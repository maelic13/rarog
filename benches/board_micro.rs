//! Cross-engine board microbenchmark (`cross-engine-board-v3`) for Rarog.
//!
//! Matches the exact `cross-engine-board-v3` contract (`CONTRACT.md`) and
//! Manta's `tools/board_micro.zig` workload and output format so Rarog can be
//! timed head-to-head against Manta, Basilisk, Stockfish, and Pawnocchio via
//! `board_micro_run.py`.

use std::env;
use std::fs;
use std::hint::black_box;
use std::process::ExitCode;
use std::time::Instant;

use rarog::board::{Board, CROSS_ENGINE_SEE_VALUES, Move, MoveList, STARTING_FEN};

const PERFT_SPECS: [(&str, u32); 3] = [
    (STARTING_FEN, 4),
    (
        "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1",
        3,
    ),
    ("8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1", 5),
];

#[derive(Copy, Clone)]
struct MoveEntry {
    board_index: u32,
    mv: Move,
}

#[derive(Default)]
struct Oracle {
    positions: u64,
    legal: u64,
    tactical: u64,
    checking: u64,
    present: bool,
}

struct Inputs {
    boards: Vec<Board>,
    legal: Vec<MoveList>,
    all_moves: Vec<MoveEntry>,
    captures: Vec<MoveEntry>,
    quiets: Vec<MoveEntry>,
    table_moves: Vec<MoveEntry>,
    not_in_check: Vec<u32>,
    perft_roots: Vec<(Board, u32)>,
    oracle: Oracle,
}

#[derive(Copy, Clone, Eq, PartialEq)]
enum ColumnId {
    LegalGen,
    CaptureGen,
    QuietGen,
    StagedGen,
    MakeUnmake,
    SeeCaptures,
    SeeQuiets,
    TableMoveTest,
    BoardPerft,
    GivesCheck,
}

impl ColumnId {
    const ALL: [Self; 10] = [
        Self::LegalGen,
        Self::CaptureGen,
        Self::QuietGen,
        Self::StagedGen,
        Self::MakeUnmake,
        Self::SeeCaptures,
        Self::SeeQuiets,
        Self::TableMoveTest,
        Self::BoardPerft,
        Self::GivesCheck,
    ];

    const fn name(self) -> &'static str {
        match self {
            Self::LegalGen => "legal_gen",
            Self::CaptureGen => "capture_gen",
            Self::QuietGen => "quiet_gen",
            Self::StagedGen => "staged_gen",
            Self::MakeUnmake => "make_unmake",
            Self::SeeCaptures => "see_captures",
            Self::SeeQuiets => "see_quiets",
            Self::TableMoveTest => "table_move_test",
            Self::BoardPerft => "board_perft",
            Self::GivesCheck => "gives_check",
        }
    }

    const fn unit(self) -> &'static str {
        match self {
            Self::LegalGen | Self::CaptureGen | Self::QuietGen | Self::StagedGen => "positions",
            Self::MakeUnmake
            | Self::SeeCaptures
            | Self::SeeQuiets
            | Self::TableMoveTest
            | Self::GivesCheck => "moves",
            Self::BoardPerft => "leaves",
        }
    }
}

#[derive(Copy, Clone, Default)]
struct Pass {
    ops: u64,
    sum: u64,
}

fn parse_oracle_line(line: &str) -> Oracle {
    let mut oracle = Oracle::default();
    let mut found = 0u8;
    let mut tokens = line.split_whitespace();
    while let Some(tok) = tokens.next() {
        match tok {
            "positions" => {
                if let Some(v) = tokens.next().and_then(|s| s.parse().ok()) {
                    oracle.positions = v;
                    found |= 1;
                }
            }
            "legal" => {
                if let Some(v) = tokens.next().and_then(|s| s.parse().ok()) {
                    oracle.legal = v;
                    found |= 2;
                }
            }
            "tactical" => {
                if let Some(v) = tokens.next().and_then(|s| s.parse().ok()) {
                    oracle.tactical = v;
                    found |= 4;
                }
            }
            "checking" => {
                if let Some(v) = tokens.next().and_then(|s| s.parse().ok()) {
                    oracle.checking = v;
                    found |= 8;
                }
            }
            _ => {}
        }
    }
    oracle.present = found == 15;
    oracle
}

