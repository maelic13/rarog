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

`ba82af5be80205abb930a9f94a7024d7ecd3ea6a` of 2026-12-23, the newest on
Bullet's main branch when it was chosen on 2026-12-27. Bullet has no releases,
so the pin is a revision. It was taken because on this host (RTX 4090, CUDA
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
Then change both `rev` lines in `Cargo.toml` together and copy Bullet's
`Cargo.lock` over this one before the first build, so that the crates below
Bullet are the ones it was tested with.

Two training runs with one seed do not give the same bits: the weights of the
loss tests differed between runs by up to 2.3e-7 after ten batches.

## Building

```
cargo build --release --features cuda --manifest-path tools/trainer/Cargo.toml
```

`cuda` needs the CUDA toolkit and `CUDA_PATH`. Without the feature everything
but `float-eval` works, and needs no GPU.

## Subcommands

- `export --width W --scale K --seed N [--perturb] --out-dir DIR [--floats FILE]`
  writes an untrained network, named by the first twelve hexadecimal digits of
  its SHA-256 with the ending `.net`. `--perturb` adds seeded noise to every
  tensor, so that no part is zero or equal to another. `--floats` also writes
  the float weights, in the form of Bullet's `weights.bin`.
- `float-eval --width W --scale K --floats FILE --positions FILE` prints each
  position and the value Bullet computes from the float weights, times `K`.
- `check-rows --positions FILE` prints each position and the active inputs of
  its training row, for the side to move and for the other side.

A position file has one FEN or EPD record a line. Both printing commands
repeat its first four fields, then a tab.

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
