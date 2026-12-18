# RAR-S151 — E.17.3: the rebuilt engine's gate, the fitted port against the pre-rebuild head `3e7e777` (4,000 games at `3+0.03`, 2,000 at `10+0.1`), then the `[0,3]` SPRT against Rarog 2.8.0 that lands it and its `10+0.1` direction read — REGISTERED 2026-12-18, before any game; AMENDED 2026-12-18, before any game: the head at `3+0.03` only, 2,000 games, and the SPRT; READ 2026-12-18: +28.2 ± 8.6 over the head, H1 against 2.8.0, the rebuilt engine accepted

Indexed under *3. Search and selectivity* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-18, before any game of these arms.
  The maintainer's to play, one command with the meter beside it
  ([RAR-M99](RAR-M99.md)), about 6.5 hours on an idle host.
- Disposition: accepted — read 2026-12-18: H1 against 2.8.0 after 856 games (+129.5 ± 17.4 Elo at the stop, which leans high), so the rebuilt engine is accepted on `search-rebuild` at `7f8d772`; +28.2 ± 8.6 Elo over the pre-rebuild head at `3+0.03` in 2,000 games; no fault or time loss. Amended before any game to these two reads (amendment 1).
- **Kind:** E.17.3's gate (PLAN, *E.17.3 The rebuilt engine's gate*):
  the unit is the evaluation and the search rebuilt together, after both
  fits (the search's, E.17.2, and the clock's, E.17.5), and nothing of
  either has landed before it. Evidence layer: Elo in games on the
  clock, every arm a clean PGO pext build of a committed tree.
- **Research question:** (1) does the fitted port play at least as well
  as the pre-rebuild head, the old search on the same evaluation, at
  `3+0.03` and at `10+0.1`; (2) is it stronger than Rarog 2.8.0, the
  last accepted head?