impl Inputs {
    fn load(fen_path: &str) -> Result<Self, String> {
        let text =
            fs::read_to_string(fen_path).map_err(|e| format!("failed to read {fen_path}: {e}"))?;
        let mut fens = Vec::new();
        let mut oracle = Oracle::default();
        for raw_line in text.lines() {
            let line = raw_line.trim_end();
            if line.is_empty() {
                continue;
            }
            if line.starts_with("# Oracle:") {
                oracle = parse_oracle_line(line);
                continue;
            }
            if line.starts_with('#') {
                continue;
            }
            fens.push(line.to_string());
        }

        let count = fens.len();
        let mut boards = Vec::with_capacity(count);
        let mut legal = Vec::with_capacity(count);
        let mut all_moves = Vec::new();
        let mut captures = Vec::new();
        let mut quiets = Vec::new();
        let mut not_in_check = Vec::new();

        for (idx, fen) in fens.iter().enumerate() {
            let board = Board::from_fen(fen).map_err(|e| format!("bad FEN {idx}: {e}"))?;
            board.check_consistency()?;
            let mut ml = MoveList::new();
            board.generate_legal_movelist_into(&mut ml);
            let idx_u32 = u32::try_from(idx).map_err(|_| "too many boards".to_string())?;
            if !board.is_in_check() {
                not_in_check.push(idx_u32);
            }
            for &mv in ml.as_slice() {
                let entry = MoveEntry {
                    board_index: idx_u32,
                    mv,
                };
                all_moves.push(entry);
                if board.is_tactical(mv) {
                    captures.push(entry);
                } else {
                    quiets.push(entry);
                }
            }
            boards.push(board);
            legal.push(ml);
        }

        let mut table_moves = Vec::with_capacity(all_moves.len() * 2);
        for idx in 0..count {
            let idx_u32 = u32::try_from(idx).map_err(|_| "too many boards".to_string())?;
            let other = (idx + 1) % count;
            for &mv in legal[idx].as_slice() {
                table_moves.push(MoveEntry {
                    board_index: idx_u32,
                    mv,
                });
            }
            for &mv in legal[other].as_slice() {
                table_moves.push(MoveEntry {
                    board_index: idx_u32,
                    mv,
                });
            }
        }

        let mut perft_roots = Vec::with_capacity(PERFT_SPECS.len());
        for (fen, depth) in PERFT_SPECS {
            let board = Board::from_fen(fen).map_err(|e| format!("bad perft FEN: {e}"))?;
            perft_roots.push((board, depth));
        }

        Ok(Self {
            boards,
            legal,
            all_moves,
            captures,
            quiets,
            table_moves,
            not_in_check,
            perft_roots,
            oracle,
        })
    }
}

fn legal_gen(inputs: &mut Inputs) -> Pass {
    let mut ops = 0u64;
    let mut sum = 0u64;
    let mut ml = MoveList::new();
    for board in &inputs.boards {
        board.generate_legal_movelist_into(&mut ml);
        black_box(&ml);
        ops += 1;
        let len = ml.len() as u64;
        let last = if ml.is_empty() {
            0u64
        } else {
            u64::from(ml.as_slice()[ml.len() - 1].0)
        };
        sum = sum.wrapping_mul(31).wrapping_add(len).wrapping_add(last);
    }
    Pass { ops, sum }
}

fn capture_gen(inputs: &mut Inputs) -> Pass {
    let mut ops = 0u64;
    let mut sum = 0u64;
    let mut ml = MoveList::new();
    for board in &inputs.boards {
        board.generate_tacticals_into(&mut ml);
        black_box(&ml);
        ops += 1;
        let len = ml.len() as u64;
        let last = if ml.is_empty() {
            0u64
        } else {
            u64::from(ml.as_slice()[ml.len() - 1].0)
        };
        sum = sum.wrapping_mul(31).wrapping_add(len).wrapping_add(last);
    }
    Pass { ops, sum }
}

