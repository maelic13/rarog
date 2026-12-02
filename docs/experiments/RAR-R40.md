# RAR-R40 — D.22: Rarog and Basilisk each against one fixed field at `3+0.03` and at `40/3`, from the same 400 openings, on fastchess, 16,000 games — REGISTERED 2026-12-02, before any game of the match; READ 2026-12-02: no reopen for either engine

Indexed under *4. Root search, time management and SMP* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-02 by the agent, after the field's
  time-loss check and before any game of the match. The maintainer runs
  the match from the machine's own terminal.
- **Kind:** observation with a frozen use (PLAN D.22). It accepts and
  rejects no change; its rule decides whether an engine's clock reopens.
- Disposition: observation — no reopen for either engine: Rarog Δ +7.5 [−3.3, +18.1], Basilisk +14.7 [+4.1, +25.2]; no time loss in 16,000 games; the cyclic control is read and D.20 stays closed.
- **Use, named before the read:** for each engine, whether its clock under
  `movestogo` is reopened. For Rarog a reopen is D.20's retry with the
  measured difference as its target, and the first candidate is
  Stockfish's growth of the cyclic share with the game's ply (below); for
  Basilisk the result goes to Basilisk's own roadmap. No reopen records the
  cyclic control as read and keeps D.20 closed.
- **Exposure:** every move at a `movestogo` control, which CCRL's 40/15
  sends; none at the rated pool's sudden-death controls.

## The question

Does an engine rate lower against the field under a cyclic control than
under `3+0.03`? Each engine's rating against the field is read at both
controls from the same openings against the same opponents, on one runner
and one host, and the two are differenced.

## What is known before

- **Rarog's cyclic budget front-loads already.** The base is the even share
  (`main / movestogo` plus the increment's share, `src/search/time.rs`,
  `budget`), but the soft bound's factors multiply it: in RAR-R36's 2,000
  games at `40/10` Rarog spent on average **1.38 times** the share a move
  with 20 to 40 moves to go, held 3,984 ms with 20 to go against an even
  5,000, and reached a period's last move with a median of 114 ms of 10 s
  (D.20's card, RAR-R37). Taking the front-loading out (RAR-R37's share of
  0.72) read **−32 ± 18 nElo** at `40/10` and −279 at `40/1` in self-play,
  though that repair also changed the hard bound.
