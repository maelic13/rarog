# RAR-E80 — E.8's opening reads on RAR-M99's games: what perfect play in tablebase endings would be worth, whether decided endings cost results, conversion by chance, and the dead draws off zero — REGISTERED 2026-12-20

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-20 by the agent (PLAN E.8), before any
  of these numbers was computed on these games. Zero games, no search,
  minutes; no idle host needed, since nothing is timed.
- **Kind:** an audit of stored games. Evidence layer: half points against
  Syzygy's verdicts and games' results, turned into Elo of the match they
  were played in. It accepts nothing.
- Disposition: observation — read 2026-12-20: perfect play in tablebase endings is worth at most +4.4 Elo at `3+0.03`, spread over families the opponents lose as much in; E.8's items 1 to 4 close by the frozen rules and the tail stays at F.6.
- **Research question:** is there enough left in the rebuilt engine's endings
  to build anything for, beyond the two repairs E.8 already names?
- **What it is for, frozen now:** it opens or closes E.8's items 1 to 4 and
  says whether the decided-ending tail returns from F.6. Item 5, the knight
  promotion, is a repair and stays open whatever is read; its exposure is
  reported for its registration.
- **Games:** [RAR-M99](RAR-M99.md)'s three reads, the rebuilt engine
  `7f8d772` (`bench 13` 1,951,663) as `e173port`, no tablebases and no
  adjudication on either side. E.6 since changed its speed alone.

  | Key | Opponent, control | Games | `games.pgn` SHA-256 |
  |---|---|---:|---|
  | `sf16-stc` | Stockfish 16 HCE, `3+0.03` | 4,000 | `8556144D…17193` |
  | `basilisk-stc` | Basilisk 1.12.0, `3+0.03` | 2,000 | `690747AC…608EC` |
  | `sf16-ltc` | Stockfish 16 HCE, `10+0.1` | 1,000 | `B3F783C5…9A1E9` |

  The first two pooled, 6,000 games, decide; the third is reported beside
  them.
- **Instrument:** `local/analysis/artifacts/e8-2026-12-20/read_e80.py`
  (ignored; SHA-256 `026972C4…A241489`) with `e80.json` (`E6E44BEC…C8DAF8`),
  over `tools/diag/endgame_game_audit.py` and
  `tools/diag/conversion_audit.py`. Tables: Syzygy to six men, WDL and DTZ,
  and the seven-man KRPP-KRP. A win the fifty-move counter takes away is a
  draw.
- **Exposure before this prediction:** RAR-M99's results, depths and node
  rates. Nothing of these games' endings. The script was written and tried on
  6,000 of Basilisk's games against Stockfish 16 HCE (its BAS-D25 input),
  where it gives that record's figures, 4.64 Elo at `3+0.03` and 1.51 at
  `10+0.1`.

## The reads

1. **The bound.** The half points Rarog gave up after the first position the
   tables score: every move that lowers its verdict, and every win it let end
   by repetition. In Elo at the match's own score, the matches weighted by
   games, a 95% interval from 2,000 resamples of game pairs. It is an upper
   figure: a half point the opponent later handed back still counts. The net,
   what the results fell short of the first verdict, is reported beside it,
   and both by family of material.
2. **The last band.** Decisive games by the non-pawn material at which they
   were decided, RAR-E74's rule (a side's own score past 150 for good), won
   less lost, under 10 pawns. **RAR-E74 read it from one side's scores. The
   trial showed that this biases it:** a side sees its own losses late, so
   the same games read −56 from one engine's scores and +127 from the
   other's. Read here as the mean of the two views, with an interval over
   pairs. RAR-E74's −55, −43 and −50, which item 1 rests on, were one view.
3. **The tail.** Rarog's and the opponent's completed depth and time a move
   in decided endings (under 10 pawns of non-pawn material, one side three
   pawns or more ahead, no mate score). And the half points Rarog missed in
   the endings it had a persistent piece-up in, did not win, and made a
   decided-ending move in at a completed depth under 12: what the tail can
   have cost at most.