fn quiet_gen(inputs: &mut Inputs) -> Pass {
    let mut ops = 0u64;
    let mut sum = 0u64;
    let mut ml = MoveList::new();
    for &idx in &inputs.not_in_check {
        let board = &inputs.boards[idx as usize];
        board.generate_non_tactical_quiets_into(&mut ml);
        black_box(&ml);
        ops += 1;
        let len = ml.len() as u64;
        let last = if ml.is_empty() {
            0u64
        } else {
            u64::from(ml.as_slice()[ml.len() - 1].0)
        };
        sum = sum.wrapping_mul(31).wrapping_add(len).wrapping_add(last);
    }
    Pass { ops, sum }
}

fn staged_gen(inputs: &mut Inputs) -> Pass {
    let mut ops = 0u64;
    let mut sum = 0u64;
    let mut caps = MoveList::new();
    let mut quiets = MoveList::new();
    for board in &inputs.boards {
        board.generate_tacticals_into(&mut caps);
        board.generate_non_tactical_quiets_into(&mut quiets);
        black_box(&caps);
        black_box(&quiets);
        ops += 1;
        sum = sum
            .wrapping_mul(31)
            .wrapping_add((caps.len() as u64).wrapping_mul(256))
            .wrapping_add(quiets.len() as u64);
    }
    Pass { ops, sum }
}

fn make_unmake(inputs: &mut Inputs) -> Pass {
    let mut ops = 0u64;
    let mut sum = 0u64;
    for entry in &inputs.all_moves {
        let board = &mut inputs.boards[entry.board_index as usize];
        board.make_move(entry.mv);
        let key = board.hash();
        let checkers = board.checkers().0;
        black_box(key);
        sum = sum.wrapping_add(key ^ checkers);
        board.unmake_move(entry.mv);
        ops += 1;
    }
    Pass { ops, sum }
}

fn see_captures(inputs: &mut Inputs) -> Pass {
    let mut ops = 0u64;
    let mut sum = 0u64;
    for entry in &inputs.captures {
        let board = &inputs.boards[entry.board_index as usize];
        let r = board.see_ge_exchange_with_values(entry.mv, 0, CROSS_ENGINE_SEE_VALUES);
        black_box(r);
        sum = sum.wrapping_mul(3).wrapping_add(u64::from(r));
        ops += 1;
    }
    Pass { ops, sum }
}

fn see_quiets(inputs: &mut Inputs) -> Pass {
    let mut ops = 0u64;
    let mut sum = 0u64;
    for entry in &inputs.quiets {
        let board = &inputs.boards[entry.board_index as usize];
        let r = board.see_ge_exchange_with_values(entry.mv, -75, CROSS_ENGINE_SEE_VALUES);
        black_box(r);
        sum = sum.wrapping_mul(3).wrapping_add(u64::from(r));
        ops += 1;
    }
    Pass { ops, sum }
}

fn table_move_test(inputs: &mut Inputs) -> Pass {
    let mut ops = 0u64;
    let mut sum = 0u64;
    for entry in &inputs.table_moves {
        let board = &inputs.boards[entry.board_index as usize];
        let r = board.is_legal_move(entry.mv);
        black_box(r);
        sum = sum.wrapping_mul(3).wrapping_add(u64::from(r));
        ops += 1;
    }
    Pass { ops, sum }
}

fn board_perft(inputs: &mut Inputs) -> Pass {
    let mut ops = 0u64;
    let mut sum = 0u64;
    for (board, depth) in &mut inputs.perft_roots {
        let n = board.perft(*depth);
        ops += n;
        sum = sum.wrapping_mul(1_000_003).wrapping_add(n);
    }
    Pass { ops, sum }
}

fn gives_check(inputs: &mut Inputs) -> Pass {
    let mut ops = 0u64;
    let mut sum = 0u64;
    for entry in &inputs.all_moves {
        let board = &inputs.boards[entry.board_index as usize];
        let r = board.gives_check(entry.mv);
        black_box(r);
        sum = sum.wrapping_mul(3).wrapping_add(u64::from(r));
        ops += 1;
    }
    Pass { ops, sum }
}

