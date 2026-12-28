# F.3.1 — Fast inference on x64: the packet

Written 2026-12-28 at F.2's code, from F.0's card
(`analysis/f0_network_card_2026-12-27.md`, sections 3.3, 6.1 and 7) and the
code F.1 and F.2 left. Zero games. It fixes what F.3.1 builds, how it is
proved, what is timed, for which use, and what the timings are predicted to
be. It also registers the two reads that close F.2 (A and B below), so it
is committed before their pools are built. The NEON tier is F.3.2 and is
not here.

**Attacked before it was frozen.** An independent reviewer read a draft
against the source, the rules and the ledger
(`local/analysis/artifacts/f31-packet-2026-12-28/review-1.md`: one finding
that broke the step, eight serious, eleven minor). The runtime design held:
the exact arithmetic, the wrapping update, the lazy walk with one king
square, the cache's four entries. The measurement plan did not, and this is
the text after it. The largest changes: the stage with vectorisation
switched off is gone (stage 2 is already vectorised, so that arm read two
changes at once and its prediction had the wrong sign); the reads on one
network are reads of one tree and are held to it; the speed predictions
are derived again from the ledger's 0.45 to 0.49 evaluations a node; the
kernels' shapes are fixed and a standing check guards them; a command in
the engine proves the kernels in the binary that ships; the classical tree
is counted and timed with the network's work beside it; each input of
PLAN's F.3 is adopted or left out with its reason.

**Two amendments of F.0's card.** Section 6.1 has the fast path chosen by
the file's 32-bit worst cases; here it is chosen by the width of the
output weights (2.4). Section 7 names stage 3 "in scalar code"; here stage
3 is the update by the move with F.2's output, and stage 4 adds the fast
output (5). The card's "how many nodes never ask for an evaluation is not
measured" (3.1, 10) was wrong: RAR-P69, RAR-P75 and RAR-P81 read 0.483,
0.489 and 0.451 evaluations a node.

## 1. What is built

The network's hidden layer is brought up to date by the move, through the
stack F.1 built, and the output is summed in code the compiler turns into
vector instructions. F.2's evaluation from nothing stays, unchanged, as the
reference every kernel is held to and as the path for a file the fast code
cannot take.

## 2. The design

### 2.1 State

A perspective's state is one accumulator: `WIDTH` values of `i16`, aligned
to 64 bytes. The stack keeps two for each of its 256 entries, about 1 MB a
thread at 1,024 wide (computed), allocated with the worker and first
touched on its thread. The entries' moves and flags stay in their compact
array; a push writes a few bytes and touches no accumulator. Without a
network nothing is rebuilt at a search's start and no accumulator is
read.

### 2.2 The update

One pass writes the new accumulator from the one below it and the rows of
the men that changed. Three shapes, each its own function over fixed-size
arrays, each a plain loop over the neurons: one row added and one taken
away (a quiet move, a promotion); one added and two taken away (a
capture); two and two (castling). No shape loops over a list of rows
inside the neuron loop: that form compiles to scalar code (the reviewer
timed it at 30 times the fused form).

The adds wrap. A committed entry never holds more than 32 men's rows (a
position is held to 16 men a side at setup and no move adds one), so the
loader's bound holds for every committed sum; a pass that adds before it
takes away passes 33 for a moment, and arithmetic modulo 2^16 is exact
whenever the committed sum fits.

