# RAR-P63 — D.12.0's counts: the compact kernel's board calls a node, the check answer before a make, and the exchange test's repeated and unneeded work — REGISTERED 2026-11-30, before the counting build; READ 2026-11-30: 28.9% of the exchange test's recapturer searches cannot change its answer, a ceiling of 1.35% of search time

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-11-30 by the agent, before the counting
  binary was built or D.16.3.1's samples were split. The read is the
  agent's: counts and a re-reading of existing samples, nothing timed, no
  games.
- Disposition: observation — read 2026-11-30: every wire passed; the kernel hints no make; 28.9% of the
  exchange test's recapturer searches cannot change its answer (no violation in 75.9M), a ceiling of 1.35%
  of search time, so D.12.5 is ready; D.12.1.2 closes `NO_CHANGE`, D.12.2.1 and D.12.2.2 are kept, the
  replay is dropped, and the hold on D.12.1 to D.12.4 stays.
- **Kind:** a zero-game census for a research leaf (PLAN D.12.0). Evidence
  layer: call counts and shares of CPU samples. They are not NPS and not
  Elo, and a bound from them is a ceiling, not a prediction of a read.
- **Baseline:** `d12` at `f5430b3`, engine source of `master` at `7b9e9d8`
  (`git diff 7b9e9d8 f5430b3 -- src` is empty), `bench 13`
  **3,694,298 / EBF 2.324**, `rustc 1.100.0`.

## The question

PLAN D.12.0 ranks Rarog's board options by an upper bound from Rarog's own
profile and counts, counts the check hint's precondition first, and decides
keep, reshape or drop for D.12.1.1, D.12.1.2, D.12.2.1 and D.12.2.2. Its
text was written for the search before D.7. Read in source at the baseline,
the compact kernel differs where those leaves stand:

- No make is hinted. The move loop, ProbCut and quiescence all call the
  plain `make_move`, which computes the checkers. `make_move_with_check`
  has no caller in the search.
- The search computes only whether a move gives *direct* check, from
  `check_info`, for its pruning rules (late-move, futility and bad-noisy
  pruning, quiescence's move limit) and for quiet ordering. The full
  `gives_check` has no caller in the search.
- Every exchange test is `see_ge_exchange_with_values`, quiets included;
  `see_ge` and the quiet-aware form are gone. The picker asks once about
  each noisy move it picks; the move loop's and quiescence's pruning tests
  then ask again with another bar.
- ProbCut runs its own staged picker; when it does not cut, the move loop's
  picker generates and scores the noisy moves again.
- Quiet scoring builds the node's check masks itself (`quiet_context` is
  handed `&mut None`), beside the move loop's own.

So the bounds need the kernel's call mix, which no record holds, and one
option the source reading turned up needs a count of its own (N1, below).

## The four questions (AGENTS)

- **Mechanism.** None is changed here. The census prices these options:
  - **N1, new: the exchange test looks for a recapturer whose capture
    cannot change the answer.** `see_ge_impl`'s loop calls `see_recapturer`
    (the attackers of the square, the least valuable one, and its king's
    legality) and only then tests `capture_gain < limit`. That gain is the
    value of the piece standing on the square, plus a promotion's gain when
    a pawn recaptures on the last rank, less nothing else: it is known
    before the search. When the largest gain any recapture could have is
    under `limit`, the loop breaks with the same answer whether or not a
    recapturer exists. Stockfish's `see_ge` has this order (the value test
    ahead of each attacker step, and its two exits before any lookup).
  - The hint (D.12.2, lead 2): `calculate_checkers` on makes that give no
    check.
  - D.12.1.2's two counts: exchange answers an earlier answer at the node
    settles, and noisy generations repeated at a node.
  - D.12.2.1: the king-legality test inside `see_recapturer`.
  - D.12.2.2: the derived-key work in `unmake_move`.
- **Interactions.** The counters observe and steer nothing. What each option
  would touch is the analysis's subject, not this record's.
- **Invariants.** The counting build reproduces the fingerprint, and each
  family of site counters sums to the counter the tree already has for it
  (the wire, below).
- **Falsifier.** For N1: a counter of unneeded searches after which the loop
  went on (`d120_see_unneeded_violations`). One such call refutes the
  claim that the search is unneeded, and N1 is dropped.

## Instrument

