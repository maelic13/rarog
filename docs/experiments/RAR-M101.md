# RAR-M101 — The head against Basilisk 1.13.0's release candidate at `3+0.03` (2,000 games), played and recorded by Basilisk as BAS-M47 — OBSERVED 2026-12-22: +5.0 ± 9.5, level within the read

Indexed under *6. Throughput, build and platforms* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** played 2026-12-22 by the maintainer in Basilisk's
  project, registered there before any game as BAS-M47
  (`D:/code/basilisk/docs/experiments/BAS-M47.md`, branch `release-1.13.0`).
  Recorded here the same day at the maintainer's request. Rarog registered
  nothing and predicted nothing; this row quotes that record.
- Disposition: observation — played 2026-12-22 by Basilisk's project (BAS-M47): the head stands **+5.0 ± 9.5** Elo [−4.5, +14.6] against Basilisk 1.13.0's release candidate over 2,000 games at `3+0.03`, no fault or time loss; level within the read, first place between the two not settled.
- **Kind:** a measurement, head to head on the clock. Evidence layer: Elo
  in games. It accepts nothing and is not E.11.2's gate.
- **Use, by the maintainer's direction of 2026-12-22:** Basilisk 1.13.0 is
  released from this build unchanged, and it is the Basilisk that Rarog is
  compared with, beside Stockfish 16 HCE, on the way to first place among
  hand-crafted engines (PLAN E.11.2, item 3).

## Arms

- **Rarog's head:**
  `D:/chess/engines/rarog/rarog-dev-20261222-fb617dee-windows-x64-pext.exe`,
  SHA-256 `610D1C99…8B82BEBD`, the same bytes as this checkout's
  `target/dist` file of that name (checked here 2026-12-22); built from
  `fb617de`, the pext tier with PGO by its name, `bench 13` 1,951,663. It
  carries E.6's speed pass (RAR-P83) and nothing of RAR-E90, whose tune had
  not run. `Move Overhead` 10.
- **Basilisk 1.13.0's release candidate:** `basilisk-1.13.0-rc-pext-pgo.exe`,
  Basilisk's commit `42dbb32`, SHA-256 `51EFE0B0…50CBB078`, its `bench 13`
  3,175,461. Since 1.12.0, RAR-M99's opponent, it has a new clock and a
  tablebase fix, with the same search and evaluation. By Basilisk's record
  the release differs from this build in the printed score alone.

## Conditions

`3+0.03`, one thread, Hash 64, a 20 ms margin, the UHO book in random
order, paired, no adjudication, no tables, Colosseum CLI 0.7.0, seed
511002, an idle host; 2,000 games on 1,000 openings, played 18:32 to 18:52
in one piece (`D:/code/basilisk/tools/results/e-rarog`).

## Result

Quoted from BAS-M47 and turned to Rarog's side; nothing is recounted here.

- **Rarog less Basilisk 1.13.0: +5.0 ± 9.5 Elo** [−4.5, +14.6], about +8.1
  ± 15.2 nElo; 581 wins, 867 draws, 552 losses; pentanomial [44, 213, 445,
  266, 32]. No fault, no time loss.
- **Speed,** by the engines' own time: Rarog 2.396 M nodes a second,
  Basilisk 2.248 M, a ratio of 1.066, steady over the fifths (1.064 to
  1.068). Each engine counts its own nodes.
- **Conversion,** by Basilisk's audit: a piece up, Rarog fails to win 59
  games (56 draws, 3 losses), Basilisk 45 (39 and 6). Rarog discards 36
  half points in tablebase endings, Basilisk 28.
- **Against Stockfish 16 HCE,** on the same openings and conditions,
  Basilisk 1.13.0 reads +28.0 ± 9.3 (668-825-507; BAS-M46). Rarog's +28.6
  ± 6.4 (RAR-M99) was played at Hash 128 with a 2,000 ms margin and before
  the speed pass, so the two are not one comparison.

## What it supports

- The two engines are level at `3+0.03` on one thread within ±9.5. Rarog's
  +20.0 ± 9.6 over 1.12.0 (RAR-M99) is no longer the distance: Basilisk's
  new clock took most of it back, with different match conditions between
  the two reads.
- First place at this control is between the two and unsettled. A true
  lead of 5 Elo needs about 7,500 games for an interval clear of zero
  (BAS-M47's figure).
- Not read: Basilisk at `10+0.1` and at four threads, against either
  rival.
- *Seen and not tested:* Rarog fails to convert a piece up more often than
  Basilisk in these games (59 against 45), mostly by draws.

## Artifacts

`D:/code/basilisk/docs/experiments/BAS-M47.md` and `BAS-M46.md`; games in
`D:/code/basilisk/tools/results/e-rarog` and `e-sf16`. No file of this run
is kept in Rarog's tree.
