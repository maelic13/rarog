# RAR-S152 — The with-tables activation read on Phase E's head against 2.8.0: RAR-S140's design, the release check (E.12.1) — REGISTERED 2026-12-23, before any game; READ the same day

Indexed under *3. Search and selectivity* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-23 by the agent, before any game of
  it; the games are the maintainer's, the first read of RAR-M103's command.
- Disposition: accepted — read 2026-12-23: passed, the release head has its
  with-tables check.
- **Kind:** a correctness read, not a strength result (D.9.4's check, which
  every release head takes before its tag). Evidence layer: conversions,
  time losses and terminations; Elo is context only.
- **Use:** E.12.1. The rebuilt engine passed this check on 2026-12-14
  (RAR-S148); since then its search and its clock were fitted (RAR-S150,
  RAR-R53) and its code made faster (RAR-P83), so the release head takes it
  again. A failure is a defect, repaired before the tag.
- **Arms:** A, `e11head`, `tools/test_engines/rarog-e11head-pext-pgo.exe`, `master`'s
  engine at `b312a05` built at `8d2b679` (SHA-256 `1D05DCA5…FC6DCF8B`,
  `bench 13` 1,951,663, rustc 1.100.1).
  B, `v280`, `tools/test_engines/rarog-e444base-pext-pgo.exe`, Rarog 2.8.0
  (`39E06ADA…02FDB832`, `bench 13` 3,694,298, the same compiler).
- **Conditions:** the endgame cohort (`tools/books/endgame_cohort_v1.epd`, 3
  to 6 men), 1,500 games at `3+0.03`, one thread, Hash 64, a 20 ms margin,
  `SyzygyPath=D:/chess/tablebases/syzygy3456` on both sides, seed
  2026122301, Colosseum CLI 0.7.0, no time loss allowed;
  `local/tools/results/rar-s152-tables`.
- **Read** by `tools/diag/tb_activation.py`, run by the driver.
- **Rule (RAR-S140's):** the head passes with no unconverted clean
  tablebase win, no time loss, no fault, every game a normal termination,
  and more than 95% of its moves from a tablebase root (below it the read
  says nothing). Moves past the maximum are reported, not judged.
- **Stop rule:** one run. The command's other reads do not wait for the
  verdict: none of them loads tables.
- **The wire,** 30 games in another directory on 2026-12-23: 638 of 638
  moves of the head from a tablebase root, 11 of 11 clean wins converted,
  no fault. Its 30 games are not read for anything else.

## RESULT — played and read 2026-12-23: passed

| | `e11head` | `v280` |
|---|---:|---:|
| Clean tablebase wins converted | 456 of 456 | 456 of 456 |
| Moves from a tablebase root | 31,133 of 31,133 | 31,154 of 31,154 |
| Longest move | 953 ms | 162 ms |
| Lowest clock | 179 ms | 425 ms |

- No time loss, no fault, 1,500 normal ends, pentanomial [0, 0, 750, 0, 0], all as
  predicted.
- *Reported, not judged:* four moves passed the maximum and the walk's share,
  by 13 ms at most.
- Files: `local/tools/results/rar-s152-tables` (`games.pgn`, SHA-256 beginning
  43bddb5aa7e87463); the reader's output is
  `local/analysis/artifacts/e11-gate-2026-12-23/rar-s152-tables.txt`.

## PRE-REGISTERED PREDICTION (frozen 2026-12-23)

- 100% of the head's moves from a tablebase root; no unconverted clean win;
  no time loss or fault; every game normal; pentanomial [0, 0, 750, 0, 0].
- A pass: 0.96. Most likely failure: a time loss under the clock fitted
  since RAR-S148.
