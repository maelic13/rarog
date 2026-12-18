//! Every position packaged with the engine is legal: the `bench` suite, the WAC
//! suite and the endgame EPD.
//!
//! `Board::from_fen` rejects an illegal position, so a bad edit of the data
//! fails here, naming its source and FEN, and not in whichever test loads it
//! first.

use rarog::board::Board;
use rarog::tools::bench::BENCH_FENS;
use rarog::tools::wac::wac_positions;

const ENDGAMES_EPD: &str = include_str!("endgames.epd");

/// Extract the FEN from an endgame EPD line (`<FEN> ; <verdict> ...`).
fn endgame_fens() -> Vec<String> {
    ENDGAMES_EPD
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split_once(';').map(|(fen, _)| fen.trim().to_string()))
        .collect()
}

#[test]
fn every_packaged_position_is_legal() {
    let mut checked = 0usize;

    let mut check = |source: &str, fen: &str| {
        checked += 1;
        if let Err(e) = Board::from_fen(fen) {
            panic!("illegal packaged position in {source}: `{fen}` — {e}");
        }
    };

    for fen in BENCH_FENS {
        check("bench (src/tools/bench.rs)", fen);
    }
    for pos in wac_positions() {
        check(&format!("WAC {}", pos.id), &pos.fen);
    }
    for fen in endgame_fens() {
        check("endgames.epd", &fen);
    }

    // Every row of every source, so a parser change that drops some of them
    // fails: 40 bench, 300 WAC and endgames.epd's 91. Adding rows updates the
    // count in the same commit.
    assert_eq!(
        checked, 431,
        "canary swept {checked} positions, not every row of its sources"
    );
}
