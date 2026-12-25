//! The search recorder (`RecordFile`): text lines on the decisions of the main
//! thread's search, for measuring them offline. It only reads the search's
//! state; `tools/search_record_format.txt` lists every line and field.

use std::fmt::{Arguments, Write as _};
use std::fs::File;
use std::io::{BufWriter, Write as _};

use crate::board::{AttackedBy, Bitboard, Color, Move, Piece, Square};

use super::movepick::{MovePicker, PickerTables};
use super::params::P;
use super::position::{BISHOP, KING, KNIGHT, NO_MAN, PAWN, Position, QUEEN, ROOK, is_ok, type_of};
use super::timeman::{LimitsType, TimePoint};
use super::types::{Bound, Depth, PAWN_VALUE, PIECE_VALUE, VALUE_NONE, Value};
use super::worker::Stack;

/// The rules before the move loop, in the order the node asks them.
pub const RAZOR: usize = 0;
pub const REVERSE_FUTILITY: usize = 1;
pub const NULL_MOVE: usize = 2;
pub const PROBCUT: usize = 3;
pub const TABLE_PROBCUT: usize = 4;
const RULE_NAMES: [&str; 5] = ["razor", "rfp", "nmp", "pc", "smallpc"];

/// The bounds of the exchange value found by bisection, and its resolution.
const EXCHANGE_LIMIT: Value = 2600;
const EXCHANGE_STEP: Value = 16;

/// The moves a picker generated and scored, in its sorted order.
#[derive(Default)]
pub struct Kept {
    pub quiets: Vec<(Move, i32)>,
    pub captures: Vec<(Move, i32)>,
    pub quiets_made: bool,
    pub captures_made: bool,
}

/// One node entered and not yet left.
#[derive(Default)]
struct Frame {
    id: u64,
    sampled: bool,
    /// Sampled, or every node's history line is wanted.
    kept: bool,
    quiescence: bool,
    nodes_at_entry: u64,
    /// The fields of the node's own line, as they become known.
    line: String,
    /// The node line's list: ProbCut's captures or quiescence's moves.
    list: String,
    /// The move in hand: its fields and the node count before it was made.
    row: String,
    nodes_at_move: u64,
    rules: [Option<bool>; 5],
    exit: &'static str,
    best: Option<(Move, i32, char)>,
    searched: u32,
    handed_out: i32,
    /// Quiets handed out, or dropped by the count limit, so far.
    quiets: u32,
    handed: Vec<Move>,
    tried: Vec<Move>,
    count_limit_seen: bool,
    /// The node's rules are off: what they would do is written, not done.
    priced: bool,
    /// The verdict the table's cutoff would have returned: a fail high or low.
    table_cut: Option<bool>,
    /// The rules that would prune the move in hand, `+`-joined, and whether
    /// it is at or past the count limit.
    would: String,
    at_limit: bool,
    /// Quiescence's gates of the move in hand, appended to its item.
    gates: String,
}

impl Frame {
    fn reset(&mut self) {
        self.line.clear();
        self.list.clear();
        self.row.clear();
        self.rules = [None; 5];
        self.exit = "";
        self.best = None;
        self.searched = 0;
        self.handed_out = 0;
        self.quiets = 0;
        self.handed.clear();
        self.tried.clear();
        self.count_limit_seen = false;
        self.priced = false;
        self.table_cut = None;
        self.reset_move();
    }

    fn reset_move(&mut self) {
        self.would.clear();
        self.at_limit = false;
        self.gates.clear();
    }

    fn up(&self) -> u64 {
        if self.sampled { self.id } else { 0 }
    }
}

pub struct Recorder {
    out: BufWriter<File>,
    /// A node is sampled when its table key is divisible by this.
    pub stride: u64,
    /// Every node with a best move writes its history line.
    pub all: bool,
    /// Correction updates write their lines.
    pub corr: bool,
    /// Sampled nodes are priced: the pruning rules are written, not acted on.
    pub price: bool,
    /// Sampled nodes write their position.
    pub fen: bool,
    /// The caller's mark on the `G` lines; empty for none.
    pub tag: String,
    /// The index of the position about to be searched, where there is one.
    pub position: Option<usize>,
    /// Main-search and quiescence nodes entered since the file was opened.
    nodes: u64,
    /// The frames of the nodes open now; the rest are spare.
    frames: Vec<Frame>,
    live: usize,
}