4. **Conversion by chance.** `conversion_audit.py`'s persistent piece-up in
   an ending, the share not won, Rarog's beside the opponents'. RAR-M90's
   rate was a game's, not a chance's, and stayed unresolved for it.
5. **Dead draws off zero.** Games Rarog did not win that entered a drawn
   position of item 4's kinds with Rarog the side ahead (a rook's pawn and
   the wrong bishop; pawns against a king; a queen against a pawn; two
   knights), counted where its last move before it threw a tablebase win, or
   where no table spoke and its own score was +100 or more.

**Wires, frozen; one failing voids the read:** each match's counts are its
record's; every position of six men or fewer without castling rights gets a
verdict; every move has a score; and in every game the first verdict, both
sides' discards and the result add up exactly.

## The rules, frozen

1. **The bound under +3 Elo** closes item 3, as PLAN says. **At +3 or more**
   item 3 opens only for a family of material worth at least +1.5 Elo by
   itself in which Rarog is behind its opponents at a swap probability under
   0.05; with none it closes too. A rule in the evaluation speaks for a
   family; a bound spread over families its opponents lose as much in is move
   quality, and no term of it would resolve at a gate.
2. **Item 1** (Rarog's old endgame layer in the donor's place) opens only if
   read 2's interval lies wholly under zero. This is stricter than PLAN's
   line, which lets read 1 alone close it: the tables end at six men and this
   band does not.
3. **The tail** comes back into E.8 only if its most is +1 Elo or more.
   Otherwise it stays at F.6.
4. **Item 2** closes unless Rarog fails a larger share of its chances than
   its opponents do, at z of 2 or more.
5. **Item 4** closes if its count is worth under +1 Elo. Otherwise it gets a
   card, and its gate by its case.
6. The `10+0.1` read decides nothing at 1,000 games. If it would turn a rule
   the other way, that is reported to the maintainer before anything closes.

**Stop rule:** one run. A defect of the script is fixed and the whole run
repeated, with the defect recorded. No line moves.

## PRE-REGISTERED PREDICTION (frozen 2026-12-20)

| Read | Prediction, 80% band |
|---|---|
| 1, `3+0.03` | +4.3 Elo [3.0, 6.0]; under +3, 0.10 |
| 1, `10+0.1` | +1.7 [0.4, 3.5] |
| The net, `3+0.03` | +1.0 [0.3, 2.0] |
| A family that opens item 3 | 0.04; KRPP-KRP the largest, +1.4 [0.8, 2.2] |
| 2, the last band | +60 games [+10, +110]; wholly under zero, 0.02 |
| 3, the tail's most | +0.2 Elo [0, 0.6]; +1 or more, 0.03 |
| 4, z | −2 [−5, +1]; +2 or more, 0.04 |
| 5, dead draws | +0.1 Elo [0, 0.4]; +1 or more, 0.02 |

- *Basis:* Basilisk's engine on the same form of evaluation gave up 13.3 half
  points in 1,000 games and Stockfish 16 HCE 16.7 (BAS-D25, a prior); RAR-R45
  found no stall left; RAR-R44 scores the lone minors as draws.
- *Expected outcome:* all four items close, and the tail stays at F.6.
- *Most likely failure:* the bound over +3 by rook endings with pawns, which
  both engines lose alike.

Files: `local/analysis/artifacts/e8-2026-12-20/` (ignored): the script, its
config, `smoke.txt`, and the read's `e80.txt` and `e80.out.json`.

## RESULT — read 2026-12-20, one run, every wire held