- **Patch.** `analysis/arm_patches/d120-rar-p63-counts.patch` (SHA-256
  `b7dc557e36af942711f5f0a2ec88831914930840b4ff21c1e63ceccecf2ff552`), 46
  counters behind the existing `diag` feature in six files; proved through
  a temporary index to apply to `f5430b3` and give the tree `4db6f8cd…`.
  It compiles with and without the feature (`cargo check`, no warning). A
  throwaway: it is never committed to the engine.
- **Binary.** `cargo xtask build --tier pext --nopgo --features diag` in a
  detached worktree of `f5430b3` with the patch, copied to
  `analysis/artifacts/d120-2026-11-30/` with its hash. Counts do not depend
  on PGO.
- **Workloads.** (1) `bench 13`, as PLAN names it, summed by
  `tools/diag/bench_counters.py`'s runner. (2) D.16.3.1's: E.0's 281 game
  positions, one process, one thread, Hash 128, `go nodes 150000`, the
  table carried, by D.16.3.1's `drive_nodes.py` unchanged. A bound pairs a
  share of D.16.3.1's samples with a share of calls on workload (2), the
  one the samples were taken on; `bench 13` is reported beside it.
- **The samples.** D.16.3.1's 42,055 instruction-pointer samples of the PGO
  pext build of `4ea670f` and that binary with its PDB, all archived. They
  are symbolised again with every inlined frame, and a sample inside a
  board function is charged by the frame of a named callee and that
  frame's line: the exchange test into its recapturer search (the square's
  attackers, the selection, the king's legality) and the rest; make and
  unmake into checkers, derived keys, Zobrist loads and the rest;
  generation by stage and its pins. `4ea670f` precedes D.8's split of
  `board/board.rs`; the tree is the same (3,694,298).
- **Scripts,** frozen with this registration, in
  `analysis/artifacts/d120-2026-11-30/`: `mkpatch.py` `26b72156…`,
  `run_counts.py` `03c2bad8…`, `split_profile.py` `2dbf1b92…`, `report.py`
  `1bcaf2e7…`.
- **Nothing is timed.** The host need not be idle.

## Wire

- `bench 13` on the counting build reads 3,694,298 and dumps 40 times a
  counter; the game positions dump 281 times.
- On both workloads: the makes by site are `board_make_plain_calls` less at
  most two a search; `board_make_with_check_calls` is 0; the exchange tests
  by site sum to the tests; every test ends one way (the gain exit, no
  recapturer, the limit, a king on the square); the noisy generations by
  site sum to `board_gen_staged_capture_calls`; the check-mask builds by
  site sum to `board_check_info_calls`.
- `d120_see_unneeded_violations` is 0 on both.
- Reported, not a wire: how many of the 281 searches equal D.16.3.1's drive
  in best move, depth and nodes. Fewer than 281 would mean the head's
  search differs from `4ea670f`'s on these positions, and each pairing of a
  count with the samples would say so.

## Exposure, stated

Seen before this registration: D.16.3.1's packet, its function totals and
its largest leaf lines (`rg_funcs.json`: `see_ge_impl` 6.25% of samples,
`make_move_inner` 3.15%, `unmake_move` 1.86%, `toggle_derived_keys` 1.23%,
`calculate_checkers` 1.04%, `compute_pinned` 1.02%, `check_info` 0.29%, and
leaf lines such as `board.rs:1499` 170 samples and `board.rs:1647` 286);
its probe totals on the game positions (`see_margin` asked 24.0M times,
`q_see` 7.1M, `pick_noisy` 36.1M, `probcut_gate` fired 3.9M times in 40.9M
nodes). Unexposed: every counter of the patch on either workload, and the
split of any function's samples by callee frame and call-site line.

## Decision (frozen)

The floor is D.12.0's: an option whose bound is under the pooled read's
resolution, about **0.4%** of search time, is listed and not proposed. A
bound is a share of the samples times a share of the calls on the game
positions.

1. **The hint (PLAN D.12.2, lead 2).** Its rule keeps the hint while the
   search already computes `gives_check` for nearly every move it makes.
   With no hinted make and no full `gives_check` in the search, the rule's
   premise does not hold and nothing is kept by it. A hint, or checkers
   derived from the move, is then one option among the others: its bound is
   `calculate_checkers`' share of the samples times the share of makes that
   give no check. It is proposed only if that bound is 0.4% or more **and**
   the analysis names how the full answer is had for less than the lookups
   it removes; otherwise it is listed.
2. **N1.** Void if a wire fails. Dropped if a violation is counted.
   Otherwise its bound is the recapturer search's share of the samples
   times the unneeded share of searches: under 0.4% it is listed; at 0.4%
   or more it becomes a new leaf with a card, `READY_FOR_IMPLEMENTATION`,
   behaviour-neutral, priced by PROCESS's pooled read.