/// Appends a field to a line being built.
fn put(line: &mut String, field: Arguments<'_>) {
    let _ = line.write_fmt(field);
}

fn move_kind(pos: &Position, m: Move) -> char {
    if m.is_promotion() {
        'p'
    } else if pos.capture(m) {
        'c'
    } else {
        'q'
    }
}

fn move_text(m: Move) -> String {
    if is_ok(m) {
        m.to_string()
    } else {
        String::from("-")
    }
}

fn man_letter(man: usize) -> char {
    let letter = ['-', 'P', 'N', 'B', 'R', 'Q', 'K', '-'][type_of(man)];
    if man >= 8 {
        letter.to_ascii_lowercase()
    } else {
        letter
    }
}

pub fn bound_letter(bound: Bound) -> char {
    match bound {
        Bound::None => 'n',
        Bound::Upper => 'u',
        Bound::Lower => 'l',
        Bound::Exact => 'e',
    }
}

/// What the move wins at once: the man taken, the pawn taken in passing, and
/// for a promotion the new piece less a pawn.
fn immediate_gain(pos: &Position, m: Move) -> Value {
    let mut gain = 0;
    if pos.capture(m) {
        let man = pos.man_on(m.to_sq());
        gain = if man == NO_MAN {
            PAWN_VALUE
        } else {
            PIECE_VALUE[man]
        };
    }
    if m.is_promotion() {
        gain += PIECE_VALUE[m.promotion_piece().type_code()] - PAWN_VALUE;
    }
    gain
}

/// The exchange value of `m`, by bisection of the engine's exchange test.
fn exchange_value(pos: &Position, m: Move) -> Value {
    let (mut low, mut high) = (-EXCHANGE_LIMIT, EXCHANGE_LIMIT);
    if !pos.see_ge(m, low) {
        return low;
    }
    if pos.see_ge(m, high) {
        return high;
    }
    while high - low > EXCHANGE_STEP {
        let mid = (low + high) / 2;
        if pos.see_ge(m, mid) {
            low = mid;
        } else {
            high = mid;
        }
    }
    low
}

/// The bounds of [`exact_exchange`]: past anything an exchange can win or lose.
const EXCHANGE_REACH: Value = 8000;

/// The largest threshold the exchange test passes, to the unit.
pub fn exact_exchange(pos: &Position, m: Move) -> Value {
    let (mut low, mut high) = (-EXCHANGE_REACH, EXCHANGE_REACH);
    while high - low > 1 {
        let mid = low + (high - low) / 2;
        if pos.see_ge(m, mid) {
            low = mid;
        } else {
            high = mid;
        }
    }
    low
}

/// A rule's test as `contracts,gap,margin`; `-` for a gap the node lacks.
fn gate_text(contracts: bool, gap: Option<Value>, margin: Value, separator: char) -> String {
    let gap = gap.map_or_else(|| String::from("-"), |g| g.to_string());
    format!("{}{separator}{gap}{separator}{margin}", u8::from(contracts))
}

/// The mean and standard deviation of the scores, truncated to whole units.
fn spread(moves: &[(Move, i32)]) -> Option<(i64, u64)> {
    let n = i64::try_from(moves.len()).ok().filter(|&n| n > 0)?;
    let mean = moves.iter().map(|&(_, s)| i64::from(s)).sum::<i64>() / n;
    let squares: u64 = moves
        .iter()
        .map(|&(_, s)| {
            let d = i64::from(s).abs_diff(mean);
            d * d
        })
        .sum();
    Some((mean, (squares / n.unsigned_abs()).isqrt()))
}

/// The pawns of `color`'s attacks.
fn pawn_attacks(pawns: Bitboard, color: Color) -> Bitboard {
    const FILE_A: u64 = 0x0101_0101_0101_0101;
    const FILE_H: u64 = FILE_A << 7;
    Bitboard(if color == Color::White {
        ((pawns.0 << 7) & !FILE_H) | ((pawns.0 << 9) & !FILE_A)
    } else {
        ((pawns.0 >> 9) & !FILE_H) | ((pawns.0 >> 7) & !FILE_A)
    })
}