fn run_column(id: ColumnId, inputs: &mut Inputs) -> Pass {
    match id {
        ColumnId::LegalGen => legal_gen(inputs),
        ColumnId::CaptureGen => capture_gen(inputs),
        ColumnId::QuietGen => quiet_gen(inputs),
        ColumnId::StagedGen => staged_gen(inputs),
        ColumnId::MakeUnmake => make_unmake(inputs),
        ColumnId::SeeCaptures => see_captures(inputs),
        ColumnId::SeeQuiets => see_quiets(inputs),
        ColumnId::TableMoveTest => table_move_test(inputs),
        ColumnId::BoardPerft => board_perft(inputs),
        ColumnId::GivesCheck => gives_check(inputs),
    }
}

struct Options {
    fen_path: String,
    samples: usize,
    sample_ms: f64,
    only: Option<String>,
    preflight_only: bool,
    check_see: Option<String>,
}

fn parse_options(args: &[String]) -> Result<Options, String> {
    if args.len() < 2 {
        return Err("missing FEN path".to_string());
    }
    let mut opts = Options {
        fen_path: args[1].clone(),
        samples: 15,
        sample_ms: 200.0,
        only: None,
        preflight_only: false,
        check_see: None,
    };
    let mut idx = 2;
    while idx < args.len() {
        match args[idx].as_str() {
            "--samples" if idx + 1 < args.len() => {
                idx += 1;
                opts.samples = args[idx]
                    .parse()
                    .map_err(|_| format!("invalid --samples: {}", args[idx]))?;
            }
            "--sample-ms" if idx + 1 < args.len() => {
                idx += 1;
                opts.sample_ms = args[idx]
                    .parse()
                    .map_err(|_| format!("invalid --sample-ms: {}", args[idx]))?;
            }
            "--columns" if idx + 1 < args.len() => {
                idx += 1;
                opts.only = Some(args[idx].clone());
            }
            "--preflight-only" => {
                opts.preflight_only = true;
            }
            "--check-see" if idx + 1 < args.len() => {
                idx += 1;
                opts.check_see = Some(args[idx].clone());
            }
            other => return Err(format!("unknown argument: {other}")),
        }
        idx += 1;
    }
    if opts.samples < 3 || opts.sample_ms <= 0.0 {
        return Err("invalid sample settings".to_string());
    }
    Ok(opts)
}

fn check_see_fixtures(path: &str) -> Result<usize, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("read {path}: {e}"))?;
    let zero_king = rarog::board::SeeValues::new(100, 300, 300, 500, 900, 0);
    let mut count = 0usize;
    for (line_no, raw) in text.lines().enumerate() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split('|').collect();
        if cols.len() < 8 {
            return Err(format!("{path}:{}: malformed row", line_no + 1));
        }
        let name = cols[0];
        let fen = cols[2];
        let uci = cols[3];
        let expected: i32 = cols[5]
            .parse()
            .map_err(|_| format!("{path}:{}: bad lva {}", line_no + 1, cols[5]))?;
        let board = Board::from_fen(fen)
            .map_err(|e| format!("{path}:{} ({name}): bad FEN: {e}", line_no + 1))?;
        let mv = board
            .parse_move(uci)
            .ok_or_else(|| format!("{path}:{} ({name}): illegal move {uci}", line_no + 1))?;
        for (label, vals) in [
            ("king=20000", CROSS_ENGINE_SEE_VALUES),
            ("king=0", zero_king),
        ] {
            if board.is_capture(mv) {
                let got = board.see_with_values(mv, vals);
                if got != expected {
                    return Err(format!(
                        "{path}:{} ({name}, {label}): see={got} expected={expected}",
                        line_no + 1
                    ));
                }
            }
            for (th, want) in [
                (expected - 1, true),
                (expected, true),
                (expected + 1, false),
            ] {
                let got = board.see_ge_exchange_with_values(mv, th, vals);
                if got != want {
                    return Err(format!(
                        "{path}:{} ({name}, {label}): see_ge({th})={got} expected={want}",
                        line_no + 1
                    ));
                }
            }
        }
        count += 1;
    }
    Ok(count)
}