3. **D.12.1.2** keeps its own stop rule, 0.5%: (1) the exchange test's share
   times the share of tests an earlier answer at the node settles; (2) the
   noisy generation's share times the share of noisy generations repeated
   at a node. Under 0.5% each, the leaf closes `NO_CHANGE` on the counts
   taken here; at 0.5% or more it stays, reshaped to these counters (no
   trace is needed for a count).
4. **D.12.2.1** is kept if the king-legality test's share of the samples,
   less the part N1 would already remove, is 0.4% or more; else dropped.
5. **D.12.2.2** is kept if unmake's derived-key work (its key toggles and
   Zobrist loads) is 0.4% of the samples or more; else dropped.
6. **D.12.1.1** (the replay, its verify mode, the stub control and the
   screen) is kept only if a kept option needs what the existing
   instruments do not give: exactness beyond the fingerprint, the board's
   tests and an old-against-new check in debug builds, or a price the
   pooled read cannot resolve. Otherwise it is dropped.
7. **The hold** on D.12.1 to D.12.4 (2026-11-23) lifts only on a board
   function that costs more than the donor's. Removable work inside a
   function that costs no more than the donor's does not lift it.

**Reported, not deciding:** every rate a node on `bench 13`; the check-mask
builds made again for quiet scoring; the table-move legality test's share;
the key hint's; the draw tests'.

## PRE-REGISTERED PREDICTION (frozen before exposure)

1. The wire passes, all 281 searches equal D.16.3.1's. 0.8.
2. No hinted make: certain from source. Makes after the direct-check test:
   85% to 97%. Makes that give check: 5% to 10%; of those, 3% to 12% where
   the test said not direct. 0.6 each.
3. Check-mask builds: 0.6 to 1.0 a node; quiet scoring's, 20% to 35% of
   them. 0.5.
4. Exchange tests: 1.1 to 1.6 a node on the game positions; the pickers 40%
   to 55%, the move loop's pruning test 30% to 45%, quiescence's 8% to
   15%. 0.5.
5. Tests leaving at the gain exit, before any lookup: 5% to 15%. 0.5.
6. **Unneeded recapturer searches: 20% to 50% of all searches. 0.6.** The
   recapturer search is 70% to 85% of the exchange test's samples (RAR-M36
   read 83% on the old kernel), so N1's bound is **0.9% to 2.7%**, and at
   0.4% or more with 0.8.
7. Tests asked again by a pruning test: 20% to 35% of all tests; settled by
   the picker's answer: 10% to 25% of all tests. 0.5. D.12.1.2's own frozen
   figures (2026-11-14, for the search before D.7) stand beside these:
   repeated 20% to 40%, settled 8% to 20%.
8. Noisy generations repeated at a node: 8% to 15% (D.12.1.2's: 3% to
   10%). 0.5.
9. The king-legality test: 30% to 50% of the exchange test's samples, 1.9%
   to 3.2% of all. 0.5. Candidates refused by it: under 2%. 0.7.
10. Unmake's derived-key work: 0.4% to 0.9% of the samples. 0.5.
11. `calculate_checkers` on makes that give no check: 0.9% to 1.0% of the
    samples (its 1.04% times 90% to 95%). 0.7.
12. Table-move legality tests: 0.35 to 0.50 a node, under 0.5% refused. 0.5.
13. **Outcome:** N1 becomes a leaf; D.12.1.2 (1) clears 0.5% and (2) does
    not; D.12.2.1 is kept; D.12.2.2 sits at the floor; the hint is listed.
    0.4 for the whole line.
14. **Most likely failure mode:** the exchange tests that matter are the
    move loop's on quiets at low depth, where the bar is close to zero, the
    moved piece is worth more than the limit, and the search is needed to
    find that nothing recaptures. N1's share then falls under 20%.
## Result: the read (2026-11-30)

Read by `report.py` (`1bcaf2e7…`), `run_counts.py` (`03c2bad8…`) and
`split_profile.py` (`2dbf1b92…`), unchanged since registration, on the
counting binary
`rarog-dev-20261130-m-f5430b3c-windows-x64-pext-nopgo-diag.exe` (SHA-256
`6c4170a4…ff94b`), built after the registration's commit (`9cfbf70`) from
a detached worktree of `f5430b3` whose tree with the patch is `4db6f8cd…`.
The first build, in the session's scratch directory, failed at the link
(`LNK1104`, a path too long, as it seems: the same tree linked at a short
one) and produced no binary; the worktree was made again at
`D:/code/rarog-d120` and built there. The packet is
`analysis/d120_board_interactions_2026-11-30.md`.

