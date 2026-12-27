//! One table file: its header, checked once when it is opened, and the
//! decoding of a position's value.
//!
//! After the header come, for every part of the table, the sizes and the
//! symbols of its code, the maps of distance values, a sparse index into the
//! blocks, the blocks' lengths and the blocks themselves. A part is one side
//! to move and, with pawns, one file of the leading pawn. A block is a run of
//! canonical Huffman codes, and each code's symbol stands for up to 256
//! values through a tree of pairs.
//!
//! Every place in the file is an offset from its start, and the sections are
//! aligned by it.

use std::fmt;

use crate::board::{Board, Color};
use crate::infra::index;

use super::index::{Lead, Men, Numbering, PawnLead, View};

/// What a file's values say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// Win, draw or loss.
    Wdl,
    /// The distance to the next capture or pawn move.
    Dtz,
}

impl Kind {
    pub(super) const fn extension(self) -> &'static str {
        match self {
            Self::Wdl => "rtbw",
            Self::Dtz => "rtbz",
        }
    }

    const fn magic(self) -> [u8; 4] {
        match self {
            Self::Wdl => [0x71, 0xE8, 0x23, 0x5D],
            Self::Dtz => [0xD7, 0x66, 0x0C, 0xA5],
        }
    }
}

/// Whether a file can be a table by its length: whole blocks of 64 bytes and
/// a checksum of 16.
pub(super) const fn is_table_length(len: u64) -> bool {
    len % 64 == 16
}

/// What is wrong with a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Damage(pub(super) &'static str);

impl fmt::Display for Damage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

const CUT_SHORT: Damage = Damage("a section runs past its end");

/// A part's flags. The first four are a distance table's only.
mod flag {
    /// The side to move the part is about, set for the weaker side.
    pub(super) const SIDE: u8 = 1;
    pub(super) const MAPPED: u8 = 2;
    /// Wins, and losses, are counted in plies and not in moves.
    pub(super) const WINS_IN_PLIES: u8 = 4;
    pub(super) const LOSSES_IN_PLIES: u8 = 8;
    /// The maps hold two bytes a value.
    pub(super) const WIDE: u8 = 16;
    /// Every position has the same value.
    pub(super) const ONE_VALUE: u8 = 128;
}

/// Symbols are numbers of 12 bits.
const SYMBOLS: usize = 1 << 12;
const SYMBOL_MASK: u32 = 0xFFF;
/// In place of a pair's second symbol: the first one is a value.
const NO_SYMBOL: u32 = SYMBOL_MASK;
/// The longest code the decoder's window can hold after a refill.
const MAX_CODE_LENGTH: usize = 32;

/// The symbols of a part in one word each: the first symbol of the pair in
/// bits 0 to 11, or the value of a leaf; the second in 12 to 23; and in 24 to
/// 31 how many values the symbol stands for, less one, which is 0 for a leaf
/// alone.
type Symbols = Box<[u32; SYMBOLS]>;

const COUNT_SHIFT: u32 = 24;

/// A map from a stored number to a distance: where it starts in the file and
/// how many values it has.
#[derive(Clone, Copy, Default)]
struct Map {
    start: usize,
    len: usize,
}

/// One part of a table.
struct Part {
    numbering: Numbering,
    flags: u8,
    /// The value of a part that has only one.
    value: u8,
    block_shift: u32,
    span_shift: u32,
    sparse_index: usize,
    /// Two bytes for each block, the values it holds less one.
    block_lengths: usize,
    block_count: usize,
    /// The blocks that hold data; the lengths of a few more follow, so that a
    /// block the sparse index names is always there.
    blocks: usize,
    data: usize,
    data_end: usize,
    min_code_length: usize,
    /// By a code's length less the shortest: the lowest code, at the top of
    /// 64 bits, and its symbol. From the longest code on the first is 0.
    lowest_code: [u64; MAX_CODE_LENGTH],
    lowest_symbol: [u16; MAX_CODE_LENGTH],
    symbols: Symbols,
    /// For wins, losses, wins and losses the fifty-move rule draws.
    maps: [Map; 4],
}

/// A table's answer about the distance to zeroing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Distance {
    /// In plies, for the side to move's result.
    Plies(i32),
    /// The table holds the position with the other side to move only.
    OtherSide,
}