fn column_selected(only: Option<&str>, name: &str) -> bool {
    match only {
        None => true,
        Some(filter) => filter.split(',').any(|tok| tok == name),
    }
}

fn median(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let n = sorted.len();
    if n % 2 == 1 {
        sorted[n / 2]
    } else {
        0.5 * (sorted[n / 2 - 1] + sorted[n / 2])
    }
}

struct ColumnState {
    id: ColumnId,
    expected: Pass,
    passes: u64,
    samples: Vec<f64>,
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let opts = match parse_options(&args) {
        Ok(o) => o,
        Err(e) => {
            eprintln!(
                "board_micro: {e}\nusage: board_micro <positions.fen> [--samples N] [--sample-ms MS] [--columns a,b] [--preflight-only]"
            );
            return ExitCode::from(2);
        }
    };

    let mut inputs = match Inputs::load(&opts.fen_path) {
        Ok(i) => i,
        Err(e) => {
            eprintln!("board_micro: {e}");
            return ExitCode::from(1);
        }
    };

    let mut columns: Vec<ColumnState> = ColumnId::ALL
        .into_iter()
        .filter(|id| column_selected(opts.only.as_deref(), id.name()))
        .map(|id| ColumnState {
            id,
            expected: Pass::default(),
            passes: 1,
            samples: vec![0.0; opts.samples],
        })
        .collect();

    if columns.is_empty() {
        eprintln!("no column matches filter");
        return ExitCode::from(2);
    }

    println!("profile: cross-engine-board-v3");
    println!(
        "positions: {} ({} legal moves, {} capture-stage, {} quiet, {} table-move candidates)",
        inputs.boards.len(),
        inputs.all_moves.len(),
        inputs.captures.len(),
        inputs.quiets.len(),
        inputs.table_moves.len(),
    );

    let mut ok = true;
    for col in &mut columns {
        col.expected = run_column(col.id, &mut inputs);
        let again = run_column(col.id, &mut inputs);
        if again.ops != col.expected.ops || again.sum != col.expected.sum {
            eprintln!("preflight: {} is not repeatable", col.id.name());
            ok = false;
        }
        println!(
            "work {:<16} {:>10} {:<9} checksum {:016x}",
            col.id.name(),
            col.expected.ops,
            col.id.unit(),
            col.expected.sum,
        );
    }

    let mut checking = 0u64;
    for entry in &inputs.all_moves {
        let board = &mut inputs.boards[entry.board_index as usize];
        let predicted = board.gives_check(entry.mv);
        board.make_move(entry.mv);
        let actual = board.is_in_check();
        board.unmake_move(entry.mv);
        if predicted != actual {
            eprintln!(
                "preflight: gives_check disagrees on board {} move {}",
                entry.board_index, entry.mv
            );
            ok = false;
            break;
        }
        if actual {
            checking += 1;
        }
    }

    let mut see_true = 0u64;
    for entry in &inputs.captures {
        let board = &inputs.boards[entry.board_index as usize];
        if board.see_ge_exchange_with_values(entry.mv, 0, CROSS_ENGINE_SEE_VALUES) {
            see_true += 1;
        }
    }

    let mut tactical_generated = 0u64;
    let mut ml = MoveList::new();
    for board in &inputs.boards {
        board.generate_tacticals_into(&mut ml);
        tactical_generated += ml.len() as u64;
    }

    let mut quiet_legal = 0u64;
    let mut quiet_generated = 0u64;
    for &idx in &inputs.not_in_check {
        let i = idx as usize;
        for &mv in inputs.legal[i].as_slice() {
            if !inputs.boards[i].is_tactical(mv) {
                quiet_legal += 1;
            }
        }
        inputs.boards[i].generate_non_tactical_quiets_into(&mut ml);
        quiet_generated += ml.len() as u64;
    }
    let perft_pass = board_perft(&mut inputs);