/// The picker's hand-out order of a sorted list: the table's move first if it
/// is there, then the moves `good` accepts, then the rest.
fn hand_out_order(
    list: &[(Move, i32)],
    table_move: Move,
    good: impl Fn(Move, i32) -> bool,
) -> Vec<(Move, i32)> {
    let mut order = Vec::with_capacity(list.len());
    order.extend(list.iter().filter(|e| e.0 == table_move));
    let rest = || list.iter().filter(|e| e.0 != table_move);
    order.extend(rest().filter(|e| good(e.0, e.1)));
    order.extend(rest().filter(|e| !good(e.0, e.1)));
    order
}

/// One earlier move, `man.target.capture.check`, as the history rows see it.
fn earlier_move(frame: &Stack<'_>) -> String {
    let m = frame.current_move;
    if is_ok(m) {
        let (man, capture, check) = frame.record_move;
        format!(
            "{}.{}.{}.{}",
            man_letter(usize::from(man)),
            m.to_sq(),
            u8::from(capture),
            u8::from(check)
        )
    } else if m.is_null() {
        String::from("-")
    } else {
        String::from("null")
    }
}

impl Recorder {
    /// Opens `path` to append to.
    pub fn create(path: &str) -> std::io::Result<Self> {
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?;
        Ok(Self {
            out: BufWriter::with_capacity(1 << 20, file),
            stride: 64,
            all: false,
            corr: false,
            price: false,
            fen: false,
            tag: String::new(),
            position: None,
            nodes: 0,
            frames: Vec::new(),
            live: 0,
        })
    }

    pub fn flush(&mut self) {
        let _ = self.out.flush();
    }

    /// The `G` line of one search.
    pub fn go(&mut self, fen: &str, limits: &LimitsType) {
        self.live = 0;
        let mut line = String::new();
        if let Some(index) = self.position.take() {
            put(&mut line, format_args!(" index={index}"));
        }
        if !self.tag.is_empty() {
            put(
                &mut line,
                format_args!(" tag={}", self.tag.replace(' ', "_")),
            );
        }
        put(&mut line, format_args!(" fen={}", fen.replace(' ', "_")));
        let numbers: [(&str, i64); 10] = [
            ("depth", i64::from(limits.depth)),
            ("nodes", i64::try_from(limits.nodes).unwrap_or(i64::MAX)),
            ("movetime", limits.movetime),
            ("wtime", limits.time[0]),
            ("btime", limits.time[1]),
            ("winc", limits.inc[0]),
            ("binc", limits.inc[1]),
            ("movestogo", i64::from(limits.movestogo)),
            ("mate", i64::from(limits.mate)),
            ("infinite", i64::from(limits.infinite)),
        ];
        for (name, value) in numbers {
            if value != 0 {
                put(&mut line, format_args!(" {name}={value}"));
            }
        }
        if limits.ponder_mode {
            line.push_str(" ponder=1");
        }
        if !limits.searchmoves.is_empty() {
            line.push_str(" searchmoves=");
            for (i, m) in limits.searchmoves.iter().enumerate() {
                let sep = if i == 0 { "" } else { "," };
                put(&mut line, format_args!("{sep}{m}"));
            }
        }
        let _ = writeln!(self.out, "G id={} up=0{line}", self.nodes);
    }

    /// A node of the main search or of quiescence is entered; `priceable`
    /// says whether its kind of node may be priced.
    pub fn enter(&mut self, key: u64, nodes: u64, quiescence: bool, priceable: bool) {
        self.nodes += 1;
        if self.live == self.frames.len() {
            self.frames.push(Frame::default());
        }
        let sampled = key.is_multiple_of(self.stride);
        let frame = &mut self.frames[self.live];
        self.live += 1;
        frame.reset();
        frame.id = self.nodes;
        frame.sampled = sampled;
        frame.kept = sampled || self.all;
        frame.priced = sampled && priceable && self.price;
        frame.quiescence = quiescence;
        frame.nodes_at_entry = nodes;
        if sampled {
            put(&mut frame.line, format_args!(" key={key:016x}"));
        }
    }