/// A file's contents, apart from the bytes themselves.
pub(super) struct Table {
    lead: Lead,
    symmetric: bool,
    /// The parts by side to move, and within a side by file.
    parts: Vec<Part>,
    files: usize,
    sides: usize,
}

// ---- Opening ----------------------------------------------------------------

/// Reads a header from front to back and never past the end.
struct Reader<'a> {
    data: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    /// Steps over `count` items of `width` bytes and returns where they start.
    fn skip(&mut self, count: u64, width: u64) -> Result<usize, Damage> {
        let start = self.at;
        let end = count
            .checked_mul(width)
            .and_then(|len| len.checked_add(start as u64))
            .filter(|&end| end <= self.data.len() as u64)
            .ok_or(CUT_SHORT)?;
        self.at = index(end);
        Ok(start)
    }

    fn bytes<const N: usize>(&mut self) -> Result<[u8; N], Damage> {
        let start = self.skip(N as u64, 1)?;
        self.data[start..].first_chunk().copied().ok_or(CUT_SHORT)
    }

    fn byte(&mut self) -> Result<u8, Damage> {
        self.bytes::<1>().map(|[byte]| byte)
    }

    /// Steps to the next multiple of `alignment`.
    fn align(&mut self, alignment: usize) {
        self.at = self.at.next_multiple_of(alignment);
    }
}

impl Table {
    /// Reads the header of `data`, the file of `kind` for `men`, and checks
    /// everything a probe will rely on.
    pub(super) fn parse(data: &[u8], men: &Men, kind: Kind) -> Result<Self, Damage> {
        let mut reader = Reader { data, at: 0 };
        if reader.bytes()? != kind.magic() {
            return Err(Damage("it does not start as a table does"));
        }
        let (other_pawns, pawns) = match men.lead {
            Lead::Pawns { others, .. } => (others != 0, true),
            _ => (false, false),
        };
        if reader.byte()? & 3 != u8::from(!men.symmetric()) | u8::from(pawns) << 1 {
            return Err(Damage("its header is another table's"));
        }
        let files = if pawns { 4 } else { 1 };
        // Both sides to move, unless the table is a distance table or the same
        // from either side.
        let sides = if kind == Kind::Wdl && !men.symmetric() {
            2
        } else {
            1
        };

        // By file, and for each file by side: the low half of a byte is the
        // first side's, the high half the second's.
        let mut numberings = Vec::new();
        for file in 0..files {
            let lead_order = reader.byte()?;
            let pawn_order = if other_pawns { reader.byte()? } else { 0xFF };
            let mut codes = Vec::new();
            for _ in 0..men.count() {
                codes.push(reader.byte()?);
            }
            for side in 0..sides {
                let half = |byte: u8| byte >> (4 * side) & 15;
                let codes: Vec<u8> = codes.iter().map(|&byte| half(byte)).collect();
                let order = [lead_order, pawn_order].map(|byte| usize::from(half(byte)));
                let numbering = Numbering::new(men, &codes, order, file)
                    .ok_or(Damage("its header is another table's"))?;
                numberings.push(numbering);
            }
        }
        reader.align(2);

        let mut parts = Vec::new();
        for numbering in numberings {
            parts.push(Part::read(&mut reader, numbering)?);
        }
        if kind == Kind::Dtz {
            for part in &mut parts {
                part.read_maps(&mut reader)?;
            }
            reader.align(2);
        }
        for part in &mut parts {
            part.sparse_index = reader.skip(part.sparse_entries(), 6)?;
        }
        for part in &mut parts {
            part.block_lengths = reader.skip(part.block_count as u64, 2)?;
        }
        for part in &mut parts {
            reader.align(64);
            part.data = reader.skip(part.blocks as u64, 1 << part.block_shift)?;
            part.data_end = reader.at;
        }

        Ok(Self {
            lead: men.lead,
            symmetric: men.symmetric(),
            parts,
            files,
            sides,
        })
    }
}

