# RAR-O16 — Stockfish's last classical evaluation before its network, inside Rarog's search, against Rarog at equal nodes: are the donor's later terms worth porting? — REGISTERED 2026-12-20

Indexed under *3. Search and selectivity › Search-oracle observations* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-20 (PLAN E.8), before any scored game.
  The instrument and the registration are the agent's; the match is the
  maintainer's, about 40 minutes.
- **Kind:** observation, one fixed match at equal nodes. It accepts no change
  and lands no code.
- Disposition: observation — played 2026-12-20: the later evaluation reads **+6.3 ± 9.5 Elo** over Rarog's at equal nodes, under the +10 line, so the donor's later terms are not ported (use 1).
- **Research question:** Rarog plays Stockfish 11's evaluation. Between it and
  `9587eeeb`, the last master before the network was merged, 24 changes to
  the evaluation passed Stockfish's own gain tests. Is that later evaluation
  stronger inside Rarog's search, by enough to pay for a port?
- **Hypothesis:** it is stronger by a few Elo, as its tests say.
  *Competing:* (1) the gains were made with Stockfish's search of 2020 and do
  not carry over; (2) Rarog's search is fitted to Stockfish 11's evaluation
  (RAR-S149), so any other plays under constants made for this one and reads
  low. The match cannot tell (2) from (1); see *Confounds*.
- **The instrument:** `tools/donor-eval/` with `--features sf9587,clock0`.
  `Eval::evaluate` at contempt 0 and halfmove clock 0, where `9587eeeb` is a
  function of the position alone, replaces the engine's evaluation; the
  search damps both by the clock in the same way. Checked on 2026-12-20:
  - the commit's own engine gives its message's bench, 4,746,616;
  - the bridge equals the commit's FEN setter on all 356,719 positions of
    RAR-E76's pool, and its `eval` command on 60,000 of them;
  - the hook is live and exact: the `sf_11` bridge gives the engine's own
    `bench 13`, 1,951,663, its 931,409 evaluations equal to the engine's, and
    the `9587eeeb` bridge gives 1,842,225 / EBF 2.213.
- **The scale:** RAR-O13's rule, each evaluation's K on `hce-v4-tb`'s 194,444
  validation rows: the engine's 1.62789, `9587eeeb`'s 1.14433, so 720/1024.
- **Arms,** both `pext` without PGO from `998b92d`, since equal nodes do not
  read code generation and the bridge cannot be built with it:

  | Name | File under `tools/test_engines/` | SHA-256 | `bench 13` |
  |---|---|---|---:|
  | `e8base` | `rarog-e8base-pext-nopgo.exe` | `35D7FFBA…69C156` | 1,951,663 |
  | `e8-sf9587c0` | `rarog-e8-sf9587c0/rarog-e8-sf9587c0.exe` | `FEF6C90E…3D5F27` | 1,842,225 |
  | its library | `rarog-e8-sf9587c0/sf9587_eval.dll` | `AD29352D…8F1462` | |

  The donor's patch, `local/tools/donor-eval/sf9587-bridge.patch`, is
  `91CC7FC6…BB7CE2`.
