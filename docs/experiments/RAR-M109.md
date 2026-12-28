# RAR-M109 — The shake-down network against the classical engine at equal nodes: a sanity check of the whole pipe — REGISTERED 2026-12-28, before its first game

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
- Disposition: open — registered 2026-12-28, before its first game
- **Engines,** both clean PGO `pext` builds by `rustc 1.101.0`:

| Arm | What it is | SHA-256 |
|---|---|---|
| A | the pilot's engine, `Rarog dev-20261228-db974934`, the classical evaluation | `13EEB55207C1A6B1726AA3A50E4F7E76AC2307528CFF13A48DE5831A5346BC0F` |
| B | `53311322` with the shake-down's one-pass network embedded | added here when it is built, before the games |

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