    /// The node returns `value`: its line is written.
    pub fn leave(&mut self, value: Value, nodes: u64) {
        let Some(top) = self.live.checked_sub(1) else {
            return;
        };
        self.live = top;
        let frame = &mut self.frames[top];
        if !frame.sampled {
            return;
        }
        let line = &mut frame.line;
        if frame.priced {
            line.push_str(" priced=1");
        }
        if let Some(high) = frame.table_cut {
            put(
                line,
                format_args!(" ttcut={}", if high { 'h' } else { 'l' }),
            );
        }
        if frame.quiescence {
            if !frame.list.is_empty() {
                put(line, format_args!(" moves={}", frame.list));
            }
        } else {
            for (name, rule) in RULE_NAMES.iter().zip(frame.rules) {
                let said = match rule {
                    None => 'n',
                    Some(false) => '0',
                    Some(true) => '1',
                };
                put(line, format_args!(" {name}={said}"));
            }
            if !frame.list.is_empty() {
                put(line, format_args!(" pc_moves={}", frame.list));
            }
            if let Some((m, rank, kind)) = frame.best {
                put(line, format_args!(" best={m} brank={rank} bkind={kind}"));
            }
            put(
                line,
                format_args!(" searched={} handed={}", frame.searched, frame.handed_out),
            );
        }
        let tag = if frame.quiescence { 'Q' } else { 'N' };
        let _ = writeln!(
            self.out,
            "{tag} id={id} up={id}{line} exit={exit} value={value} nodes={spent}",
            id = frame.id,
            exit = frame.exit,
            spent = nodes - frame.nodes_at_entry,
        );
    }

    /// The open node's frame, if it is sampled.
    fn sampled(&mut self) -> Option<&mut Frame> {
        let top = self.live.checked_sub(1)?;
        Some(&mut self.frames[top]).filter(|f| f.sampled)
    }

    /// The open node's frame, if its moves are followed.
    fn kept(&mut self) -> Option<&mut Frame> {
        let top = self.live.checked_sub(1)?;
        Some(&mut self.frames[top]).filter(|f| f.kept)
    }

    pub fn is_sampled(&mut self) -> bool {
        self.sampled().is_some()
    }

    /// Whether the open node's rules are off.
    pub fn priced(&self) -> bool {
        self.live
            .checked_sub(1)
            .is_some_and(|top| self.frames[top].priced)
    }

    /// The table's cutoff would have returned here, with this verdict.
    pub fn would_table_cut(&mut self, high: bool) {
        if let Some(frame) = self.sampled() {
            frame.table_cut = Some(high);
        }
    }

    /// `rule` would prune the move in hand.
    pub fn would(&mut self, rule: &str) {
        if let Some(frame) = self.sampled() {
            let sep = if frame.would.is_empty() { "" } else { "+" };
            put(&mut frame.would, format_args!("{sep}{rule}"));
        }
    }

    /// The move in hand is at or past the count limit.
    pub fn at_limit(&mut self) {
        if let Some(frame) = self.sampled() {
            frame.at_limit = true;
        }
    }

    pub fn is_kept(&mut self) -> bool {
        self.kept().is_some()
    }

    /// A rule's contracts, gap and margin, on the open node's line.
    pub fn gate(&mut self, name: &str, contracts: bool, gap: Option<Value>, margin: Value) {
        if let Some(frame) = self.sampled() {
            let text = gate_text(contracts, gap, margin, ',');
            put(&mut frame.line, format_args!(" {name}={text}"));
        }
    }

    /// The same for a rule of the move loop, on the move in hand.
    pub fn move_gate(&mut self, name: &str, contracts: bool, gap: Value, margin: Value) {
        if let Some(frame) = self.sampled() {
            let text = gate_text(contracts, Some(gap), margin, ',');
            put(&mut frame.row, format_args!(" {name}={text}"));
        }
    }

    /// Quiescence's four tests of the move in hand, in their order.
    pub fn quiet_search_gates(&mut self, gates: [(bool, Value, Value); 4]) {
        if let Some(frame) = self.sampled() {
            frame.gates.clear();
            for (contracts, gap, margin) in gates {
                let text = gate_text(contracts, Some(gap), margin, '/');
                put(&mut frame.gates, format_args!(",{text}"));
            }
        }
    }

    /// Adds fields to the open node's line.
    pub fn field(&mut self, field: Arguments<'_>) {
        if let Some(frame) = self.sampled() {
            put(&mut frame.line, field);
        }
    }