    println!("semantic positions {}", inputs.boards.len());
    println!("semantic legal {}", inputs.all_moves.len());
    println!("semantic tactical {tactical_generated}");
    println!("semantic checking {checking}");
    println!("semantic see_ge0 {see_true}");
    println!("semantic perft {}", perft_pass.ops);
    println!("semantic quiet_positions {}", inputs.not_in_check.len());
    println!("semantic quiet {quiet_legal}");
    if tactical_generated != inputs.captures.len() as u64 {
        println!(
            "noncomparable capture_gen {tactical_generated} of {}",
            inputs.captures.len()
        );
    }
    if quiet_generated != quiet_legal {
        println!("noncomparable quiet_gen {quiet_generated} of {quiet_legal}");
    }

    if !inputs.oracle.present {
        eprintln!("preflight: {} has no oracle line", opts.fen_path);
        ok = false;
    } else if inputs.oracle.positions != inputs.boards.len() as u64
        || inputs.oracle.legal != inputs.all_moves.len() as u64
        || inputs.oracle.tactical != inputs.captures.len() as u64
        || inputs.oracle.checking != checking
    {
        eprintln!("preflight: board disagrees with oracle counts");
        ok = false;
    }

    for board in &inputs.boards {
        if let Err(e) = board.check_consistency() {
            eprintln!("preflight: board state not restored: {e}");
            ok = false;
            break;
        }
    }

    if let Some(ref see_path) = opts.check_see {
        match check_see_fixtures(see_path) {
            Ok(n) => println!("see_fixtures: PASS ({n}/{n}, king=20000 and king=0)"),
            Err(e) => {
                eprintln!("see_fixtures: FAIL: {e}");
                return ExitCode::from(1);
            }
        }
    }

    if !ok {
        return ExitCode::from(1);
    }
    println!("preflight: PASS");
    if opts.preflight_only {
        return ExitCode::SUCCESS;
    }

    let sample_duration = std::time::Duration::from_secs_f64(opts.sample_ms / 1_000.0);
    for col in &mut columns {
        let t0 = Instant::now();
        let mut passes = 0u64;
        while t0.elapsed() < sample_duration {
            black_box(run_column(col.id, &mut inputs).sum);
            passes += 1;
        }
        col.passes = passes.max(1);
    }

    println!(
        "samples: {} round-robin, about {:.0} ms each",
        opts.samples, opts.sample_ms
    );
    for s in 0..opts.samples {
        for col in &mut columns {
            let mut ops = 0u64;
            let mut sum = 0u64;
            let t0 = Instant::now();
            for k in 0..col.passes {
                let p = run_column(col.id, &mut inputs);
                ops += p.ops;
                sum ^= p.sum.wrapping_add(k);
            }
            let elapsed_ns = t0.elapsed().as_nanos();
            black_box(sum);
            if ops != col.expected.ops * col.passes || elapsed_ns == 0 {
                eprintln!("sample {s}: {} invalid measurement", col.id.name());
                return ExitCode::from(1);
            }
            let ns_per_op = elapsed_ns as f64 / ops as f64;
            col.samples[s] = ns_per_op;
            println!(
                "sample {:>2} {:<16} {:>10.3} ns/op",
                s,
                col.id.name(),
                ns_per_op
            );
        }
    }

    println!(
        "\n{:<16} {:>12} {:>10} {:>8} {:>12}",
        "column", "median ns/op", "MAD ns", "MAD %", "passes/sample"
    );
    for col in &columns {
        let med = median(&col.samples);
        let dev: Vec<f64> = col.samples.iter().map(|v| (v - med).abs()).collect();
        let mad = median(&dev);
        let mad_pct = if med == 0.0 { 0.0 } else { 100.0 * mad / med };
        println!(
            "{:<16} {:>12.3} {:>10.3} {:>7.2}% {:>12}",
            col.id.name(),
            med,
            mad,
            mad_pct,
            col.passes
        );
    }

    ExitCode::SUCCESS
}
