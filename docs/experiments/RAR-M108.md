# RAR-M108 — F.4's pilot corpus: self-play of the classical engine from two opening books, each search ended by a finished iteration at a soft 8,000 nodes under a cap of 64,000 — REGISTERED 2026-12-28, before its first game

Indexed under *2. Measurement, harness and tuning* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-28 for PLAN F.4 by the agent, acting
  for the maintainer overnight under the maintainer's instruction of
  2026-12-27 to register and run the pilot. The maintainer may stop and
  resume it.
- **Why:** F.0's card (`analysis/f0_network_card_2026-12-27.md`, sections 5
  and 12) asks for a pilot corpus of Rarog's own games, labelled by finished
  iterations, before a recipe is chosen or F.5's corpus is paid for. The
  uses, each F.4's own:
  1. The first read: the output scale `K`, by least squared error of
     sigmoid(target / `K`) against the game's result, overall and for each of
     the eight outputs. The greatest-likelihood scale is printed beside it
     and never used: drawn endings with large scores weigh without limit in
     it.
  2. The check of Rarog's recipe against the reference recipe, on a frozen
     holdout.
  3. The learning curve that sizes F.5's corpus.
  4. The two opening sources compared on one holdout.
  5. The figures F.5's hours need: games an hour, rows a game after the skip
     rule, the share of labels lost to the cap.
- **Kind:** data generation with frozen predictions. It gates nothing and is
  no evidence of strength.
- Disposition: open — registered 2026-12-28, before its first game
- **Binary:** `rarog-pilot-pext-pgo.exe`, a clean PGO `pext` build of commit
  `db974934` on the local branch `f1-board-events`, made by
  `tools/build_test.py` with `rustc 1.101.0`; `id name`
  `Rarog dev-20261228-db974934`, `bench 13` 1,951,663. It plays the classical
  evaluation and holds the soft node limit. SHA-256
  `13EEB55207C1A6B1726AA3A50E4F7E76AC2307528CFF13A48DE5831A5346BC0F`, which
  every chunk's manifest repeats.
- **Conditions:** the engine against itself, one thread, `Hash` 16, no
  adjudication, 30 games at once; `SoftNodeLimit` 8,000 and `go nodes`
  64,000 as the hard cap. Limits are in nodes, so the host's load changes
  the games an hour and no game.
- **Instrument:** `tools/datagen.py` on Colosseum CLI 0.7.0 plays the games;
  `tools/pack_games.py` packs and verifies them.
- **Evidence:** `local/analysis/artifacts/f4-pilot-2026-12-28/`: `books/`
  with their manifests, `judge/`, `engine/`, the dry runs `dry/`,
  `dry-cap64/` and `dry-cap100/`, the cap test's `cap_table.log`, and
  `run_pilot.py`, which runs the chunks. The soft limit's proof table is
  `local/analysis/artifacts/f4-softlimit-2026-12-28/table.json`, its depths
  in `compare.log` there.

## The limits, and why these

A ply that ends at the cap has no exact label and is packed with the reserved
score.

- **The soft limit.** On 1,000 game positions with empty tables, a fixed
  8,000 nodes ended on a window's bound 621 times (RAR-M107's count again)
  and a soft 8,000 never. The soft limit spends 1.58 times the nodes, and its
  last exact line stands at depth 11.52 against 10.90, eight searches that
  ended early on a mate left out.
- **The cap.** In whole games it fires more often than on empty tables. Read
  on 200 games a book and a cap, played by the books' judge:

| Cap | Plies that lose their label | Nodes against a cap of 40,000 |
|---:|---|---|
| 40,000 | 4.2% to 4.3%, most of them with 8 to 15 men | |
| 64,000 | 1.6% to 1.7% | 4.3% to 4.5% more |
| 100,000 | 0.7% | 7% more |

64,000 is taken: a label it saves costs about 1.6 times an average one, and
the next step's about 2.6 times.

## The books

| Book | Positions | How drawn | SHA-256 |
|---|---:|---|---|
| `random-300k.epd` | 300,000 | 8 to 12 random plies from the start | `A68D6C703104201D00BEE0B5C9CDF32075EC53C3CB7558B6C9B62FEC2241ADEE` |
| `sampled-300k.epd` | 300,000 | one a game, plies 10 to 30, from four game collections | `295F5454B19454B7E54F17405D62F55A95EBF7E62435895680D6F41E894199C4` |