- **What the readings are for, frozen now:** read 3 lands the rebuilt
  engine on `search-rebuild` (it then reaches `master` by the
  maintainer's merge); reads 1 and 2 decide whether the maintainer sees
  the port's standing against the old head before any evaluation step of
  Phase E is registered on the port (PLAN's frozen use of 2026-12-12);
  read 4 is PROCESS's direction read for an accepted unit (*Longer
  control*, item 6).

## Arms

| Arm | Build | `id name` | `bench 13` | SHA-256 |
|---|---|---|---:|---|
| `e173port`, the candidate | `search-rebuild` at `7f8d772`, RAR-S149's and RAR-R51's theta baked (E.17.2, E.17.5); `tools/test_engines/rarog-e175bake-pext-pgo.exe`, clean tree | `Rarog dev-20261218-7f8d7723` | 1,951,663 / EBF 2.216 | `3651848D…F0ACC02` |
| `e15base`, the pre-rebuild head | `3e7e777`, `e4-rebuild` with `board-speed` merged: the compact kernel on the port of `sf_11`'s evaluation with RAR-P78's board (RAR-S145's theta never baked); RAR-M96's file, `tools/test_engines/rarog-e15base-pext-pgo.exe` | `Rarog dev-20261212-3e7e7778` | 4,391,755 | `A8F618A0…C17D1653` |
| `v280`, Rarog 2.8.0 | tag `v2.8.0` (`23b60bc`), RAR-E77's rebuild of the release, `tools/test_engines/rarog-e444base-pext-pgo.exe`, not the release's own file | `Rarog 2.8.0` | 3,694,298 | `39E06ADA…02FDB832` |

All three are `pext-pgo` builds by `cargo xtask build --tier pext` with
rustc 1.100.1, so no build offset separates them. The head has neither
the board written again from nothing (E.15.8, RAR-P80: +17.19% node
rate on `pext`), which the candidate carries, nor any of the port.

## Before this registration

- **The port against the head so far** (both on Colosseum CLI 0.5.0,
  whose openings all started at move 1): unfitted and before the rebuilt
  board, **−50.7 ± 9.1** Elo at `3+0.03` and **−33.5 ± 11.3** at
  `10+0.1` (RAR-M96); with the rebuilt board and tables, **−28.4 ± 9.0**
  at `3+0.03` in 2,000 whole games (RAR-S148, context).
- **The fits since:** the search's theta **+29.3 ± 4.9** Elo over the
  port's seeds at `3+0.03` and +30.7 ± 7.6 at `10+0.1` (RAR-S150); the
  clock's theta **+10.6 ± 4.8** over its seeds at `3+0.03` and +1.4 ±
  5.6 at `10+0.1` (RAR-R53). Each was read against its own seeds on a
  tune build.
- **The head against 2.8.0:** the head's evaluation in the compact kernel
  read **+79.4 ± 10.3** over 2.8.0 at `3+0.03` (RAR-E77, the same
  fingerprint 4,391,755, before `board-speed`'s merge).
- **The harness:** all reads here play on Colosseum CLI 0.6.0, which
  hands on the book's move numbers (RAR-R51, read 3); the head's clock
  spends 126 ms a move in its first ten moves there.
- **Exposure:** no game of the candidate against either base has been
  played; the dry runs below play nothing.

## Hypothesis and competing hypotheses

- **Hypothesis:** the fitted port is at least level with the pre-rebuild
  head and far above 2.8.0: the two fits recover what the unfitted port
  lost to the head (RAR-S148's −28.4 against the fits' +29.3 and +10.6).
- **Competing:** (1) *the fits' gains shrink against another engine:*
  each was read against its own seeds, and gains read against a
  predecessor transfer only in part (2.8.0's +83.0 over 2.7.0 in
  RAR-M94 became +57.7 against Stockfish 16 HCE between RAR-M89 and
  RAR-M95, 0.70); then the port stays a little below the head at
  `3+0.03`; (2) *the head's clock fits CLI 0.6.0 better than either
  read assumed:* it was fitted on fastchess, which handed on the move
  numbers too; (3) *the longer control favours the port* again, as
  RAR-M96 found (+17.2 ± 14.5).
- **Interacting mechanisms:** everything: the port changes the search,
  the clock, the threads' code and the board together; this gate
  measures the unit and attributes nothing inside it.

## PRE-REGISTERED PREDICTION

- **Read 1, the head at `3+0.03`:** the port **+6 Elo, 80% band [−8,
  +20]**; its point estimate below zero, 0.3. *Basis:* RAR-S148's −28.4
  plus the fits' +29.3 and +10.6, discounted by a quarter for transfer.
- **Read 2, the head at `10+0.1`:** **+12 Elo, 80% band [−5, +29]**;
  below zero, 0.2. *Basis:* RAR-M96's longer control 17 above its
  shorter, the search fit's +30.7 at `10+0.1` and the clock's +1.4.
- **Read 3, the SPRT against 2.8.0:** **H1, 0.98**, inside 2,000 games
  with 0.85; the runner's Elo at the stop +88, 80% band [+60, +115].
  *Basis:* RAR-E77's +79.4 for the head's evaluation, `board-speed`'s
  node rate and read 1; at +88 Elo (about +130 nElo) the `[0,3]` test's
  expected length is about 900 games (below).
- **Read 4, 2.8.0 at `10+0.1`:** **+72 Elo, 80% band [+50, +95]**;
  negative, under 0.01. *Basis:* RAR-M94's `10+0.1` read 0.82 of its
  `3+0.03` read.
- **Most likely failure:** read 1 a little under zero by competing
  hypothesis 1, which brings both reads to the maintainer and lands
  nothing less: read 3 decides the landing.
- **Falsifiers:** read 3 at H0 or at its cap, which leaves the rebuilt
  engine unlanded (PLAN: the maintainer decides before a later step of
  the phase opens); read 1 or read 2 below zero, which goes to the
  maintainer under the frozen use.

## The reads (frozen)

Each through `tools/colosseum.ps1` on the pinned Colosseum CLI 0.6.0
(`8D24E00E…`, `3ae2fd2`), one thread, Hash 64, a 20 ms margin, 14 games
at a time, the UHO book (`UHO_Lichess_4852_v1.epd`) in random order, no
adjudication, no tables, `-ExpectBench` on both arms. Played in this
order; the meter's reads follow.

| Read | Pair | Instrument | Seed | Directory |
|---|---|---|---:|---|
| 1 | `e173port` against `e15base` | match, **4,000 games** at `3+0.03` | 2026121811 | `local/tools/results/rar-s151-head-stc` |
| 2 | `e173port` against `e15base` | match, **2,000 games** at `10+0.1` (`match-fixed-ltc.toml`) | 2026121812 | `local/tools/results/rar-s151-head-ltc` |
| 3 | `e173port` against `v280` | **SPRT `[0,3]` nElo**, normalized pentanomial GSPRT, α = β = 0.05, cap **5,000 pairs** (10,000 games), `3+0.03` | 2026121813 | `local/tools/results/rar-s151-v280` |
| 4 | `e173port` against `v280` | match, **1,000 games** at `10+0.1` | 2026121818 | `local/tools/results/rar-s151-v280-ltc` |

- **Why these sizes:** reads 1 and 2 feed one decision, whether the port
  stands below the head; at 4,000 and 2,000 games their 95% intervals are
  about ±6 and ±8 Elo, half RAR-M96's, so a port 10 below or above reads
  apart from zero. Read 4 is PROCESS's 1,000 games.
- **Why the default bracket, not a wider one:** PLAN asked for a bracket
  widened for the large prior. The rule (`docs/rules/gating.md`) widens
  only to resolve a large effect fast, and the default already does: at
  the predicted +130 nElo the test's log-likelihood ratio rises about
  3 × (130 − 1.5) / 347² ≈ 0.0032 a game (the standard error of nElo at
  N games is about 347/√N, RAR-S150's 6,000 games read ±8.8), so it
  reaches its bound of 2.94 in about 900 games, ten minutes; at a true
  +40 nElo, the band's bottom by far, in about 3,000. Widening would save
  minutes and accept on a weaker bracket; it is not taken.
- **The cap:** 5,000 pairs. At any true gain near the prediction the test
  ends far inside it; reaching it means the prior is wrong, which is a
  finding for the maintainer, not a reason to play on.
- **Validity:** every game a rules result; faults and time losses within
  the runner's allowance, reported with each result. Over the allowance,
  or an abnormal game, the read goes to the maintainer with its record
  and is not re-run.
- **Read:** reads 1, 2 and 4 by the runner's final `Elo` line, whose ± is
  its 95% interval, with its `nElo` beside it; read 3 by the runner's
  verdict, H1 or H0, with its Elo and games. No early stop of a fixed
  read, no extension of any.

## Use of the readings, frozen

1. **Read 3 at H1:** the rebuilt engine is accepted on `search-rebuild`;
   it reaches `master` by the maintainer's merge. E.17.3 is done when the
   meter (RAR-M99) is read too.
2. **Read 3 at H0 or at its cap:** the rebuilt engine does not land; the
   maintainer decides before a later step of Phase E opens (PLAN).
3. **Read 1's or read 2's point estimate below zero:** the fitted port
   reads below the pre-rebuild head; both intervals go to the maintainer
   before any evaluation step is registered on the port (PLAN's frozen
   use of 2026-12-12). It does not stop read 3, the meter or the
   landing.
4. **Read 4's point estimate below zero:** by PROCESS the accepted unit
   is reopened, and the maintainer decides.
5. No read is played again, and none rescues another.

## Full conditions

The driver `local/analysis/artifacts/e173-2026-12-18/run_e173.ps1`
(SHA-256 `7FDD924C…5D7083E8`) plays this gate's four reads and then the
meter's four, in one command. It checks all five binaries' SHA-256,
skips a read whose directory holds its finished `results.txt` (so the
same command resumes at the next read after an interruption), refuses a
directory with games and no results, and retries a start refused for a
busy host once a minute, before any game. Its `-DryRun` passed on
2026-12-18 for all eight reads (`dryrun_e173.log` beside it), and
`check_dryrun_e173.py` read the eight resolved configurations
(`check_dryrun_e173.txt`): the executables, labels, options (Hash 64 and
Threads 1 on both sides here), clocks with their margins, games, seeds,
14 slots, no adjudication, and read 3's design `[0,3]`, normalized,
α = β = 0.05, 5,000 pairs. The command, about 6.5 hours (up to 8 if
read 3 ran to its cap):

```powershell
pwsh -NoProfile -File D:\code\rarog\local\analysis\artifacts\e173-2026-12-18\run_e173.ps1
```

`-Only head-stc,v280` (any of the keys) plays the named reads alone; the
order of reads in one command is fixed by the driver.

## Amendment 1 (2026-12-18, before any game): the reads pruned to what decides something

- **The decision** (maintainer, 2026-12-18, on the agent's list of what
  each read decides): the gate keeps two reads; reads 2 and 4 are
  dropped.

  | Read | Now | Why |
  |---|---|---|
  | 1, the head at `3+0.03` | **2,000 games** (was 4,000), seed 2026121811, first | It feeds one decision, whether the port stands below the head; at 2,000 games its 95% interval is about ±8.5 Elo, enough to tell a port 10 above or below from zero. |
  | 2, the head at `10+0.1` | **dropped** | It decides nothing beyond read 1's frozen use; the meter's `10+0.1` read (RAR-M99) carries the longer control. |
  | 3, the SPRT against 2.8.0 | unchanged, second | It lands the engine. |
  | 4, 2.8.0 at `10+0.1` | **dropped**: PROCESS's direction read (*Longer control*, item 6) waived for this unit by the maintainer | It catches a unit whose gain at `3+0.03` is a loss at `10+0.1`. Here its answer is known: at a predicted +88 its negative read was under 0.01, and every part read at `10+0.1` was positive (RAR-M96's port 17 better there than at `3+0.03`, the search fit +30.7, the clock fit +1.4). The meter's `10+0.1` read would show a scaling problem against Stockfish 16 HCE. |

- **What does not change:** the arms, read 1's and read 3's instruments,
  seeds, directories and harness, the predictions for reads 1 and 3, and
  the use of the readings for them (uses 1, 2, 3 and 5; use 3 now reads
  read 1 alone). Read 2's and read 4's predictions and use 4 are void,
  never scored.
- **The command:** one run of five reads, the gate's two first and the
  meter's three after them, about 2 hours 20 minutes (up to 4 if read 3
  ran to its cap). The driver `run_e173.ps1` is cut to them (SHA-256
  `A0CCED00…03C8B79B`); its `-DryRun` passed for all five
  (`dryrun_e173.log`), and `check_dryrun_e173.py` read the five resolved
  configurations as registered here and in RAR-M99's amendment
  (`check_dryrun_e173.txt`); the first dry run of eight reads is kept in
  `dryrun-8reads/` beside them.

```powershell
pwsh -NoProfile -File D:\code\rarog\local\analysis\artifacts\e173-2026-12-18\run_e173.ps1
```

## The readings (2026-12-18): the rebuilt engine is accepted, and reads above the old head

Played by the maintainer with the amended command, read 1 from 10:28 to
10:52 and read 3 to 11:02 local time. Read by the frozen lines above;
nothing was changed after a game. Progress lines of read 3 were looked at
while it played; they decided nothing.

**Identity, checked from the run records:** both runs `completed` with
exit 0, `host_idle_waived` false, the runner `8D24E00E…`; the resolved
configurations name the registered executables, whose SHA-256 still read
`3651848D…`, `A8F618A0…` and `39E06ADA…`, Hash 64 and Threads 1 on both
sides and no other option, `3000+30` with a 20 ms margin, seeds
2026121811 and 2026121813. No fault and no time loss in either.

| | Read 1: the port against the pre-rebuild head `3e7e777` | Read 3: the port against 2.8.0, SPRT `[0,3]` |
|---|---|---|
| Verdict | above the head, the interval +19.6 to +36.8 | **H1 accepted**, LLR 2.947 over the bound 2.944 |
| Games | 2,000 | 856 (28 more finished after the bound and are excluded) |
| Elo | **+28.2 ± 8.6** | +129.5 ± 17.4 at the stop |
| nElo | +50.4 ± 15.2 | +189.9 ± 23.3 |
| Pentanomial | [12, 182, 464, 316, 26] | [7, 31, 126, 178, 86] |
| The port's games | 602 won, 958 drawn, 440 lost | 431 won, 299 drawn, 126 lost |
| Node rate, the port and the base | 2.37 M and 2.03 M | 2.34 M and 1.85 M |
| Depth without mate scores, mean | 21.15 and 17.81 | 20.27 and 16.33 |
| Time a move | 64.2 and 65.4 ms | 67.4 and 69.9 ms |

Read 3's Elo is an estimate at the stop of a sequential test that ended
early, so it leans high; its verdict is the result, not its size. Read 1
is a fixed match and has no such bias.

### The prediction, scored

| Frozen | Read | |
|---|---|---|
| Read 1: +6 Elo, 80% band [−8, +20] | +28.2 ± 8.6 | **missed**, above the band |
| Its point estimate below zero, 0.3 | above | did not happen |
| Read 3: H1, 0.98 | H1 | happened |
| Inside 2,000 games, 0.85 | 856 | happened |
| The runner's Elo at the stop +88, band [+60, +115] | +129.5 ± 17.4 | **missed**, above the band, on an estimate that leans high |
| Reads 2 and 4 | not played (amendment 1) | void |

**Calibration:** the misses are in magnitude, and the assumption that
failed is the discount. The two fits' gains were cut by a quarter on the
ground that a gain read against the engine's own seeds transfers only in
part; summed whole, RAR-S148's −28.4 with +29.3 and +10.6 gives +11.5,
and the read stands 17 above even that, with the four reads' errors
together at ±14. So the discount was wrong in direction here, and
something beyond the sum is suggested, not shown. Candidates, none
tested: the harness's move numbers (RAR-S148 was played on Colosseum CLI
0.5.0, this on 0.6.0), the fits read on builds without PGO, and tables in
RAR-S148's games.

### Use, by the frozen rules

1. **Use 1 applies:** read 3 is at H1, so **the rebuilt engine is
   accepted on `search-rebuild`** at `7f8d772`, the evaluation, the
   search, the clock, the threads' code and the board together. It
   reaches `master` by the maintainer's merge.
2. **Use 3 does not fire:** read 1 is above zero, so the port's standing
   against the old head holds up no evaluation step.
3. The meter is read ([RAR-M99](RAR-M99.md)), so E.17.3 is done, and
   E.17 with it.

**Not read:** the port against 2.8.0 or the old head at `10+0.1`, and any
pair at four threads (amendment 1). Nothing here separates the board's
share, or either fit's, from the rest.

**Evidence layer:** Elo in games on the clock at `3+0.03`, one thread,
PGO builds, no tables.
