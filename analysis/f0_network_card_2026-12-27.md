# F.0 — The network's card: board events, accumulators, the trainer, the data contract, the first architecture

Written 2026-12-27 on the branch `f0-network-investigation`, at engine
source `3354ad9e` (2.9.0's engine, fingerprint 1,951,663 / EBF 2.216). Zero
games and no engine code changed. One count was made for it: how often a
fixed-node search ends on a window's bound (section 5.5). It answers PLAN's
step F.0 and hands F.1 to F.5 their contracts.

**Renumbered the same day, after it was frozen** (section 12): the step
that makes inference fast is F.3, the trainer's is F.4 and the corpus's
is F.5; they were F.5, F.3 and F.4 when this was written. The text below
carries the new numbers and is otherwise as frozen, but for 5.4 and one
line of section 10, which the maintainer's statement on the position
store replaced.

**What it freezes:** how a move reaches the network's state and who owns
that state (F.1); the network's inputs, integer arithmetic, file and
conformance proof (F.2); the trainer, where it lives and what Rarog's own
tools add to it (F.4); the data contract from a played game to a training
row (F.4's pilot, F.5); the first architecture; the stages of the cost
ledger; a prior for the first network's strength. A step's last details
are fixed by its own implementation against the code, inside these
contracts.

**The maintainer's directions for this step, 2026-12-27:** Stockfish
stays the primary reference, and the aim is independence: the network must
not extend an evaluation that reads as Stockfish's copy. The trainer's
home was left to this investigation, with a second question: whether one
toolset could later serve an engine with policy and value networks too. A
tool another project wants is copied, not shared. Openings for self-play
come from both sources, random and sampled from human games, with the
shares recorded. The first corpus has no ceiling of machine time yet:
F.4's curve brings an hours figure to the maintainer.

**Reviewed before it was frozen.** An independent reviewer attacked two
drafts against the source, the rules and the fact sheets the same day
(`local/analysis/artifacts/f0-network-2026-12-27/review-1.md`: 28 findings,
five marked as breaking a step; `review-2.md`: 15 more, three of them
breaking). It confirmed the core design: the record of men can be read
after the make for every kind of move, no evaluation lies inside a bare
make, and a stop unwinds through every unmake; its second pass found no
open fault in F.1's contract. This is the text after both. The largest
changes: a label can be a window's bound, and in a count on empty tables
621 of 1,000 were, so the contract now requires labels from finished
iterations (5.5);
the output's scale is read from the data and no longer a fixed 400 (6.1);
where the network's value enters the search is stated, so the search's
material term is not counted twice (6.5); the holdout is built once for a
corpus and no recipe touches it (5.3); the stack is refreshed at the root
of every search, and its debug check sees a missing pop as well as a
missing push (3.3); the input index, the tensors and the header are
written out (6.1, 6.4). Section 11 lists what the maintainer decides.

## 1. What was read

| Source | At | How |
|---|---|---|
| Rarog's engine | `3354ad9e` | read directly: `src/board/make.rs`, `src/board/state.rs`, `src/eval/mod.rs`, `src/search/search.rs`, `src/search/iterate.rs`, `src/search/worker.rs`, `src/search/position.rs`, `src/search/interface.rs`, `src/uci/info.rs`, `tools/datagen.py`, `tools/texel/extract.py` |
| Stockfish | tag `sf_19` (`edb0d9db`) and the development head `84eda064` (2026-12-13) | a helper's fact sheet with file and line, `stockfish_runtime_facts.md`; three of its references opened and found as stated |
| Bullet | `ba82af5b` (2026-12-23), and `cebc78a0`, the revision `net_trainer` pins | a helper's fact sheet, `trainer_source_facts.md`; six references opened and found as stated, and the reviewer checked the rest that matter here |
| Stockfish's nnue-pytorch | `17d9a8f6` (2026-12-26) | the same fact sheet; not spot-checked |
| The viriformat crate | 2.0.1 (`5967bbac`), source as published on docs.rs | a helper's report through a fetch tool; to be checked against the vendored source when the trainer first builds |
| How other projects organise training | 16 alpha-beta and 4 tree-search engines, public repositories on 2026-12-27 | a helper's fact sheet, `trainer_landscape.md`: mostly keyword reads of raw files, each fact marked as read in a file, claimed by a README, or inferred from a name |
| `D:/code/net_trainer` | `59d190e` (2026-07-13) | read directly: its README, `docs/architecture.md`, `docs/nnue_format.md`, `trainer/src/main.rs` |
| Rarog's records | | PLAN's Phase F; `analysis/nnue_architecture_survey_2026-12-22.md`; `analysis/trinity_read_2026-11-23.md`; `analysis/gyatso_read_2026-09-26.md`; `analysis/triumviratus_review_2026-11-03.md` §11 to §12b; the archived Phase 5 text (`local/docs/archive/PLAN-phase4-2026-09-09.md`, section 5); one self-play run's record |
| A count on 2.9.0 | the released binary, SHA-256 `edd4076d…`, `bench 13` 1,951,663 | 1,000 searches at 8,000 nodes: section 5.5 |

The fact sheets, the review and the count are in
`local/analysis/artifacts/f0-network-2026-12-27/`. Every number below that
comes from another engine or project is a prior, never evidence about
Rarog (`docs/rules/measurement.md`).

## 2. The decisions

| Question | Decision | Section |
|---|---|---|
| How a move reaches the network | A factual record of the men that left and appeared, read from the board right after the make; `make` itself is not changed | 3 |
| Who owns the accumulators | The thread's evaluator: a stack of entries pushed and popped by the search's own make and unmake, brought up to date only when an evaluation is asked for; the weights are the engine's, shared by the threads | 3 |
| The trainer | Bullet, as a library pinned by revision, in a crate of Rarog's own inside this repository | 4 |
| `net_trainer` | Not built on. Its integer contract, its reference and its conformance method are copied into Rarog's tools; the repository stays as it is | 4 |
| Stockfish's trainer | Not used: it trains Stockfish's inputs and writes Stockfish's file, and it is built for Linux | 4 |
| The corpus of record | Whole games with every move, its score and the result: Colosseum's game file with its manifest, then packed in viriformat | 5 |
| A label | The exact score of a finished iteration. In a count of 1,000 fixed-node searches 621 ended on a window's bound, so a soft node limit comes before the pilot | 5.5 |
| The skip rule, deduplication and the splits | In Rarog's stream builder, between the pack and the trainer; the writer drops nothing; the holdout is built once | 5 |
| The first architecture | 768 piece-square inputs mirrored by the own king's side of the board, one hidden layer 1,024 wide for each perspective, squared clipped activation, eight outputs chosen by the count of men | 6 |
| The output's scale | Read from the pilot's own scores and results, stated in the file | 6.1 |
| The first network's strength | Not assumed to be hundreds of Elo over 2.9.0: a prior with a wide band | 9 |

## 3. Board events and accumulator ownership (F.1's contract)

### 3.1 What the engine has

- `Board::make_move_with` (`src/board/make.rs:64`) writes the next ply's
  `State` and edits the placement. It records the captured man's code in
  the new state (`child.captured`, line 127) and nothing else about what
  moved. Castling, en passant and promotion go through `make_special`
  (line 165). A castling move names the king's square and the rook's.
- The board keeps a ring of 512 states of 192 bytes
  (`src/board/state.rs:19`, `:81`). By a standing contract, what make
  writes of a state, but for the count of men, is its first cache line;
  `captured` is in it. An unmake steps back and touches no state.
- The search makes a move in three places through `Search::do_move`
  (`src/search/search.rs:303`; call sites at `:1373`, `:1928`, `:2713`),
  which already reads the moved man before the make. A null move goes
  through `do_null_move` (`:331`). Other places make and unmake a move on
  the bare position and never evaluate in between: the table-cutoff check
  (`search.rs:1006`), the recorder's copy of it (`:568`, only in a
  `search-record` build), the ponder move (`src/search/iterate.rs:472`),
  and the tablebase code (`src/search/tb.rs`, and `src/syzygy/probe.rs`
  reached from it).
- A stop unwinds through every unmake; no return lies between a searched
  make and its unmake.
- A thread's `Worker` owns its `Evaluator` (`src/search/worker.rs:296`),
  and each worker is boxed and first touched on its own thread. A change
  of `Threads` builds every worker anew. The evaluator is handed `&Board`
  (`src/eval/mod.rs:96`), and tests call it on boards of their own with
  no search around them.
- The static evaluation is computed at six places (`search.rs:741`, `:815`,
  `:832`, `:2473`, `:2534`, `:2552`). A node in check takes the evaluation
  of two plies before (`:806`), an exclusion search reuses its frame's, and
  a table hit with a stored evaluation reuses that (`:812`). So many
  nodes never ask for an evaluation, the root often among them; how many
  is not measured.
  *Corrected 2026-12-28:* how many evaluations a node asks for had been
  measured, on earlier heads. RAR-P69 read **0.483** on 281 game positions
  (0.262 at the search's nodes, 0.221 in quiescence); RAR-P75 repeated that
  figure and read **0.489** on the ported search; RAR-P81 read **0.451** on
  `bench 13` after the board's rebuild. How often a root asks is still not
  measured.

### 3.2 What the reference does

Stockfish at `sf_19`, as mechanisms (`stockfish_runtime_facts.md`, sections
1 to 4):

- `do_move` fills a record of the moved piece, its squares and up to one
  removed and one added piece (seven bytes), and beside it a list of up to
  96 changed threats and the pawns before and after, 432 bytes in all. The
  record lives inside the accumulator stack's entry, which the search
  pushes before the make and pops after the unmake.
- A null move pushes nothing: the child reads the same entry, and only the
  order of the two perspectives changes.
- Nothing is computed at make. An evaluation walks back to the last
  computed entry, or to the perspective's own king move, and updates
  forward ply by ply, storing every ply. When nothing below is computed it
  refreshes the top entry from a cache and updates backward. The cache
  holds one entry for each king square and perspective: an accumulator and
  the placement it stands for.
- Each worker holds the stack (247 entries of about 4.6 KB) and the cache
  by value; the weights are shared between threads, and loading a network
  clears every thread.
- The makes outside the tree bypass the stack.

At the development head the piece-square inputs are in three blocks by
the heavy pieces on the board, a change of block also refreshes, and a
wider path avoids a full refresh on king moves. Those belong to its
threat inputs and its blocks, which the first network here does not have.

### 3.3 Rarog's form

1. **The record is a fact about men, read after the make.** A new
   `Board` query, valid right after a make and before any other, returns
   the men that left a square and the men that appeared on one: one and
   one for a quiet move; two and one for a capture, the victim on the
   destination or, in passing, off it; two and two for castling; one and
   one with a change of type for a promotion, two and one when it also
   captures. It names men and squares, never an evaluation weight or a
   feature index. It is built from the move, the placement after the make
   and the new state's `captured`; for castling the four squares come
   from the move. **`make` is not changed**, so the board's contracts and
   its code for the classical evaluation are untouched by construction.
   *Changed 2026-12-28, as section 12's answer 2 allowed:* the read saw this
   form's cost, so since F.1 the make hands back the men it moved and took.
   The board's `State` and what the make writes are unchanged (RAR-P87).
2. **The search hands the record over.** `Search::do_move` asks for it
   after `pos.do_move` and pushes it on the evaluator's stack; the unmake
   wrapper pops. A null move pushes nothing: the placement is the
   parent's, and the evaluation reads the two perspectives by the side to
   move.
3. **The stack is the evaluator's, the weights the engine's.** One stack
   a thread, inside `Evaluator`, with a capacity of the search's own
   frame count (`STACK_SIZE`, 256; a line makes at most 246 pushes). An
   entry holds the record of the move that led to it, one accumulator for
   each perspective and whether each is computed. At 1,024 wide an entry
   is 4,096 bytes of accumulators and a few bytes more, about 1 MB a
   thread (computed, not measured). No accumulator is ever stored in the
   board or copied at make. The weights are one shared object the engine
   owns and hands to every worker, when a worker is made and when a
   network is loaded.
4. **Two ways in.** The search evaluates from its stack. Every other
   caller, the tests among them, evaluates a board from nothing, which
   builds both accumulators afresh and touches no stack. That second way
   is also what the first is proved against.
5. **A new search refreshes the root.** The reset leaves one entry and
   builds both its accumulators from the root's board, one refresh a
   search and thread. A root often takes its evaluation from the table
   and never asks for one, so without this every line below it would find
   nothing computed.
6. **Nothing more is computed until an evaluation asks.** For each
   perspective the evaluation walks down from the top to the last computed
   entry and applies the records forward, storing every ply it passes and
   marking it computed. If a record on the way moved that perspective's
   king across a boundary the inputs depend on (section 6: the centre of
   the board for the first network, a king bucket later), the top entry
   alone is refreshed and marked computed.
7. **A refresh goes through a small cache.** One entry for each
   perspective and each class of king placement the inputs distinguish
   (two for the first network: the king on files a to d, or e to h), holding
   an accumulator and the placement it was built for; a refresh applies
   the difference between that placement and the board's. The cache
   starts as the biases on an empty board.
8. **Loading a network is a new game.** It empties the caches, the
   transposition table and the histories, since the table serves stored
   evaluations and the corrections were learned against the old one, and
   it reaches every worker, also the ones a later change of `Threads`
   builds.
9. **The bare makes stay bare, and a debug build proves the balance.**
   The places that make and unmake without evaluating do not push. In a
   build with debug assertions each entry carries a key of the placement
   alone (the pawn key folded with both non-pawn keys, which a null move
   leaves). A push asserts that the entry below it carries the key the
   board had before the make, which catches a missing pop; an evaluation
   asserts that the top carries the board's, which catches a missing
   push.

What this form takes and leaves of its inputs:

- *PLAN's F.1 names Triumviratus's TB-10:* one board for search and
  network (taken), and the pending moves replayed from the current board
  before an evaluation (not taken: a record stored at its push is a few
  bytes, and cheaper and simpler than walking back over the moves and
  each state's `captured`).
- *Left out of the reference's design,* each with the read that would
  bring it in: the backward update after a refresh, which gives the
  siblings below a king's crossing a computed ancestor, and the combined
  path for king moves. F.3 counts refreshes by reason on game positions;
  either is built only if that count prices it.

**Threat inputs (F.7).** A record of men cannot say which attacks a move
opened or closed; that needs the occupancy before and after. The search's
wrapper sees both boards, so a later threat record can be computed there
without changing `make`; whether it is, and how, is F.7's decision with
its rung.

### 3.4 Invariants and their tests

| Invariant | Test |
|---|---|
| The record applied to the placement before a move gives the placement after it | every legal move of a perft walk over a fixed set of positions that holds both castlings, en passant, every promotion and promotion with capture |
| A push for every searched make, a pop for every unmake, none for a null move | randomised walks of makes, null moves and unmakes; the stack's depth returns to its start and the debug keys hold |
| The debug check sees both faults | a test build with one pop removed, and one with one push removed, must each fail an assertion |
| An accumulator brought up to date equals one built from nothing | at every node of a walk, with a deterministic test transformer, including king moves across the centre and back, castling to each side, and a walk whose root never evaluates; two cloned workers do not disturb each other |
| The classical evaluation's play is unchanged | `bench 13` at 1,951,663 nodes exactly; the allocation guard passes; every existing test that evaluates a bare board passes unchanged |
| The bookkeeping's cost is known | one pooled speed read on game positions (`tools/nps.py`), recorded as the ledger's first stage (section 7) |

In F.1 the classical evaluation still plays. The push and the pop are
live and unconditional, so their cost is measured; accumulators exist only
in the tests' transformer.

### 3.5 Not F.1's

Any network arithmetic, any file, any SIMD (F.2, F.3); a record of threats
(F.7); a change to `make`, to the state's layout or to the search's
rules.

## 4. The trainer (F.2's export, F.4's contract)

### 4.1 How other projects organise it

From the survey (`trainer_landscape.md`; counts over what was found):

- Of 16 alpha-beta engines, 12 name Bullet as their trainer, 3 wrote their
  own (one keeps it in the engine's repository, two in a repository of its
  own) and one, Stockfish, uses nnue-pytorch.
- Where a Bullet user's training code was found, it is a fork of Bullet
  carrying the engine's own file (three verified; three more forks exist
  whose engine file was not verified).
- Seven keep a generator of self-play games in the engine's repository;
  two only emit openings for an outside harness that plays the games.
  Of the generators whose limits were read, three give a move a soft and a
  hard node limit, one a least and a most, and two one fixed count.
- Ten publish their networks as release assets of a separate repository;
  three commit them in the engine's repository.
- Of four tree-search engines with policy networks, two keep the trainer
  in the engine's repository and two apart. One of them trains both its
  networks on Bullet, as crates of the engine's own workspace pinned to a
  Bullet revision: the value trainer on the same library an alpha-beta
  engine uses, the policy trainer on Bullet's lower layers with operations
  of its own, and a game format that also stores each move's visit
  distribution. Leela's stack is unrelated to any of this: a trainer of its
  own in another framework and a record of about 8 KB a position.
- No project was found that uses one trainer repository for both an
  alpha-beta and a tree-search engine. What they share is the library.

### 4.2 Bullet as read (`ba82af5b`)

- MIT. An engine's trainer is a Rust program on the crate `bullet_lib`: a
  model built from named layers, a training schedule, a data loader and a
  description of the saved file.
- **It trains on a GPU only.** Without the `cuda`, `rocm` or `metal`
  feature the backend is a mock that computes nothing. By reading, the
  mock still holds and saves weights, so an untrained network should
  export without a GPU; that was not built. This host has an RTX 4090 and
  CUDA 13.5, and `net_trainer`'s program was built here at `cebc78a0`.
  *Settled 2026-12-28:* it does: the trainer crate built without a GPU
  feature writes the same file as the one built with `cuda`.
- **It has no validation loss.** A test set in the settings prints a
  warning and is ignored.
- **Its game loaders are not reproducible.** They shuffle in a buffer
  seeded from the clock and merge worker threads in completion order. The
  loader of plain 32-byte records reads its files in one order at any
  thread count, and starts the same files again when they end. The
  weights' start is seeded and the seed can be set. Whether its GPU
  arithmetic repeats bit for bit is not stated.
  *Settled 2026-12-28:* it does not. Two runs of Bullet's own loss tests
  gave weights up to 2.3e-7 apart after ten batches, though the printed
  losses agree to six digits (`tools/trainer/README.md`).
- **It has no epoch.** A schedule counts superbatches of a stated number
  of batches; its examples use 6,104 batches of 16,384 rows, 100 million
  rows a superbatch.
- A training row is always a 32-byte record from the side to move: the
  placement, a score, a result, both kings' squares. No move, no clock, no
  castling rights. The loaders of game formats make such rows on the way,
  behind a filter that sees the board, the played move, the score and the
  result.
- The target of a row is `w · result + (1 − w) · sigmoid(score / scale)`,
  with `w` the weight of the game's result. **PLAN's λ weighs the score,
  so `w = 1 − λ`**; the two are never written without saying which.
- Inputs it has: plain 768, king-bucketed, and king-bucketed with
  horizontal mirroring by the own king; a factoriser for the bucketed
  ones. Its `advanced` example shows pawn-pair and threat inputs written
  outside the library. Output buckets by count of men are built in, and
  another chooser is a small trait.
- A checkpoint is a quantised file (the listed tensors, each transformed,
  rounded and quantised as stated, behind an optional header of the
  trainer's own bytes, padded to a multiple of 64 bytes) and the float
  weights by name. A failed quantisation prints a line and training goes
  on.
- Since `cebc78a0` the decay schedules count their progress differently
  and several lower interfaces changed; no change was seen in the builder
  or in the description of the saved file.

### 4.3 nnue-pytorch as read (`17d9a8f6`)

Its inputs are Stockfish's (threats, pawn pairs, 32 king buckets in three
blocks) and no plain set remains; it writes Stockfish's file; its loader
is a C++ library built by a shell script that reads `/proc/cpuinfo`, and
Windows is not mentioned. Its loader's skip rules and its loss are
recorded in the fact sheet as ideas for F.4's recipe.

### 4.4 Decision

**Bullet, as a pinned library, in a crate of Rarog's own at
`tools/trainer/`, outside the engine's workspace as `tools/texel-tuner`
is.** The reasons:

1. One commit of this repository names the engine's inference, the input
   mapping, the saved file and the trainer that writes it. A network's
   mapping is an interface chosen once (PLAN, *Licence notes from Coda*),
   and its proof is a set of tracked vectors and a tracked small network
   that the engine's own tests read (section 6.4).
2. It is what the field does in substance: the engine's training code is
   the engine's, the library is shared. A fork of Bullet would add a
   second repository to keep; a dependency by revision does not.
3. Independence. Nothing in it is Stockfish's: not the trainer, not the
   inputs, not the file. Rarog's later rungs are written in its own crate
   without waiting on anyone's format.
4. A trainer of Rarog's own from nothing would add its GPU code and its
   proof to the phase before a first network exists, and a shared trainer
   is not held against an engine (the survey of 2026-12-22, section 5).
   *Retry trigger:* a rung of F.7 that Bullet cannot express.

The crate is built on this host, where the GPU is. CI does not build it:
that would add a fetch of Bullet and its build to every run for a tool
that trains nowhere else. CI runs the engine's conformance tests on the
tracked fixtures and the reference's own tests.

**The second question: one toolset for an engine with policy and value
networks.** What carries over is the library and the method: a crate in
the engine's repository pinned to a Bullet revision, the conformance
proof, a game format with a move and a score for the value network. What
does not: a policy network needs each move's visit distribution in the
data and training code of its own. So a shared trainer repository would
share little, and no project read has one. That is a reading of four
projects, not a measurement.

**`net_trainer`.** It was made as the shared contract of two engines, on
Bullet since 2026-07-13. Two of its choices conflict with PLAN's data
rule: it filters quiet positions when it extracts, and its training text
has no move. Its network is the plain one (section 6 differs by the
mirroring, the header and the scale). What Rarog takes from it, as the
maintainer's own work: the written integer contract
(`docs/nnue_format.md`), the independent reference in Python and the
method of conformance vectors. The repository is left as it is.

### 4.5 What Rarog's tools add around Bullet

In the trainer crate unless a file is named.

| Need (PLAN's step) | Bullet | Rarog's tool |
|---|---|---|
| Holdout loss at fixed λ = 0 and λ = 1 (F.4) | none | `holdout`: a checkpoint and a holdout file in; the loss against results and against scores out, by output bucket and by label band. It evaluates the quantised file the engine would load and the float weights read by name, so the gap between the two is read too (PLAN, *Inputs from Trinity's network path*, item 5). It fails on a checkpoint without a quantised file, and its own arithmetic must reproduce the conformance vectors |
| Arms that share the seed and the data order (F.4) | only with a file shuffled beforehand | `stream` (section 5.3) writes the training file with a seed in its manifest, and the crate's reader orders every pass from that seed |
| A schedule that means the same on a small corpus (F.4) | superbatches of a fixed row count, and a loader that repeats one order for ever | the schedule is written in rows seen, with the batches of a superbatch set from the stream's row count, and its manifest states the passes over the data. A reader of the crate's own holds the stream in memory and gives each pass an order drawn from the seed and the pass's number, so one file serves a run of any length (Bullet's reader is a public trait). F.4's curve holds the rows seen fixed across its points and reports each point's passes |
| The rows the trainer sees are the positions the engine sees (F.2's gate: the loader's indices against an independent reader) | none | `check-rows`: for some thousands of positions, the input indices Bullet's mapping yields for the 32-byte row equal the reference's for the position. F.2 runs it on rows made from the positions of `tools/game_cohort_v1.epd` with the constructor `stream` will use, so its gate needs no games; F.4 runs it again on a real stream file. CPU only |
| The architecture in the file (F.2, F.6) | a header of the trainer's own bytes | a header of Rarog's own (section 6.4) |
| An integer reference that is not the engine (F.2) | a float evaluation of a position, on the GPU | `tools/netref.py`: section 6's arithmetic in Python, from `net_trainer`'s reference, with the vectors and the small test networks it writes from a seed |
| Openings of Rarog's own (F.4's pilot) | none | `tools/openings.py`: section 5.4 |

**The reference recipe** that F.4 checks its own against (PLAN's lesson
2) is Bullet's example for this shape,
`examples/progression/2_output_buckets.rs` with the mirrored input:
AdamW, a rate of 0.001 falling by cosine to 0.001 × 0.3⁵, batches of
16,384, and a result weight of 0.75, which is λ = 0.25. Its score scale
of 400 and its 512 neurons are not taken (sections 6.1 and 6.3). Its
length is not taken either: 320 superbatches are 32 billion rows, about
1,600 passes over a pilot of 20 million rows (the reviewer's
computation). F.4 registers one count of rows seen for the pilot and runs
both recipes to it, two seeds each. The pass mark, on the frozen holdout
at λ = 0 and at λ = 1: the mean of Rarog's two seeds is no worse than the
reference's by more than the reference's own two seeds differ.

**The Bullet revision is pinned by F.2**, whose export is the crate's
first part: `ba82af5b` if it builds here and repeats the losses its own
test examples print, else `cebc78a0`, which is known to build here.
Nothing was built for this card.

## 5. The data contract (F.4's pilot, F.5)

### 5.1 The corpus of record: games

A corpus is whole games, each from a stated start position, with every
move played, the score the search reported for it, and how the game
ended. `tools/datagen.py` generates it today through Colosseum CLI:
one fixed-node game an opening, no adjudication, one thread, a release
build with its fingerprint, and a manifest with the engine's, the book's
and the game file's SHA-256. The game file is a PGN whose every move
carries `s=` (the printed score from the mover's side, or `#N` for a
mate), `d=` (depth), `n=` (nodes) and `t=` (time).

The writer drops nothing. That is PLAN's rule of 2026-11-30: the noisy
positions stay for F.7.2's head and F.8's mining.

**Throughput, one record** (not a measurement of today's head):
3,000 games from the phase book at 8,000 nodes a move, the C.8 head,
2026-10-14: 238,354 scored plies in 112 seconds, 96,504 games an hour by
the runner's report, about 7.7 million plies an hour, 10.4 MB of PGN (44
bytes a ply). Today's engine on full games from an opening book is
unmeasured; F.4's pilot reads it.

### 5.2 The pack

The game file is packed into viriformat, the format Bullet reads and
several own-data engines write: a 32-byte start position (placement, side
to move, en-passant square, both clocks, the result from White's side),
then four bytes a ply (the move, and the score of the position it was
played from, from White's side), then four zero bytes. Castling rights
are carried by a code for a rook that has not moved. It is MIT, and a
data format is an interface, as PGN is. The pack is written in the
subset that versions 2.0.1 and 3.0.0 both read, without 3.0.0's extension
records.

*Corrected 2026-12-28, from the crate's source:* 3.0.0 has no extension
records. The two versions write and read the same bytes, so there is no
subset to keep to (`tools/pack_games.py`, its docstring).

The pack keeps the move, the score and the result. A ply's depth, node
count and time stay in the game file alone.

Rules of the packing, in `tools/pack_games.py` (python-chess, which
`pyproject.toml` already pins, so the pack's reader of the games is not
the engine's board):

- every game and every ply of the game file, in order; nothing skipped;
- the score as printed, turned to White's side; a mate in `N` as
  32,767 − N with its sign, so the loader recognises it;
- the result from the game's header; a game without a result is a fault,
  not a row;
- a ply whose node count reached the hard cap has no exact label (5.5)
  and is packed with the reserved score −32,768, which the skip rule
  drops;
- the split of every game (5.3), computed here and written beside the
  pack, so that `stream` never has to rebuild a FEN;
- a manifest that makes the pack stand without its game file: the game
  file's SHA-256 and the pack's; the counts of games and plies, of results
  and of terminations; the labelling engine's SHA-256, its source revision
  and its node limits; the constants of the printed score and of the
  search's scaling, read from that revision (the cubic's coefficients
  and its range; the material term's pawn 521, knight 781, bishop 825,
  rook 1,276, queen 2,538 and divisor 92,840; the clock's 189); the
  tool's revision;
- the proof: an independent count of the pack's games and positions
  (`bullet-utils viribinpack count`) equals the manifest's, and a sample
  of games decoded from the pack replays to the game file's final
  positions.

At four bytes a ply against 44, the pack is the copy that is kept at
scale; the game file may be removed once its pack is proved, which is the
maintainer's to do.

### 5.3 The stream: Rarog's loader

`stream`, in the trainer crate, turns packs into the holdout files, once,
and into training files, for each recipe. It is where every rule that
drops or changes a row lives, and its manifests state each rule's
parameters and how many rows each removed.

1. **Splits by game.** A game belongs to training, validation or test by
   its start position: the SHA-256 of the first four fields of the start's
   FEN as python-chess writes it, its first eight bytes as a big-endian
   number modulo 1,000,000, test below 50,000, validation below 100,000,
   training above. This is the texel corpus's function
   (`tools/texel/extract.py:116-146`) at its 5% and 5%, called and not
   written again, so a start in that corpus's frozen test is in this
   one's too. `tools/pack_games.py` computes it and writes it beside the
   pack. A game's rows never straddle splits, and no game ever changes
   its split.
2. **The skip rule.** A row is dropped when the side to move is in
   check, or the played move is a capture or a promotion (PLAN's rule), or
   its printed score lies at or beyond the end of the ordinary band
   (`MAX_ORDINARY_CP`, `src/uci/info.rs:15`): a mate or a tablebase score,
   or the pack's mark for a label that is not exact.
3. **The holdout is built once for a corpus.** Validation and test are
   written with the skip rule alone and no recipe parameter, less every
   position that occurs anywhere in the training split, and their hashes
   are frozen in the corpus's manifest. Every point of F.4's curve and
   every recipe is read on the same rows. A loss against scores compares
   runs only at one `K` and one scaling of the targets; the loss against
   results compares any two. The test file is opened once, behind a
   marker file.
4. **A training file is a recipe's.** The recipe adds its own drops,
   each a parameter: a first ply, a band of scores, and whatever F.4's
   reads justify.
5. **Targets in the unit the network enters the search in.** The printed
   score is the search's value `x` as `100 · x · 1024 / (HceScale · a(m))`,
   rounded: `a` is a cubic in the material `m` (a pawn 1, a knight or
   bishop 3, a rook 5, a queen 9, both sides, held to 17 to 78;
   `src/search/interface.rs:56`, `src/uci/info.rs:23-56`) and runs from
   149.5 to 204.9. `stream` computes `cp · a(m) / 100`, which is the
   search's value with `HceScale` taken out again, as the printing takes
   it out: the network enters the search before that factor (section
   6.5), and a test at another `HceScale` holds the two together. The
   rounding costs at most `a / 200`, about one unit (computed). It then
   divides out the search's material term. PLAN's rule for F.6 is kept:
   a target comes from the search's own value, never from the printed
   one as it stands.
6. **Repeats.** A row's identity is what the network sees: the placement
   and the side to move. A position that recurs inside one game is kept
   once, at its first occurrence. Repeats across games are kept and counted by default, and
   dropping them is a recipe parameter that F.4's pilot may read. The
   count of unique positions goes to the manifest: it is what F.4's
   learning curve is read against.
7. **Order.** Rows are shuffled with a seed from the manifest and written
   as Bullet's 32-byte records, one file a stream; the trainer's reader
   orders each pass from that seed (section 4.5).

### 5.4 Openings

Both sources, by the maintainer's decision, each as its own book, with the
games drawn from each recorded in the corpus's manifest:

- **Rarog's own random openings** (`tools/openings.py`): from the start
  position, a small number of random legal plies (eight to twelve in the
  engines read), each result kept once and only if a short search of
  Rarog's scores it inside a stated band. The tool writes the book and
  its manifest with the seed.
- **Positions sampled from games that are not Rarog's.** The source is
  the game collections behind the texel corpus's position store
  (`analysis/texel_fitting_handbook.md`, section 2), by the maintainer's
  statement of 2026-12-27 and the files as listed that day: the
  maintainer's own 202 games, two files of ICCF correspondence games
  (1,450,005 and 99,999) and a database of 1,001,757 over-the-board
  games. The store is every position of every game with exact repeats
  removed, and keeps no game's identity. So `tools/openings.py` samples
  the PGNs themselves: every start has its game, and a game's starts
  share a split. Books made from them stay untracked. The gate's book,
  2,632,036 openings chosen to be unbalanced, may be a further slice of
  the pilot.
  *Corrected 2026-12-28:* counted, each file holds one game more than
  written here: 203, 1,450,006, 100,000 and 1,001,758.

F.4's pilot holds a slice of each, so that the two can be compared on one
holdout. Their streams' shapes are read against the positions the search
evaluates in F.5 (PLAN's lesson 4). No instrument for that population
exists: the `diag` build's count at each evaluation
(`src/eval/mod.rs:101-115`) stops above five men beside the kings
(`src/diag.rs:93-99`). F.5 adds a `diag` count of the evaluations the
search asks for, by the number of men and by the material's sum, and
reads it beside the stream's own counts.

### 5.5 Labels

**A label is the exact score of a finished iteration.** Today's game
files do not meet that.

- *The fact.* Under a node limit the present search stops inside an
  iteration, sorts the root moves with what that iteration finished and
  plays and reports from it (`src/search/iterate.rs:152-158`). If the
  window had failed, the reported value is the window's edge, printed with
  `lowerbound` or `upperbound` (`:441-447`). PROCESS still described the
  driver before the port, which discarded the interrupted iteration; it is
  corrected with this card.
- *The count* (RAR-M107). The released 2.9.0 at 8,000 nodes on the 1,000 positions
  of `tools/game_cohort_v1.epd`, an empty table before each: **621 of
  1,000 last reports carry a bound**, 442 an upper one and 179 a lower
  one. The upper bounds lie a median of 10 printed centipawns below the
  last exact score, the lower ones 2 above; over all 621 the distance has
  a median of 8, a ninth decile of 40 and a largest of 4,305. Games keep
  their table from move to move, so a corpus's share will differ and is
  not measured.
- *What the game file shows.* Nothing: Colosseum keeps a move's last
  score and has no field for a bound.
- *The rule.* Before the pilot the engine gains a soft node limit, the
  kind three of the generators in section 4.1 state. It is a new option
  that holds the soft count; `go nodes N` keeps its meaning and is the
  hard cap. With the option set, the search stops after the first
  finished iteration that leaves its node count at or past the soft
  count. It acts in the iteration loop, after the iteration's line is
  printed (`src/search/iterate.rs:209-216`), on the main thread, and not
  in the time manager, which runs inside the tree. A finished iteration
  always ends on an exact score (the reviewer's reading of the aspiration
  loop), so such a stop's last report is exact and every node spent is in
  it.
- *At the cap* the search still stops inside an iteration and may report
  a bound. Such a ply is found in the game file by its node count, at or
  past the cap, and `tools/pack_games.py` packs it with a reserved score
  that the skip rule drops (5.2). So a pack proves its own labels, and no
  change to Colosseum is asked for. The cap and how often it fires are
  the pilot's to state and to read.
- *The proof.* The option changes nothing unless set: the fingerprint is
  unchanged. With it set, the count above repeated shows no bound among
  the searches that ended below the cap, and a cap low enough to fire
  shows those plies found. It is F.4's first engine part.
  `tools/datagen.py` passes the option and writes the soft count in its
  manifest; its node-budget guard keeps reading the cap.
- *What the count does not show:* that the 379 exact last reports came
  from finished iterations. An interrupted iteration can end on an exact
  score too, so 621 is a floor for the labels that miss the rule.

Further:

- One label scale a run: positions from different heads or budgets are
  scored again by one search before they are mixed (PLAN's lesson 3). The
  manifest names the labelling binary by its SHA-256 and its limit, so a
  corpus says what scored it.
- Games are played without tablebases, so a label is the search's own.
  A result corrected by tablebase truth is a derived label that `stream`
  could apply (the instrument of RAR-M18); whether it does is F.4's to
  read.

### 5.6 What the contract leaves to F.4 and F.5

The pilot's size and its arms (label depth, opening source), the
recipe's parameters, the corpus's size and its cohorts. F.4 registers the
pilot, with its prediction, before the maintainer runs it.

## 6. The first architecture

### 6.1 The shape

```
768 inputs, mirrored  ->  1,024, for each perspective  ->  1 of 8 outputs
```

**Inputs.** For a perspective `P`, every man is one input:

```
side    = 0 for P's own men, 1 for the other side's
kind    = pawn 0, knight 1, bishop 2, rook 3, queen 4, king 5
square  = a1 0 ... h1 7, a2 8 ... h8 63, seen from P: for Black, square ^ 56
index   = 384 · side + 64 · kind + square
mirror  : when P's own king, so seen, stands on files e to h, square ^ 7
```

This is Bullet's mirrored king-bucket input with every square in one
bucket, and `net_trainer`'s index with the mirror added. Rarog's own
codes for a man's kind start at 1, so the engine's mapping subtracts one
and a test holds it against the reference.

**Hidden layer.** One set of weights, 768 × 1,024, feeds both
perspectives. Activation: the value clamped to 0 to 255, squared.

**Outputs.** Eight, one used: by the count of all men, kings included,
`(count − 2) / 4`.

**Numbers.** Hidden weights and biases as `i16` at a scale of 255 (`QA`);
output weights as `i16` at 64 (`QB`); the output's bias at 255 × 64; and
the output's scale `K`, the divisor that turns a target into a
probability.

**`K` is read, not assumed.** PROCESS asks that a network's output scale
be fixed first, so that one logistic maps the output to the chance of
winning. Bullet's examples use 400. On Rarog's own win-rate model, which
was fitted on clocked games, the logistic that fits best has a scale of
123 to 151 across the material range in the search's units, and about
105 to 146 in the target's unit, rising as men leave the board (the
reviewer's computations). With 400, scores and results would pull every
decided position's target apart, and a network trained with any weight on
results would learn values about 1.4 times too large (computed for a
result weight of 0.25). So F.4's first read fits one logistic to the
pilot's own targets and results, overall and by output bucket; the
overall value is `K`, set in the trainer and written in the file
together. Separate outputs cannot absorb a spread, since inside one
bucket the score's target and the result's then disagree: if a bucket's
own scale differs from `K` by more than 15%, a target scaled by bucket is
a recipe arm.

**Arithmetic,** in integers, with division toward zero, the side to
move's accumulator first:

```
s     = Σ clamp(us[i], 0, 255)² · w[i]  +  Σ clamp(them[i], 0, 255)² · w[1024 + i]
value = ((s / 255) + bias) · K / (255 · 64)
```

The reference computes everything in 64 bits, and so does F.2's scalar
code. Three places can exceed a narrower type for weights the file's
type allows, and the loader checks each from the weights:

- an accumulator must never wrap: for every neuron, its bias and its 32
  largest weights by size must fit `i16`. A file that fails is refused.
  The trainer's clip of ±1.98 keeps a trained network at about half of
  the range;
- the sum `s` and the product with `K` each have a worst case by output.
  Code that adds in 32 bits (F.3's) runs only for a file whose worst
  cases fit; any other file takes the 64-bit path. Whether trained
  networks fit is not known.

**The width is a constant of the build.** The code is written over the
width, so the tests run small networks and a release runs its own; two
widths are compared as two builds, each with its fingerprint. 1,024 is
the plan, not a finding: F.4's curve and F.3's speed decide between it
and a narrower layer.

### 6.2 Why this shape, and whose it is

- It is the shape PLAN names for F.0 (a 768 × N perspective network with
  output buckets), with the mirroring of the calibration point: a network
  of 768 mirrored inputs, 1,024 wide, one output, on its author's own data
  and a simpler search, holds CCRL 3258 at 40/15 and 3341 at blitz
  (`analysis/gyatso_read_2026-09-26.md`). This is that with output
  buckets.
- The mirroring is in the first network because its machinery is F.1's
  anyway: a refresh when the king crosses the centre, a cache, a validity
  flag. With a consumer from the first network on, that code is tested by
  a real network and not by scaffolding alone, and the king-bucket rung of
  F.7 becomes a table and a new network, not a new mechanism. Its own
  gain is not measured anywhere I read.
- **Whose the shape is.** This is the common perspective network of the
  engines that train with Bullet, not Stockfish's: Stockfish's inputs are
  king-bucketed piece-squares with threats and pawn pairs, its first layer
  is multiplied pairwise and followed by two small layers in stacks
  (`stockfish_runtime_facts.md`, sections 5 and 6). What Rarog's runtime
  shares with it are mechanisms every such engine has: two perspectives, a
  first layer updated by the move, work deferred to the evaluation, a
  cache for refreshes. The record of men read after the make, the
  ownership and the file are Rarog's own forms. Being of the common shape
  is not being a copy; the rungs where Rarog can be its own are on F.7's
  ladder (the survey of 2026-12-22: outputs chosen by a learned measure of
  the game's progress, the network's own features as a key of the search's
  corrections), and their order against the standard rungs is F.7's card
  to argue.
- **Whose the judgement is.** The shape is not the only channel. The
  first corpus is labelled by 2.9.0's search over an evaluation PLAN
  calls a reimplementation of Stockfish's, which carries all of the
  measured agreement with it (RAR-M104). A network trained to those
  scores learns that judgement to the degree λ weighs scores, and only the
  game's result is Rarog's alone. Later generations are labelled by
  Rarog's own network heads (F.8), which dilutes it. This is inside the
  own-data rule, and it is the maintainer's to weigh (section 11); the
  meter exists, the agreement read of RAR-M102 and RAR-M104, and it is run
  on the first network and reported, not aimed at.

### 6.3 Not in the first network

King buckets, pairwise multiplication, further layers, threat or
pawn-pair inputs, another chooser of outputs: each a rung of F.7, one axis
at a time. A second head (F.7.2). Width above 1,024, which starts with a
negative prior at Rarog's corpus size (PLAN, *Inputs from Trinity's
network path*, item 4).

### 6.4 The file, its fixtures and the fallback

**The file** is a header of 128 bytes and then the tensors, all
little-endian, nothing compressed:

| Bytes | Field |
|---|---|
| 0 to 7 | the ASCII text `RAROGNET` |
| 8 to 11 | format version, `u32`, 1 |
| 12 to 15 | input set, `u32`: 1 is 768 mirrored inputs for each king bucket |
| 16 to 19 | king buckets, `u32`: 1 |
| 20 to 23 | hidden width, `u32` |
| 24 to 27 | outputs, `u32`: 8 |
| 28 to 31 | activation, `u32`: 1 is the squared clamp |
| 32 to 43 | `QA`, `QB`, `K`, each `u32` |
| 44 to 47 | zero |
| 48 to 79 | the king-bucket table, 32 bytes: files a to d of each rank from the first, all zero in the first network |
| 80 to 127 | zero |

| Tensor | Count of `i16` | Layout |
|---|---|---|
| hidden weights | 768 × buckets × width | for each input index, the width's values |
| hidden biases | width | |
| output weights | 8 × 2 × width | for each output, the side to move's width, then the other side's |
| output biases | 8 | |

The file ends padded to a multiple of 64 bytes, as Bullet writes it.
*Corrected 2026-12-28:* to the same length, but not with the same bytes.
Bullet pads with text, Rarog's file with zeros, and its readers refuse
anything else: a network is named by its content, so it has one form. The
engine reads the header first and refuses a file that is not the
architecture and width it was built for, or whose length does not match
its header. It also refuses a `QA` other than 255, a `QB` other than 64,
a `K` outside 1 to 4,096 and a reserved byte that is not zero. The value
is held inside the evaluation's range before it enters the search.

- **The name** is the file's content: the first twelve hexadecimal digits
  of its SHA-256 (PLAN, *Licence notes from Coda*); the tools check a
  file's name against its content.
- **Fixtures.** The conformance vectors and small networks are tracked:
  networks `tools/netref.py` writes from a seed, with single outputs
  perturbed, and one file the trainer crate exported, so that CI holds the
  engine to the reference and to the trainer's layout without the trainer
  or a GPU.
- **Embedded or loaded.** A release carries its network inside the
  binary; a development build also loads a file by an option. Loading is
  a new game for every thread (section 3.3). A build that embeds a network
  has that network's own `bench` fingerprint, and its sidecar names the
  file's hash.
- **Without a network** the engine plays the classical evaluation, as
  today.
- **Where networks are kept:** outside Git while the phase runs (under
  `local/`); where published ones live is asked at F.6 with the first
  network worth keeping. Ten of 16 projects read use the release assets of
  a separate repository.

### 6.5 Where the value enters the search

`Search::evaluate` takes the evaluator's value, scales it by `HceScale`,
and passes it through `scale_evaluation` (`src/search/search.rs:293-301`,
`:2934-2940`): the value grows by `material / 92,840` of itself (a pawn
at 521, a knight at 781, a bishop at 825, a rook at 1,276, a queen at
2,538), then shrinks by `rule50 / 189` of itself. With every man on, the first factor is 1.269 (computed).

**The network's value enters where the classical evaluator's does,** and
the search applies both terms to it. A label, though, is a searched
value, which holds them already. So `stream` divides each target by
`1 + material / 92,840` at the row's own position, with the constants of
the labelling engine from the pack's manifest; without that, the first
network would read up to 27% high and the first match would measure the
error. Dividing at the row's own material is an approximation: the
leaves of an exchanging line have less, about 5% if a pair of queens
goes (the reviewer's computation).

**The clock's term is not settled.** The network does not see the clock
and the search damps its value again, so two rows with one placement and
different clocks carry targets it cannot tell apart; the damping is 11%
at 20 plies, 21% at 40 and 27% at 51 (the reviewer's computation).
Dividing it out at the row's clock would overcorrect wherever the line
ahead resets the clock. Until it is read the term stays in the target,
and a recipe may drop rows above a stated clock; F.4's pilot reads which
target, divided or not, predicts results better by band of the clock.
F.6 fits the wrapper's coordinates to the network first, as PLAN says.

## 7. The cost ledger

The audit PLAN's text points to was made on the board that E.15 replaced,
so the ledger starts again on the present board. Each stage is one pooled
speed read on game positions (`tools/nps.py`), against the stage before
it:

| Stage | Step | What is added |
|---|---|---|
| 0 | today | 2.9.0's engine: 3.05 M nodes a second on `bench 13` (RAR-P83); the reads below are on game positions |
| 1 | F.1 | the record of men, the push and the pop, with the classical evaluation playing |
| 2 | F.2 | the network evaluated from nothing at every evaluation: a system number, since the tree changes with the evaluation |
| 3 | F.3 | accumulators brought up to date by the move, in scalar code |
| 4 | F.3 | each SIMD tier |

Beside the speed, F.3 counts on game positions: evaluations a node, plies
applied an evaluation, refreshes by reason (a king's crossing; nothing
computed below, which the root's refresh should hold at zero), and bytes
a thread. It also prices one piece of work a network makes dead: `make`
keeps the classical piece-square sum at every move
(`src/board/make.rs:111`), and only the classical evaluation reads it.
Priors from other engines, none of them Rarog's: a first layer of 1,536 or
2,048 cost 11% to 33% of speed (PLAN's F.0 and *Inputs from Trinity's
network path*, item 4), and memory was the cost of the update
(Triumviratus's TN-8).

## 8. Readiness

**F.1** is behaviour-neutral by its own tests, so its contract is section
3 and its focused checks are section 3.4.

- *Mechanism:* none that changes play. It prepares the state F.2 and F.3
  consume.
- *Interactions:* the board's `State` and `make` are not touched; the
  search's make and unmake wrappers gain a push and a pop; the evaluator
  gains its second way in; the search recorder and the trace read the same
  frames and are not changed.
- *Invariants:* the table in 3.4; PLAN's standing contracts for the
  board, for per-node allocation and for a behaviour-neutral change.
- *Falsifier and stop rule:* a fingerprint other than 1,951,663, or a
  walk where an updated accumulator differs from a rebuilt one, returns
  the step to its code. A cost in stage 1 that the pooled read can see is
  recorded and brought to the maintainer before F.2 builds on it; it does
  not reject the step, since the network needs the record.

**F.2** is ready after F.1. Its first act is the trainer crate's first
part: the Bullet revision pinned and built on this host, the model, the
saved file with its header, an export. Its contract is sections 6.1, 6.4
and 6.5 and item 8 of 3.3; its proof is PLAN's conformance gates on
networks the crate exports and `tools/netref.py` writes, `check-rows` on
rows made from fixed positions, and a network loaded at one thread and at
four with the pool built anew.

**F.4** is ready for its tools (sections 4.5, 5.2 to 5.4) and for its
engine part, the soft node limit (5.5). It registers its pilot, with the
read of `K` first, before the maintainer runs it. The second book waits
on its source (section 11); the pilot can open on Rarog's own openings.

**F.5** keeps its state: its generator and its formats are fixed here, its
size is F.4's curve.

## 9. A prior for the first network, frozen 2026-12-27

Not a registration: F.6 registers its reads, and that registration
replaces this. Written before any network exists, so that it can be
scored.

- **F.1's cost,** stage 1 against stage 0 on game positions: between 0
  and −1% of nodes a second, most likely under half a percent.
  Confidence low: no stage of this ledger has been read.
- **The read F.6 makes first:** the better of two seeds of this
  architecture, trained on F.5's corpus, against 2.9.0 at `20+0.2`, in the
  search as fitted to the classical evaluation, before any refit.
  **Median +60 Elo; eight chances in ten between −40 and +180; positive
  with probability 0.75.** Assumed: at least 100 million rows after the
  skip rule, labels of finished iterations at 8,000 nodes or more. If
  F.5's corpus is smaller, this prior lapses and F.6's registration
  states its own.
  - *How the band is built.* From whole engines at equal time, in
    Rarog's own field (RAR-M105): the first Stockfish with a network
    stands 90 Elo above 2.9.0 and the first Komodo with one 29, each
    +184 and +203 above its own family's last hand-crafted release, with
    other changes. Against those two, Rarog's search is years newer,
    which raises the figure, and its first network is plainer and trained
    on far fewer positions, which lowers it. The speed is inside those
    figures and is the largest unknown here: no network build of Rarog
    has been timed, and PROCESS's rate of about 145 Elo a doubling is
    measured only up to +18% of speed and only at `3+0.03`.
  - *Why not the hundreds of Elo first networks are known for.* Those
    gains are over much weaker evaluations: +358 in one engine after five
    earlier networks, +315 for a whole release of another, +100 to +200
    from 1 to 18 million positions in small engines (the survey of
    2026-12-22). The first Stockfish with a network stands 90 Elo above
    2.9.0 in that field.
  - *Most likely failures:* a fault in the pipeline; labels too shallow
    or too few for 1,024 neurons; a speed cost above the band assumed; a
    search whose margins sit on the classical evaluation's scale, which
    F.6 refits only after this read.
  - *What a miss would mean:* below the band, a fault before a weak
    architecture: conformance, the stream's shape and the recipe against
    its reference are checked first. In the band's lower half, the
    ladder's first rungs and a larger corpus come before a release, which
    is what PLAN's F.7 and F.8 are for. Above it, the data went further
    than assumed.

## 10. Not known, not verified

- Whether Bullet at `ba82af5b` builds and trains on this host, and
  whether two runs with one seed and one stream give the same weights.
  F.2 reads the first, F.4 the second on a small network before any
  comparison of arms.
  *Settled 2026-12-28:* it builds with `cuda` and repeats the losses its own
  three tests expect; two runs do not give the same weights (4.2).
- viriformat's layout was read through a fetch tool, and neither its
  source nor the 32-byte record's is on this machine; the reader's
  handling of a fullmove number of zero and the longest game it takes
  were not established.
  *Settled 2026-12-28, from the crate's source (5.2):* a fullmove number of
  zero stops a debug build and wraps in a release build, so a pack never
  holds one; the reader takes a game of any length.
- python-chess's speed on Colosseum's game files, and so the packing
  time of a large corpus.
- The share of bound labels in games with a warm table, what a soft
  limit costs in nodes a move, and how often its cap would fire.
- Where the over-the-board database behind the position store came
  from, beyond what its headers name, and whether the smaller ICCF file
  is a part of the larger.
  *Settled 2026-12-28 for the second:* it is not. Of its 100,000 games
  27,854 share moves and players with the larger file.
- Whether one logistic fits Rarog's targets and results across the eight
  outputs, and the value of `K`.
- How many nodes ask for an evaluation, how often a root does, how often
  a king crosses the centre in the tree, and what the push and the pop
  cost: F.1's and F.3's counts.
  *Corrected 2026-12-28:* the first had been read on earlier heads, 0.451 to
  0.489 evaluations a node (3.1). The push and the pop read −0.18% [−0.52,
  +0.15] nodes a second (RAR-P87).
- The gain of mirroring alone, of output buckets, and of 1,024 against a
  narrower layer on Rarog's data; whether trained networks fit 32-bit
  sums.
- Today's self-play throughput.
- The survey's facts on other projects are a day's reading of public
  repositories, many by keyword; six engines' training code was not found.
- No licence beyond Bullet's, nnue-pytorch's and viriformat's was read.

## 11. What the maintainer decides

*Answered the same day: section 12.*

1. **The trainer's home** (section 4.4). Decided here as the
   investigation was asked to; F.2 builds on it, so a different wish is
   best said before F.2.
2. **Labels and independence** (section 6.2). The first network learns
   2.9.0's judgement to the degree λ weighs scores. Whether that is
   acceptable for the first generation, with the agreement read reported
   beside its strength, or whether λ is to lean toward results from the
   start at a cost in strength that F.4's pilot can price.
3. **The second book's source** (section 5.4): which games that are not
   Rarog's the sampled openings come from, and whether the store the
   texel books used will do though it keeps no game's identity. The
   pilot can open on Rarog's own openings alone.
4. **CI and the trainer** (section 4.4): not built there, by this card.
5. **Where published networks live** (section 6.4): asked at F.6.

## 12. The maintainer's answers, 2026-12-27

Given the same day, after the card was frozen. Each names the section
it bears on.

1. **The trainer's home** (11.1, 4.4): as decided, tracked in this
   repository. The Bullet revision is the newest that builds and
   repeats its own examples on this host; Bullet has no releases or
   tags, so the pin is a revision.
2. **Speed from the start** (3, 7). The step that brings accumulators
   up to date by the move and adds the SIMD tiers comes directly after
   F.2 and is F.3 since this day. It needs no trained network, so it
   runs while F.4's pilot data is generated. In F.1, if the pooled read
   sees the bookkeeping's cost, the record built inside the make is
   tried in the same step and the faster form kept; only then does
   item 1 of 3.3 change.
3. **One file to ship** (6.4). A release embeds its network, in Rust
   `include_bytes!` behind an aligned wrapper, so the weights are read
   in place; about 1.6 MB for the first network (computed). An option
   still loads a file. A build without a network file builds and plays
   the classical evaluation.
4. **Labels** (11.2, 5.5). The soft node limit stands. The pilot's
   first trainings use the classical head's labels. What a released
   network's record says of its labels is decided before one ships.
   Later generations: the best network plays and labels the next, each
   position's target mixing its search's score and its game's result
   (F.8).
5. **The second book's source** (11.3): as 5.4 now says.
6. **Earlier games.** Positions from Rarog's earlier games may enter a
   corpus as positions, those from games against other engines
   included, as positions from human games do. Each is scored again by
   one Rarog search under the soft limit, and another engine's score
   is never a label. Scoring a position costs what generating one
   does, so such games add variety and results from deeper play, not
   machine time. The result of a game another engine played in is not a
   label: such a position is a start for Rarog's own play. Precedent
   was looked for the same day. The guideline TCEC had until 2021-10-22
   asked that all training data be generated by the engine's own search
   or evaluation, and a developer wrote in 2024 that the top events
   still prefer own data. One long-standing engine's author takes
   positions from its games against itself and other engines, scores
   them with his own engine and stores each game's result, and nobody
   in that discussion objected
   (<https://talkchess.com/forum3/viewtopic.php?f=7&t=81330>, read
   through a fetch tool). So such results would probably pass. The line
   is drawn tighter here because the maintainer wants the rule stated
   without a qualification: every score and every result comes from
   Rarog playing Rarog. The 620,000 self-play games of
   2026-12-20 and 21 may shake the pipeline down before the pilot of
   record.
7. **The controls** (9; PLAN's lesson 5). Networks are judged at
   `3+0.03` with `10+0.1` beside it. The first network is also played
   once at `20+0.2`, which is section 9's read; if it agrees with the
   read at `10+0.1`, the longer control leaves the phase.
8. **Where networks live** (11.5): proposed, a separate public
   repository with networks as release assets named by content hash,
   fetched and verified at build. Stockfish's build has that form
   (`scripts/net.sh` at `84eda064`: the name read from the source, two
   places tried, the hash checked, the file embedded). Decided at F.6.
9. **CI** (11.4) and **the first architecture** (6): stand. By the one
   budget point on record (PLAN, *Inputs from Trinity's network path*,
   item 8) a full training run is hours on this host's GPU, and the
   corpus is the cost: one record of about 7.7 million scored plies an
   hour (5.1).
