# RAR-M106 — The endings a piece up that were not won, by kind and against the six-man tables, in RAR-M103's and RAR-M105's games — OBSERVED 2026-12-25: thrown table wins are few (27 of Rarog's 526 failures, about half an Elo), and the gap to Basilisk is mostly arriving in endings that are already drawn

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** read 2026-12-25 by the agent for PLAN E2.2.2, whose
  lead it was. Zero games; no engine was run.
- **Why:** RAR-M103 found that Rarog does not win 8.5% of its endings a
  piece up against Basilisk 1.13.0, and Basilisk 4.8% of its own. PLAN
  asked which kinds of ending these are and how many the tables call won,
  before the evaluation's card planned any endgame form on it.
- **Kind:** an observation on games already played. No prediction was
  frozen, so none is scored.
- Disposition: observation — read 2026-12-25, zero games: by the six-man tables Rarog threw 27 won endings of its 526 failures in RAR-M103 and Basilisk 10 of 248, about half an Elo if every one were won (inferred); two thirds of both engines' failures were drawn at first table sight, and Rarog reaches rook and minor against rook without pawns 141 times against 67. No endgame form is planned on it.
- **Instrument:** `tools/diag/conversion_audit.py`'s definition and
  classifier, unchanged; the record's counts reproduce exactly (526 of
  6,196 and 248 of 5,114 in RAR-M103; 123 of 2,935 and 73 of 2,840 over
  RAR-M105's ten shared opponents, every row). The tables are the complete
  three to six men Syzygy set, read at each failed game's first position
  of six men or fewer, from the side that was a piece up. The games were
  played without tables.
- **Evidence:** `local/analysis/artifacts/e222-conversion-2026-12-25/`
  (`CONVERSION.md`, `numbers.json`, the scripts).

## The tables' verdict on each failure

| Set, engine | Failures | Won, so thrown | Drawn | Never reached six men | Lost or a cursed win |
|---|---|---|---|---|---|
| RAR-M103, Rarog | 526 | 27 | 354 | 119 | 26 |
| RAR-M103, Basilisk | 248 | 10 | 179 | 50 | 9 |
| The ten opponents, Rarog | 123 | 8 | 77 | 34 | 4 |
| The ten opponents, Basilisk | 73 | 2 | 44 | 25 | 2 |

## By kind

- The largest kind for both engines is a dead one: a rook and a minor
  against a rook with no pawns. Rarog entered it 141 times in RAR-M103 and
  Basilisk 67 (45 against 20 over the ten opponents). Each engine scores
  it about +0.7 to +0.8 on arrival.
- A rook against pawns alone fails 38 of 75 for Rarog and 13 of 46 for
  Basilisk; the tables call all but 2 of Rarog's drawn when the piece-up
  condition first held.
- Rarog's largest kind of thrown win is a rook and an extra minor against
  a rook with pawns on one flank: 16 of its 27 in RAR-M103.
- With the table-drawn endings set aside Rarog still fails more often:
  172 of 5,821 against 69 of 4,894 in RAR-M103. Most of that is games
  that never reach six men, nearly all repetitions.

## The thrown wins

- 18 of Rarog's 27 ended by insufficient material, 4 by repetition, 4 by
  the fifty-move rule and 1 by stalemate. All 27 were given away by a
  move.
- Those 27 moves were made with 104 to 301 ms on the clock (median 154),
  at a median depth of 14. Whether that differs from other moves at that
  stage of a game was not read: a lead for the clock, untested.
- *Elo, inferred and not measured:* winning every thrown table win would
  have added 13.5 points in RAR-M103's 20,000 games, about 0.5 Elo, and
  about 0.4 over the ten opponents. RAR-M103's "at most about 4 Elo"
  counted endings the tables call drawn.

## What it does not show

- Why Rarog arrives in the dead endings twice as often as Basilisk.
- Anything before six men: a "drawn" verdict does not prove the win was
  never there, and wins given away with seven men or more are out of
  sight.

**Retry trigger:** a read of where the dead endings come from (the
position some moves before the piece-up condition first held, by both
engines' scores) if endgame knowledge is planned again; not registered.
