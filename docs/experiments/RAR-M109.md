# RAR-M109 — The shake-down network against the classical engine at equal nodes: a sanity check of the whole pipe — REGISTERED 2026-12-28, before its first game; PLAYED 2026-12-28: −114.8 ± 14.4 Elo

Indexed under *2. Measurement, harness and tuning* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-28 for PLAN F.4 by the agent, acting
  for the maintainer overnight.
- **Why:** before hours are spent training on the pilot corpus (RAR-M108),
  one cheap check that the chain, pack, stream, trainer, export, loader and
  fast evaluation, yields a network that plays chess. F.0's card names a
  fault in the pipeline first among the most likely failures of the first
  network (`analysis/f0_network_card_2026-12-27.md`, section 9).
- **Kind:** a fixed read of games: one run, no stopping rule on the result.
  It accepts and rejects nothing.
- **It is not a strength claim:** equal nodes and not equal time, labels as
  printed, most of them window bounds, and one seed.
- Disposition: observation — played 2026-12-28: −114.8 ± 14.4 Elo for the network at equal nodes over 2,000 games, above the fault line of −250, so the pipe is not treated as faulty; no strength claim
- **Engines,** both clean PGO `pext` builds by `rustc 1.101.0`:

| Arm | What it is | SHA-256 |
|---|---|---|
| A | the pilot's engine, `Rarog dev-20261228-db974934`, the classical evaluation | `13EEB55207C1A6B1726AA3A50E4F7E76AC2307528CFF13A48DE5831A5346BC0F` |
| B | `53311322` with the shake-down's one-pass network embedded, `Rarog dev-20261228-53311322`, `bench 13` 2,529,206 read twice; its file and sidecar name the network | `6980083BDF0991835026EAC96BAFBB099E02676B71DAC8DF537C9C8392EA3E25` |

- **The network:** `b9965177441c.net`, 1,024 wide, 1,607,872 bytes, SHA-256
  `b9965177441c4026a58ec512ad11364cba5822e097e61e3b68ed3c4812ffa7ae`, under
  `local/analysis/artifacts/f4-shakedown-2026-12-28/sanity/`. Trained in one
  pass over 35,307,520 rows of 640,000 old self-play games, `K` 166, result
  weight 0.75 (λ 0.25), seed 1. On a sample of 58,295 rows its validation
  loss is 0.0645 against results and 0.0149 against scores.
  `tools/netref.py check` passes it, with its arithmetic inside 32 bits; its
  largest output weight is 57 in size, so it takes the fast path, and its
  largest accumulator bound is 5,050.
- **Conditions:** `SoftNodeLimit` 8,000 and `go nodes` 64,000 for both
  engines, one thread, `Hash` 16, no adjudication. 2,000 games: 1,000
  openings, each played with both colours. The openings are 250,001 to
  251,000 of `random-300k.epd` in its shuffled order under seed 1; the
  pilot's 80 chunks use 1 to 200,000 of that order. Limits are in nodes, so
  the host's load changes no game.
- **Instrument:** Colosseum CLI through the project's tools; its own figure
  and interval are quoted.
- **Evidence:** `local/analysis/artifacts/m109-sanity-2026-12-28/`: the two
  engines, the cut book with its check, the check build and the trial.

## Added before the registered run, 2026-12-28

- **Engine B's evaluation.** Its own binary has no check command:
  `check_network` came with the later commit `0a4d88ef`. A second build, of
  that commit with the same network, SHA-256
  `61E0A57BA86632A5361CD3FAB6158C18DE78554CB04A6ABF9146E5FA802D5504` and the
  same `bench 13` of 2,529,206, passed it on 235,904 positions: "every
  position evaluates as it does from nothing". That is strong evidence about
  B's evaluation, and not a check run in B's own binary.