- **The read:** Colosseum CLI 0.6.0 as pinned, `-Mode match -ForeignB`,
  **160,000 nodes a move** (about what Rarog searches a move at `3+0.03`;
  RAR-M99 read 153,563, before E.6's 5%), **2,000 games** as PLAN sets, Hash
  64, one thread, 14 at a time, the UHO book in random order, seed 2026122001,
  no adjudication, no tables.
- **Precision:** about ±10 Elo at 95%, from RAR-O14's ±10.8. A true +10 passes
  the line half the time, a true +4 about one time in eight, a true +19 about
  19 in 20.

## Use of the reading, frozen (PLAN, E.8)

The point estimate of `e8-sf9587c0` over `e8base` decides; its interval is
reported beside it.

1. **Under +10 Elo:** the later terms are not ported, and this part of E.8
   closes. They would cost about 4% more of a node, some 7 Elo at RAR-M92's
   price, which the line allows for.
2. **At or above +10:** a card picks the terms by their static signal on the
   port's own positions and ports them as one cluster, gated as an evaluation
   change. Planning prior for that cluster: 0 to +12 Elo.

**Validity:** the run completes at 2,000 games within the runner's allowance
of faults. **Stop rule:** one match, no early stop, no extension, no second
seed.

**Confounds:** the search's constants were tuned on the evaluation the base
plays, so the donor's arm plays at a disadvantage of unknown size, and a
reading a little under the line is not proof that a fitted port would gain
nothing. The line stands all the same: it decides whether to spend sessions on
a port, not whether the terms are good. Equal nodes hide the terms' cost, in
the donor's favour.

## PRE-REGISTERED PREDICTION (frozen 2026-12-20)

- `e8-sf9587c0` over `e8base`: **+3 Elo, 80% band [−11, +17]**. At or above
  +10: **0.25**.
- *Basis:* `sf_16`'s evaluation read +5.9 over `sf_11`'s with an interval of
  about ±15 in the old kernel, between two matches (RAR-O13); Basilisk's games
  put `sf_16` and `9587eeeb` level within 8, a prior; a few Elo off for a
  search fitted to the other arm.
- *Exposure:* the two benches and the two Ks above. A 28-game smoke under
  other names (seed 7) ended with no fault and no abnormal game; it was read
  for those lines only and its score was not looked at.
- *Most likely failure:* the fitted search costs the donor more than a few
  Elo, and the reading is below zero.

## The command

`local/analysis/artifacts/e8-2026-12-20/run_o16.ps1` (ignored; SHA-256
`A7322BD5…C0B93E`) checks the three hashes, refuses a directory that
already holds games, and retries only a start refused for a busy host. Its
`-DryRun` passed every check on 2026-12-20. The games go to
`local/tools/results/rar-o16-sf9587c0`.

```powershell
pwsh -NoProfile -File D:\code\rarog\local\analysis\artifacts\e8-2026-12-20\run_o16.ps1
```

## RESULT — played 2026-12-20, read the same day: +6.3 ± 9.5, under the line

Played by the maintainer through `run_o16.ps1` from 14:31 to 14:55 local
time, from the registration commit `8bea4d6` with a clean tree. Manifest
`local/tools/results/colosseum_match_rar-o16-sf9587c0_20261220_143127.manifest.txt`.

**Validity, from the manifest:** `run_status: completed`, exit 0, 2,000
scored games in 1,000 pairs, the pentanomial recount agreeing; no fault, no
time loss, no abnormal game; `host_idle_waived: False`, the host 0.5% busy at
the start. The binaries, the base's revision and bench, the runner, the seed,
Hash 64 and one thread are the registered ones, and the three files still
hash as registered. `games.pgn` is `48A28CFC…DA00C`.

Colosseum reports the base as engine A: `Elo -6.3 +/- 9.5; nElo -10.0 +/-
15.2 over 2000 paired games`, pentanomial [41, 245, 463, 211, 40], 564 won,
836 drawn, 600 lost. The other way round:

| `e8-sf9587c0` over `e8base` | |
|---|---|
| Elo | **+6.3 ± 9.5** [−3.2, +15.8] |
| nElo | +10.0 ± 15.2 |
| Games | 600 won, 836 drawn, 564 lost |
| Nodes a move, both arms | 157,287 and 157,281 |
| Depth without mate scores, both arms | 20.73 and 20.74 |

**The frozen use:** +6.3 is under +10, so **use 1: the later terms are not
ported, and this part of E.8 closes.**

**What it does not show.** The interval holds both zero and +10, so the later
evaluation is neither shown to be stronger nor shown to be worth under +10.
The line was a price, not a test: at about 4% more of a node, some 7 Elo at
RAR-M92's price, the point estimate leaves nothing over on the clock
(inferred, not played). The base's search is fitted to the base's evaluation,
which holds the reading down by an amount this match cannot give. The donor
arm's 77.8 ms a move against 63.1 holds the bridge's own work and is not the
terms' cost.

## PREDICTION CALIBRATION

**+3 [−11, +17]** predicted, +6.3 read: inside, 3.3 above the centre. At or
above +10, 0.25 stated: it did not happen. The most likely failure named, a
reading below zero, did not happen either. It agrees with RAR-O13's +5.9 for
`sf_16` over `sf_11`, which two separate matches gave with an interval of
about ±15.

**Retry trigger:** none for the whole evaluation. A single later term returns
only if E.9's work on the port's own games finds a residual it describes.
