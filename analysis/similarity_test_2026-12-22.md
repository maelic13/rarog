# What a move-similarity test says about Rarog: the research card

- **Record:** RAR-M102 (`docs/experiments/RAR-M102.md`), which holds the
  panel's identities, the conditions as run and the result.
- **Kind:** research, an observation. It accepts and rejects no engine change.
- **Evidence layer:** move agreement, which is not Elo and has no exchange
  rate to it.
- **Design:** the main session's (class R3), recorded here as given. What the
  design left open and the building session settled before any search is
  listed apart, in *Settled at the build*.
- Registered 2026-12-22, before the tool existed and before any position was
  searched.

## Use

1. What a tester's similarity check will show for the current Rarog, so that
   the README and any announcement describe the engine truthfully.
2. A baseline for the same read after the constants' refit (E.10) and after
   the first network of Rarog's own (Phase G).

## Why it is asked

Rarog's search, move picker, histories, transposition table, clock and threads
were ported on 2026-12-12 from Stockfish's development tree at `feb944e2` and
proved by equal node counts (E.15). Its evaluation is a port of Stockfish 11's
(`sf_11`). A source comparison on 2026-12-22 found 22 of the main search's 24
steps structurally identical to Stockfish's, 120 of 285 search and clock
parameters still at Stockfish's values (the changed ones moved by a median of
3%), and 924 of 989 evaluation weights equal to Stockfish 11's. The README
says where they come from. The maintainer intends to ask rating lists to test
the engine, and testers check a suspected derivative with a move-similarity
test.

## What the community's test is

As researched on 2026-12-22 by the main session:

- Don Dailey's SIM03 plays 8,238 positions from random games. It sends
  `go depth 50`, sleeps 100 ms, sends `stop`, and scores the share of
  positions on which two engines chose the same move, at one thread. Ed
  Schröder's SIMEX is the same method; in November 2026 he ran it at depth 1 on
  the same positions.
- The bands in use: 60 to 64% "orange", 65% and above "red". Adam Hair's rule
  is that a raw percentage means nothing without the distribution of other
  pairs, and that a pair is suspicious at 5 standard deviations above the mean
  of unrelated pairs. Dailey: the test "tells you mostly about the evaluation
  function".
- Published figures at 100 ms on that position set:

| Pair | Agreement |
|---|---|
| Stockfish 10, Stockfish 11 | 60.39% |
| Stockfish 11 (hand-crafted), Stockfish 12 (network) | 51.00% |
| Ethereal 11.50, Stockfish 11 | 50.47% |
| Komodo 13.02, Stockfish 11 | 49.61% |
| Stockfish 14.1, its derivative ShashChess 20.1 | 64.70% |
| Stockfish 19, Triumviratus 8.0, at depth 1 | 64.05%, called "extreme high" |

No ready tool is used and none was downloaded: SIM03 is distributed as Windows
binaries without a licence from a personal mirror, SIMEX's site is
unreachable, and the one open-source tester found is days old and validated on
other hardware only. Their position file is not taken either.

## Instrument

Each engine, in a fresh process, one thread, Hash 64, no tablebases, no book,
searches every position once. The move it reports is its choice. `ucinewgame`
goes before each position in every arm. The agreement of a pair is the
positions with the same move over the positions both answered.

| Arm | Search | Why |
|---|---|---|
| **D1** | `go depth 1` | Schröder's setting of 2026 |
| **T100** | `go depth 50`, wait 100 ms, `stop`, take `bestmove`; `isready`/`readyok` between positions | Dailey's method exactly |
| **N** | `go nodes 200000` | the deterministic arm, independent of the host's load |

## Positions

Our own set, 8,000 positions from games this project's harness has already
played. One position a game at most, at a random ply between 16 and 120 with a
fixed seed; not in check; more than seven pieces; at least two legal moves; no
duplicate by the FEN's first four fields. The set is tracked under `tools/`
with a manifest: its SHA-256, the seed, the source runs and the count each rule
rejected. Under 8,000 survivors, what survives is used if it is at least 4,000
and the record says so; below that the read stops.

## Panel

| Group | Engines |
|---|---|
| Rarog | the head `fb617dee` (`bench 13` 1,951,663), 2.8.0 (before the port), 2.4.0 |
| Basilisk | 1.12.0, 1.13.0 |
| Stockfish | 10, 11, 15.1, 16 with `Use NNUE=false`, 18, 19 |
| Other families | Ethereal 14.40, Berserk 4.7.0, Weiss 2.1-dev, Sirius dev, Koivisto 4.83, Fruit 2.1, Fire 8.3, Critter 1.6a, and the newest Komodo, Houdini, Rybka and Reckless on disk |

