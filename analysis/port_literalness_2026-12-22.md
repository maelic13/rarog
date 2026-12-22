# How literal the port is: a source comparison (2026-12-22)

Made at the maintainer's request, to answer whether the engine can be
described as using ideas from Stockfish or must be described as a rewrite
of it. An agent read Rarog at `968fc8d` beside Stockfish's development
tree at the port's commit and Stockfish 11 at its tag, each by
`git show <commit>:<path>`, never from a working tree. Nothing was built
or run. The counts of constants and weights were paired by hand and by
one script and were not checked a second time; the node-parity claims of
E.15 were taken from the record. This file holds counts only and quotes
no other engine's code.

## The search

The main search against the development tree's, step by step:

| | Steps | Same structure and formula shape | Differ |
|---|---|---|---|
| Main search | 24 | 22 | dead material scored as a draw (in play); `currmove` output absent (output only) |
| Quiescence | 10 | 9 | dead material again |

"Same" means the same conditions in the same order and the same shape of
formula, the constants aside. The arithmetic's side effects are
reproduced too, such as the rounding of a negative bonus.

In Rarog and not in the donor: dead material as a draw, the clock never
stopping the first iteration, the evaluation's scale into the search,
commands polled inside the search, the clock's reserve before a tablebase
line, the search trace. In the donor and not in Rarog: skill levels,
`currmove`, NUMA replication, Chess960, the network, prefetches of the
correction tables.

## The constants

| Group | Declared | Equal to the donor's | Changed | No counterpart |
|---|---|---|---|---|
| Search, picker, histories, table, root | 231 | 90 | 141 | 0 |
| Evaluation's scale | 4 | 2 | 1 | 1 |
| Clock | 50 | 28 | 22 | 0 |
| **All** | **285** | **120** | **164** | **1** |

The changed search constants moved by a median of 3.0% and at most 15%;
six moved by more than 10%. For 243 of the 285 the tune range's outer
bound is still exactly twice the donor's value. The history limits, the
piece values and a few gates are not parameters and equal the donor's.
The clock has the same branches and formulas; its largest change is the
ply exponent, 40%.

## The rest of the search side

| Part | A transliteration? | What is Rarog's own |
|---|---|---|
| Move picker | yes: the same eight stages and scoring terms | the sort, the packed scored move |
| Histories | yes: the same tables, dimensions, limits and update | the types |
| Transposition table | yes: the same entry and key layout, write rule, ageing and replacement | allocation, safe atomics |
| Threads | the vote yes; the pool no | the pool, the main search on the engine's thread |
| Iterative deepening, aspiration | yes | split into functions |

## The evaluation

Against Stockfish 11's: the same terms in the same order with the same
formulas, pawn-hash king safety, the king-danger sum, the quadratic
imbalance, ten value endings and twelve scaling rules included. Of 989
weights, 924 equal Stockfish 11's; 64 are one corner table shifted by a
constant; one freezes a formula. RAR-E90's tune had not been applied.
Rarog adds the unit conversion, the tune coordinates, the trace and a
build-time bitbase; it lacks contempt, the Chess960 bishop rule and
clock-dependent scaling.

## What is Rarog's own

| Part | Lines | |
|---|---|---|
| Board and move generation | 4,856 | mixed: own state ring, key ring, lazy blockers, attack tables and make; the donor's piece codes, move layout, emission order and exchange test |
| UCI shell | 1,114 | own |
| Engine and commands | 812 | own |
| Search driver, interface, options, output | 1,672 | own |
| Tablebase layer | 329 | wraps Fathom |
| CPU tiers, large pages, build name, crash report | 1,668 | own |
| Evaluation trace, tune options, bitbase | 1,260 | own |
| Build tooling (`xtask`, `build.rs`) | 5,318 | own |

Of `src/`'s 22,389 non-test lines, 10,147 (45%) sit in files that are
transliterations: 6,581 on the search side and 3,566 in the evaluation.

## Text

Three sampled functions are line-for-line in control flow, with the
donor's identifiers in snake case and comments worded independently. A
few comments and names still echo the donor's. Nothing under `src/` names
another engine, which `tools/diag/check_comments.py` enforces.

## The design decisions

Fourteen decisions of the search were listed where another engine of
similar strength could choose differently: the order and gating of the
pruning before the move loop; the hindsight depth changes and the table's
next-ply check; reductions as one sum in 1/1024 of a ply; shallow pruning
driven by the reduced depth; which histories exist and how they are
indexed; the correction tables' keys; the table's entry and replacement;
the aspiration scheme; the singular margins and extensions; quiescence;
the threads' diversity; the vote; the picker's stages; the clock's model.
Rarog's form is identical to the donor's on thirteen and of the same form
with 22 of 50 constants moved on the fourteenth, the clock.

## What it means

The engine is a translation of the donor's search side and of Stockfish
11's evaluation into Rust, written anew and not copied, with its own
board internals, shell, driver and tooling. Refitting constants moves
numbers by a few percent and leaves every decision above where it is.
RAR-M102 reads the same in play.
