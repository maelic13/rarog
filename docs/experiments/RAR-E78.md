# RAR-E78 — The Syzygy drawn-overclaim screen on the port (PLAN E.4.4.4): RAR-E36's method on generated cohorts and on the port's own game positions, zero games

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-04, before any read of the port on
  these positions; agent-run, zero games, minutes.
- **Kind:** a zero-game screen (PLAN E.4.4.4, entered there from the
  endgame step on 2026-12-03). It accepts nothing and lands no code.
  Evidence layer: the search's score at a fixed node budget against
  Syzygy's WDL truth; not Elo.
- Disposition: registered — no read yet.
- **Research question:** D.6's endgame cards (D.6.9, D.6.10, D.6.21 to
  D.6.26, moved into E.4.2 on 2026-11-22, now E.8) were written against
  Rarog's own evaluation, which E.4.4.2 deleted. The port carries
  Stockfish 11's endgame functions (a rook against a bishop or a knight,
  a rook against a pawn, the rook-pawn and bishop-pawn scales) and its
  pawnless scale (4 or 14 of 64, `pawnless_scale`). Which drawn endgame
  families does the port still score as won, and how often do its own
  games reach them?
- **What the reading is for, frozen now:** which families E.8 receives
  as overclaimed (its item 3, *What E.4.4.4 leaves open*), and the record
  of what the port fixed against the old evaluation's census. It decides
  no tune and gates nothing.
- **Engine:** the port as played in RAR-E77,
  `tools/test_engines/rarog-e444port-pext-pgo.exe`, SHA-256
  `3B96A5EA7E5C238D6E44DF18F74A7A3D78B7F926F4B44A16E23E5590CF02FCBF`,
  `e4-rebuild` at `57a56d8` (engine source `e4fa8c1`, the evaluation
  this branch's head still plays), `bench 13` 4,391,755. Its tablebases
  are off (`endgame_truth.configure_engine` sets `SyzygyPath` empty), so
  the score is the engine's own knowledge.
- **Comparison:** the drawn census v2
  (`local/tools/diag/endgame_drawn_census_v2.json`, the 2.5.0-era
  `rarog-411b-cand`, seed 6200600, 1,500 positions a family, 60,000
  nodes, +100 cp): RAR-E36's families read there KR-KN 100% of 796
  drawn positions, KR-KB 99.6% of 1,002, KRP-KB 100% of 38; KBP-KB 60%,
  KBP-KN 51%, KNN-KP 58%, KRP-KR 30%.
- **Hypothesis:** the donor's functions and pawnless scale remove the
  rook-against-minor overclaim (D.6.26, RAR-E36) and the pawnless one
  (D.6.10); what is left sits in pawn endings with pieces, where no
  function applies and the general evaluation reads an extra pawn.
- **Competing hypotheses:** (1) *the search, not the evaluation:* at
  60,000 nodes a drawn position can read high because the search wins
  material in a line the defence refutes deeper; RAR-E36 read the same
  budget, so the comparison holds, and read 2 reports it beside the
  evaluation's knowledge. (2) *the halfmove clock damps the games' reads:*
  game positions carry their real clock, which the wrapper reads, so a
  drawn family met late in a game may read lower than the same family
  generated at clock 0. Read 1 is at clock 0.
- **Interacting mechanisms / consumers:** the evaluation's scale factors
  and endgame functions; the wrapper's damping by the halfmove clock; the
  correction tables (cleared by `ucinewgame` before each position); the
  kernel's draw verdict. Consumer: E.8's endgame items.
- **Exposure before this prediction:** RAR-E77's result (+79.4 ± 10.3,
  no endgame breakdown read); the count of the games' tablebase
  positions (49,873 unique positions of at most six men, 28,584 of them
  drawn, 20,764 won for the side ahead; `syzygy_count.json`), which
  searched nothing. No score of the port on any of these positions has
  been read.