- **Basilisk's evidence (imported, not Rarog's):** Basilisk spends by
  Stockfish's cyclic formula, `min((0.88 + ply / 116.4) / mtg, 0.88 * time
  / timeLeft) * timeLeft`, about 1.4 times the even share early in a
  period; replacing it with the plain even share lost at `40/3` in
  self-play (−10.1 ± 4.7 Elo, 5,764 games), and its 1,400 self-play games
  at `40/1` and `40/10` lost none on time (Basilisk's report, 2026-12-02).
  The remaining difference from Rarog's shape is the growth with the
  game's ply, larger multiples in later periods; nothing measured in Rarog
  points to it.
- **No read has set either engine against other engines under
  `movestogo`.** Self-play hides a weakness both arms share; this is the
  first read where the opponents' clocks differ.

## Binaries

| Entrant | File | SHA-256 | Options |
|---|---|---|---|
| Rarog `d22head` | `analysis/artifacts/d22-2026-12-02/bin/rarog-d22head-pext-pgo.exe` (a copy of `tools/test_engines/`'s, with its sidecar), `id name Rarog dev-20261201-886bae03` | `cd6b47c2147f7db9cd2cd11415456b55af5d17bba77988d18e39141c6efa905f` | defaults |
| Basilisk `c44-pass` | `analysis/artifacts/d22-2026-12-02/bin/basilisk-c44-pass-pext-pgo.exe` (a copy of Basilisk's `tools/test_engines/` file) | `40e1e6f6c46768232466e7bed067f51ebdeb3ac35339d4056727e25290f4249c` | defaults |
| Stockfish 16 HCE | `D:\chess\engines\stockfish-16-x64-bmi2-classical-pgo.exe` | `041396a4b14ec25bae0b57f90e917a17e7fceb1fbbab80859ee2ec3774d25442` | `Move Overhead=10`, `Use NNUE=false` |
| Stockfish 11 | `D:\chess\engines\stockfish\stockfish-11-x64-bmi2.exe` | `271b62dce0226789433a86cbad8a5a14a1dd06e846974d9501cfd82dd1da5b02` | `Move Overhead=10` |
| Berserk 4.7.0 HCE | `D:\chess\engines\berserk-4.7.0-hce-native-pgo.exe` | `2f1d85fa6e86315d1e03610e539e448aa750c9f697322c252bea73ad1e4257bf` | `MoveOverhead=10` |
| Ethereal 14.40 HCE | `D:\chess\engines\Ethereal-14.40-pext-pgo.exe` | `317a21dbe9a3c37d8e7b86843712ce061569cb8fc7bd94b0e08da1b69f74bcd8` | `MoveOverhead=10` |
| Komodo 14.1 | `D:\chess\engines\komodo\komodo-14.1-64bit-bmi2.exe` | `0d32bcbd0d4276219c74f1ca0aaaaaa004248e2c6f31c74a53f5b7697b4a77fd` | `Overhead ms=10`, `OwnBook=false` |

Rarog's file is a pext PGO build by `tools/build_test.ps1` of `886bae0`
(`d22`, the source of `master` at `4c91371`), `bench 13` 3,694,298 / EBF
2.324 on this file, the fingerprint. Basilisk's is current Basilisk master
as Basilisk reported it: `bench 13` 3,525,148 on this host (2026-12-02),
the hash reproduced. The field is RAR-M89's and RAR-M91's files with their
options (move overhead 10 ms, the fair-clock rule); every engine plays
Threads 1 and Hash 64. Every hash and every option's presence is checked
by the driver before each start.

## The field's time-loss check (before the registration)

Played by the agent on 2026-12-02 on the idle host (the maintainer's
word, and the driver's own check before every run: 0% to 1% CPU, no
engine, harness or build process), `run_d22.ps1 -Mode check` from the 15
openings of `openings_check.epd`, disjoint from the match's: each test
engine against each field engine, 10 openings with both colours at `40/3`
and 5 at `3+0.03`, 300 games. **No time loss by any engine:** every field
engine played 40 games at `40/3` and 20 at `3+0.03`, each test engine 100
and 50, every game ended by the rules (`results-check/`, `check.log`,
`check-read.txt`). The field is frozen as listed. These games are not the
match's and are not read for strength.

A first check the same day, with each test engine run as a fastchess
gauntlet against the five, also lost no game on time in 300, and its read
was refused: the openings were not shared across the pairings (*The
match*, *Design*; `results-check-gauntlet/`). The driver was changed to
one match a pairing and the check played again in full.

## The match

- **Runner:** fastchess alpha 1.8.0 (`tools/bin/fastchess.exe`), the only
  runner here with a moves-per-period clock (Colosseum CLI 0.5.0 has none);
  20 ms margin, as Rarog's earlier `movestogo` reads; 14 games at a time
  on the explicit physical-core list (`2,4,…,28`); no adjudication, no
  tablebases, no ponder.
- **Controls:** `3+0.03` and `40/3` (3 s for each 40 moves, repeating,
  no increment; about 75 ms a move over the kernel's 73-move games,
  against `3+0.03`'s 71).
- **Openings:** 400 lines drawn without replacement from
  `UHO_Lichess_4852_v1.epd` (SHA-256 `7a7f6470…644a`) by seed 20261202,
  `openings_match.epd` (SHA-256 `034536a3…6910`), written by
  `make_openings.py` before any game. Every test engine plays every
  opening once with each colour against every field engine, at both
  controls.
- **Design:** each fastchess run is one test engine against one field
  engine, a match of two, one opening a round in sequence. A gauntlet was
  tried first and refused by the reader: fastchess loads only as many
  openings as rounds and deals them out across the pairings, so each
  opponent saw two openings five times each (the first check above), and
  its gauntlet pairs two seeds with each other. Four blocks of 100
  openings; each block is played at `3+0.03` and then at `40/3`, Rarog's
  five matches and then Basilisk's, so a drift in the host's state falls
  on both controls. 200 games a run, eighty runs, **16,000 games**: 4,000
  a test engine a control, 400 a pairing a control.
- **The host:** before every run the driver waits until no engine,
  harness or build process runs and the CPU is under 15%; installs,
  updates and scans stay off the host for the whole match (D.20: an
  uninstall forfeited games at a period's end).
- **The command:** `run_d22.ps1 -Mode match`
  (`analysis/artifacts/d22-2026-12-02/`, SHA-256 in *Files*), from
  `D:\code\rarog` in the machine's own terminal. A finished
  run leaves a `.done` file and is skipped on a restart; an unfinished run
  is played again from its start. A crash, illegal move, disconnect or
  protocol error voids that run (`Assert-NoMatchAnomaly`); time losses are
  data.
- **Hours:** about 4.5 to 5 hours, from the first check's throughput
  (0.95 games a second at `40/3` and 1.1 at `3+0.03` with 14 at a time),
  with eighty run starts and their idle checks.

## Rules (frozen)

1. **The measure.** An engine's rating against the field under a control
   is the mean over the five field engines of its logistic Elo against
   each, from the score. **Δ** = rating at `40/3` − rating at `3+0.03`. Its
   95% interval is the percentile interval of 10,000 resamples (seed
   20261202) of the 400 openings with replacement, each drawn opening
   carrying all of that engine's games from it, both controls and every
   opponent. `d22_read.py` computes it; sides come from the `White` and
   `Black` tags, never from the order of moves.
2. **Reopen:** an engine whose Δ is below **−10** with the interval's upper
   end below zero reopens its clock. Otherwise its cyclic control is
   recorded as read and its clock stays closed. A rise is recorded and
   decides nothing.
3. **Time losses** are counted per engine and control and reported. A
   time loss by Rarog under `40/3` on a host shown idle (no install,
   update or scan in Windows' logs for that run) fires D.20's retry
   trigger whatever Δ says. A run in which Windows' logs show an install,
   update or scan is played again from its start before the read; the
   logs decide, not the results.
4. **Completeness:** the read requires all eighty runs, every opening
   played with both colours against every field engine at both controls
   (`d22_read.py` refuses otherwise). The match is not shortened after a
   game is seen.

**Power, my estimate from RAR-M90's pairs** (pentanomial spread against
Stockfish 16 HCE, 164 Elo a pair): about ±3.7 Elo a control for the
rating, about ±5.2 for Δ with the controls treated as independent (the
shared openings make it smaller), so the rule reads in effect Δ < −10.2.
A true drop of 20 reopens with probability about 0.97, 10 with 0.48, 5 with
0.16; no change with 0.025.

## PREDICTION (frozen before any game of the match)

- **Rarog:** Δ **−4**, 80% band **−16 to +6**; a reopen with probability
  **0.15**. Its spend already has the front-loaded shape Basilisk found
  better, and its self-play reads under `movestogo` found nothing to buy;
  the lean is negative because a period at `40/3` ends with about 1% of
  its clock for the last moves, a shared weakness self-play cannot show,
  and two of the five opponents run Stockfish's budget.
- **Basilisk:** Δ **−1**, band **−10 to +8**; a reopen with probability
  **0.07**: it runs Stockfish's cyclic budget.
- **Time losses:** none by Rarog or Basilisk (probability 0.8); a field
  engine's loss at `40/3` with probability 0.3 (the check showed none in 200).
- **Most likely failure:** a field engine whose clock handling at `40/3`
  moves the ratings of both test engines alike: it shifts both Δ and
  cancels in neither; the per-opponent rows show it.
- **Not answered:** whether a difference at `40/3` holds at CCRL's 40/15,
  five times longer; a reopen's research reads that first.

## Files

`analysis/artifacts/d22-2026-12-02/` (ignored): `run_d22.ps1` (the
driver), `d22_read.py` (the reader, with a self-test that recovers a known
Δ), `make_openings.py`, `openings_match.epd`, `openings_check.epd`, `bin/`,
`results-check/`, `results-check-gauntlet/`, `probe/` (fastchess's opening
assignment, two opponents), `build.log`.
SHA-256: `run_d22.ps1`
`5e6f33b5cad9e1e77e7d1864e5daf1b5c2489eb3fa3fb949672cd66bf0eec07e`,
`d22_read.py` `9de893bb2eba91c194521f751a29e835f4ea247888e057a6196a457874ef2d7f`,
`make_openings.py` `e1798d3fc352530c93320fecb9979fe9ddb63708dfa108c2daf5c09fec2352d3`,
`openings_match.epd`
`034536a38b0908ffb391f453f4ce3d95e5196277787151c8dde57e9ff2bc6910`,
`openings_check.epd`
`e9e4936610080a3217562107003a03c844c3614c9a3e5ff35c73777c4f48f2d1`.
The book is `tools/books/UHO_Lichess_4852_v1.epd`
(`7a7f6470615a69c6cf23d565417701d38732876f480af90d67b42abade35644a`,
2,632,036 lines).

## Result (read 2026-12-02)

The match ran 2026-12-02 from 14:56 to 18:30 UTC, all eighty runs, every
run checked by the driver for a crash, illegal move, disconnect or protocol
error and every host check before a run under 1.5% CPU. Windows' logs for
the match's window (Application `MsiInstaller`, System
`WindowsUpdateClient`, Defender's operational log, the AppX deployment
log; `host-events-match.txt`, `host-events-overlap.txt`) showed no MSI
install, no Defender scan, and package work inside three runs:
`k1-cyc-Basilisk-c44-Komodo-14.1` (16:40:25 to 16:42:58, 131 events: a
Store update of WhatsApp, DevHome staged, a failed CrossDevice install,
Windows Update downloading) and `k0-inc-Rarog-d22head-Ethereal-14.40-HCE`
and `k2-inc-Rarog-d22head-SF11` (four events each: failed deletions of a
removed package's files). By rule 3 the three were played again from their
start, 19:42 to 19:50 UTC, on the maintainer's word that the host was idle,
with no event of those kinds in that window (`host-events-replay.txt`);
the first runs are kept in `results-match-voided/`. A read of the first
eighty runs gave Δ +6.7 and +14.4 (`match-read-provisional.txt`) and is
superseded. The CBS servicing log was not read (the query named a provider
that log does not hold).

`d22_read.py match` on the eighty runs (`match-read.txt`, exit 0):

| Engine | Rating against the field, `3+0.03` | at `40/3` | Δ | 95% interval | Rule |
|---|---|---|---|---|---|
| Rarog `d22head` | −17.9 | −10.4 | **+7.5** | −3.3 to +18.1 | no reopen |
| Basilisk `c44-pass` | +63.2 | +77.9 | **+14.7** | +4.1 to +25.2 | no reopen |

Per opponent, Elo from 800 games a control (`3+0.03` → `40/3`):

| Opponent | Rarog | Basilisk |
|---|---|---|
| Stockfish 16 HCE | −99.5 → −99.5 | −27.9 → −3.5 |
| Stockfish 11 | −48.5 → −53.8 | +34.0 → +44.5 |
| Berserk 4.7.0 HCE | −32.7 → +20.9 | +54.3 → +86.9 |
| Ethereal 14.40 HCE | +34.4 → +37.1 | +116.2 → +121.1 |
| Komodo 14.1 | +56.5 → +43.2 | +139.5 → +140.5 |

**Time losses: none** by any engine in 16,000 games, 8,000 at each control;
every game ended by the rules. D.20's retry trigger did not fire.

**Reading.** Neither engine rates lower under `40/3`; by rule 2 the cyclic
control is read for both, Rarog's clock stays closed and D.20 with it.
Both rise, and most of the rise is against one field engine: against
Berserk 4.7.0 HCE Rarog gains 54 and Basilisk 33 at `40/3`, the shared
shift the prediction named as the likeliest failure. That Berserk's own
clock handling at `40/3` causes it is a hypothesis read from these rows,
untested. Without Berserk, Rarog's Δ over
the other four is −4.0 and Basilisk's +10.2 (not the rule; with intervals
in *After the read*). A rise decides nothing (rule 2); Basilisk's
goes to Basilisk's roadmap. Not answered: CCRL's 40/15, five times longer.

**After the read** (2026-12-02, asked by the maintainer after the
per-opponent rows were seen; not a rule and decides nothing): the frozen
reader's measure and resampling (same seed), once with Berserk 4.7.0 HCE
left out of the field and once as Basilisk's Δ less Rarog's, both engines
resampled by the same openings (`posthoc_no_berserk.py`,
`posthoc_pair.py`, `posthoc.txt`; the all-five lines reproduce the read).

| Field | Rarog Δ | Basilisk Δ | Basilisk's Δ less Rarog's |
|---|---|---|---|
| All five (the rule's) | +7.5 (−3.3 to +18.1) | +14.7 (+4.1 to +25.2) | +7.2 (−7.6 to +22.3) |
| Without Berserk | −4.0 (−16.4 to +7.9) | +10.2 (−1.6 to +21.9) | +14.2 (−2.5 to +31.7) |

Without Berserk, Rarog is level between the controls (25% of resamples
above zero) and still far from the reopen line; Basilisk leans up (96%
above zero), its interval just reaching below zero. That Basilisk's
clock gains more than Rarog's under `40/3` is not shown at 95% either way,
and the two engines differ in more than their clocks. The one difference
left between the budgets, Stockfish's growth of the cyclic share with the
game's ply, goes to PLAN H.3 as a prior with a retry trigger (EXPERIMENTS,
*Open retry map*), not to a step now.

**Calibration.** Rarog: predicted −4 (80% band −16 to +6), read +7.5, just
above the band; a reopen at 0.15, none. Basilisk: predicted −1 (−10 to +8),
read +14.7, above the band; a reopen at 0.07, none. Both predictions were
low by a similar amount (11.5 and 15.7), as a field-wide shift would make
them. The miss is in sign for Rarog, in magnitude for both, and in
confidence: both reads fell outside their 80% bands. The failed
assumption is Rarog's lean, that a period's last moves at `40/3` cost the
test engines something self-play cannot show; nothing here shows that
cost. What moved both Δ is, as far as these rows show, on the field's
side, which the prediction named as its likeliest failure but did not
price into its central values. Time losses: none by the test engines at
0.8, right; a field engine's loss at 0.3, none.

Result files, in `analysis/artifacts/d22-2026-12-02/` (ignored):
`results-match/` (eighty PGNs, logs and `.done` stamps), `results-match-voided/`,
`replay.log`, `match-read.txt`, `match-read-provisional.txt`,
`host-events-match.txt`, `host-events-overlap.txt`, `host-events-replay.txt`,
and *After the read*'s `posthoc_no_berserk.py`, `posthoc_pair.py`,
`posthoc.txt`.