impl Part {
    /// Reads the part's flags, its sizes and its code.
    fn read(reader: &mut Reader<'_>, numbering: Numbering) -> Result<Self, Damage> {
        let mut part = Self {
            numbering,
            flags: reader.byte()?,
            value: 0,
            block_shift: 0,
            span_shift: 0,
            sparse_index: 0,
            block_lengths: 0,
            block_count: 0,
            blocks: 0,
            data: 0,
            data_end: 0,
            min_code_length: 0,
            lowest_code: [0; MAX_CODE_LENGTH],
            lowest_symbol: [0; MAX_CODE_LENGTH],
            symbols: Box::new([NO_SYMBOL << 12; SYMBOLS]),
            maps: [Map::default(); 4],
        };
        if part.flags & flag::ONE_VALUE != 0 {
            part.value = reader.byte()?;
            return Ok(part);
        }

        let [block_shift, span_shift, padding] = reader.bytes()?;
        if block_shift >= 32 || span_shift >= 32 {
            return Err(Damage("a block size is out of range"));
        }
        part.block_shift = block_shift.into();
        part.span_shift = span_shift.into();
        part.blocks = u32::from_le_bytes(reader.bytes()?) as usize;
        if part.blocks == 0 {
            return Err(Damage("a part has no blocks"));
        }
        part.block_count = part.blocks + usize::from(padding);

        let [longest, shortest] = reader.bytes()?.map(usize::from);
        if shortest == 0 || shortest > longest || longest > MAX_CODE_LENGTH {
            return Err(Damage("a code length is out of range"));
        }
        part.min_code_length = shortest;
        part.read_code(reader, longest - shortest + 1)?;
        part.read_symbols(reader)?;
        Ok(part)
    }

    /// Reads the lowest symbol of each of `lengths` code lengths and finds the
    /// lowest codes. In a canonical code the codes of one length are
    /// consecutive, and longer ones are lower.
    fn read_code(&mut self, reader: &mut Reader<'_>, lengths: usize) -> Result<(), Damage> {
        for symbol in &mut self.lowest_symbol[..lengths] {
            *symbol = u16::from_le_bytes(reader.bytes()?);
        }
        let mut lowest = 0u64;
        for length in (0..lengths - 1).rev() {
            let [symbol, longer] =
                [length, length + 1].map(|length| u64::from(self.lowest_symbol[length]));
            let sum = (lowest + symbol)
                .checked_sub(longer)
                .ok_or(Damage("its code is not canonical"))?;
            lowest = sum / 2;
            let bits = self.min_code_length + length;
            if lowest >> bits != 0 {
                return Err(Damage("its code is not canonical"));
            }
            self.lowest_code[length] = lowest << (64 - bits);
        }
        if !self.lowest_code[..lengths].is_sorted_by(|a, b| a >= b) {
            return Err(Damage("its code is not canonical"));
        }
        Ok(())
    }

    /// Reads the pairs and counts the values behind every symbol.
    fn read_symbols(&mut self, reader: &mut Reader<'_>) -> Result<(), Damage> {
        let count = usize::from(u16::from_le_bytes(reader.bytes()?));
        if count > SYMBOLS {
            return Err(Damage("it has too many symbols"));
        }
        for symbol in &mut self.symbols[..count] {
            let [a, b, c] = reader.bytes()?;
            *symbol = u32::from_le_bytes([a, b, c, 0]);
        }
        reader.align(2);
        let mut counted = vec![false; count];
        for symbol in 0..count {
            count_values(&mut self.symbols, &mut counted, symbol, 0)?;
        }
        Ok(())
    }

    /// Reads the part's four maps of distance values.
    fn read_maps(&mut self, reader: &mut Reader<'_>) -> Result<(), Damage> {
        if self.flags & flag::MAPPED == 0 {
            return Ok(());
        }
        let wide = self.flags & flag::WIDE != 0;
        if wide {
            // The parts before may have had narrow maps.
            reader.align(2);
        }
        for map in &mut self.maps {
            let (len, width) = if wide {
                (u16::from_le_bytes(reader.bytes()?).into(), 2)
            } else {
                (reader.byte()?.into(), 1)
            };
            let start = reader.skip(len, width)?;
            *map = Map {
                start,
                len: index(len),
            };
        }
        Ok(())
    }

    /// One entry for every started span of positions.
    fn sparse_entries(&self) -> u64 {
        if self.flags & flag::ONE_VALUE != 0 {
            0
        } else {
            self.numbering.size.div_ceil(1 << self.span_shift)
        }
    }
}

