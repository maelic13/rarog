# RAR-P84 — The Linux x64 build on musl against glibc, both static: speed in WSL2 — REGISTERED 2026-12-23, before the measured builds

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-23 by the agent, at the maintainer's request: move
  both Linux downloads to musl if x64 loses no speed that matters. Zero games.
- **Kind:** performance qualification of a build change. The engine source is the same
  in both arms. Evidence layer: nodes a second, not Elo.
- **Use:** the maintainer decides from it whether the Linux x64 download moves to musl.
- **Why musl:** Android kills an app's process at a system call outside its list, and
  glibc makes two such calls at start-up (`set_robust_list`, `rseq`); musl makes
  neither (GitHub issue 40). It also ends the hold on the `ubuntu-24.04` runner, whose
  successor's `libc.a` runs AVX2 code outside its dispatch.
- **What differs:** the C library's copy, fill and compare routines (glibc picks one for
  the CPU, musl has one plain form), its allocator, threads and unwinder.

## Arms

One `pext` PGO build an arm, `cargo xtask build --tier pext --target <target>` in clean
WSL2 clones on Ubuntu 24.04, Rust 1.100.1: `x86_64-unknown-linux-gnu` (base) and
`x86_64-unknown-linux-musl` (candidate), from one commit of `linux-musl`. Linux PGO
builds of one source are the same bytes, so an arm has one file (PROCESS, *Speed reads*).

## Read

`tools/nps.py` needs two builds an arm, so the pinned runner is called directly, with
that tool's ordinary settings: `tools/nps_positions_v1.jsonl`, 186,000 nodes, a fresh
process a search, `--state cold --cold-init-depth 1`, the project's options, seed 1,
twelve cycles. First the instrument: the base file against itself, the same way. The
Windows host is checked idle by hand before and after.

## Rule, fixed before the read

The runner's own difference and interval are quoted.

- **The instrument** is good enough when the self-pair is within ±1.0%. If not, both are
  repeated once; failing again, the read is recorded as unable to resolve the question.
- **No loss that matters:** the difference is −0.5% or better.
- **A loss:** −1.5% or worse with an interval wholly below zero. The recommendation is
  then glibc for x64.
- **Between:** reported as it is; the maintainer weighs it against one C library for
  both Linux downloads.

## Prediction

Musl over glibc **−0.3%**, 90% interval −2.0% to +1.0%; P(no loss that matters) 0.6,
P(a loss) 0.1. The node code allocates nothing and copies little.
