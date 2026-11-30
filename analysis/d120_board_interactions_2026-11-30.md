# D.12.0: Rarog's board inside the compact kernel — interaction map, ranked options, decisions (2026-11-30)

The packet PLAN D.12.0 asks for. Research only: no engine source changed,
nothing was timed, no games. It starts from Rarog's source at `d12`
(`f5430b3`, engine source of `master` at `7b9e9d8`, `bench 13`
3,694,298 / EBF 2.324) and Rarog's records, and reads the import
(`analysis/basilisk_board_handoff_2026-11-14.md`) last. The counts are
RAR-P63's, registered before its counting build
(`docs/experiments/RAR-P63.md`). The evidence layer is call counts and
shares of CPU samples: a bound here is a ceiling on a share of search time,
not an NPS read and not Elo.

## Result

- **D.12's text describes a search that no longer exists.** It was written
  for the search before D.7. The compact kernel hints no make, computes
  only *direct* check, asks every exchange question through one form, and
  reads no minor-piece key. Lead 2's precondition is not re-established: it
  is gone.
- **The board is not the right target.** It is level with Stockfish 16's
  (88.2 against 88.0 ns a node, D.16.3.1) while the search side is 76.7 ns
  dearer. Nothing here changes that.
- **One option clears the floor and is new: D.12.5.** The exchange test
  looks for a recapturer in 28.9% of its searches when the answer is
  already fixed. Hoisting one comparison removes those searches exactly; the
  ceiling is 1.35% of search time. It is `READY_FOR_IMPLEMENTATION`.
- **Of the four imported leaves:** D.12.1.1 (the replay) is dropped,
  D.12.1.2 (the two counts) closes `NO_CHANGE` on the counts taken here,
  D.12.2.1 and D.12.2.2 are kept and reshaped, with no replay under them.
  The hold on D.12.1 to D.12.4 stays: no board function costs more than the
  donor's.
- **A finding outside the list:** the minor-piece key is kept on every make
  and unmake and nothing in the engine has read it since PR #20
  (`94d7f72`).

## Instruments

1. **Source,** read at `f5430b3`: `src/board/` and the kernel
   (`src/search/compact/`, `movepick.rs`, `correction.rs`, `stack.rs`).
2. **D.16.3.1's samples** (42,055, the PGO pext build of `4ea670f` on E.0's
   281 game positions at 150,000 nodes; 412.7 ns a node), symbolised again
   with every inlined frame and charged inside each board function by its
   callee frames and their lines (`split_profile.py`). D.16.3.1 could name
   the function; this names the statement.
3. **RAR-P63's counting build:** 46 counters behind `diag` at the kernel's
   board call sites, a patch on `f5430b3`
   (`analysis/arm_patches/d120-rar-p63-counts.patch`), run on `bench 13`
   and on the samples' own workload. All 22 wires passed; `bench 13` read
   3,694,298; all 281 game searches equal D.16.3.1's in best move, depth
   and nodes, so a count pairs with the samples one to one.

A time a call below is derived: a share of the samples times 412.7 ns,
over the calls a node on the game positions. It is not measured as such.

## The kernel's board calls a node

A node is a move made. Game positions (40,419,697 nodes), `bench 13`
beside.

| Call | A node, games | `bench 13` | Share of samples | Derived cost |
|---|---:|---:|---:|---:|
| make (plain; none hinted) | 1.000 | 1.000 | 3.75% | 15.5 ns |
| `calculate_checkers`, inside every make | 1.000 | 1.000 | 1.04% | 4.3 ns |
| unmake | 1.000 | 1.000 | 2.53% | 10.4 ns |
| exchange test | 1.392 | 1.461 | 6.37% | 18.9 ns |
| its recapturer searches | 1.707 | 1.879 | 4.66% | 11.3 ns |
| its king-legality tests | 0.910 | 0.993 | 1.33% | 6.0 ns |
| noisy generation, with its pins | 0.562 | 0.590 | 3.62% | 26.6 ns for 1.59 moves |
| quiet generation | 0.257 | 0.276 | 2.69% | 43 ns for 19.8 moves |
| check-mask build (`check_info`) | 0.736 | 0.769 | 0.29% | 1.6 ns |
| table-move legality test | 0.224 | 0.196 | 1.01% | 18.6 ns |
| key hint for the prefetch | 1.463 | 1.505 | 1.94% | 5.5 ns |
| threat maps | not counted | | 2.11% | |
| draw and repetition tests | not counted | | 0.72% | |
| null move | 0.021 | 0.020 | under 0.05% | |