    /// Adds an item to the open node's list.
    pub fn item(&mut self, item: Arguments<'_>) {
        if let Some(frame) = self.sampled() {
            let sep = if frame.list.is_empty() { "" } else { ";" };
            put(&mut frame.list, format_args!("{sep}{item}"));
        }
    }

    /// Adds a field the node may come to again, once.
    pub fn field_once(&mut self, field: &str) {
        if let Some(frame) = self.sampled()
            && !frame.line.contains(field)
        {
            frame.line.push_str(field);
        }
    }

    pub fn rule(&mut self, rule: usize, held: bool) {
        if let Some(frame) = self.sampled() {
            frame.rules[rule] = Some(held);
        }
    }

    pub fn exit(&mut self, exit: &'static str) {
        if let Some(frame) = self.sampled() {
            frame.exit = exit;
        }
    }

    /// The table's entry at a main-search node.
    pub fn table_entry(
        &mut self,
        pos: &Position,
        hit: bool,
        value: Value,
        bound: Bound,
        depth: Depth,
        age: u8,
        m: Move,
    ) {
        if let Some(frame) = self.sampled() {
            let line = &mut frame.line;
            put(line, format_args!(" tt={}", u8::from(hit)));
            if hit {
                if value != VALUE_NONE {
                    put(line, format_args!(" ttv={value}"));
                }
                put(
                    line,
                    format_args!(" ttb={} ttd={depth} ttage={age}", bound_letter(bound)),
                );
            }
            let kind = if is_ok(m) && pos.legal(m) {
                move_kind(pos, m)
            } else {
                '-'
            };
            put(line, format_args!(" ttm={kind}"));
        }
    }

    /// The open node's position, where `RecordFen` asks for it.
    pub fn position_field(&mut self, pos: &Position) {
        if self.fen
            && let Some(frame) = self.sampled()
        {
            let fen = pos.board().to_fen().replace(' ', "_");
            put(&mut frame.line, format_args!(" fen={fen}"));
        }
    }

    /// The table move's kind at a quiescence node.
    pub fn table_move(&mut self, pos: &Position, m: Move, legal: bool) {
        let kind = if legal { move_kind(pos, m) } else { '-' };
        self.field(format_args!(" ttm={kind}"));
    }

    /// A move the picker handed out, before anything is decided about it.
    pub fn move_start(
        &mut self,
        pos: &Position,
        picker: &MovePicker<'_>,
        m: Move,
        rank: i32,
        depth: Depth,
        alpha: Value,
        best: Value,
    ) {
        let Some(frame) = self.kept() else {
            return;
        };
        frame.handed.push(m);
        frame.handed_out = rank;
        let quiet = !pos.capture_stage(m);
        frame.quiets += u32::from(quiet);
        if !frame.sampled {
            return;
        }
        frame.reset_move();
        let row = &mut frame.row;
        row.clear();
        put(row, format_args!(" move={m} rank={rank}"));
        if quiet {
            put(row, format_args!(" qrank={}", frame.quiets));
        }
        put(
            row,
            format_args!(
                " kind={} check={} cs={} gain={} gain10={} d={depth} a={alpha}",
                move_kind(pos, m),
                u8::from(pos.gives_check(m)),
                u8::from(!quiet),
                PIECE_VALUE[pos.man_on(m.to_sq())],
                immediate_gain(pos, m),
            ),
        );
        if best > -super::types::VALUE_INFINITE {
            put(row, format_args!(" best={best}"));
        }
        if let Some(score) = picker.record_score(m) {
            put(row, format_args!(" score={score}"));
        }
        if quiet
            && pos.checkers().is_empty()
            && let Some(kept) = picker.record_kept()
            && kept.quiets_made
            && let Some((mean, deviation)) = spread(&kept.quiets)
        {
            let n = kept.quiets.len();
            put(row, format_args!(" qn={n} qmean={mean} qdev={deviation}"));
        }
        put(row, format_args!(" see={}", exchange_value(pos, m)));
    }

    /// Adds fields to the move in hand.
    pub fn move_field(&mut self, field: Arguments<'_>) {
        if let Some(frame) = self.sampled() {
            put(&mut frame.row, field);
        }
    }