The update is given where the perspective's own king stands at the top
(F.1's `View`). The walk stops at any crossing of the centre by that king,
so the king's half of the board is the same from the walk's base to its
top, and the input index reads nothing else of the king. This holds
because the layer's `forces_rebuild` reads castling's own king squares,
which a test holds.

### 2.3 The refresh

A rebuild goes through a cache of four entries a thread: for each
perspective, the king on files a to d and on files e to h. An entry holds
an accumulator and the placement it stands for, as twelve bitboards. A
rebuild counts the men by which the entry and the board differ. If they
are fewer than the men on the board, it applies their rows to the entry,
one whole row at a time; otherwise it starts from the biases and adds the
board's men. It then copies the entry to the stack's top. That copy of
2 KB is deliberate: the entry must outlive the stack's entry, and the
counts of section 5 say how often it is paid.

The cache is the thread's, starts as the biases with no men, and is
emptied when a network is loaded; a new game leaves it, since it depends
on the network alone. The root's rebuild at the start of a search goes
through it.

The trait's `rebuild` therefore changes state of its own, so it takes the
layer by `&mut`; the weights stay the shared object.

### 2.4 The output

For the side to move's accumulator and then the other side's:
`v = clamp(x, 0, 255)`, the product `v * w` in 16 bits, then that product
times `v` in 32 bits, summed. The neurons are taken in blocks of at most
256; a block's sum is 32 bits, the blocks are added in `i64`, and all that
follows is F.2's code: the division by 255, the bias, the product with K,
the last division, the clamp into the evaluation's range.

It is exact for every file whose output weights all lie within -127 to
127, at any width:

- the 16-bit product is at most 255 x 127 = 32,385;
- a block's true sum, and every part of it in any order, is at most
  256 x 255 x 255 x 127 = 2,114,092,800, inside 32 bits, so the compiler
  may order a block's adds as it likes.

The loader checks the weights once and the network carries the answer.
The trainer clips output weights to 1.98, which is 126.72 at the file's
scale, so a trained network passes; a file with a wider weight takes
F.2's path. Of the four fixtures two are narrow (`3e91457d6d2f.net`, the
trainer's `f63886da4092.net`) and two are wide (`caa8ac6e5ef7.net`,
`c387ed66c3d3.net`). The reference's 32-bit verdict stays a fact the loader
and the vectors state; nothing dispatches on it.

The block is written as a plain `zip` of the two arrays' chunks with a
32-bit sum. Lanes kept by hand compile to the same two instructions six
times slower (the reviewer's timing); the shape is not to be "improved".

### 2.5 No `unsafe`; the tiers are the builds

Rarog's x64 tiers (`base`, `sse42`, `avx2`, `pext`) are each compiled
whole for their CPU, so code the compiler vectorises uses each tier's
instructions with no dispatch and no intrinsic. The `unsafe` floor stays
at 17.

The proof that the compiler did vectorise is not left to one reading of
the assembly:

- **A standing check.** The three updates, the row add and the output
  block are functions of their own that are never inlined into each
  other's callers by name, so their symbols exist. Where the tier
  contracts are checked today, a check fails when, in the `avx2` and
  `pext` builds, an update or the row add holds no 256-bit packed 16-bit
  add or subtract, or the output block no packed 16-bit multiply. It runs
  on PGO builds trained with a network and on the default build, whose
  profile never runs these functions.
- **A kernel bench** in `benches/`, a number for each kernel at 1,024
  wide, recorded with the reads. Not a gate.

Expected from the reviewer's single-file timings on this host (a screen,
±20%): an update of one row in and one out about 55 ns a perspective, a
row add about 33 ns, the output about 50 ns a perspective.

A network loaded by `EvalFile` into a build made without one runs kernels
the profile saw as cold: still vectorised, but laid out and unrolled as
cold code. Timed reads and matches use an embedded network. `EvalFile` is
for development and for the conformance tests.

Explicit intrinsics need one `unsafe`, at the entry of a function
compiled for a named feature, even in a build that enables the feature
(the reviewer tried it on this toolchain). They are not written in this
step. One measurement is made for the maintainer, who alone moves the
floor: the output block and the one-in-one-out update with 256-bit
intrinsics, on a side branch, read against stage 4 (read I). It is kept
out of the branch whatever it reads.

An AVX-512 or AVX-VNNI build would be a new tier, and no such tier
exists; the development host has neither.

### 2.6 PLAN's inputs for F.3, each adopted or left out

| Input | Here |
|---|---|
| Incremental against refresh at every node | Adopted: the walks of section 4 and the engine's own check command |
| A refresh cache per bucket | Adopted, 2.3, with one bucket |
| The hybrid update on king moves; the backward update after a refresh | Left out. Each is built only if the rebuild counts on the classical tree price it (section 7) |
| Both perspectives in one pass over the changes | Left out: the frozen shapes are one perspective each, and the kernel bench shows what a perspective costs. A later step may fuse them against that number |
| A pawn-block refresh cache keyed by the pawn bitboards | Not applicable: the first network has no pawn block |
| No feature opened and closed inside one walk | Left out: a walk applies about one ply, so a man that appears and is taken within one walk is rare; the count of plies applied says if that changes |
| Neurons permuted at export so zero activations fall in skipped blocks | Left out: needs a trained network and an output that skips; F.6 or F.7 |
| The network on large pages | Left out here; decided with how a release holds its network (F.9) |
| An AVX-VNNI tier | Left out: no tier, no host |
| Whether the evaluation cache still pays | Answered without a read: RAR-P83 counted 0.3% of evaluations as exact repeats (5.0% with the other side to move), which no probe pays for; the network path gets no cache |
| Memory as the cost | Read, not assumed: read G and the bytes a thread |