/// Counts the values `symbol` stands for, less one, into its word. A symbol
/// has at most 256, so a chain of pairs deeper than that is a cycle.
fn count_values(
    symbols: &mut Symbols,
    counted: &mut [bool],
    symbol: usize,
    depth: usize,
) -> Result<u32, Damage> {
    const MAX_VALUES: u32 = 256;
    let word = symbols[symbol];
    match counted.get(symbol) {
        Some(true) => return Ok(word >> COUNT_SHIFT),
        Some(false) if depth < MAX_VALUES as usize => {}
        _ => return Err(Damage("its symbols do not form a tree")),
    }
    let (first, second) = (word & SYMBOL_MASK, word >> 12);
    let mut values = 0;
    if second != NO_SYMBOL {
        values = 1
            + count_values(symbols, counted, first as usize, depth + 1)?
            + count_values(symbols, counted, second as usize, depth + 1)?;
        if values >= MAX_VALUES {
            return Err(Damage("a symbol stands for too many values"));
        }
        symbols[symbol] = word | values << COUNT_SHIFT;
    }
    counted[symbol] = true;
    Ok(values)
}

// ---- Reading a position ---------------------------------------------------

impl Table {
    /// The value stored for the position in a win-draw-loss table, from -2
    /// (loss) to 2 (win), for the side to move. `black_is_strong` says that
    /// Black has the men of the name's first side.
    ///
    /// It is the position's result only together with its captures: where one
    /// is as good, the table may hold anything lower.
    #[inline]
    pub(super) fn wdl(&self, data: &[u8], board: &Board, black_is_strong: bool) -> Option<i32> {
        let (part, view, pawns, _) = self.locate(board, black_is_strong);
        let number = part.numbering.number(view, pawns.as_ref());
        let value = i32::from(part.value_of(data, number)?);
        (value <= 4).then_some(value - 2)
    }

    /// The distance stored for the position, whose result is `wdl`, not a
    /// draw.
    pub(super) fn distance(
        &self,
        data: &[u8],
        board: &Board,
        black_is_strong: bool,
        wdl: i32,
    ) -> Option<Distance> {
        let (part, view, pawns, black_to_move) = self.locate(board, black_is_strong);
        // A symmetric table without pawns is the same from either side.
        let either_side = self.symmetric && !matches!(self.lead, Lead::Pawns { .. });
        if (part.flags & flag::SIDE != 0) != black_to_move && !either_side {
            return Some(Distance::OtherSide);
        }
        let number = part.numbering.number(view, pawns.as_ref());
        let value = part.value_of(data, number)?;
        part.plies(data, value, wdl).map(Distance::Plies)
    }

    /// The part the position is in, the position as the table sees it, its
    /// leading pawns, and whether Black is then to move.
    #[inline(always)]
    fn locate<'a>(
        &self,
        board: &'a Board,
        black_is_strong: bool,
    ) -> (&Part, View<'a>, Option<PawnLead>, bool) {
        let black = board.side_to_move() == Color::Black;
        // A symmetric table has White to move only.
        let flipped = black_is_strong || (self.symmetric && black);
        let black_to_move = black != flipped;
        let view = View { board, flipped };
        let pawns = match self.lead {
            Lead::Pawns { code, .. } => Some(PawnLead::of(view, code)),
            _ => None,
        };
        let file = pawns.as_ref().map_or(0, |pawns| pawns.file);
        let side = usize::from(black_to_move && self.sides == 2);
        debug_assert!(file < self.files);
        (
            &self.parts[file * self.sides + side],
            view,
            pawns,
            black_to_move,
        )
    }
}

/// `N` bytes at `at`, zeros where the data has ended.
#[inline(always)]
fn bytes_at<const N: usize>(data: &[u8], at: usize) -> [u8; N] {
    data.get(at..)
        .and_then(<[u8]>::first_chunk)
        .copied()
        .unwrap_or([0; N])
}

