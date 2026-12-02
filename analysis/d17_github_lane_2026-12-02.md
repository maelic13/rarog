# D.17: GitHub-hosted runners as a test lane, 2026-12-02

PLAN D.17's card: whether Rarog's registered self-play SPRTs and tunes
should also run on GitHub's hosted runners, how that would work, whether
it stays within GitHub's terms, and whether it is worth building. It
answers the card's five questions only as far as the decision needs; the
instrument checks (a null pair and a cross-check against the match host)
are designed, not run, because the decision does not reach them.

**Recommendation: do not build the lane now** (low expected value at a
real, if unquantified, risk to the account's CI; not refuted). The match
host is idle about 85% of the time, so the lane would buy turnaround on a
few runs a month, not capacity Rarog lacks; and the account-wide penalty
GitHub names for "excessive usage" would fall on Rarog's CI and release
pipeline, the one use of Actions Rarog cannot do without. Close D.17
`NO_CHANGE`, with the retry trigger below.

## 1. What GitHub allows (read 2026-12-02)

Read from docs.github.com the same day (*GitHub Terms for Additional
Products and Features*, Actions section, effective 2026-08-27; *Actions
limits*; *Billing and usage*; *GitHub-hosted runners*), agreeing with
the Trinity read of 2026-11-23 (`analysis/trinity_read_2026-11-23.md`):

- **Use:** Actions may be used only "to develop and test your
  application(s)". Self-play SPRTs and tunes of the engine are testing
  and development of the software in this repository, so the purpose is
  within the terms. Barred: cryptomining, remote desktops, reselling
  Actions, anything unrelated to the project, and "any activity that
  places a burden on our servers, where that burden is disproportionate
  to the benefits provided to users".
- **The penalty is account-wide:** "excessive usage may result in the
  restriction of access to GitHub-hosted runners from your account", and
  misuse may bring termination of jobs, restrictions, disabled
  repositories or, in some cases, suspension of the account. "Excessive"
  has no number.
- **Free and unlimited for a public repository** (Rarog's is public):
  standard runners cost nothing, minutes are not counted.
- **Runner:** `ubuntu-latest` and `windows-latest` for a public
  repository, 4 vCPU and 16 GB; GitHub does not say whether the four are
  cores or SMT threads.
- **Limits:** 6 hours a job (the job fails at the limit), 35 days a
  workflow run, 256 jobs a matrix, **20 concurrent jobs on the Free plan**
  (40 Pro, 60 Team); the limits "are subject to change".

So the lane is allowed in purpose, and its risk is in volume: the line
between bursts for registered tests and a farm is GitHub's to draw,
after the fact, and the cost of crossing it is the account's hosted
runners. Rarog's CI runs on them on every push (five platforms, the bench
fingerprint, the documents job) and so does the release pipeline (five
archives, the tier checks under SDE), and so does every other
repository of the same account.

## 2. What a runner gives

- **Per-thread speed:** the same PGO-instrumented `pext` training bench
  (`bench 13`, the build's own training run) took **2,048 ms** on the
  match host (`analysis/artifacts/d22-2026-12-02/build.log`, 2026-12-02)
  and **2,516 ms** on `ubuntu-24.04` and **2,522 ms** on `windows-2025` in
  PR #30's release-candidate run (2026-12-02): a runner thread about
  **19% slower**, one sample each, the runner otherwise idle. With two or
  three games on four vCPUs it is slower again if the vCPUs are SMT
  siblings; unmeasured.
- **Throughput at `3+0.03`:** the host plays 14 games at a time, one a
  physical core, at about **5,170 games an hour** (RAR-S139's run record,
  Colosseum CLI 0.5.0), so about 370 a slot. Games are bound by the clock,
  not the CPU, so a runner slot plays about as many: two slots a runner
  (one a core, if the vCPUs are two SMT cores) give about 740 an hour; 20
  jobs about **14,800 an hour, 2.9 times the host**; Trinity's five jobs
  at three games each about 5,500, the host's rate. A 6-hour job plays
  about 4,000 games after its build.
- **What it cannot run:** four-thread reads (D.13's and D.14's gates,
  D.23's next) need more cores than a runner has; NPS and timing reads
  never run on a shared VM (the card's item 5); matches against the engine
  library (`D:\chess\engines`, commercial engines among them) cannot be
  uploaded to a public repository's runners. What is left is one-thread
  self-play: SPRTs and fixed reads at `3+0.03` or `10+0.1`, and tunes.
- **What it measures:** each pair plays on one VM, so a self-play
  comparison stays fair between its arms; but the build is the runner's
  (Linux, its own PGO profile), not the Windows binary that ships, the
  effective control is about 0.8 of the host's in nodes, and the VM is
  never shown idle. Trinity's checks say such a lane can agree with a PC
  (identical engines +0.15 over 9,000 games; one candidate +16.3 ± 4.4
  there against +19.1 ± 8.5 at home), at 8+0.08, not `3+0.03`, where a
  VM stall costs more: forfeits at `3+0.03` there are unmeasured.

## 3. What Rarog would use it for

The host's own record, every Colosseum run directory's `run-record.json`
in `tools/results/` (started time, elapsed seconds, games):

| Month | Runs | Host hours | Games |
|---|---|---|---|
| 2026-09 | 74 | 112.6 | 72,094 |
| 2026-10 | 103 | 129.4 | 114,488 |
| 2026-11 | 69 | 92.1 | 137,728 |

From 2026-11-02 to 2026-12-02: **65 runs, 90.6 host hours**, 140,878 games;
with the fastchess reads outside Colosseum (D.20's, D.22's 3.6 hours)
roughly 100 hours, **about 14% of the month**. The longest SPRT took 4.4
hours (RAR-S142, four threads); the one-thread SPRTs 1.2 to 2.0 hours;
the three tunes 9.8 to 13.3 hours, each overnight. Of the 90.6 hours,
about half could have run on runners (one-thread SPRTs, fixed reads and
the tunes); the four-thread gates, the thread-scaling matches and the
rated-pool tournaments could not.

So the lane would turn a 2-hour SPRT into about 40 minutes and an
overnight tune into an afternoon, a few times a month. The host is not
what paces Rarog's work: registrations, reviews and the maintainer's
decisions are, and the next steps need no games (D.19's card, D.18) or
four threads (D.23).

## 4. How it would work, if built

For the record, so a reopen starts from it:

1. A `workflow_dispatch` workflow with a matrix of N jobs, each building
   the engine at a committed SHA with the release pipeline's PGO recipe,
   checking `bench 13` against the registration before any game, and
   playing its share of pairs with the pinned Colosseum CLI's Linux build
   (pinned by hash) at two slots.
2. A final job summing the jobs' pentanomials and computing the GSPRT;
   the next wave dispatched until the test decides or reaches its cap. A
   tune is one registered run in large-batch steps: every job plays at the
   same parameters, the final job updates them (card item 3).
3. Each wave's games, run records and a manifest copied into
   `tools/results/` before the artifacts expire.
4. The instrument before the first registered use: a null pair reading
   about zero, a registered pair read there and on the host agreeing
   within the intervals, forfeits no more often than on the host.
5. The rules it changes: `docs/rules/measurement.md`'s idle host and
   pinned runner, `docs/rules/gating.md`'s one runner a registered
   experiment, and AGENTS' long runs belonging to the maintainer
   (dispatching a workflow on the maintainer's account is a long run).

The cost: a day or two of agent work for the workflow, the coordinator
and the import; about two to three host hours for the cross-check; and
the rule changes.

## 5. Decision and retry trigger

Recommended: D.17 closes `NO_CHANGE`. Low expected value against an
account-wide risk, not a refutation: Trinity's checks suggest the lane
would work.

**Retry trigger:** the match host becomes the bottleneck. Concretely:
the host busy more than half of a 30-day window by its run records, or
registered one-thread work waiting more than a week for it, as Phase F's
own-data generation and network tunes may make it. Even then, a second
machine or a rented VM measured like the host, or a self-hosted runner on
it, comes before GitHub's runners, whose penalty falls on CI.
