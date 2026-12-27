# RAR-M107 — Under a node limit a search's last score is often a window's bound: the released 2.9.0 at 8,000 nodes on 1,000 game positions — OBSERVED 2026-12-27: 621 of 1,000 last reports carry a bound

Indexed under *2. Measurement, harness and tuning* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** read 2026-12-27 by the agent for PLAN F.0, after a
  review of that step's card found the rule in the source. Zero games.
- **Why:** F.0's data contract takes a training label from a self-play
  game file, where every move carries the search's last reported score.
  PROCESS said that under a node limit Rarog's driver plays and reports
  the last completed iteration. The source has said otherwise since the
  search was ported in Phase E, and the count decides whether a label
  needs a rule.
- **Kind:** an observation. No prediction was frozen, so none is scored.
- Disposition: observation — read 2026-12-27, zero games: 621 of 1,000 last reports of the released 2.9.0 at 8,000 nodes carry a bound, 442 an upper one and 179 a lower one, a median of 8 printed centipawns from the last exact score; the game file cannot show which
- **Binary:** the released `rarog-2.9.0-windows-x64-pext.exe`, SHA-256
  `edd4076d…`, its `bench 13` read at 1,951,663 nodes before the count.
- **Conditions:** the 1,000 positions of `tools/game_cohort_v1.epd`, their
  first four FEN fields; one engine process, `ucinewgame` before every
  position, `Hash` 16, one thread, `go nodes 8000`. Fixed nodes, so the
  host's load does not change a count.
- **Instrument:** `bound_labels.py`: the last `info` line with a score
  before `bestmove`, which is the one Colosseum keeps; whether it carries
  `lowerbound` or `upperbound`; the last exact score before it.
- **Evidence:** `local/analysis/artifacts/f0-network-2026-12-27/`
  (`bound_labels.py`, `bound_labels_n8000.json` with every position's row,
  its log, `bench13_290.log`). An independent reviewer counted the rows
  again and found the same figures (`review-2.md` there).

## The count

| Last report | Positions | Against the last exact score, printed centipawns |
|---|---:|---|
| a bound | 621 | a distance with a median of 8, a ninth decile of 40, a largest of 4,305 |
| an upper bound | 442 | a median of 10 below |
| a lower bound | 179 | a median of 2 above |
| exact | 379 | 32 of them mates |

Every bound stands one depth past the last exact score. The last line's
node count averages 7,960.

## What it says, and what it does not

- The rule is in the source: on a stop the root moves are sorted with
  what the interrupted iteration finished and the loop breaks
  (`src/search/iterate.rs:152-158`), and a root move whose window failed
  carries the window's edge as its reported score (`:441-447`). PROCESS's
  paragraph on fixed nodes described the driver before the port and is
  corrected with this record.
- Colosseum's game file keeps a move's last score and has no field for a
  bound, so a fixed-node game file does not show which scores are exact.
- The tables were empty before each search. Games keep their table from
  move to move, and a game file's share was not measured.
- The 379 exact reports are not shown to come from finished iterations:
  an interrupted iteration can end on an exact score too.
- Reads made on such scores before this count: RAR-E104 and RAR-E105
  asked what an evaluation form adds on top of the searched score, and
  took that score from 620,000 self-play games at 8,000 nodes played on
  2026-12-20 and 21, after the port. A share of those scores are bounds,
  so the control of those reads was blurred by an unmeasured amount,
  which can only have flattered a form. No decision changes: no form
  entered the engine, and each was judged by games.

**Conditional lesson:** under a node limit, a score read from this engine's
last report is not known to be exact. A training label needs a search that
stops at an iteration's end.

**Retry trigger or closed:** closed as an observation. PLAN's F.4 repeats
the count under its soft node limit, as that option's proof
(`analysis/f0_network_card_2026-12-27.md`, section 5.5).