**Wire: passed, all 22 lines.** `bench 13` read 3,694,298 and dumped 40
times a counter; the game positions dumped 281 times. On both workloads
the site counters sum to the tree's own; no make was hinted;
`d120_see_unneeded_violations` is 0. **All 281 searches equal D.16.3.1's**
in best move, depth and nodes, so each count pairs with its samples.

| A node (a move made) | Game positions, 40,419,697 | `bench 13`, 3,694,298 |
|---|---:|---:|
| Makes: the move loop, quiescence, ProbCut | 81.8%, 13.1%, 5.1% | 80.9%, 15.3%, 3.8% |
| Makes after the search's direct-check test | 92.1% | 92.3% |
| Makes that give check | 10.9% | 13.4% |
| of them: the test said direct, said not, was not asked | 90.6%, 3.8%, 5.6% | 93.8%, 2.2%, 4.0% |
| `calculate_checkers` | 1.000 | 1.000 |
| Check-mask builds; quiet scoring's share of them | 0.736; 34.2% | 0.769; 34.5% |
| Exchange tests | 1.392 | 1.461 |
| by the pickers, the move loop's pruning, quiescence's | 49.1%, 38.4%, 12.5% | 48.7%, 38.0%, 13.3% |
| ending on the gain, no recapturer, the limit, a king | 11.2%, 58.7%, 17.2%, 12.9% | 9.8%, 62.5%, 15.9%, 11.8% |
| Recapturer searches a test | 1.226 | 1.286 |
| **of them unneeded** | **28.9%** (19,931,935 of 68,991,927) | **27.1%** (1,879,232 of 6,940,081) |
| Legality tests a search; candidates refused | 0.533; 2.28% | 0.528; 2.68% |
| Tests asked again by a pruning test; settled by the picker's answer | 20.5%; 5.4% | 21.0%; 6.2% |
| Noisy generations; repeated at the node | 0.562; 9.5% | 0.590; 10.0% |
| Quiet generations | 0.257 | 0.276 |
| Moves handed over (a key hint each); made | 1.463; 68.4% | 1.505; 66.5% |
| Table-move legality tests; refused | 0.224; 186 of 9,036,859 | 0.196; 2 of 723,514 |

D.16.3.1's 42,055 samples inside the board, by callee frame and line: the
exchange test 6.37% (its recapturer search 4.66%: the square's attackers
2.26%, the king-legality test 1.33%, the selection 0.65%); make 4.79%
(`calculate_checkers` 1.04%, derived keys 0.57%); unmake 2.53% (derived
keys 0.66%, their Zobrist loads 0.11%); generation 6.40% (quiet moves
2.69%, noisy moves 2.60%, pins 1.02%); threat maps 2.11%; the key hint
1.94%; table-move legality 1.01%; draw tests 0.72%; `check_info` 0.29%.

**Bounds, by the frozen rules:**

| Rule | Bound | Outcome |
|---|---:|---|
| 1. The hint | 0.92% (1.04% × 89.1%) | The rule's premise does not hold: no hinted make, no full answer in the search. At 0.4% or more, but no form is named that has the full answer for less than the four lookups it removes: **listed** |
| 2. N1 | **1.35%** (4.66% × 28.9%) | No violation, wire passed, at 0.4% or more: **a new leaf, D.12.5, `READY_FOR_IMPLEMENTATION`** |
| 3. D.12.1.2 | (1) 0.34% (6.37% × 5.4%); (2) 0.34% (3.62% × 9.5%) | Both under 0.5%: **`NO_CHANGE`** |
| 4. D.12.2.1 | 1.33%; 0.94% less what N1 removes | At 0.4% or more: **kept** |
| 5. D.12.2.2 | 0.78% | At 0.4% or more: **kept** |
| 6. D.12.1.1 | — | No kept option needs a trace: **dropped** |
| 7. The hold | — | No board function above the donor's: **stays** |

Reported, not deciding: the check masks built again for quiet scoring
bound 0.10%; 31.6% of key hints are for moves pruned before the make
(0.61% of the samples). Read after the counts, exploratory
(`explore_lines.py`): the unpinned capture generator's pawn loop is about
0.33% of the samples; the history push and pop lines are 0.65% and 0.41%.
Found in source while reading, not a count: `minor_key()` has no reader in
the engine since PR #20 (`94d7f72`).