    /// The move in hand is finished with: its `M` line.
    pub fn move_done(&mut self, end: Arguments<'_>) {
        let Some(top) = self.live.checked_sub(1) else {
            return;
        };
        let frame = &mut self.frames[top];
        if !frame.sampled || frame.row.is_empty() {
            return;
        }
        if !frame.would.is_empty() {
            put(&mut frame.row, format_args!(" would={}", frame.would));
        }
        if frame.at_limit {
            frame.row.push_str(" atlimit=1");
        }
        let _ = writeln!(
            self.out,
            "M id={id} up={id}{row} {end}",
            id = frame.id,
            row = frame.row,
        );
        frame.row.clear();
    }

    /// The move in hand is pruned by `rule`, at the pruning depth it had.
    pub fn pruned(&mut self, rule: &str, depth: Depth) {
        self.move_field(format_args!(" pd={depth} prune={rule}"));
        self.move_done(format_args!("end=pruned"));
    }

    /// The move in hand is about to be made and searched.
    pub fn make(&mut self, m: Move, nodes: u64) {
        if let Some(frame) = self.kept() {
            frame.tried.push(m);
            frame.searched += 1;
            frame.nodes_at_move = nodes;
        }
    }

    /// The move in hand has been searched.
    pub fn searched(&mut self, value: Value, nodes: u64) {
        let Some(frame) = self.sampled() else {
            return;
        };
        let spent = nodes - frame.nodes_at_move;
        put(&mut frame.row, format_args!(" v={value} nodes={spent}"));
        self.move_done(format_args!("end=searched"));
    }

    pub fn best(&mut self, pos: &Position, m: Move, rank: i32) {
        if let Some(frame) = self.sampled() {
            frame.best = Some((m, rank, move_kind(pos, m)));
        }
    }

    /// The count limit has just dropped the quiets not yet handed out: a line
    /// each, the first time it does so at a node.
    pub fn count_limit(
        &mut self,
        pos: &Position,
        picker: &MovePicker<'_>,
        tables: &PickerTables<'_>,
        excluded: Move,
        depth: Depth,
        alpha: Value,
        best: Value,
    ) {
        let Some(top) = self.live.checked_sub(1) else {
            return;
        };
        let frame = &mut self.frames[top];
        if !frame.kept || frame.count_limit_seen {
            return;
        }
        frame.count_limit_seen = true;
        if !frame.sampled {
            return;
        }
        let made = picker.record_kept().filter(|k| k.quiets_made);
        let scored_by_picker = made.is_some();
        let list = made.map_or_else(
            || picker.record_quiets(pos, tables),
            |kept| kept.quiets.clone(),
        );
        let n = list.len();
        let stats = spread(&list);
        let good = P.mp_good_quiet_threshold();
        let order = hand_out_order(&list, picker.record_table_move(), |_, s| s > good);
        let mut qrank = frame.quiets;
        for (m, score) in order {
            if m == excluded || frame.handed.contains(&m) {
                continue;
            }
            qrank += 1;
            let mut row = format!(
                " move={m} qrank={qrank} kind={} check={} cs=0 gain={} gain10={} d={depth} \
                 a={alpha}",
                move_kind(pos, m),
                u8::from(pos.gives_check(m)),
                PIECE_VALUE[pos.man_on(m.to_sq())],
                immediate_gain(pos, m),
            );
            if best > -super::types::VALUE_INFINITE {
                put(&mut row, format_args!(" best={best}"));
            }
            put(&mut row, format_args!(" score={score}"));
            if let Some((mean, deviation)) = stats {
                put(
                    &mut row,
                    format_args!(" qn={n} qmean={mean} qdev={deviation}"),
                );
            }
            let _ = writeln!(
                self.out,
                "M id={id} up={id}{row} see={} prune=count qgen={} end=pruned",
                exchange_value(pos, m),
                u8::from(scored_by_picker),
                id = frame.id,
            );
        }
    }