An engine that will not start is skipped and named.

## Controls

- Each engine against itself on a second pass in T100: the noise ceiling.
- Stockfish 10 against 11: published 60.39% on the community's set.
- Stockfish 11 against Ethereal and against Komodo: published about 50%.
- Houdini, Fire and Critter among themselves: a known family.

## Reading rule, frozen

- The full matrix is reported for each arm.
- *Unrelated pairs* are all pairs whose engines are from different families.
  The families are {every Stockfish, both Basilisks, the Rarog head},
  {Rarog 2.8.0, Rarog 2.4.0}, {Houdini, Fire, Critter}, {Rybka, Fruit}, and
  every other engine alone.
- For each pair of the Rarog head: the raw percentage, its 95% interval by a
  bootstrap over positions, and its distance from the unrelated pairs' mean in
  that distribution's standard deviations.
- A pair is *in the derivative band* at 5 standard deviations or more, or at
  60% or more raw in T100 or D1. It is *inside the unrelated range* below 3.
- The Rarog head's place in the Stockfish family above is by its known origin,
  not by the test.

## Predictions, frozen before any run

80% bands, by the main session.

| Arm | Pair | Predicted | Band |
|---|---|---|---|
| T100 | Rarog head, Stockfish 11 | **62%** | [55, 70] |
| T100 | Rarog head, Stockfish 16 hand-crafted | 57% | [50, 64] |
| T100 | Rarog head, Stockfish 10 | 58% | [51, 66] |
| T100 | Rarog head, Basilisk 1.13.0 | 54% | [47, 61] |
| T100 | Rarog head, Stockfish 19 | 47% | [41, 54] |
| T100 | Rarog head, Ethereal 14.40 | 49% | [43, 55] |
| T100 | Rarog head, Rarog 2.8.0 | 48% | [42, 55] |
| T100 | Rarog 2.8.0, Stockfish 11 | 48% | [42, 54] |
| D1 | Rarog head, Stockfish 11 | **78%** | [65, 90] |

The probability that the Rarog head against Stockfish 11 is in the derivative
band by the rule above: 0.8 in D1, 0.6 in T100.

*Basis:* the evaluation's weights are Stockfish 11's on 924 of 989 slots, and
Dailey's finding is that the test mostly reads the evaluation; the search is
six years newer than Stockfish 11's, which lowers agreement at 100 ms.

## Settled at the build, before any search

The design is silent on these; none changes what it asks for.

- **The driver.** `colosseum-cli suite` (0.7.0) searches a position file at a
  fixed depth or node count and returns each best move. It cannot carry this
  read: it has no `go depth 50` … `stop`, it reports neither depth nor nodes,
  and an engine's first fault ends its run, where this read records a fault
  per position. One driver of our own therefore plays all three arms, so that
  they differ in the search command alone, and the runner's `suite` is the
  check on it: the same engine, options and positions must give the same moves
  at a fixed node count.
- **Sources of the positions:** three runs whose PGNs carry the openings' true
  move numbers, so that a ply is a game ply: the twelve-engine round robin of
  RAR-M100 (20,369 games), RAR-M99's match at `3+0.03` against Stockfish 16
  hand-crafted (4,000) and RAR-R53's gate (6,000).
- **The ply** is drawn uniformly from the part of 16 to 120 the game reached.
  A game gets one draw; if its position fails a rule, the game is rejected
  under the first rule it fails.
- **The position sent** is the full FEN with the game's own halfmove clock,
  without the moves before it.
- **The newest Rybka** is Deep Rybka 4.1. The Fritz builds in the same folder
  are not entered.
- **Threads and options.** Whatever an engine calls its thread count is set to
  1, since two of the panel default to every core. Books are switched off
  where an engine has one. Contempt stays at each engine's default, as in the
  community's test. The record lists every option sent.
- **An engine that ignores an arm's limit** (a node limit it does not
  implement, say) is found in the smoke test and left out of that arm by name.
  A fault inside the read is recorded for its position, the process restarted,
  and the position counts for no pair of that engine.
- **Between 3 and 5 standard deviations**, and under 60% raw, the rule gives no
  name; the report calls such a pair *raised, not in the band*.
- **The standard deviation** is the sample one over the unrelated pairs. A
  pair of the Rarog head with an engine of another family is one of them.
