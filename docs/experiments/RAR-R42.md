# RAR-R42 — E.4.4.4's stall card: which rule carries the decided-ending lines on the port under RAR-S145's theta, read by intervention on bench position 15, three more roots, 788 decided endings, 200 game positions and four threads — READ 2026-12-05

Indexed under *3. Search and selectivity* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** read 2026-12-05 by the agent, after RAR-S146 kept
  theta and before the bake, on the maintainer's order of 2026-12-05
  (gate theta, then the stall's card and repair, then the bake). Not
  registered before the counts: a zero-game card, an observation recorded
  after them, with no prediction, as RAR-R41.
- Disposition: observation — two rules carry the lines past twice the iteration's depth, each standing in for the other: the singular result's positive extension and a reduced move searched deeper than its unreduced depth. Capping both there ends every stall in 788 decided endings (8 under theta), on bench position 15 at one thread (6 of 18) and nearly at four (3 of 30 against 30 of 30); it changes 26 of 200 game trees at depth 14, middlegames among them, so it is not confined to a domain. The stall is not theta's: the seeds stall as often. No repair is chosen here.
- **Kind:** a zero-game card (PLAN E.4.4.4, re-ordered 2026-12-05): node
  counts at one thread, deterministic, and stall counts at four threads,
  run in parallel on the host (counts, not timings). Evidence layer: nodes
  and stalls. Not Elo.
- **Earlier answers on this class**, read in full: D.9.3
  (`analysis/d9_tablebase_policy_2026-11-25.md`, its `d_lmr2` and `d_ply2`
  builds and the correction's reach), RAR-R41 (D.19, the line bound at four
  times the depth and the singular guard on this position at four
  threads), RAR-P75 (the same tail on the port). This card is the same
  class, read on the port and its fitted theta.
- **Engine:** the tree at `f2b17e3` (engine source `2a4d71d`, equal to the
  tune build's `b4e1924` in behaviour; `bench 13` **4,391,755**), exported
  with `git archive` to `D:\code\rarog-stall` and patched by
  `stall_patch.py` (never committed), built `--tier pext --nopgo
  --features tune`. Variants are picked at run time by `RAROG_STALL`;
  unset, the build reads 4,391,755. `stall.exe` (patch v1) and
  `stall2.exe` (v2, `ply2` split into its five parts); v2's `ply2` and its
  unset mode equal v1's on all 200 game positions. Theta is RAR-S145's 69
  values (`theta-2000.txt`) as UCI options; the seeds are the build's
  defaults.

## Variants

All act only at a node whose ply is at least twice the iteration's depth
(`2d`), except the line bounds.

| Variant | What it changes |
|---|---|
| `sext2` | The singular result extends by at most zero (the singular search, its multi-cut and its negative extension stay) |
| `lmr2` | A reduced move is searched at most at its unreduced depth (`lmr_depth`'s up to two plies deeper are cut) |
| `ldse2`, `res2`, `hind2` | No LDSE ply; no deeper re-search; no hindsight ply |
| `ply2` | All five above, D.9.3's `d_ply2` |
| `sing2` | No singular search at all (Stockfish 16's guard in form; RAR-R41's `ext2x`) |
| `lb4`, `lb6` | The line bound at four or six times the depth, not eight |
| `shuffle` | No singular search for a shuffling TT move (`sf_19`, `edb0d9db`, `src/search.cpp`, `is_shuffling`) |

## Reads

- **Roots** (`stall_read.py pop`): bench positions 15 and 39, king and rook
  against king (`6K1/8/5k2/8/8/8/4R3/8 b - - 0 56`) and RAR-P75's
  `7R/6P1/5n2/6kP/8/8/1b2KP2/8 w - - 7 59`; `go depth D nodes 30000000` for
  D 11 to 16 at Hash 4, 16 and 64, a fresh process each, 18 runs a root. A
  stall: the last exact depth below D. Within one hash a stall at D
  repeats at every deeper D, so the population is small.
- **Cohort** (`set`): the 788 decided endings of
  `tools/books/endgame_cohort_v1.epd` at depth 14, Hash 64, the same cap,
  no tables.
- **Game positions** (`set`): the 200 of `tools/nps_positions_v1.jsonl` at
  depth 14, Hash 64: how many trees a variant changes at all, and the
  nodes on the 198 that finish (positions 34 and 91 stall in every arm).
- **Four threads** (`mt`): bench position 15 at `go depth 13 nodes
  60000000`, Threads 4, Hash 64, 30 fresh processes an arm (RAR-R41's
  configuration with a node cap in place of its 15-second silence).
- **`bench 13`** under each variant, the fingerprint's shared table.

## Results

| Arm | Cohort stalls of 788 | Position 15 at 1T, of 18 | `rnb` root, of 18 | Position 15 at 4T, of 30 | Game trees changed, of 200 | Nodes on the 198 | `bench 13` | Its position 15 |
|---|---|---|---|---|---|---|---|---|
| seeds | 11 | 10 | 3 | 29 | — | — | 4,391,755 | 831,333 |
| theta | **8** | **6** | 2 | **30** | 0 | — | **900,908,018** | 895,640,973 |
| theta `sext2` | 1 | 5 | 3 | 21 | 21 | −8.8% | 6,175,576 | 690,149 |
| theta `lmr2` | 1 | 8 | 3 | 23 | 20 | −10.8% | 5,622,185 | 585,146 |
| theta `sext2,lmr2` | **0** | **0** | 1 | **3** | 26 | −6.4% | 21,378,096 | 16,228,666 |
| theta `sing2` | 4 | 1 | 1 | 21 | 22 | −8.1% | 3,762,173 | 220,180 |
| theta `sing2,lmr2` | 0 | 1 | 1 | 5 | 27 | −2.8% | 8,114,114 | 4,010,465 |
| theta `ldse2` / `res2` / `hind2` | 3 / 3 / 8 | — | — | — | 145 / 111 / 160 | — | — | — |
| theta `ply2` | 0 | 0 | 0 | — | 162 | −12.6% | 4,794,876 | 472,942 |
| theta `lb4` / `lb6` | — | 6 / 9 | 2 / 3 | — | — | — | 5,978,837 / 188,854,168 | 295,354 / 183,844,941 |
| theta `shuffle` | — | 12 | 2 | — | — | — | 5,445,304 | 991,210 |

Bench position 39 and king and rook against king stall in no arm. The two
game positions that stall in every arm (34 and 91) are endings whose lines
reach seldepth 93 to 109 at depth 14. The seeds' `bench 13` under the
variants moves too (`sext2` 5,845,568; `sext2,lmr2` 15,405,915; position
15 1,197,847 and 9,763,191).

## Reading

- **The stall is not theta's.** The seeds stall as often (11 against 8 in
  the cohort, 10 against 6 of 18 on position 15, 29 against 30 of 30 at
  four threads). Theta's 900 million in `bench 13` is position 15 falling
  into the runaway under the bench's shared table, where the seeds'
  table happens not to (their fresh process at Hash 16 took 410 million,
  RAR-S145's tail read).
- **What carries the lines, by intervention:** past `2d`, the singular
  result's positive extension and a reduced move searched deeper than its
  unreduced depth. Each alone takes the cohort from 8 stalls to 1 and
  leaves position 15 stalling (5 and 8 of 18; 21 and 23 of 30 at four
  threads): the other carries the line, as D.9.3's `d_lmr2` read
  showed for LMR alone. Both together: 0 of 788, 0 of 18, 3 of 30. The
  other three extenders past `2d` do not end it (LDSE 3, the deeper
  re-search 3, hindsight 8 of 788) and act in most ordinary trees (145,
  111 and 160 of 200 changed), so they are neither the carrier nor a
  confined lever.
- **Read and not a lever here:** the line bound at four or six times the
  depth (one thread: 6 and 9 of 18; RAR-R41's four-thread result for
  `lb4` is not reproduced at one thread), and Stockfish 19's shuffling
  gate (12 of 18).
- **What the cap leaves:** with both caps the tree is still deep (position
  15's seldepth up to 76 at depth 13 to 16, up to 27 million nodes) and
  `bench 13` under theta reads 21,378,096, position 15 three quarters of
  it. That remainder is, untested here, D.9.3's other mechanism, the
  correction's reach collapsing late-move reductions, which belongs to the
  correction's fit (E.10), not to a repair here.
- **Confinement:** the two-cap variant changes 26 of 200 game trees at
  depth 14, seven of them with at least 45 of non-pawn material: it is
  not confined to a domain a static differential can name, so a repair of
  this form changes shared search signals in the rated configuration
  (`docs/rules/gating.md`, repair case 3).
- **In games:** no cost of the stall is shown at `3+0.03` (RAR-R41's
  review; RAR-S145's and RAR-S146's 74,156 games lost no game on time
  outside RAR-S145's accepted burst of host use). What the stall costs is the fingerprint, the PGO profile that
  trains on `bench 13`, and a fixed-depth search at more than one thread,
  which on the port stalls on position 15 nearly always (29 and 30 of 30,
  against RAR-R41's 4 of 30 on the old evaluation).
- **No repair is chosen here.** The candidate the reads support is the two
  caps past `2d` (`sext2,lmr2`); the maintainer chooses the repair, its
  gate and what `bench 13` and the PGO profile take (PLAN E.4.4.4).

## Files

`local/analysis/artifacts/e444-stall-2026-12-05/` (ignored):
`stall_patch_v1.py` and `stall_patch.py` (the recipes), `stall_read.py`
(the driver), `stall.exe` and `stall2.exe`, `files.sha256`, the build logs,
and each read's `.json` and `.log` (`bench_seeds`, `bench_theta`,
`bench_v2`, `pop1`, `pop2`, `cohort`, `cohort_v2`, `games200`,
`games200_v2`, `games200_v3`, `mt4`, `mt4b`). SHA-256: `stall.exe`
`ee130112116735c527f6d4192c209592c161354aad9d45379ec46c665af8684f`,
`stall2.exe` `3e126a67d216fa8db632a85027a09bb85060d0ca346d39c501ae88ad94119e1f`,
`stall_patch.py` `70c8a3c78da579f1117c6885d23b71031d67d3dec412495f7d84de455c44cf1b`,
`stall_read.py` `ec76ee8208538a6dfe47d2ed4cc5fea01bcb916b52de72c8ba183d4d9bd07f32`.