## PREDICTION CALIBRATION (appended after exposure)

The prediction above is not rewritten.

| # | Predicted | Observed (game positions) | |
|---|---|---|---|
| 1 | The wire passes, 281 searches equal | Passed; 281 of 281 | hit |
| 2 | Makes after the test 85% to 97%; checks 5% to 10% of makes; not direct 3% to 12% of checks | 92.1%; **10.9%** (13.4% on the bench); 3.8% | the check rate missed high |
| 3 | Check-mask builds 0.6 to 1.0 a node; quiet scoring's 20% to 35% | 0.736; 34.2% | hit |
| 4 | Exchange tests 1.1 to 1.6 a node; pickers 40% to 55%, loop 30% to 45%, quiescence 8% to 15% | 1.392; 49.1%, 38.4%, 12.5% | hit |
| 5 | The gain exit 5% to 15% | 11.2% | hit |
| 6 | Unneeded searches 20% to 50%; the search 70% to 85% of the test's samples; N1's bound 0.9% to 2.7% | 28.9%; 73%; 1.35% | hit |
| 7 | Asked again 20% to 35%; settled 10% to 25% of all tests | 20.5%; **5.4%** | settled missed low, by half |
| 8 | Noisy generations repeated 8% to 15% | 9.5% | hit |
| 9 | The legality test 30% to 50% of the test's samples, 1.9% to 3.2% of all; refused under 2% | **21%, 1.33%; 2.28%** | missed low on the share, high on refusals |
| 10 | Unmake's derived keys 0.4% to 0.9% | 0.78% | hit |
| 11 | Checkers on makes without check 0.9% to 1.0% | 0.92% | hit |
| 12 | Table-move tests 0.35 to 0.50 a node; under 0.5% refused | **0.224**; 0.002% | the rate missed low |
| 13 | N1 a leaf; D.12.1.2 (1) clears and (2) does not; D.12.2.1 kept; D.12.2.2 at the floor; the hint listed | N1 a leaf; neither count clears; both kept; the hint listed | missed on D.12.1.2 (1) |

Eight of thirteen hit in full, three in part, two missed.

- **Sign and magnitude.** The quantity the census turned on, N1's share,
  landed inside its band and near its low end, as the named failure mode
  said it might: 35.4% of tests end in a search that could be skipped,
  and the rest need theirs.
- **Which assumption failed, item 7.** I took the picker's yes to settle
  the later, lower bar. It is the other way round: the picker's bar falls
  with a move's score, so for the good captures it sits below the pruning
  bar, and a yes at a lower bar says nothing about a higher one. A miss in
  mechanism, not in instrument. D.12.1.2's own 8% to 20% missed the same
  way.
- **Item 9.** I scaled the legality test from RAR-M36's old-search split.
  On this kernel 48% of searches find no attacker and never reach the
  test, because quiets now go through the exchange. A miss in magnitude
  from an interaction: the test's population changed with the form.
- **Item 12.** I counted a table move at most nodes; razoring, reverse
  futility and the table cut end many nodes before a move is wanted, and
  quiescence validates none.
- **Confidence.** The 0.5 and 0.6 items hit about that often; no item
  given 0.8 or more missed.

## Conditional lesson

On this kernel the exchange test's cost is its recapturer search, and
three in ten of those searches are for a capture whose value is already
known to be too small to matter. Counting at the call sites gave in an
hour what D.12.1.1's trace was designed to give; a trace is for order, not
for rates.

## Retry trigger

An exchange-answer cache a node, or ProbCut's noisy moves handed to the
move loop: only after a change to the picker's bar, to the pruning bars or
to ProbCut's gate that raises the settled share (5.4%) or the repeated
share (9.5%). A hinted make, or checkers derived from the move: only when
a rule in the search needs the full `gives_check` for its own use. The
replay: a board rewrite, or F.1's board events needing an exact check in
search order. In `docs/EXPERIMENTS.md`, section 9.

## Artifacts

`analysis/artifacts/d120-2026-11-30/` (ignored): the binary and
`SHA256SUMS.txt`, the four frozen scripts and `explore_lines.py`,
`counts_bench13.json`, `counts_games.json`, `drive_games.jsonl`,
`split.json`, `report.txt`, `explore_lines.txt`, `run_counts.log`,
`split.log`. Tracked: `analysis/arm_patches/d120-rar-p63-counts.patch`;
the registration is `9cfbf70`.