- Both are written by `tools/openings.py` with seed 20261228. A position is
  kept once, and only if a 2,000-node search scores it within −100 to +100
  printed centipawns. The two books share no position.
- The collections are the four behind the texel corpus's position store:
  170,457 positions from `iccf_base_utf8.pgn`, 117,763 from
  `big_database_utf8.pgn`, 11,756 from `games_100k.pgn` and 24 from
  `macurek.pgn`. Their hashes are in the book's manifest.
- **The judge** of the 2,000-node search was a clean PGO `pext` build,
  `Rarog dev-20261228-68e256c3`, SHA-256
  `369F7ECDE55165EE38618D097D1C679EDBDA544F082AA9EC423397123D97EB89`. Its
  commit, 68e256c3, is the tip of the throwaway branch the soft limit and the
  tools were written on, and lives nowhere else; `db974934` is the same
  change on the branch that lands, over the network's code. The judge
  searches the same tree as the pilot's engine: without a network both have
  the same `bench 13`.

## The run, fixed before any game

- **Order:** chunks of 5,000 games, alternating the books: random 1 to 5,000,
  sampled 1 to 5,000, random 5,001 to 10,000, and so on. Each is a segment of
  the book's one shuffled order under `--seed 1`, so no opening is played
  twice. Any stop at the end of a pair of chunks leaves equal shares.
- **A chunk's command:**

```
python tools/datagen.py <engine> --bench 1951663 --book <book> --seed 1 --start <first> --games 5000 --nodes 64000 --soft-nodes 8000 --dir <run>/<book>-<nn>
```

- **Each finished chunk** is packed and verified by `tools/pack_games.py`
  (`pack`, then `verify --all`).
- **Size and stop rule:** 80 chunks, 400,000 games. The run stops there or at
  the maintainer's word. A chunk stopped inside is resumed by the same
  command or left out whole. No chunk is left out for what it contains. A
  chunk the generator's guard refuses is run again with the same command.
- **Not in this run:** a label-depth arm, a soft limit of 5,000 on the same
  openings. It is registered on its own if F.4's curve asks for it.

## PRE-REGISTERED PREDICTION (frozen 2026-12-28)

Bands of eight in ten.

| Quantity | Predicted | Band | From |
|---|---|---|---|
| Plies a game | 130 | 115 to 145 | the dry runs, 134 and 125 |
| Plies at the cap | 1.6% | 1.0% to 2.5% | the cap test |
| Games an hour, 30 at once | 50,000 | 36,000 to 64,000 | the dry runs' floor and ceiling, less the larger cap |
| Draws | 31% | 26% to 36% | the dry runs |
| Rows a ply after the skip rule | 0.65 | 0.55 to 0.75 | no measurement on exact labels; captures, checks, promotions, mates, capped plies and repeats inside a game leave |
| `K`, squared error, in the target's unit | 160 | 130 to 195 | 165 on the old games' inexact labels; F.0's card expected 105 to 146 from the clocked win-rate model |
| An output whose own scale differs from `K` by more than 15% | yes (0.85) | | output 0 (2 to 5 men) read 305 against 144 to 188 on the old games |
| The sampled book's rows against the random book's, loss on the common holdout | no direction predicted | | nothing to base one on |

The old games are the self-play of 2026-12-20 and 21 at a fixed 8,000 nodes,
whose last scores are often bounds (RAR-M107).

## What hangs on it

- `K` is set from the overall squared-error fit and written into the network
  file. If an output's own scale differs from it by more than 15%, a target
  scaled by output joins F.4's recipe arms (F.0's card, 6.1).
- The learning curve's hours figure for F.5 goes to the maintainer.
- A share of plies at the cap above 2.5% in the first chunks is recorded and
  does not stop the run; the cap is not changed inside a registered run.

## Interim looks, 2026-12-28

The run was looked at while it played. **Nothing of it was changed:** not the
engine, the limits, the books, the order, the size or a prediction. No
look is a read of record.

