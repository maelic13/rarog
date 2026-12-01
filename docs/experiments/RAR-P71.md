# RAR-P71 — D.21.1's pooled NPS read: the node's threat maps built where they are first needed, with five removals, one summed change against `8bd8eac` — REGISTERED 2026-12-01, before the pools are built; READ 2026-12-01: +0.22%, `NO_CHANGE`; N4, N3 and N2 reverted, N5, N6 and N9 kept by the clause

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-01 by the agent, after the items
  were built and qualified and before any pool is built; the read is the
  maintainer's, on an idle host.
- Disposition: rejected — read 2026-12-01: +0.22% (95% −0.09% .. +0.52%), six cycles, `NO_CHANGE` by step 2; by the frozen rule N4, N3 and N2 reverted (`30996fc`, `b421399`, `8adcef4`) and N5, N6 and N9 kept, removing work and adding none; D.21.1 and D.21 close `NO_CHANGE`.
- **Kind:** performance qualification of a behaviour-neutral change (PLAN
  D.21.1). Evidence layer: pooled-PGO `bench 13` nodes a second. Not Elo.
- **Use:** one decision: which of D.21.1's items stay, by the stop rule
  below.
- **Baseline / candidate:** `8bd8eac` (`d21`, the commit before D.21.1's
  first engine commit) against `bb6b455`, the last kept item. Six engine
  commits, one an item, in this order:

  | Item | Commit | What it does | Ceiling (RAR-P69, RAR-P70, the review) | Kind |
  |---|---|---|---:|---|
  | N4 | `74d4e20` | the node's threat maps built where first needed: reverse futility asked with both values of its threat bit, the maps built for it only when the answers differ, otherwise after the null move, before ProbCut; eager in the probes build | 0.55% | adds a test |
  | N5 | `bd48251` | the quiet context takes the node's check masks through its `node_ci` parameter (ProbCut, the move loop and quiescence pass theirs; the root's scorer keeps its own build, once an iteration) | 0.15% | removes work |
  | N6 | `69e37f0` | an in-check quiescence node computes no correction | 0.15% | removes work |
  | N3 | `05847e6` | the table cut's threat maps kept for the node when the cut does not return | 0.04% | uses N4's slot |
  | N2 | `cf7ae3b` | the quiet context's bishop and queen maps built only when the side to move has that piece, their only readers | ≤ 0.20% | adds two tests a context |
  | N9 | `bb6b455` | quiescence's check masks asked for only from the stop rule's move-count limit | ≤ 0.05% | removes work |

  N2's ceiling is RAR-P69's for the map built only when a quiet of that
  piece is scored; this form skips it only when the side has no such
  piece, a share not counted. **Dropped, not built:** N8 (the table move
  validated only where a table cut uses it) needs the table cut's reward
  rule split and the return test moved ahead of the reward, not a few
  lines; N7 (razoring's quiescence reusing the node's probe and
  correction) needs a second entry into quiescence or a parameter at
  every call site.
- **Qualification, every engine commit** (`analysis/artifacts/d211-2026-12-01/`,
  `check-<item>.log` and `<item>_contract.json`, by `contract.py` and
  `check_item.sh`): `bench 13` **3,694,298 / EBF 2.324**; all 281 of
  D.16.3.1's game-position searches equal its drive (`rg_drive_s1.jsonl`)
  in best move, depth and nodes; a probes build's fires and asks on those
  positions equal `probes_281_totals.json` in all 36 keys; `cargo fmt
  --check`; `cargo clippy --all-features --all-targets` at zero warnings;
  debug 566 and release 568 tests passed. On the final state: the `tune`
  (308) and `texel` (310) lib tests passed; the release library's assembly
  (`asm_scan.py` over `--emit=asm`) has no `memcpy`, `memset` or `memmove`
  in the node, quiescence, the picker, the quiet context, the make or the
  root's scorer, the two hits being `Evaluator`'s `Default` as at D.16.3;
  no `unsafe` line added. N4 carries a debug assertion that the decision
  without the maps equals the one with them, run by every debug search
  test.
- **Build:** `tools/nps_build_pool.ps1 -Arch pext -Builds 4
  -ExpectFingerprint 3694298` in a clean throwaway worktree at each commit,
  `rustc 1.100.0`, MSVC, PGO; the pools `pool-8bd8eac` and `pool-bb6b455`
  in `analysis/artifacts/d211-2026-12-01/`. No existing pool has
  `8bd8eac`'s engine inputs (D.12's five pools and D.13's were compared on
  `src`, the manifests, the toolchain file, `.cargo`, `xtask` and
  `vendor`).

## Mechanism, interactions, invariants

RAR-P70 and `analysis/d21_review_2026-12-01.md`: each item removes work the
search computes and nothing reads, or computes twice. N4's one new cost is
reverse futility asked twice where it was asked once (arithmetic on values
in registers, at every node that reaches the test). Between the node's
build point and ProbCut the maps have one reader, reverse futility's
margin; razoring's quiescence builds its own; the null move's child reads
its parent's frame for them only after a real move (both readers require
it), and an exclusion search runs at its caller's ply after the caller's
store. RAR-P70's poisoned slot ran clean with a live control.

## Exposure, stated