impl Part {
    /// The value of position `number`; `None` where the file contradicts
    /// itself.
    #[inline]
    fn value_of(&self, data: &[u8], number: u64) -> Option<u16> {
        if self.flags & flag::ONE_VALUE != 0 {
            return Some(self.value.into());
        }

        // An entry of the sparse index names the block, and the place in it, of
        // the position in the middle of its span.
        let span = 1i64 << self.span_shift;
        let entry = self.sparse_index + 6 * index(number >> self.span_shift);
        let block: [u8; 4] = bytes_at(data, entry);
        let mut block = u32::from_le_bytes(block) as usize;
        let mut place = i64::from(u16::from_le_bytes(bytes_at(data, entry + 4)));
        place += number.cast_signed() & (span - 1);
        place -= span / 2;

        // From there block by block to the one that holds the position.
        let length = |block: usize| {
            i64::from(u16::from_le_bytes(bytes_at(
                data,
                self.block_lengths + 2 * block,
            )))
        };
        if block >= self.block_count {
            return None;
        }
        while place < 0 {
            block = block.checked_sub(1)?;
            place += length(block) + 1;
        }
        while place > length(block) {
            place -= length(block) + 1;
            block += 1;
            if block == self.block_count {
                return None;
            }
        }
        if block >= self.blocks {
            return None;
        }
        let place = u32::try_from(place).ok()?;

        let start = self.data + (block << self.block_shift);
        let symbol = self.symbol_at(data.get(start..self.data_end)?, place);
        Some(self.expand(symbol))
    }

    /// The symbol in `block` that holds the value at `place`, and the value's
    /// place in it.
    #[inline(always)]
    fn symbol_at(&self, block: &[u8], mut place: u32) -> (u32, u32) {
        // The next bits of the block, from the top; at least 33 are there when
        // a code is read.
        let mut window = u64::from_be_bytes(bytes_at(block, 0));
        let mut filled = 64;
        let mut next = 8;
        loop {
            // Longer codes are lower. The last bound is 0, so one is found.
            let mut length = 0;
            while window < self.lowest_code[length] {
                length += 1;
            }
            let bits = self.min_code_length + length;
            let above = (window - self.lowest_code[length]) >> (64 - bits);
            let symbol = index(above) + usize::from(self.lowest_symbol[length]);
            let word = self.symbols[symbol & (SYMBOLS - 1)];
            let count = word >> COUNT_SHIFT;
            if place <= count {
                return (word, place);
            }
            place -= count + 1;
            window <<= bits;
            filled -= bits;
            if filled <= 32 {
                let refill = u32::from_be_bytes(bytes_at(block, next));
                window |= u64::from(refill) << (32 - filled);
                filled += 32;
                next += 4;
            }
        }
    }

    /// The value at `place` among those behind a symbol's word.
    #[inline(always)]
    fn expand(&self, (mut word, mut place): (u32, u32)) -> u16 {
        while word >> COUNT_SHIFT != 0 {
            let first = self.symbols[(word & SYMBOL_MASK) as usize];
            let count = first >> COUNT_SHIFT;
            if place <= count {
                word = first;
            } else {
                place -= count + 1;
                word = self.symbols[(word >> 12 & SYMBOL_MASK) as usize];
            }
        }
        let [low, high, ..] = (word & SYMBOL_MASK).to_le_bytes();
        u16::from_le_bytes([low, high])
    }

    /// The plies a stored distance value means for the result `wdl`.
    fn plies(&self, data: &[u8], value: u16, wdl: i32) -> Option<i32> {
        let (map, in_plies) = match wdl {
            2 => (0, flag::WINS_IN_PLIES),
            -2 => (1, flag::LOSSES_IN_PLIES),
            1 => (2, 0),
            _ => (3, 0),
        };
        let mut value = i32::from(value);
        if self.flags & flag::MAPPED != 0 {
            // The values are numbered from the most frequent one down.
            let map = self.maps[map];
            let place = usize::try_from(value)
                .ok()
                .filter(|&place| place < map.len)?;
            value = if self.flags & flag::WIDE != 0 {
                u16::from_le_bytes(bytes_at(data, map.start + 2 * place)).into()
            } else {
                u8::from_le_bytes(bytes_at(data, map.start + place)).into()
            };
        }
        if self.flags & in_plies == 0 {
            value *= 2;
        }
        Some(value + 1)
    }
}

#[cfg(test)]
mod tests;