Together 26.2% of the samples: D.16.3.1's board block (21.4%) with the
threat maps, the key hint and the draw tests it charged to the search and
the table.

**Makes by site:** the move loop 81.8%, quiescence 13.1%, ProbCut 5.1%.

**Inside make and unmake** (shares of all samples): make's body 2.28%
(the history push line alone 0.65%), its piece boards and mailbox 0.75%,
derived keys 0.57%, Zobrist loads 0.15%, checkers 1.04%; unmake's body
1.07% (the history pop line 0.41%), piece boards and mailbox 0.68%,
derived keys 0.66%, Zobrist loads 0.11%.

**Inside the exchange test:** the recapturer search is 73% of it: the
square's attackers 2.26%, the king-legality test 1.33%, the selection
0.65%, the loop's own test 0.40%; the rest of the function 1.71%.

## The interaction map

### The exchange test

- **Producer.** `see_ge_exchange_with_values` (`see_ge_impl`, the quiet
  played through the exchange) with the kernel's own exchange values
  (`exchange_values()`, tunable seeds), not `PRODUCTION_SEE_VALUES`.
  `see_ge` and `see` have no caller in the search.
- **Consumers, and what each does with an answer** (shares of the 56.3M
  tests on game positions):
  - the picker's good-noisy split, 49.1% (the move loop 24.5%, quiescence
    16.9%, ProbCut 7.7%): a yes hands the move over now and raises the
    count of good moves, which sets the next move's bar; a no sends it to
    the bad-noisy list in the order it failed. The bar is
    `-score / divisor + offset`, or 1 past the first few good moves under
    a quiet table move; in ProbCut it is one fixed bar.
  - the move loop's exchange pruning, 38.4% (quiets 30.4%, noisy 8.0%):
    out of check, after late-move, futility, bad-noisy and history
    pruning; a no skips the move.
  - quiescence's exchange pruning, 12.5%: only with an evaluation, so out
    of check.
- **Shared signals.** The picker's answer decides the stage, and the stage
  feeds bad-noisy futility (`bad_stage`), which ends the move loop. So an
  answer that moved would move the order, the count of good moves, the
  pruned sets and the tree. A change that keeps every answer is neutral by
  construction.
- **How a test ends:** before any lookup, on the gain alone, 11.2%; no
  recapturer found 58.7%; the limit 17.2%; a king on the square (king
  moves, and exchanges a king ends) 12.9%.
- **Asked twice.** 20.5% of tests ask about a noisy move the picker asked
  about at the same node, with another bar. The picker's answer settles
  5.4% of all tests (the move loop's 18% of its repeats, quiescence's
  31%): the picker's bar is usually the lower one, so its yes says little
  about the higher bar. ProbCut's asks at nodes whose move loop then asks
  again are 3.4% of tests.
- **The king-legality test** runs 0.533 times a search (48% of searches
  find no attacker) and refuses 2.28% of candidates: rare, never absent.

### Check information

- **The checkers** (`Board.checkers`) are computed by every make
  (`calculate_checkers`, four lookups). Readers: the node's `in_check`,
  evasion generation's check mask, castling, the rule-50 mate test, the
  continuation context, the noisy ordering's evasion term, the null
  move's precondition.
- **The check masks** (`CheckInfo`, direct-check squares by piece) are
  built lazily: by the move loop at its first move (49.8% of builds), by
  quiescence's loop (16.0%), and again by quiet scoring (34.2%), which is
  handed `&mut None` and so never shares the loop's. C.12's shared masks
  (+0.17% then) did not survive the rebuild.
- **Readers of the direct-check answer:** late-move, futility and
  bad-noisy pruning, quiescence's move limit, and the quiet ordering's
  check term. LMR's input is hard-wired false. Nothing in the search calls
  the full `gives_check`, and nothing calls `make_move_with_check`.