**The runner.** `run_pilot.py`, untracked, in the evidence folder, SHA-256
`D782C4F834FCF8A14602A47429C56F3629AFFBC7AE793963B187468C07189496`; its
docstring states what it does. It started at 05:04:39 from a clean worktree
detached at `db974934`.

**Its log at 05:55,** four chunks done, each packed and verified with exit
status 0:

| Chunk | Done at | Games an hour | Plies | Plies at the cap |
|---|---|---:|---:|---:|
| `random-001` | 05:09:52 | 60,038 | 660,930 | 1.6914% |
| `sampled-001` | 05:14:24 | 68,898 | 620,859 | 1.5997% |
| `random-002` | 05:21:20 | 44,468 | 657,637 | 1.7134% |
| `sampled-002` | 05:52:24 | 71,012 | 625,053 | 1.6618% |

`random-002` shared the machine with RAR-M109's match. From 05:21:20 to
05:48:00 the run waited, with nothing of it running, for the timed reads of
RAR-P88. The games an hour are of the games alone, without packing.

**An interim read of the first three chunks,** by the trainer's own tools,
10,000 games of the random book and 5,000 of the sampled one
(`local/analysis/artifacts/f4-pilot-interim-2026-12-28/interim-a/`,
`interim-read.log`):

| Quantity | All | Random | Sampled | Predicted |
|---|---|---|---|---|
| Plies a game | 129.3 | 131.9 | 124.2 | 130, 115 to 145 |
| Plies at the cap | 1.67% | 1.70% | 1.60% | 1.6%, 1.0% to 2.5% |
| Draws | 34.3% | 31.2% | 40.5% | 31%, 26% to 36% |
| Rows a ply | 0.664 | 0.661 | 0.670 | 0.65, 0.55 to 0.75 |
| `K`, squared error | 153.6 | 153.8 | 153.2 | 160, 130 to 195 |

- The books are not at equal shares here. At equal shares the draws would be
  about 35.9%, at the upper edge of their band.
- The scale of greatest likelihood is 164.8 and is not used.
- Two outputs fit scales more than 15% from `K`: output 0, 317, and output 7,
  183.
- `tools/trainer/check_stream.py`, which works the rows out again from the
  packs, agrees on one chunk of each book.

**A second look,** at about 07:26, by the same tools on the 13 chunks then
proved, 35,000 games of the random book and 30,000 of the sampled one
(`interim-b/interim-read.log` beside the first):

| Quantity | All | Random | Sampled | Predicted |
|---|---|---|---|---|
| Plies a game | 128.5 | 132.0 | 124.3 | 130, 115 to 145 |
| Plies at the cap | 1.66% | 1.69% | 1.63% | 1.6%, 1.0% to 2.5% |
| Draws | 34.9% | 30.7% | 39.7% | 31%, 26% to 36% |
| Rows a ply | 0.665 | 0.661 | 0.669 | 0.65, 0.55 to 0.75 |
| `K`, squared error | 152.6 | 153.7 | 151.1 | 160, 130 to 195 |

- It gives 4,988,119 training rows. The outputs more than 15% from `K` are
  again output 0, 333, and output 7, 182.
- Over those 13 chunks the log gives about 64,700 games an hour of play, just
  above the predicted band of 36,000 to 64,000, `random-002`'s shared time
  included.
- The run waited twice more for timed reads, with nothing of it running:
  06:11:24 to 06:23:24 and 06:46:01 to 07:25:01.

**Its data were also used to prove the trainer's wiring,** two short runs on
the first 17 chunks; PLAN's F.4 says what they showed. They are no result.

**Paused by the maintainer,** on the morning of 2026-12-28, to use the machine.
A STOP file ended the run at a chunk's end, with 35 of its 80 chunks done, 18
of the random book and 17 of the sampled one. The log's last lines:

```
2026-12-28 09:01:41 done chunk=random-018 book=random-300k.epd start=85001 games=5000 seconds=287 datagen_seconds=276 games_an_hour=65107 plies=659064 at_cap=1.6790% exit=0,0,0
2026-12-28 09:01:41 STOP exists: no further chunk is started
```

The maintainer has decided that it is to finish. With the STOP file removed,
the same command takes it up at the next chunk.

**None of this is a read of record.** The corpus of record and its holdout,
which is built once, wait for the run's end. The interim corpora's test rows
were counted and not read.