- **PRE-REGISTERED PREDICTION (frozen 2026-12-04, before any read):**
  1. *Read 1:* KR-KN and KR-KB each overclaimed in under 10% of their
     drawn positions (probability 0.8 each); KRB-KR and KRN-KR each under
     25% (0.7 each); KRP-KB still at or above 50% (0.55), since the
     donor's rook-pawn scale reaches only rook pawns.
  2. *Read 2:* no family handed to E.8 (probability 0.6); if one is, a
     rook ending with pawns on both sides (0.5).
  3. *Read 2:* games reaching at least one overclaimed drawn position:
     3% to 12% of the 2,000 (0.6).
  - Expected Elo: none. Most likely failure: drawn rook endings with
    pawns, met early in their ending with a low clock, reading above
    +100 in enough games to pass the exposure line.
- **Falsification criteria:** read 1's comparison is void for a family
  whose cohort hash differs from census v2's; read 1 then stands as the
  port's own reading and read 2 is unaffected.
- **Cheapest prior falsifier:** read 1, seconds a family.
- **Registered order (frozen):**
  1. *Read 1, generated cohorts:* `python tools/diag/endgame_drawn.py
     --engine tools/test_engines/rarog-e444port-pext-pgo.exe --syzygy
     D:/chess/tablebases/syzygy3456 --families <the 30 below> --positions
     1500 --nodes 60000 --threshold 100 --seed 6200600 --workers 14
     --output local/analysis/artifacts/e444-2026-12-04/drawn-port.json`.
     The families: census v2's 19 (KBB-K, KBN-K, KBP-K, KBP-KB, KBP-KN,
     KNN-K, KNN-KP, KP-K, KP-KP, KPP-K, KQ-K, KQ-KP, KQ-KR, KR-K, KR-KB,
     KR-KN, KR-KP, KRP-KB, KRP-KR), and the eleven of D.6.10's and
     D.6.26's pawnless families of six men or fewer that reached 0.5% of
     the kernel's games in RAR-M91 (KRN-KR, KB-KP, KRB-KR, KRN-KRP,
     KN-KP, KR-KBP, KRB-KRP, KR-KNP, KB-KNP, KB-KPP, KN-KPP). Overclaim
     is the tool's: the strong side's score above +100.
  2. *Read 2, the port's game positions:*
     `local/analysis/artifacts/e444-2026-12-04/syzygy_games.py` over
     RAR-E77's `games.pgn` (SHA-256 `add16851…`), the same engine, 60,000
     nodes, Hash 16, `ucinewgame` before each unique position, 14
     workers, output `syzygy_games.json`. Every position after a move
     with at most six men and no castling rights; unique by the FEN
     without its move number, so the halfmove clock is the game's. A
     drawn position (WDL 0) is overclaimed when |score| is above +100,
     either side. A family is the material signature, the side with more
     material first. Won positions read at or below 0 for the winner are
     counted and decide nothing (D.6.21, D.6.22 and D.6.24 are wins read
     as draws, a different defect).
  - Nothing is added after the numbers are seen.
- **Use (frozen):**
  - Read 2 decides. A family is **handed to E.8** when its drawn game
    positions number at least 25, at least 50% of them are overclaimed
    (RAR-E36's residual line), and at least 0.5% of the 2,000 games (10
    games) reach an overclaimed drawn position of it. The exposure line
    is E.0's lever 3 (a family under 0.5% is dropped), counted in games
    as D.6.10's card counted it: a game reaching a family is the event
    that can cost a result, and positions within one game are not
    independent.
  - A family with a residual in read 1 (at least 50% with at least 100
    drawn positions, or 25 for a family with fewer) and under the
    exposure line in read 2 is named as dropped by exposure.
  - With no family handed, E.8's item 3 records the screen clean, and its
    other items stand as they are.
- **Artifacts:** `local/analysis/artifacts/e444-2026-12-04/`
  (`syzygy_games.py`, `syzygy_count.json`, `drawn-port.json`,
  `syzygy_games.json`, logs).
