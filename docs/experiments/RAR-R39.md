# RAR-R39 — D.14's zero-game screen: at four threads, how often a thread that voted to stop would have withdrawn its vote — READ 2026-12-01: 13 of 300 searches (4.33%), over the 2% line

Indexed under *4. Root search, time management and SMP* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** run 2026-12-01 by the research session under the
  maintainer's delegation of 2026-11-30, its rule frozen in PLAN D.14's card
  (2026-11-20) before it ran; recorded by the agent.
- Disposition: observation — 13 of 300 searches (4.33%) had a vote that
  would have been withdrawn before the pool stopped; over the card's 2%
  line, so the vote with withdrawal is built behind an option.
- **Kind:** PLAN D.14's screen, zero games. Evidence layer: counts of a
  rule's firings at four threads. Not Elo.

## Question and rule (PLAN D.14, frozen 2026-11-20)

Rarog's soft-stop vote is a strict majority, and a thread that votes keeps
its vote. The donor's thread withdraws a vote when its soft limit is no
longer met at a later completed iteration. At four threads the thresholds
are equal, so only withdrawal differs. Counted: the searches in which a
thread that had voted would have withdrawn before the pool stopped. Under 2%
of searches: `NO_CHANGE`. At 2% or more: the vote with withdrawal is built
behind an option.

## Instrument

- A throwaway counting patch behind `diag`, observing only:
  `analysis/arm_patches/d14-rar-r39-screen.patch` (SHA-256
  `cfe9fa292ceb8e4258eb06a26a4950df751091a63ff9ad78f254fa666b27dd9c`),
  applied to `6c2df60`; proved 2026-12-01 through a temporary index to apply
  and give the tree `c5b56ffe23237636e1bceb440a43345678d3517d`. Counted per
  search: searches under a clock at four threads, those with a vote, those
  in which a thread that had voted would have withdrawn while the pool ran,
  those events, the votes cast, and the searches whose stop rested on such
  a vote.
- The binary: `rarog-dev-20261201-m-6c2df606-windows-x64-pext-nopgo-diag.exe`,
  SHA-256 `7d9a6451264383cb131c55d2189186462bce3aa20849fac4cf87f25cadb85b15`;
  `bench 13` 3,694,298 with every counter at 0 (no pool at one thread).
- The run: `run_screen.py`, 300 positions drawn from the UHO book with seed
  20261201 (`positions_300_seed20261201.epd`, SHA-256
  `54e7ee59…04f9`), `go wtime 3000 winc 30 btime 3000 binc 30`, Threads 4,
  Hash 256, a fresh process a position, pinned to CPUs 2, 4, 6 and 8.
  Evidence in `analysis/artifacts/d14-screen-2026-12-01/` (ignored).

## Result

| Count | Total |
| --- | --- |
| Searches | 300 |
| Searches with a vote | 299 |
| **Searches in which a voted thread would have withdrawn** | **13 (4.33%)** |
| Withdrawal events | 23 |
| Votes cast | 883 |
| Searches whose majority rested on such a vote | 10 |

Over the 2% line, so the rule builds the vote with withdrawal behind an
option.

**Liveness:** an eight-position smoke of the real binary counted no
withdrawal; two forced variants (liveness only, never measured) counted
withdrawals in 2 and 7 of 8 searches, so the counter's numerator moves.

## Limits

One run, on a host the agent reads found noisy that night (RAR-P67,
RAR-P68); the count is of a rule's firings, not a timing, but how often a
soft limit is met at a later iteration depends on how fast the iterations
run. No game was played; nothing here is Elo.