Seen before this registration: RAR-P69, RAR-P70 and the review, whole.
The qualification's bench printed one plain (non-PGO) `bench 13`
nodes-a-second line per item build, on a host not checked idle and with
no base reading beside them: N4 2,083,642; N5 2,132,966; N6 2,121,940; N3
2,142,864; N2 2,152,854; N9 2,162,937. Single runs of different builds,
not a measurement of anything; stated because they were seen. Nothing else
was timed. The base pool's first build was started and stopped before it
finished, before this registration (`aborted/`); no binary came of it and
nothing was read.

## Prediction (frozen here, before any pool)

Pooled-PGO NPS **+0.6%**, 80% band **0% to +1.3%**; the read accepts with
probability 0.5. The ceilings sum to at most 1.14% of the samples; a
removed share does not convert whole (D.12's reads), and N4's second test
takes some back. Most likely failure mode: the gain is real but under
+0.5%, between, and the adding items are reverted.

## Rule (frozen here)

PROCESS's two-step read, `tools/nps_read.py`: step 1 accepts at +0.9% or
more and closes `NO_CHANGE` at +0.1% or less; between, step 2 (`--extend`,
six cycles in all) accepts at +0.5% or more with the interval's lower bound
above zero, and otherwise does not accept. A disturbed step is repeated by
the harness's rule, and each cycle's run spread is checked with
`analysis/artifacts/d12-reads-2026-11-30/run_spread.py` before the result is
trusted (RAR-P67). An accept under +1% is recorded as possibly code layout.

**On anything but an accept** (PLAN D.21.1, D.7.8.12's clause: an item
stays only if it removes code or work without adding any), the items that
add code are reverted: **N4, N3** (its slot is N4's) **and N2**; **N5, N6
and N9** stay, each removing work and adding no test or computation to any
path (their added lines pass a reference or wrap a value already
computed). Each revert is a plain revert in its own commit, the
fingerprint and the two tree checks run again on the result. On an accept
every item stays and D.21.1 closes `DONE`.

## Result (read 2026-12-01, 16:01 to 16:07)

- **`NO_CHANGE` by step 2:** **+0.22%**, 95% t-interval **−0.09% ..
  +0.52%**, six cycles (`analysis/artifacts/d211-2026-12-01/read-RAR-P71-1/`,
  run by `run_read.py` from the maintainer's PC). Step 1's two cycles,
  recomputed from `raw.json` by the tool's measure (which gives the
  six-cycle +0.217%), read about +0.34%: between, so step 2 ran.
- **The host:** each step waited 64 s under 1% CPU first; CPU 0.2% to
  0.8% before each cycle, 0.9% after; no busy process, nothing waived, no
  disturbed cycle; median run spread **0.58%** (90th 0.94%, max 1.38%, none
  over 2% of 48), under the 1.0% limit, so the read is valid. The agent's
  session ran light commands (log reads, removing the two worktrees) while
  the first quiet wait ran; the harness's own measure saw nothing.
- Per-build medians: base (`8bd8eac`) 2,664,477, 2,659,681, 2,656,812,
  2,666,400; candidate (`bb6b455`) 2,660,639, 2,667,363, 2,672,190,
  2,670,255.
- **By the frozen rule** the items that add code are reverted, newest
  first, each a plain revert in its own commit: N2 (`30996fc`), N3
  (`b421399`), N4 (`8adcef4`). N5, N6 and N9 stay; how much of the +0.22%
  they carry is not measured. On the head after the reverts: `bench 13`
  3,694,298 / EBF 2.324, all 281 game-position searches equal D.16.3.1's,
  a probes build's 36 totals equal, fmt, clippy at zero warnings, debug
  and release tests (`check-final.log`).

## PREDICTION CALIBRATION (appended after exposure)

The prediction above is not rewritten.

| | Predicted | Observed | |
|---|---|---|---|
| The summed change | +0.6%, 80% band 0% to +1.3% | +0.22% (−0.09% .. +0.52%) | inside the band, under the centre |
| Accept | probability 0.5 | not accepted | — |
| Failure mode | a gain under +0.5%, between, the adding items reverted | between at step 1, `NO_CHANGE` at step 2, reverted | hit |

- **Which assumption failed.** The ceilings (1.14% of the samples at most)
  were taken to convert about half; about a fifth did. A miss in
  magnitude. Two causes are possible and neither is tested: a removed
  share of samples is not a removed share of time when the work overlaps
  other loads (the threat-map build at a node that returns early may sit
  under the table probe's latency), and N4's second test takes back part
  of what it saves.
- **Exposure.** The plain single-run bench lines seen before the
  prediction (2.08M to 2.16M over the items) suggested more than was
  read: one more case of a single build's level saying nothing about a
  pooled difference.

## Conditional lesson

On this kernel, unread work under about 1% of the samples does not show
as speed by the pooled read even summed: six items with a summed ceiling
of 1.14% read +0.22%, not resolved from zero. A neutral item now needs a
ceiling well above 1% to be worth a read, or a reason other than speed
(code it removes) to land.

## Retry trigger

N4, N3 and N2: a change that makes the node's own threat-map build at
least 3% of a fresh profile's samples (the network head's inputs, if they
take the maps), or one that makes most nodes past the table cut return
before ProbCut. In `docs/EXPERIMENTS.md`, section 9.