- **The openings** are cut into a book of their own,
  `random-300k-seed1-250001-251000.epd`, by the runner's own order
  (`book slice --order random --seed 1`), SHA-256
  `5808105E406DDE74EED2E36B6C5F9E87604ED2339FA44745F04AAC5F07380835`. That
  order was held against the 200 dry-run games and a 20-game run from
  opening 191, equal in all 220. None of the 1,000 is among the first
  200,000, the pilot's.
- **The command:** `tools/colosseum.py match`, `--nodes 64000`,
  `SoftNodeLimit=8000`, `Hash` 16, one thread, 2,000 games, 15 at once,
  match seed 1, which only orders the openings. `--allow-busy`, because the
  pilot runs beside it; the manifest records the waiver.
- **Letters:** the runner's engine A is the network, this record's B, so the
  Elo it reports is already the network minus the classical engine.
- **Twenty of the 2,000 games are not blind.** A trial of the wire, 20 games,
  was played by the agent's mistake on 10 of the registered openings, both
  colours, at the same seed, after the prediction was frozen and before this
  was written. The network won 7, drew 1 and lost 12, −88.7 ± 148.3 Elo by
  the runner. Nodes fix the games, so the registered run plays those 20
  again. They stay in: to leave out or replace games after seeing them would
  change the contract. The prediction is not changed.

## PRE-REGISTERED PREDICTION (frozen 2026-12-28)

| Quantity | Predicted | Band (eight in ten) |
|---|---|---|
| B minus A at equal nodes | +20 Elo | -120 to +150 |

Confidence is low: no network of Rarog has played.

## What hangs on it

- Below -250 Elo, the result is treated as a fault in the pipe, which is
  found before any training on the pilot's games.
- Anything above that changes nothing on this night and is reported with its
  interval.

## RESULT, 2026-12-28

Played from 05:15:29 to 05:21:13, after `947c1276`, beside the pilot. All
2,000 games completed; no fault, no abnormal game. The runner's figures, its
engine A being the network:

| | |
|---|---|
| Network | 543 won, 1,181 lost, 276 drawn |
| Elo | **−114.8 ± 14.4** |
| nElo | −130.9 ± 15.2 |
| Ptnml | [341, 157, 360, 83, 59] |
| Nodes a move, mean | network 15,547, classical 15,474 |
| Moves at the cap | network 1.69%, classical 1.78% |
| Depth without mate scores, mean | network 11.20, classical 11.60 |

The nodes were equal, as the match asks. The 20 games seen in the trial came
out identical, by result, move, score, depth and nodes.

**By the registered rule** the line of −250 is not reached: the pipe is not
treated as faulty, and nothing changes on this night.

**What it says.** The chain works from end to end, and this first network is
weak: 115 Elo below the classical evaluation at equal nodes. It was trained
for one pass on 35.3 million rows of the 640,000 old games with their labels
as printed. 98.7% of those games' plies ended at the hard node cap, where by
RAR-M107's count most last scores are window bounds. It used one scale `K`
though four of the eight outputs fit scales more than 15% from it, one seed,
and the first recipe tried. Which of these costs what is not known.

**What it does not say.** It does not measure the architecture, the pilot's
labels, or strength at equal time, where the network engine also searches
fewer nodes a second (RAR-P88).

**For F.4:** the next network is trained on the pilot's exact labels. A clear
gain over this figure under the same conditions is the first thing to look
for. That comparison is not registered here.

## PREDICTION CALIBRATION

| Predicted | Read | |
|---|---|---|
| +20 Elo, −120 to +150 | −114.8 ± 14.4 | inside the band at its lower edge, 135 below the centre; the sign was wrong |

The read's interval reaches past the band's lower end.

SHA-256, in the evidence folder: `run/result.json`
B03448672A4DBF57CA1AAAD855C354DA478F6E9ED9D2A835AEC19E0C3F5C693B,
`run/games.pgn`
8EB7858F9139634656978F610CB61ADAAC696667EDD8F2D58A8351F028ABE541, the run's
manifest in `run-manifest/`
C646C968739C148B02ABDB9D58E53578EA9D24393C93BA776775E24BF918D045.

**Closed** as an observation; it opens no retry.