Also not built: king buckets, NEON (F.3.2), any change to the search.

## 3. Interactions

- The search is not changed. With a network in use the evaluator brings
  the top's two accumulators up to date and sums the output; without
  one the classical evaluation plays.
- An installed `foreign-eval` still comes first, and a `diag` build's
  count at each evaluation still sees every evaluation, as in F.2.
- A null move pushes nothing; the two perspectives swap by the side to
  move.
- Loading a network empties the refresh cache with the table and the
  histories. Nothing computed under an old network survives: every
  search starts with a reset.
- The classical evaluation's piece-square sum is still kept by `make`
  when a network plays, and nothing reads it then. Its price is owed
  before F.9 and is not read here: no decision before a release build
  needs it.

## 4. Invariants and their tests

| Invariant | Test |
|---|---|
| Brought up to date equals built from nothing | at every node of perft walks, for networks of both kinds: both accumulators equal F.2's from nothing, value equal; every move type; evaluations skipped at random so several plies are applied at once; king crossings both ways and castling to each side counted, not assumed. In `cargo test` at width 32 on the fixtures and at the build's width on a network made in memory, sized to stay within the suite's time |
| The cache's rebuild equals a rebuild from nothing | the same walks with every evaluation forced through a rebuild; an entry reused after hundreds of unrelated positions; the branch that starts from the biases taken and counted; after a load the cache is empty |
| The fast output equals the reference | `vectors.tsv`: the two narrow networks through the fast path, the two wide ones through F.2's, each asserted to have taken its path; a network made in memory at a block's worst case (every clamp at 255, every weight 127, then -127), and one with a single weight of 128 that must take F.2's path |
| A search with a network evaluates what the reference would | whole searches at small depth with a check at every evaluation against the from-nothing value (a test-only switch) at one thread and at four |
| **The binary that ships is exact** | a command of the engine itself walks perft positions with the network in use and compares the kept accumulators and the value with the from-nothing ones at every node. `cargo test` builds for the baseline CPU with overflow checks, so it never runs a tier's kernels; this command is run once on each tier's release build and on a PGO build, with a dense random network of the build's width and with the timing network. It prints its counts and fails loudly |
| One network, one tree | the timing network's `bench 13` count is the same number in stage 2, stage 3 and stage 4 and in every tier; the reads between those builds show no search that differs |
| Per-node code does not allocate | the allocation guard with a network in use |
| The default build is unchanged | `bench 13` 1,951,663; read C |

The run of `cargo test` with `RAROG_EVALFILE` set to a fixture covers the
library's tests at width 32 (`--lib`); the integration tests assume the
classical evaluation's play and belong to the default build.

## 5. What is measured, and for what

**The timing network.** `tools/netref.py write-net --kind material`,
1,024 wide (`797374faf2c7.net`): hand-set weights that compute the
material balance and a small piece-square term exactly. A random network
makes the tree meaningless and its `bench` does not finish. The timing
network's tree is a material evaluation's, not a trained network's; 982
of its neurons are zero, which does not change the kernels' time (nothing
skips a zero) and means its node count cannot see an error past neuron
41, which is why exactness rests on section 4's command and a dense
network, never on this fingerprint.

**The classical tree.** The network's work is also read in the tree a
strong evaluation makes: a measurement-only build in which the classical
evaluation plays and the network's value is computed beside it at every
evaluation and thrown away. Its node count is the default build's.

**The reads,** each the ordinary pooled read of PROCESS on game positions,
`pext` PGO pools of four unless a tier is named:

| Read | Base | Candidate | Tree | Feeds |
|---|---|---|---|---|
| A | F.1's kept form | F.2 without a network | same | F.2's close: the network's presence costs the classical build nothing (no regression) |
| B, stage 2 | F.1's kept form | F.2 with the timing network | differs | the ledger |
| C | F.2 without a network | F.3.1 without a network | same | F.3.1's close (no regression) |
| D, stage 3 | stage 2 | the update by the move and the cache, F.2's output | same | the ledger: what the update alone gives |
| E, stage 4 | stage 3 | F.3.1 whole | same | the ledger; with B and D, the network's speed against the classical engine's, which is F.6's first unknown |
| F | stage 4, `pext` | the same source as `avx2`, and as `sse42` | same | what the release's other x64 files run at |
| G | F.3.1 without a network | the classical tree with the network's work beside it | same | the network's cost a node in a strong evaluation's tree; the counts that price the paths 2.6 leaves out |
| I | stage 4 | the two kernels with intrinsics, side branch | same | the maintainer's decision on one `unsafe` |

Reads D, E, F, G and I compare one tree, so the tool's own checks apply:
a search that differs voids the read. Read B compares two trees and is a
figure with its interval, no verdict. The speed of stage 4 against the
classical engine is the product of B, D and E. `sse42` carries that tier's
whole difference, not the kernels' alone.

**The counts,** from `diag` builds on the game positions, in the timing
network's tree and in the classical tree: evaluations a node; plies
applied an evaluation; rebuilds by reason (the king crossed; nothing
computed below, which the root's rebuild should hold at zero); for each
rebuild the men that differed beside the men on the board, and how often
it started from the biases; bytes a thread.

## 6. Predictions, frozen before any pool of F.2's or F.3.1's code is built

Nodes a second against the base named, on game positions. Derived from:
a node of 349 ns (2.87 M nodes a second, RAR-P87's base); 0.47
evaluations a node; a classical evaluation of about 79 ns; about 39 rows
for the two perspectives from nothing at about 33 ns a row and F.2's
output at about 170 ns for both; the kernel timings of 2.5; and an
allowance for memory the single-file timings do not see (1.6 MB of
weights read three rows at a time). Confidence is low: no network build
of Rarog has been timed, and B's tree is not the classical one.

| Read | Predicted | Band (eight in ten) |
|---|---|---|
| A | no change | -0.3% to +0.2% |
| B, stage 2 against F.1 | -65% | -78% to -50% |
| C | no change | -0.3% to +0.2% |
| D, stage 3 against stage 2 | +105% | +60% to +170% |
| E, stage 4 against stage 3 | +8% | +3% to +18% |
| Stage 4 against F.1 (B x D x E) | -26% | -40% to -12% |
| F, `avx2` against `pext` | -1% | -3% to +1% |
| F, `sse42` against `pext` | -12% | -25% to -4% |
| G, the network's work beside the classical evaluation | -30% | -42% to -17% |
| I, intrinsics against stage 4 | +2% | 0 to +5% |
| Evaluations a node, classical tree | 0.47 | 0.44 to 0.50 |
| Evaluations a node, timing network's tree | 0.50 | 0.40 to 0.62 |
| Plies applied an evaluation, each perspective | 1.3 | 1.0 to 1.8 |
| Rebuilds a thousand evaluations, classical tree | 12 | 3 to 40 |
| Men that differ a rebuild | 6 | 2 to 12 |

## 7. Falsifiers and stop rules

- A walk, a vector or the engine's own check that differs returns the
  step to its code; nothing is timed on code that is not exact.
- A different node count for the timing network between stages or tiers
  is a failed exactness check, treated the same.
- A default-build read (A or C) that resolves a loss is a defect of the
  step: its cause is found before the step closes.
- Stage 4 outside its band on either side: below it, the kernel bench,
  the standing check and the counts are read first (a kernel that lost
  its vectors, a rebuild rate far above the band, memory); above it, the
  derivation's inputs are corrected in the record. Either way the
  prediction is scored, not rewritten.
- In the classical tree, rebuilds above 40 a thousand evaluations, or a
  mean of men that differ above 12, price the king-move path and the
  backward update of 2.6 for a step of their own; neither is built here.

## 8. What goes to the maintainer

The stage figures and the network's speed against the classical engine's;
read I's figure with the one `unsafe` it would need; whether a release
embeds its network by a start-up parse, as F.2 has it, or in place
(F.0's card, 12.3: in place without `unsafe` costs 12 to 23 seconds of
every compile of a network build); the counts that price the paths left
out.