- **What "direct" misses:** a promotion (tested on the pawn's squares), a
  castling rook, en passant and every discovered check. 10.9% of makes
  give check (13.4% on `bench 13`); the test had said direct for 90.6% of
  them, not direct for 3.8%, and was not asked for 5.6% (ProbCut's makes,
  and quiescence's once every evasion so far loses).
- **So lead 2's precondition** ("the search already computes
  `gives_check` for nearly every move it makes") reads: the full answer
  for none, the direct part for 92.1% of makes.

### Threats and pins

- **Threat maps** are built once a full-width node, after the table cut,
  and once a quiescence node, after the stand pat. Readers: both
  generators' king moves, the quiet and noisy histories' index, quiet
  scoring's escape, threatened and offence terms, reverse futility's
  `unthreatened`, and the child, which reads its parent's for the prior
  move's update. D.16.3.1's item 5 stands: nearly every node needs them.
- **The pinned set** is computed inside noisy generation and handed to
  quiet generation at the same node (RAR-M34's one real sharing, still
  active). ProbCut's picker and the move loop's each compute it. The
  table-move legality test does not use it.

### Generation and its order

- **Noisy generation** runs 0.562 times a node (the move loop 51.2%,
  quiescence 31.4%, ProbCut 17.3%) for 1.59 moves, 17.8% of them in check.
  9.5% repeat at the node: ProbCut's picker first, then the move loop's.
  The table move is handed over before anything is generated, so the lazy
  form RAR-S120 priced is the kernel's own.
- **Quiet generation** runs 0.257 times a node for 19.8 moves, each then
  scored from six tables (D.16.3.1's P1, 9.73 ns a quiet): the generator
  is a fifth of what its moves cost.
- **Order as an input.** The selection takes the highest score and
  resolves a tie to the earliest entry, and its swap moves the displaced
  entry. So generation order reaches the tree through ties, through the
  order of the searched-move lists the maluses walk, and through the root
  list. A generator change that keeps the order is neutral; one that
  reorders is a playing change and is gated as one.

### Keys

- **The main key:** the table's probe and store, the repetition history
  (each undo record's key), the cycle test, and the prefetch: a predicted
  key when a move is handed over (1.463 a node, 31.6% of them for moves
  pruned before the make) and the exact key after the make.
- **The pawn key:** the pawn cache, the king-shelter cache, the pawn
  history's row (ordering and updates), the correction's pawn slot.
- **The two non-pawn keys:** the correction's two slots.
- **The minor-piece key: no reader.** Only the board's consistency check
  and its tests read it. The search's reader left with PR #20
  (`94d7f72`). Every piece change still toggles it.

### The undo record and the stacks

- `UnmakeInfo` is 24 bytes (captured piece, castling, en-passant square,
  both clocks, plies from the null move, the key, the checkers), pushed on
  a `Vec` reserved to the ply cap before the search (RAR-M38). Readers:
  unmake; the repetition tests, which read keys back through the window of
  the two clocks; the cycle test.
- Unmake restores every scalar and the main key from the record, and
  recomputes the four derived keys through the piece helpers.
- **For F.1:** the search's own stack already holds the ply's whole delta.
  `compact_push_move` writes the move, the piece that moves and the piece
  captured before every make, at all three sites; the promotion piece, the
  castling rook and the en-passant square follow from the move's flags. A
  lazy accumulator can walk those frames back to its last computed ply
  with no record added to make. This is Basilisk's §7 design and close to
  Triumviratus's TB-10, already in place; F.0 fixes the contract.

### Legality and draws

- **The table move** is tested by `legal_move` (pseudo-legality, then the
  king's safety by an attack test on the changed occupancy) at 0.224 of
  nodes. It refused 186 of 9,036,859 moves on the game positions, 2 of
  723,514 on the bench.
- **Draw tests** (`upcoming_repetition`, `is_draw_at`) run at every node
  entry.

## The options, ranked

The bound is a share of the samples times a share of the calls on the game
positions. D.12.0's floor is 0.4% of search time.

| # | Option | Bound | Rarog's records, and the donors' forms | Decision |
|---|---|---:|---|---|
| 1 | **The exchange test asks its limit before it looks for a recapturer** | **1.35%** (4.66% × 28.9%) | New. 19.9M of 69.0M searches, no violation on either workload. Stockfish's `see_ge` has this order (`sf_16`, `68e1e9b`, `src/position.cpp`: two value exits before any lookup, and the value test right after each attacker is chosen). Not C.12's threat-based exits (a lookup and a branch a call: −0.86%, −0.58%, −1.54%) | **D.12.5, proposed** |
| 2 | The king-legality test from aligned sliders (D.12.2.1) | 1.33%; 0.94% after 1 | RAR-M35 named this test as the target; C.12's superset pre-test +0.08%. Basilisk +1.56% non-PGO for a pin-only contract Rarog's is not | Kept, reshaped, held |
| 3 | A hinted make, or checkers derived from the move | 0.92% (1.04% × 89.1%) | The kernel computes no full answer. Basilisk: a hint no gain, checkers from the move −0.74%, two check pre-tests −0.21% and −0.32% (imported priors). C.12: a pre-test is a branch | Listed |
| 4 | Unmake restores the derived keys from its record (D.12.2.2) | 0.78% | TB-5's 64-byte copy −0.61%; Basilisk +1.86% for discarded work Rarog does not do; RAR-M39's footprint guard | Kept, reshaped, held |
| 5 | The key hint only for moves that reach the make | 0.61% (1.94% × 31.6%) | C.12: the pick-time prefetch is the one prefetch that pays, and a later one shortens its lead. Search side | Listed |
| 6 | A cheaper table-move legality test | 1.01% whole | C.12's shortcut −0.4%; its pinned-set form unbuilt (+0.3% expected). No form named that removes the work | Listed |
| 7 | The minor-piece key removed | at most 0.41% (a third of the 1.23% of key toggles) | Unread since PR #20 | A simplification, put to the maintainer |
| 8 | Exchange answers kept a node (D.12.1.2, count 1) | 0.34% (6.37% × 5.4%) | C.12's one full SEE a move −0.24% | `NO_CHANGE` |
| 9 | ProbCut's noisy moves handed to the move loop (D.12.1.2, count 2) | 0.34% (3.62% × 9.5%) | The scores could not be reused: ProbCut's searches move the noisy history between the two | `NO_CHANGE` |
| 10 | The unpinned capture generator visiting only the pawns that capture | about 0.33% (its pawn loop's lines, read after the counts) | — | Listed |
| 11 | The check masks shared with quiet scoring | 0.10% (0.29% × 34.2%) | C.12's candidate C on the old search: a first screen −1.6%, the eight-build read +0.17%, kept then | Listed; rides any picker change |
| 12 | The undo stack as a fixed array | the push and pop lines are 1.06%, mostly the stores | RAR-M38 keeps the `Vec`: a clamped array drops repetition evidence | Listed |
| — | Colour as a type parameter; pins from snipers; pseudo-legal generation with late legality; an unchecked push | | RAR-M44(c) −0.55%; RAR-M31 and C.12 −0.66%; RAR-M39; RAR-M44(c) −9.6% on the bench | Read and not kept; no trigger fired |
| — | Check information stored at make; lazy threat maps; the attackers kept across an exchange | | D.16.3.1 (make with check information 31.4 against 32.9 ns, and its item 5); RAR-M34; RAR-M35; C.12 −0.31% | Closed by their records |
| — | Captures generated after the table move | | RAR-S120 | The kernel's picker already does it |

### Reading the list

**Generation** was D.12.0's named gap (the largest board share, 29% behind
Basilisk on a microbenchmark of `611307e`). On the kernel it is 6.4% of the
samples; with the legality test, 30.6 ns a node against Stockfish 16's
27.9, inside the cross-build uncertainty (D.16.3.1). The forms Basilisk's
generator has that Rarog's lacks were read in Rarog and not kept: the
colour as a type parameter (RAR-M44(c), −0.55%, a 12.7% gain on the bench
turned into a loss in search) and pins from snipers (RAR-M31 withdrawn
with no whole-search gain shown; C.12's −0.66% on a two-build screen).
Its bulk pawn shifts are Rarog's too, except in the unpinned capture
path, which is option 10 and under the floor. Nothing is proposed. The quiet
stage's cost is the scoring of its 19.8 moves, which is D.16.3's ground.

**The check queries** are no longer "about three `gives_check` calls a
node": the kernel makes a membership test a handed move against masks that
cost 0.29% of the samples.

**The hint (option 3)** is listed and not proposed. Its 0.92% is what
`calculate_checkers` costs on makes that give no check. To skip it, make
must be told "no check", and the search knows only "no direct check". The
missing part is the discovered check, the promotion, the castling rook and
en passant: 3.8% of checks, but a test of every move. The cheapest exact
test is a line lookup and a branch a make, in place of four lookups that do
not branch. That is the form Basilisk measured at −0.74%, and the pattern
C.12 measured three times. No Rarog evidence says it costs less than it
removes. **What would change this:** a rule in the search that needs the
full answer for its own use, which would pay for it as the old search did.

## Decisions on the four leaves

By RAR-P63's frozen rules.

| Leaf | Decision | Reason |
|---|---|---|
| D.12.1.1 Search replay, verify mode, stub control, engine screen | **Dropped** (`NO_CHANGE`) | No kept option needs a trace. Each is exact by the fingerprint, the board's tests and an old-against-new check in debug builds, and each bound is above what the pooled read resolves. Retry: a board rewrite (D.12.3 reopening), or F.1's board events needing an exact check in search order |
| D.12.1.2 Two counts | **Closed `NO_CHANGE`**, counted here without a trace | Settled exchange answers bound 0.34%, repeated noisy generations 0.34%; its stop rule is 0.5%. Retry: a change to the picker's bar, to the pruning bars, or to ProbCut's gate that raises either share |
| D.12.2.1 King legality from aligned sliders | **Kept, reshaped**; still held | 1.33% of the samples, 0.94% after D.12.5. Runs after D.12.5, on a fresh count; its exactness by the debug check on every call, its screen `board_v2`'s exchange column, no replay |
| D.12.2.2 Unmake restoring the derived keys | **Kept, reshaped**; still held | 0.78% of the samples. No replay: `tests/board_differential.rs` and a debug check carry it; the minor-piece key's fate decides whether the record grows by 32 bytes or 24 |

**The hold** on D.12.1 to D.12.4 stays. D.12.0 found removable work inside
a function that costs no more than the donor's (exchange with its attacker
query, 26.3 against 27.1 ns), not a function that costs more.

## D.12.5: the exchange test asks its limit before it looks for a recapturer

`READY_FOR_IMPLEMENTATION`, `I1`. Behaviour-neutral: every answer is the
same, so the fingerprint must hold.

- **Mechanism.** `see_ge_impl`'s loop finds the recapturer (the square's
  attackers, the least valuable one, its king's legality) and then tests
  `capture_gain < limit`, which ends the exchange with the answer
  unchanged. Not finding a recapturer ends it the same way. The gain is
  `value(occupant) + value(promoted) − value(piece)`: the piece standing
  on the square, plus a promotion's gain when a pawn recaptures on the last
  rank. So before the search it is at most `value(occupant)` off the last
  ranks and `value(occupant) + value(queen) − value(pawn)` on them. When
  that is under `limit`, both outcomes of the search end the loop with the
  same answer, and the search is skipped. One comparison moves ahead of
  the search; nothing is looked up.
- **Evidence it is active here.** 19,931,935 of 68,991,927 recapturer
  searches on the game positions (28.9%), 1,879,232 of 6,940,081 on
  `bench 13` (27.1%); 35.4% of exchange tests end in one.
- **Evidence it is exact.** The argument holds for any exchange values.
  RAR-P63's counter of unneeded searches after which the loop went on read
  0 on both workloads.
- **Interactions.** The picker's split, both pruning tests and ProbCut's
  bar get the same answers. The full `see`, which the search does not
  call, is untouched. The king-legality tests inside the skipped searches
  go with them, which is why D.12.2.1 is counted again afterwards.
- **Invariants.** A debug assertion that runs the skipped search and
  requires it to end the loop; `tests/see_contract.rs` (the external
  fixtures and the threshold walks), `tests/see_pins.rs` and the board's
  exchange tests; `bench 13` 3,694,298 on the PEXT and the magic backend;
  no new `unsafe` site; no allocation.
- **Size, frozen here.** Ceiling 1.35% of search time, which assumes a
  skipped search costs what an average one does. Prediction: pooled-PGO
  NPS **+0.3% to +1.2%**; a chance of no gain shown, 0.25 (the comparison
  is a new branch taken 29% of the time).
- **Falsifier and stop rule.** First `benches/board_v2.rs`'s exchange
  column, three alternating rounds as RAR-M35's stage 1: a loss in all
  three stops it with no pooled read. Then PROCESS's two-step pooled read,
  the maintainer's, on an idle host: an interval that does not exclude
  zero reverts it.
- **Retries nothing.** It adds no lookup (C.12's threat exits), carries no
  attacker set (RAR-M35, C.12) and keeps the legality test (D.12.2.1).

## What a replay would have to record on this kernel

D.12.1.1 is dropped, so this is for whoever reopens it. The leaf's list
names calls the kernel does not make (a hinted make, `see_ge`,
`see_ge_quiet_aware`, `gives_check_with`). The kernel's board operations,
in order, are: `make_move` and `unmake_move`, the null pair;
`generate_legal_noisy_staged_into` with its threats and the pinned set it
returns, `generate_legal_quiets_staged_into` with that set, and the rare
full generation; `see_ge_exchange_with_values` with its bar and exchange
values; `check_info`; `threats`; `legal_move` on the table move;
`key_after_hint`; `upcoming_repetition` and `is_draw_at`. For the options
kept, verify needs each exchange answer and, after each make and unmake,
the main key, the derived keys and the checkers.

## Where this contradicts PLAN's D.12 text

Corrected in PLAN in the commit that records this packet.

1. *Lead 2, "the main search computes `gives_check` for every move it
   makes ... and hands it to `make_move_with_check`"* (source at
   `a43443e`). The kernel hands nothing: every make is plain.
2. *Lead 5 and D.12.1, the fast `gives_check_with`.* It does not exist;
   the search's form is a membership test against `check_info`'s masks.
3. *D.12.0, "about three `gives_check` calls a node".* None.
4. *D.12.1.2, `see_ge` and `see_ge_quiet_aware` apart, quiescence asking
   three times about one capture.* One form; twice at most.
5. *D.12's opening shares* (generation 9.6%, SEE 7.1%, make/unmake 4.9%,
   C.12's profile of the old search). On the kernel: generation 6.4%, the
   exchange test 6.4%, make and unmake 7.3% with the checkers.
6. *D.12.2.1's size, "about 0.6% of search time".* The test is 1.33% of
   the samples.

## Unknowns

- What an unneeded search costs against an average one. The bound for
  D.12.5 assumes they are equal.
- The threat maps' and the draw tests' calls a node: not counted.
- The shares on `bench 13`: the samples are the game positions' only.
- How the PGO build's shares at `4ea670f` sit against a build of the head.
  The tree is the same and D.8 moved the board's code without changing it,
  but no profile of the head was taken.
- Whether the minor-piece key is kept for a later reader: the maintainer's
  to say.

## Measured and inferred

Measured here: every count in RAR-P63 on both workloads, with its wires;
the split of D.16.3.1's samples by statement. Read in source: the map.
Taken from D.16.3.1: the samples, the ns a node, the comparison with
Stockfish 16. Inferred: every bound (a share times a share), every time a
call, D.12.5's prediction. The pawn-loop figure in option 10 was read after
the counts and is exploratory.

## Artifacts

`analysis/artifacts/d120-2026-11-30/` (ignored): the counting binary
`rarog-dev-20261130-m-f5430b3c-windows-x64-pext-nopgo-diag.exe` with
`SHA256SUMS.txt`; `mkpatch.py`, `run_counts.py`, `split_profile.py`,
`report.py` (frozen with RAR-P63) and `explore_lines.py` (written after);
`counts_bench13.json`, `counts_games.json`, `drive_games.jsonl`,
`split.json`, `report.txt`, `explore_lines.txt`, the logs. The patch is
tracked: `analysis/arm_patches/d120-rar-p63-counts.patch`.
