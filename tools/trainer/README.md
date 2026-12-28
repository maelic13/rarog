# Rarog's trainer

A small program on the [Bullet](https://github.com/jw1912/bullet) library
(MIT) that builds Rarog's networks, writes the file the engine loads and
checks both. It is a workspace of its own: the engine's build never sees it,
and CI does not build it.

The network: 768 inputs mirrored by the own king's file, one hidden layer of
`W` neurons shared by both perspectives, squared clipped activation, and
eight outputs of which the count of men picks one. `src/network.rs` holds the
shape and the file.

## The pinned revision

`ba82af5b` of 2026-12-23 (`Cargo.toml` has it in full), the newest on Bullet's
main branch when it was chosen on 2026-12-27. Bullet has no releases, so the
pin is a revision. It was taken because on this host (RTX 4090, CUDA
13.5, Rust 1.101.0):

- it builds with the `cuda` feature;
- its loss tests repeat the figures they print as expected, to all six
  digits: `test1` 0.056420, `test2` 0.052189, `test3` 0.044886;
- its own test suite passes, with and without `cuda`.

To move the pin, repeat this in a clone of Bullet at the new revision:

```
cargo run --release --features cuda --example test1
cargo run --release --features cuda --example test2
cargo run --release --features cuda --example test3
cargo test --release --workspace --features cuda
```

Compare the last `running loss` of each example with its `Expected loss`.
Then change every `rev` line in `Cargo.toml` together and copy Bullet's
`Cargo.lock` over this one before the first build, so that the crates below
Bullet are the ones it was tested with.

Two training runs with one seed do not give the same bits: the weights of the
loss tests differed between runs by up to 2.3e-7 after ten batches.

## Building

```
cargo build --release --features cuda --manifest-path tools/trainer/Cargo.toml
```

`cuda` needs the CUDA toolkit and `CUDA_PATH`. Without the feature everything
but `float-eval` and `train` works, and needs no GPU.

## Subcommands

- `export --width W --scale K --seed N [--perturb] --out-dir DIR [--floats FILE]`
  writes an untrained network, named by the first twelve hexadecimal digits of
  its SHA-256 with the ending `.net`. `--perturb` adds seeded noise to every
  tensor, so that no part is zero or equal to another. `--floats` also writes
  the float weights, in the form of Bullet's `weights.bin`.
- `float-eval --width W --scale K --floats FILE --positions FILE` prints each
  position and the value Bullet computes from the float weights, times `K`.
- `int-eval --network FILE (--positions FILE | --rows FILE --count N)` prints
  the value of the engine's file, in integers, by the crate's own arithmetic.
- `check-rows (--positions FILE | --rows FILE --count N)` prints the active
  inputs of each training row, for the side to move and for the other side.
  `tools/netref.py indices` on the positions it prints must give the same.
- `stream corpus` and `stream train` turn packs of games into rows, and
  `fit-scale`, `train` and `holdout` use them; the next section.

A position file has one FEN or EPD record a line. Every printing command
repeats its first four fields, then a tab. `--rows` takes a training file or a
corpus's validation rows, and `--count` that many of them, evenly spaced. A row
is written from its side to move, so it prints as a position with White to
move.

## From games to a network

```
rarog-trainer stream corpus --pack PACKS/pilot.vf --out-dir CORPUS
rarog-trainer stream train --corpus CORPUS --out base.rows --seed 1
rarog-trainer fit-scale --rows base.rows
rarog-trainer train --rows base.rows --out-dir RUN --width 1024 --scale K \
    --result-weight 0.75 --rows-seen 1000000000 --seed 1
rarog-trainer holdout --corpus CORPUS --validation --checkpoint RUN/net-50
```

- **`stream corpus`** reads packs of `tools/pack_games.py`, held to their
  manifests, and writes the validation and test rows once. They get the skip
  rule alone, less every position that any training game contains.
  `corpus.manifest.json` freezes their hashes. Packs of one corpus share one
  labelling engine, limit and set of constants. Labels as printed are refused
  without `--allow-inexact-labels`, which the manifests repeat.
- **`stream train`** writes one recipe's training rows, shuffled by `--seed`.
  Its own drops: `--first-ply` (plies played since the game's start position),
  `--max-cp` (size of the printed score), `--max-clock` (fifty-move counter),
  `--drop-repeats` (a position once in the whole file), and `--games` for the
  first so many training games.
- The manifests state every rule and count what each dropped. The skip rule:
  no exact label, a score at or beyond the ordinary band, the side to move in
  check, a capture or a promotion played. A target is the printed score turned
  back into the evaluator's unit, rounded once. Every constant comes from the
  pack's manifest.
- **`fit-scale`** prints the `K` whose logistic fits the results best, overall
  and for each output, and names the outputs further than 15% from it. Best is
  the least squared error of `sigmoid(target / K)` against the result, the
  measure training lowers. The greatest likelihood stands beside it and is
  not used: long drawn endings with a large score weigh without limit in it.
  The manifests of a training file and of a run carry all nine scales.
- **`train`** runs AdamW with a cosine rate that falls by the batch. The length
  is in rows seen; a superbatch is about one pass. Every pass has its own order,
  from the seed and the pass's number. `--result-weight` weighs the game's
  result in a target, and lambda, the score's weight, is one less that. Each
  checkpoint folder gets the engine's file; `run.manifest.json` holds the rest.
- **`holdout`** prints a checkpoint's mean squared error of the chance of
  winning, against results (lambda 0) and against scores (lambda 1), overall,
  by output and by the size of the target, from the engine's file and from the
  float weights. `--test` reads the test rows once: a marker file refuses the
  second time, so name every checkpoint in one command.

`check_stream.py` works a corpus and its training files out again from the
packs, in Python, and compares every count and every row.

## The file

A header of 128 bytes, the hidden weights by input, the hidden biases, the
output weights by output (the side to move's half first), the output biases,
all little-endian `i16`, then zeros to a multiple of 64 bytes.
`Network::engine_file` is its only writer: a network is named by its hash, so
it has one form. Bullet's own saver pads with text and is given nothing to
save; a network from a training checkpoint goes through the same function,
from the checkpoint's `weights.bin`.

The test fixture made here, byte for byte:

```
rarog-trainer export --width 32 --scale 400 --seed 20261227 --perturb --out-dir tests/fixtures/network
```

writes `tests/fixtures/network/f63886da4092.net`.