| | `3+0.03`, 6,000 games (decides) | Stockfish 16 HCE, `3+0.03` | Basilisk 1.12.0, `3+0.03` | Stockfish 16 HCE, `10+0.1` |
|---|---|---|---|---|
| 1. The bound, Elo | **+4.37 [+3.26, +5.64]** | +4.38 | +4.36 | +4.22 [+1.41, +7.78] |
| Half points given up, Rarog's | 75 | 50 | 25 | 12 |
| The opponent's bound | +4.95 | +5.15 | +4.53 | +4.56 |
| The net | +1.69 | +1.66 | +1.74 | +1.76 |
| 2. Decided under 10 pawns, both views | **−9.0 [−45.0, +28.5]** | +11.5 [−21.0, +43.5] | −20.5 [−41.0, −2.0] | +3.5 [−10.0, +17.5] |
| From Rarog's scores, from the opponent's | −54, +36 | −26, +49 | −28, −13 | −7, +14 |
| 3. The tail's most, Elo | **+0.93** (16 games) | +0.96 | +0.87 | 0 |
| 4. Chances in an ending not won, Rarog's | 110 of 1,819 | 69 of 1,181 | 41 of 638 | 13 of 292 |
| The opponent's | 128 of 1,385 | 103 of 904 | 25 of 481 | 19 of 217 |
| z | **−3.4** | −4.6 | +0.9 | −2.0 |
| 5. Dead draws off zero, Elo | **+0.06** (1 game) | 0 | +0.17 | 0 |

**By family,** half points at `3+0.03`, Rarog's and the opponents': KRPP-KRP
19 and 24 (+1.11 Elo, the largest), KRP-KR 9 and 4, KRPP-KR 9 and 4 (swap
probability 0.113 and 0.062), KRP-KBP 4 and 5, KRP-KNP 3 and 4; at most 3 of
Rarog's in each other. None is flagged. At `10+0.1` half of the 12 are KQP-KQ,
6 against the opponent's 7.

**The rules, applied:**

1. The bound is over +3, so item 3 opens only for a family worth +1.5 Elo
   with Rarog behind in it. There is none: **item 3 closes.**
2. Read 2's interval holds zero: **item 1 closes.** Against Basilisk alone it
   lies under zero, by 2 games; the rule reads the pool, and the other two
   matches read above zero.
3. +0.93 is under +1: **the tail stays at F.6.** It is close to its line. The
   figure charges all 16 games to a shallow move that each of them happens to
   hold, so the cost is lower, by how much is not read. At `10+0.1` no game
   holds one.
4. **Item 2 closes:** Rarog fails 6.0% of its chances, the opponents 9.2%.
   PLAN's *Conversion* row stops being unresolved.
5. **Item 4 closes.** 43 games entered such a draw with Rarog ahead; one had
   been a win, a wrong-bishop ending entered at a score of +837.
6. The `10+0.1` read turns no rule.

**Item 5's exposure.** KBP-K is on the board in 93 of the 6,000 games (1.6%)
and 21 of the 1,000. Its 89 won entries were all won, and so were all but two
of KBN-K's 39, both Stockfish's. Rarog promoted to a knight 63 times in the
7,000 games, 44 of them in an ending the tables call drawn, and no such move
lowered a tablebase verdict. The repair is a correctness repair and
no strength can be expected of it.

**What it cannot see.** The tables end at six men and KRPP-KRP. Endings with
more men are in reads 2 and 4 alone, which are games' results and not truth.

## PREDICTION CALIBRATION

| Prediction | Read | |
|---|---|---|
| The bound, `3+0.03`: +4.3 [3.0, 6.0] | +4.37 | inside |
| The bound, `10+0.1`: +1.7 [0.4, 3.5] | +4.22 [+1.41, +7.78] | miss, above |
| The net: +1.0 [0.3, 2.0] | +1.69 | inside |
| No family opens item 3; KRPP-KRP the largest, +1.4 [0.8, 2.2] | none; +1.11 | inside |
| The last band: +60 [+10, +110] | −9.0 | miss, below |
| The tail's most: +0.2 [0, 0.6] | +0.93 | miss, above |
| z: −2 [−5, +1] | −3.4 | inside |
| Dead draws: +0.1 [0, 0.4] | +0.06 | inside |

The outcome expected, four items closed and the tail left at F.6, is the one
read. The misses are of magnitude. The last band was assumed to share in the
match's lead; the games Rarog wins more of are decided with more material on
the board, as RAR-E74 found of the donor. The longer control was assumed to
cut the discards by three, as Basilisk's did; on 12 half points it is not
shown that Rarog's does not.

**Retry trigger:** a later gate's or field read's games in which
`endgame_game_audit.py --candidate` flags a family against Rarog.
