# RAR-P84 — The Linux x64 build on musl against glibc, both static: speed in WSL2 — REGISTERED 2026-12-23, before the measured builds; READ 2026-12-23

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-23 by the agent, at the maintainer's request: move
  both Linux downloads to musl if x64 loses no speed that matters. Zero games.
- Disposition: rejected — musl costs x64 speed: -1.89% on the universal binary, -1.35% on
  the single tier. glibc is recommended for the x64 download. ARM64 loses 1.35%, inside
  its own limit, and moves to musl for Android.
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

## Result (2026-12-23)

Both arms from `f48ba41`, `bench 13` 1,951,663: glibc `8C25F7AA...`, musl `EAC99EFB...`.
The Windows host read 0 to 2% busy before and after, the runner's figure 0.1 to 0.5%.

| Read | Difference | The twelve cycles |
|---|---|---|
| glibc against itself | **+0.06%** | -0.44% to +0.49% |
| musl against glibc | **-1.35%** | -1.50% to -0.91%, all twelve below zero |

By the rule the instrument is good, and the result lies **between**: a loss of about
1.3%, not one of 1.5%. The runner gives no interval for one build an arm, which this
registration missed; the cycles stand in its place. One build an arm cannot tell the
C library from code placement. Trees agree on every position.

**Calibration.** Predicted -0.3% [-2.0%, +1.0%]: right in sign, inside the interval, four
times the size. The reasoning failed at "copies little": `MovePicker::fill_list` calls
`memcpy` once a list, on the path every node takes.

## Follow-up: the copy routine (registered 2026-12-23, before its build)

- **Hypothesis:** the loss is musl's x86-64 `memcpy`, a byte loop to an aligned address and
  then `rep movsq`, which is slow to start for a short copy. The hot functions have the
  same instruction counts in both builds. The rival explanation is code placement.
- **Intervention:** the musl arm built again, the same commit and command, with only
  `memcpy` and `memmove` replaced by a plain SSE2 pair linked ahead of `libc.a`. Read
  against the same glibc file by the same command, twelve cycles.
- **Reading:** at -0.5% or better the copy routine is the cause and the replacement cures
  it. At -1.0% or worse it is not the cause. Between, it is part of it.
- **Prediction:** **-0.1%**, 90% interval -0.8% to +0.6%.

**Result (2026-12-23): refuted.** With the copy routine replaced (`DCDFDF61...`, `bench 13`
unchanged) musl reads **-1.47%** against the same glibc file, all twelve cycles below
zero. The copy routine is not the cause. Predicted -0.1% [-0.8%, +0.6%]: a miss in
mechanism.

## The files that ship (registered 2026-12-23, before the read)

- **Why:** the reads above are of single-tier builds, whose functions start where the
  linker puts them. The download is the universal binary, whose every function starts on
  a 64-byte line, so most of the placement difference is absent from it.
- **Arms:** the universal binary on glibc (`b312a05`, `E9D412CF...`) and on musl (`8ed2314`),
  the same engine source, `bench 13` 1,951,663 on every tier; this host picks `pext`.
  The same command, twelve cycles.
- **Reading:** at -0.5% or better, musl is recommended for x64. Worse than that, glibc is,
  since x64 gains little else from musl.
- **Prediction:** **-0.9%**, 90% interval -1.8% to +0.2%.

**Result (2026-12-23):** musl reads **-1.89%** against glibc, the twelve cycles from -2.31%
to -1.44%, the host at most 1.4% busy outside the run. The loss is on the file that
ships, so by the reading above glibc is recommended for x64. Predicted -0.9% [-1.8%,
+0.2%]: right in sign, twice the size and just outside the interval.

**Cause: not found.** The copy routine is refuted, and aligned functions did not remove
the loss, which speaks against function placement. Not tested: the allocator, the maths
functions, thread wake-up, and any fixed cost a search, which weighs more in these short
searches (about 70 ms) than in long ones.

**Retry:** when a musl or Rust release changes one of those, or when the `ubuntu-24.04`
runner is retired and glibc's x64 build has nowhere clean to be made.

**Decision (maintainer, 2026-12-23):** x64 stays on glibc, the arm64 download moves to
musl for Android, and the runners stay on Ubuntu 24.04. The arm64 build's speed was
unmeasured then; it is read below. Under emulation it benches 1,951,663, and every system call it made in a
four-thread search is on Android's lists for versions 10, 12, 14 and the current one.

Raw reads: `local/analysis/artifacts/rar-p84/`.

## The ARM64 read (registered 2026-12-23, before its builds)

- **Use:** whether the ARM64 download can stay on musl alone, or needs a glibc one beside it.
- **Host:** WSL2 on the maintainer's Snapdragon laptop, on mains power and idle.
- **Arms:** one PGO build an arm from `eef060d`, `aarch64-unknown-linux-gnu` (base) and
  `aarch64-unknown-linux-musl` (candidate), each at `bench 13` 1,951,663.
- **Read:** the runner's Linux ARM64 build of the pinned version 0.7.0, the settings above,
  twelve cycles: glibc against itself, then musl against glibc.
- **Instrument:** good when the self-pair is within ±1.0%. If not, both are repeated once,
  and failing again the read decides nothing.
- **Reading:** at -3.0% or better, musl alone stays: Android matters more here than a small
  loss. Worse than that, two downloads are proposed to the maintainer.
- **Prediction:** **-1.0%**, 90% interval -3.0% to +0.8%. musl's ARM64 copy and fill
  routines are tuned ones, but the cause of the x64 loss is not known.

**Result (2026-12-23):** both arms from `eef060d`, `bench 13` 1,951,663 and the ISA check
passing on each: glibc `1482A3CF...`, musl `976C80E9...`. Surface Laptop 7, Snapdragon X
X1P64100, Ubuntu 24.04.5 in WSL2, mains power. Built and run by an agent on
that laptop.

| Read | Difference | The twelve cycles |
|---|---|---|
| glibc against itself | **-0.07%** | -0.58% to +0.48% |
| musl against glibc | **-1.35%** | -1.63% to -1.02%, all twelve below zero |

The instrument is good and the loss is inside the limit, so by the rule **the ARM64 download
stays on musl alone**. Trees agree on every position. One build an arm: the loss cannot be
told from code placement.

**Disturbance:** Windows averaged 3% busy before and 21% after. Its own maintenance began
at about cycle 11 of the second read, and cycles 11 and 12 ran up to 4.4% slower in both
arms, probably because of it. The runner's check, which sees only WSL, did not notice. It quotes the median cycle
and the arms slowed together, so the read stands: the first ten cycles alone lie between
-1.63% and -1.15%.

**Calibration.** Predicted -1.0% [-3.0%, +0.8%]: right in sign, inside the interval, a
third too small. The loss equals the x64 single tier's though the two have different copy
routines, which agrees with the copy routine not being the cause. The cause is still not
found.

The binaries and the raw reads are on the laptop, in `~/rarog-arm` of its WSL; the report
is `local/analysis/artifacts/rar-p84/arm64-report.txt`.
