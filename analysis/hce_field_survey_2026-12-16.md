# Hand-crafted field survey, 2026-12-16: TCEC Season 30's HCE division, four engines added, what they teach

The maintainer found TCEC Season 30's division for hand-crafted engines
(July 2026) and decided on 2026-12-16 to add its leading engines to
Rarog's hand-crafted field, each at its newest version that is still
hand-crafted and stronger than the one TCEC played. This note holds the
event's result, the four engines added (versions, builds, hashes, seed
ratings), what each engine is and where it comes from, and every finding
worth testing in Rarog, each placed in PLAN. Nothing here is a measurement
of Rarog; every Elo figure below is another engine's own test against its
own previous version, a prior that orders Rarog's tests and accepts nothing.

The source reads were done read-only through GitHub's API at the commits
named in section 2; no other engine's code was copied, and none is in the
tree (`docs/rules/evidence.md`).

## 1. The event

21 engines, a double round robin, 40 games each, 420 games. Time control,
hardware and threads are not published anywhere reachable (tcec-chess.com's
archive and the chessdom wiki gave nothing; the season's PGN is not yet in
TCEC's `tcecgames` repository). Final table from tcec-chess.com's standings
page (maintainer's screenshot, 2026-12-16):

| # | Engine as TCEC named it | Points / 40 | Elo over the field's average, from the score |
|---|---|---|---|
| 1 | StockfishClassical 202007311012 | 29 | +168 |
| 2-4 | Weiss 2.1-dev-95b0951, Lynx 1.11.0-dev-edbae92a, Clockwork 20260705-7f4099f | 27 | +127 |
| 5-6 | EtherealHCE 14.40, Sirius 3bedea6e | 25.5 | +98 |
| 7 | GinkgoHCE 5.71 | 25 | +89 |
| 8 | Komodo 14.1 | 24.5 | +80 |
| 9 | RubiChessHCE 20260308 | 23 | +52 |
| 10-11 | Stash 37.24, c4ke 3.0 | 22 | +35 |
| 12-21 | Northphrax, Potential, IgelHCE, HeimdallHCE, RenegadeHCE, ice4, WaspHCE, 4k.c, Cheese, SerendipityHCE | 20.5 to 3 | |

The last column is 400·log10(p/(1−p)) of each score; the page's own Elo
column is TCEC's running rating across seasons, not this event. At 40
games an engine's performance is uncertain by about ±95 Elo (95%), so
places 2 to 9 are not ordered by this event.

**Bridge to Rarog's scale.** Ethereal 14.40 HCE and Komodo 14.1 played
both here and in Rarog's fields, at about 3,467 and 3,469 on RAR-M89's
scale (RAR-M89, RAR-M91). TCEC's Stockfish of July 2020 finished about 70
above Ethereal, where Stockfish 11 stands in Rarog's field (3,540), so
the two scales agree. Stockfish 16 HCE (3,600, RAR-M95) and Berserk
4.7.0 HCE (3,538) did not play: the event does not reach Rarog's top.

## 2. The engines added

All four are hand-crafted at the commit used: no network file in the
tree and no network option, checked in the source at that commit.

| Engine | TCEC version | Version added | Why this one | Licence |
|---|---|---|---|---|
| Weiss | `95b0951` | master `c735b8f` (2026-08-13), 8 commits later | three changes passed its author's tests after TCEC's build, about +6 at 10+0.1 and +7 at 60+0.6 by their own sum | GPL-3.0 |
| Lynx | `edbae92a` | main `85f0be30` (2026-12-15), 211 commits later | many passed changes (staged move generation +9.1, TT buckets, root ordering +6.4, among others); not summed | MIT |
| Clockwork | `7f4099f` | main `4194bd68` (2026-12-09), 23 commits later | the passed changes after TCEC's build sum to about +25 at 8+0.08, by a naive sum | AGPL-3.0 |
| Sirius | `3bedea6e` | main `c2abbc57` (2026-11-26), 3 commits later | three small changes, no published results; no worse than TCEC's build | none |
| Ginkgo | 5.71 | **not added** | the HCE build was private to TCEC; Ginkgo is closed source and its public releases use a network. The maintainer may ask its author | closed |

**Builds** (2026-12-16, MSYS2 Clang 23.1.7 and GCC 16.2.0, .NET SDK
11.0.101, on the 5950X), installed directly in `D:\chess\engines`:

| File | SHA-256 | Recipe | `id name` |
|---|---|---|---|
| `weiss-2.1-dev-c735b8f-pext-pgo.exe` | `ec81cd42…` | `src/`: `mingw32-make CC=gcc pgo LIBS="-pthread -lm -lwsock32 -static"` (the upstream PGO target, `-march=native`, PEXT on Zen 3; `-static` added so no MSYS2 runtime library is needed) | Weiss 2.1-dev (c735b8f) |
| `sirius-dev-c2abbc57-native-pgo.exe` | `554bce83…` | `clang++ -std=c++20 -O3 -flto -DNDEBUG -march=native -fuse-ld=lld -static` over the Makefile's sources, with an instrumented pass (`-fprofile-instr-generate`, `sirius bench`, `llvm-profdata merge`, `-fprofile-instr-use`) that upstream lacks; the profiling bench read 6,236,727 nodes, the commit's own count | Sirius 9.0 |
| `clockwork-dev-20261209-4194bd68-native.exe` | `60413687…` | `cmake -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_CXX_COMPILER=clang++ -DCLOCKWORK_MARCH_TARGET=native`, the upstream release build (LTO, static). Its bench count equals the official `x86-64-v3` prerelease of the same commit (11,536,935), and it ran faster in three alternated benches on a host that was not idle: a choice, not a measurement | Clockwork 20261209-4194bd6 |
| `lynx-1.11.0-dev-85f0be30-win-x64.exe` | `4887a053…` | `dotnet publish src/Lynx.Cli/Lynx.Cli.csproj --runtime win-x64 --self-contained -p:Optimized=true -p:DeterministicBuild=true -p:ReleaseBuild=true`, the release workflow's command (single file, tiered PGO in the runtime; upstream builds no native AOT for Windows) | Lynx 1.11.0 |

Each answered `uci` and `isready` and searched to depth 8 from its final
location, in an empty working folder, writing no file. Full hashes and
the probe outputs are in `local/analysis/artifacts/hce-field-2026-12-16/`.

**Colosseum** (`%APPDATA%\Colosseum\config\engines.json`, backed up as
`engines.json.bak-2026-12-16`, 76 entries to 80): the seed ratings below
are on RAR-M89's scale, from TCEC's score over Ethereal 14.40 plus the
gains above, cross-checked against CCRL Blitz through RAR-M75's mapping
(Sirius 9.0 3,537 and Lynx 1.11.0 3,374 on CCRL Blitz). They are seeds
with ±50 to ±100 of doubt; the field round robin replaces them.

| Engine | Seed | Options set |
|---|---|---|
| Weiss | 3,500 | none; it has no overhead option and reserves 6 ms itself |
| Lynx | 3,470 | `MoveOverhead` 10 (default 50), PROCESS's fair-clock rule |
| Clockwork | 3,500 | none; no overhead option, a fixed 50 ms reserve in its source that only a source edit changes, which may cost it at `3+0.03` |
| Sirius | 3,490 | `MoveOverhead` 10 (its default) |

Not yet done: a short `3+0.03` smoke of each against Ethereal 14.40 for
time losses (Lynx's runtime and Clockwork's reserve are the risks), which
needs an idle host and is the maintainer's to start.

## 3. What they are and where they come from

| Engine | Origin | What may cross (PROCESS, *The independence boundary*) |
|---|---|---|
| Clockwork | Written from scratch in C++20 from June 2025 by a group of engine authors (Sirius's among them). Ideas credited in its pull requests to Stockfish's classical evaluation, Perseus and Weiss. Its own incremental attack tables | AGPL: ideas only |
| Sirius | Written from scratch from 2023 by one author. Ideas credited to Stockfish's classical evaluation, Ethereal, Berserk, Weiss and Stash. Its tuner is a separate repository, Sirius-Tune-2 (MIT, `ecbfc586`) | No licence, all rights reserved: ideas only |
| Weiss | Begun from VICE in 2019 and rewritten. Its fitting method is Ethereal's (Andrew Grant's paper), its search ideas Stockfish's | GPL-3.0: by licence it could be a donor, which needs the maintainer's decision as Triumviratus had |
| Lynx | C#, from the tutorial lineage of chessprogramming.org. Ideas credited in comments to Sirius, Stormphrax, Potential and others. Its tuner is a fork of a public Texel tuner (GPL-3.0) | MIT: compatible |

None is derived from Stockfish's code; each takes ideas from Stockfish's
classical evaluation. None has an evaluation or a search stronger than
Stockfish's: TCEC's July 2020 Stockfish beat all four, and Clockwork's own
README puts hand-crafted engines 50 to 150 short of Stockfish 11. Their
searches hold nothing Rarog's port of Stockfish's development search
lacks. What they offer is a way of fitting, a few forms and one
structure.

## 4. Findings and where each is placed

**F1. Fit the whole evaluation in one pass, its nonlinear parts
included.** Clockwork writes its evaluation once over a parameter type
that records a tape, so one backward pass gives the gradient of every
constant: the linear terms, king safety's inputs together with the
bounded curve they pass through, the imbalance table, the winnable term
and the scale factors. Sirius's tuner does the same for king safety with
an exact derivative through its square, and clamps the complexity term's
gradient where the clamp binds. Stockfish's classical constants came from
hand tuning and game tests, never from a static fit over positions. Rarog's handbook
alternates a dedicated king-safety pass with the linear pass
(`analysis/texel_fitting_handbook.md`, its stages 2 to 4), and E.4.4's
tuning table puts king danger's inputs and threshold into games
(`analysis/e_replan_2026-12-04.md`). Placed: **E.9.1** (a joint fit is a
candidate the admissibility test reads) and **E.9.2** (the port's trace
carries the derivative through king danger, the winnable term and the
scale, or says why not). Weiss is the counter-example: it holds king
danger fixed in its fit and tunes it by games. *Read 2026-12-20*
(RAR-E83): the port's king danger refitted on its own games gains +0.404%
of held-out loss on 85,156 field games, so it joins E.9.3's first cycle
as a candidate arm and E.9.2's trace carries its derivative; the other
non-linear parts were not read.

**F2. The fitting recipe and the data.** All three fitters label by game
result alone, keep quiet positions only, and resample to a set spread of
game phases (Clockwork and Sirius; Sirius calls it new). Clockwork starts
from zero each time with AdamW and a cosine learning-rate schedule; its
data upgrades were worth +5 to +12 each. Sirius's own-data corpus read
−0.2 ± 1.6 at 8+0.08 and +7.0 ± 3.6 at 40+0.4 against public data. Lynx
tuned one engine on each public corpus in turn and ranked them, with
lichess-big3 first; Rarog's own-data rule makes that a reference only.
Placed: **E.9.3** (phase resampling of the cycle's corpus, read on held-out
loss before the fit) and **F.4.1**.

**F3. A bounded curve for king safety.** Clockwork sums linear features
(attacked squares of the king's two rings by attacker type, the flank's
attacked and defended squares counted once and twice, shelter and storm)
and passes the sum through a fitted S-curve whose height and offset are
fitted per phase: +9.6 ± 4.5 at 8+0.08 and +9.8 ± 4.4 at 40+0.4 over its
earlier form. Stockfish's king danger is an unbounded square with fixed
weights. Placed: **E.8**, as a candidate structure, its static signal read
on the port's corpus before any code; it needs F1 to fit. *Read 2026-12-20*
(RAR-E81): the curve adds +0.015% of held-out loss against a line of +0.10%
and is not taken; its inputs reach the line as plain linear terms and go to
**E.9.4.1**.

**F4. Forms that price two things together.** Placed: **E.9.4.1**, each
family by its zero-game kill read:
- threats by attacker and victim, split by whether the victim is
  defended (Sirius +16.6 ± 7.7 and Lynx +7.0, both from bases weaker
  than Stockfish's threats);
- pinned pieces and discovered-check blockers by their type and the
  slider's, inside king safety (Sirius +4.6 ± 2.9); Stockfish counts
  blockers without types;
- the imbalance as a fully fitted table over count differences and
  count totals (Clockwork +9.5 ± 4.5), a reparametrisation of Stockfish's
  quadratic imbalance;
- threats priced by side to move (Clockwork +2.0, +2.4: small);
- a second mobility table for rooks and queens over an area that also
  excludes squares attacked by lesser pieces (Clockwork);
- passed pawns graded by how much of their path is covered (Clockwork,
  Sirius).

**F5. King-bucketed piece-square tables.** Lynx prices each piece on each
square by the bucket of its own king and of the enemy king (23 buckets
each, piece values bucketed too): its largest evaluation gains (+38.7 for
the enemy king's buckets, +20.9 and +17.6 for the first layouts), from a
base without them. It is close to a linear network with no hidden layer.
**Recommended against inside Phase E**: hundreds of thousands of
constants need a corpus Phase E does not have, it overlaps king safety,
and it blurs what the gate calls hand-crafted. Placed: **F.4.1**, a
candidate structure for the classical refit on F.4's data.

**F6. Incremental attack tables.** Clockwork keeps attack tables
incrementally with vector instructions (its AVX-512 path read +21 at
8+0.08). Placed: **E.6**, as an idea for the evaluation's entry cost if a
pass is needed past E.6.1's 10 ns rule; ideas only.

**F7. Not taken.** Their searches (Rarog holds node parity with
Stockfish's development search, E.15); Weiss's trend term (Stockfish's
dynamic contempt, since dropped) and its open-line king danger (its king
safety is its weakest part); Lynx's .NET speed work.

**F8. The field.** Weiss, Lynx, Clockwork and Sirius are candidates for
the field of **E.11.2**'s item 3, screened into it before any gate game
by a round robin with RAR-M95's bridges (Ethereal 14.40 HCE, Berserk
4.7.0 HCE, Stockfish 11).

## 5. Basilisk

The same findings were handed to Basilisk's session on 2026-12-16, for
Basilisk to place in its own PLAN under its own boundary.