    /// The `H` line of a node that ends with a best move, written before the
    /// node's history updates. `below` is the stack up to the node's frame.
    pub fn history(
        &mut self,
        pos: &Position,
        picker: &MovePicker<'_>,
        tables: &PickerTables<'_>,
        below: &[Stack<'_>],
        ply: i32,
        depth: Depth,
        best: Move,
    ) {
        let Some(top) = self.live.checked_sub(1) else {
            return;
        };
        let frame = &self.frames[top];
        if !frame.kept {
            return;
        }
        let us = pos.side_to_move();
        let in_check = pos.checkers().any();
        let mut line = String::new();
        put(
            &mut line,
            format_args!(
                " stm={} depth={depth} ply={ply} check={} pawnkey={:016x}",
                if us == Color::White { 'w' } else { 'b' },
                u8::from(in_check),
                pos.pawn_key(),
            ),
        );
        for (k, earlier) in below.iter().rev().take(6).enumerate() {
            put(
                &mut line,
                format_args!(" h{}={}", k + 1, earlier_move(earlier)),
            );
        }

        let made = picker.record_kept();
        let quiets_made = made.is_some_and(|k| k.quiets_made);
        let captures_made = made.is_some_and(|k| k.captures_made);
        let quiets = made.filter(|k| k.quiets_made).map_or_else(
            || picker.record_quiets(pos, tables),
            |kept| kept.quiets.clone(),
        );
        let captures = made.filter(|k| k.captures_made).map_or_else(
            || picker.record_captures(pos, tables),
            |kept| kept.captures.clone(),
        );
        let good_quiet = P.mp_good_quiet_threshold();
        let good_divisor = P.mp_good_capture_see_div();
        let table_move = picker.record_table_move();
        // In check the evasions are one list, handed out as sorted.
        let quiets = hand_out_order(&quiets, table_move, |_, s| in_check || s > good_quiet);
        let captures = hand_out_order(&captures, table_move, |m, s| {
            in_check || pos.see_ge(m, -s / good_divisor)
        });

        let attacked = pos.attacked(AttackedBy::Anything);
        let by_pawns = pos.attacked(AttackedBy::Pawns);
        let by_minors = pos.attacked(AttackedBy::MinorsOrLess);
        let by_rooks = pos.attacked(AttackedBy::RooksOrLess);
        let cheaper = |kind: usize| match kind {
            KNIGHT | BISHOP => by_pawns,
            ROOK => by_minors,
            QUEEN => by_rooks,
            PAWN | KING => Bitboard::EMPTY,
            _ => Bitboard::EMPTY,
        };
        let own_pawns = pos.pawns(us);

        line.push_str(" quiets=");
        for (i, &(m, score)) in quiets.iter().enumerate() {
            let (from, to): (Square, Square) = (m.from_sq(), m.to_sq());
            let man = pos.moved_man(m);
            let lesser = cheaper(type_of(man));
            let others = if type_of(man) == PAWN {
                Bitboard(own_pawns.0 & !Bitboard::from(from).0)
            } else {
                own_pawns
            };
            let defended = pawn_attacks(others, us);
            let sep = if i == 0 { "" } else { ";" };
            put(
                &mut line,
                format_args!(
                    "{sep}{m},{},{from},{to},{},{},{},{},{},{},{},{score},{}",
                    man_letter(man),
                    u8::from(attacked.contains(from)),
                    u8::from(attacked.contains(to)),
                    u8::from(lesser.contains(from)),
                    u8::from(lesser.contains(to)),
                    u8::from(defended.contains(from)),
                    u8::from(defended.contains(to)),
                    u8::from(pos.gives_check(m)),
                    u8::from(frame.tried.contains(&m)),
                ),
            );
        }
        line.push_str(" captures=");
        for (i, &(m, score)) in captures.iter().enumerate() {
            let man = pos.man_on(m.to_sq());
            let taken = if !pos.capture(m) {
                '-'
            } else if man == NO_MAN {
                if us == Color::White { 'p' } else { 'P' }
            } else {
                man_letter(man)
            };
            let sep = if i == 0 { "" } else { ";" };
            put(
                &mut line,
                format_args!(
                    "{sep}{m},{},{},{},{taken},{score},{}",
                    man_letter(pos.moved_man(m)),
                    m.from_sq(),
                    m.to_sq(),
                    u8::from(frame.tried.contains(&m)),
                ),
            );
        }
        let _ = writeln!(
            self.out,
            "H id={} up={}{line} qgen={} cgen={} best={best}",
            frame.id,
            frame.up(),
            u8::from(quiets_made),
            u8::from(captures_made),
        );
    }

    /// A `C` line: one update of the correction histories.
    pub fn correction(
        &mut self,
        pos: &Position,
        below: &[Stack<'_>],
        source: &str,
        ply: i32,
        depth: Depth,
        value: Value,
        static_eval: Value,
        raw: Value,
        sum: i32,
        bonus: i32,
        excluded: Move,
    ) {
        if !self.corr {
            return;
        }
        let Some(top) = self.live.checked_sub(1) else {
            return;
        };
        let frame = &self.frames[top];
        let board = pos.board();
        let mut line = String::new();
        put(
            &mut line,
            format_args!(
                " src={source} ply={ply} depth={depth} value={value} s={static_eval} raw={raw} \
                 cv={sum} bonus={bonus} excl={} stm={} queen={}",
                move_text(excluded),
                if pos.side_to_move() == Color::White {
                    'w'
                } else {
                    'b'
                },
                u8::from(pos.has_queen()),
            ),
        );
        put(
            &mut line,
            format_args!(
                " pawnkey={:016x} minorkey={:016x} npwkey={:016x} npbkey={:016x}",
                pos.pawn_key(),
                pos.minor_piece_key(),
                pos.non_pawn_key(Color::White),
                pos.non_pawn_key(Color::Black),
            ),
        );
        let mut back = below.iter().rev();
        let previous = back.next().map_or(Move::NULL, |f| f.current_move);
        if is_ok(previous) {
            let to = previous.to_sq();
            put(
                &mut line,
                format_args!(" prev={}.{}", pos.man_on(to), to.index()),
            );
        } else {
            line.push_str(" prev=-");
        }
        // The rows two, four and six plies back.
        for (k, earlier) in below.iter().rev().enumerate().take(6) {
            if k % 2 == 1 {
                let (man, to) = earlier.continuation_correction_history;
                put(&mut line, format_args!(" cont{}={man}.{to}", k + 1));
            }
        }
        line.push_str(" mat=");
        for (i, color) in [Color::White, Color::Black].into_iter().enumerate() {
            let sep = if i == 0 { "" } else { "." };
            put(
                &mut line,
                format_args!(
                    "{sep}{}.{}.{}.{}.{}",
                    board.pieces(color, Piece::Pawn).count(),
                    board.pieces(color, Piece::Knight).count(),
                    board.pieces(color, Piece::Bishop).count(),
                    board.pieces(color, Piece::Rook).count(),
                    board.pieces(color, Piece::Queen).count(),
                ),
            );
        }
        let _ = writeln!(self.out, "C id={} up={}{line}", frame.id, frame.up());
    }

    /// An `S` line: one singular attempt at the open node.
    pub fn singular(&mut self, fields: Arguments<'_>) {
        let Some(frame) = self.sampled() else {
            return;
        };
        let id = frame.id;
        let _ = writeln!(self.out, "S id={id} up={id} {fields}");
    }

    /// An `R` line: one root iteration.
    pub fn iteration(&mut self, fields: Arguments<'_>, ms: TimePoint) {
        let _ = writeln!(self.out, "R id={} up=0 {fields} ms={ms}", self.nodes);
    }

    /// A quiescence move's item, up to what became of it.
    pub fn quiet_search_move(
        &mut self,
        pos: &Position,
        m: Move,
        alpha: Value,
        check: bool,
        recapture: bool,
    ) {
        if let Some(frame) = self.sampled() {
            frame.reset_move();
            frame.row.clear();
            put(
                &mut frame.row,
                format_args!(
                    "{m},{alpha},{},{},{},{},{},{}",
                    move_kind(pos, m),
                    u8::from(check),
                    u8::from(recapture),
                    PIECE_VALUE[pos.man_on(m.to_sq())],
                    immediate_gain(pos, m),
                    exchange_value(pos, m),
                ),
            );
        }
    }

    /// The quiescence move in hand: pruned by `rule`, or searched. At a
    /// priced node a searched move names the rules that would have cut it.
    pub fn quiet_search_end(&mut self, rule: &str, value: Option<Value>) {
        if let Some(frame) = self.sampled() {
            let sep = if frame.list.is_empty() { "" } else { ";" };
            let rule = if frame.would.is_empty() || value.is_none() {
                rule
            } else {
                &frame.would
            };
            put(&mut frame.list, format_args!("{sep}{},{rule},", frame.row));
            match value {
                Some(value) => put(&mut frame.list, format_args!("{value}")),
                None => frame.list.push('-'),
            }
            frame.list.push_str(&frame.gates);
        }
    }
}
