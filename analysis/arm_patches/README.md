# Preserved arm patches

Six experiment arms that `docs/EXPERIMENTS.md` cites by SHA and that live only on
deleted branches, captured as diffs against a base commit (where each base
lives now: *Updated 2026-10-05*, below). A ledger row must reproduce its
artifact without the branch it came from; for these arms the recipe is the diff, and this is where the diff lives.

Captured 2026-09-10. Each was generated with `git diff <base> <arm>` and each
was verified to apply cleanly to `<base>` through a temporary index, and to
depend only on blobs reachable from a ref — so they stayed applicable after
any prune while those bases were on a ref.

| Patch | Row | Applies to | Content |
|---|---|---|---|
| `1e2a30d` | RAR-S65 | `1155ec3` | `KillerClearGrandchild` default 0 → 1, plus the 4.10 obligations note |
| `46fa4c4` | RAR-S62 | `db19aef` | ablation arm: ProbCut writes `mv` without its piece, reintroducing the desync |
| `6407061` | RAR-S58 | `dfa965e` | 4.7c-only arm: 4.7a reverted out of the accepted bundle |
| `76e72bb` | RAR-S56 | `090dedc` | 4.7a: hard `nmp_eval >= beta` entry, old margin re-homed onto `static_eval` |
| `7ea0620` | RAR-S63 | `05ba633` | 4.5.3 variant: ProbCut does not record its speculative move |
| `b517991` | RAR-S66 | `e2fd4e0` | `ImprovingPly4Fallback` default 0 → 1 |
| `23b8a7a` | RAR-S76 | `df6308e` | B.2.3 theta at iteration 3,900 baked into the 82 `CoreParams` defaults (diagnostic peek, never merged) |
| `883666d` | RAR-S82 | `7ba3a1b` | RAR-S82's block-1 theta baked into `ProofParams` (diagnostic probe) |
| `11e7145` | RAR-S84 | `f5d16d8` | RAR-S83's block-2 theta baked into all 36 coordinates (the B.3.4 gate candidate; `f53ca7d` baked the same values on `dev`) |
| `bff5fbf` | RAR-E24 | `f5802ef` | C.2's attribution-baseline candidate: the unchanged surface refitted on `hce-v4-tb` (`src/eval/params.rs`, `src/eval/material.rs`, final vector `50D7C4FE…`) and version `2.6.0-dev+e24refit`; a detached commit on no ref, proved through a temporary index to reproduce its tree (`f65a08b`) from `f5802ef` |
| `be5a802` | RAR-E24 | `bff5fbf` | Gate 2's arm: the `c2margin` block's rounded theta baked into the 28 `src/search/params.rs` defaults on the refit candidate, version `2.6.0-dev+e24gate2` (bench 12,351,448); applied after `bff5fbf`'s patch on `f5802ef`, proved through a temporary index to reproduce its tree (`2832703`); the throwaway branch is deleted |
| `f68bd31` | RAR-E25 | `05c792b` | Gate 1's candidate: C.3's king-safety unit, version `2.6.0-dev+c3king` (bench 14,270,302); proved through a temporary index to reproduce the arm's tree (`25f76d41…`); the throwaway branch `c3-arm` is deleted |
| `936e274` | RAR-E25 | `f68bd31` | Gate 2's arm: the `c3margin` block's rounded theta baked into the 28 `src/search/params.rs` defaults on the gate-1 candidate, version `2.6.0-dev+c3gate2` (bench 13,187,295); applied after `f68bd31`'s patch on `05c792b`, proved to reproduce its tree (`c31a02ec…`) |
| `160f414` | RAR-S105 | `4e7a391` | C.10.5's gate arm: RAR-S104's rounded theta baked into 76 of the 82 `src/search/params.rs` defaults and `eval::LAZY_MARGIN`, version `2.6.0-dev+c10gate` (bench 13,987,223); proved through a temporary index to reproduce the arm's tree (`04c60308…`); on the throwaway branch `c10-arm` until the gate is read |
| `082a780` | RAR-R16 | `b96a9c1` | D.1.5's gate arm: D.1.4 block 1's theta baked into the thirteen clock defaults, version `2.7.0-dev+d15fit`; reproduces the arm's tree (`087e0beb…`); the throwaway branch `d15-arm` is deleted |
| `2d013c8` | RAR-R19 | `027a604` | `AspFailHighReduce` 1 as the default, version `2.7.0-dev+d16fix`; reproduces the arm's tree (`2ff4b241…`); the throwaway branch `d16-arm` is deleted |
| `6fd195e` | RAR-R20 | `097ea5d` | the cascade fix's four parts as the defaults, version `2.7.0-dev+d16fix4`; reproduces the arm's tree (`3678a90f…`); the throwaway branch `d16-arm2` is deleted |
| `217125b` | RAR-R21 | `2f17467` | the cascade cluster's four parts as the search defaults, version `2.7.0-dev+d16fit` (the SPSA block's fit arm); reproduces the arm's tree (`56fd6135…`); the throwaway branch `d16-fit` is deleted |
| `584c02d` | RAR-R22 | `570555b` | the cascade cluster at RAR-R21's block-1 values as the search defaults, version `2.7.0-dev+d16gate2`; reproduces the arm's tree (`ea3e13ab…`); the throwaway branch `d16-gate2` is deleted |
| `a344748-d788-p305-diag` | D.7.8.8 | `a344748` | a diagnostic, never an arm: the donor's SEE forms, root re-scoring and tie rule behind `RAROG_SEE_VARIANT` bits, for position 305 against the twin (`analysis/d788_p305_2026-11-19.md`); `a344748` is on `d7-kernel`; proved 2026-11-19 to apply and reproduce the diagnostic's diff (SHA-256 `1b65be12…d274`) |
| `1bbab9f-d7811-root-rescore` | D.7.8.11 | `1bbab9f` | never an arm: the donor's live re-scoring of the root, its screen `NO_CHANGE` (`analysis/d7811_root_rescore_2026-11-20.md`), kept for the step's retry trigger; `1bbab9f` is on `d7-kernel`; proved 2026-11-20 to apply and reproduce the diff (SHA-256 `134aab10…d98e`), `bench 13` 3,369,926 |
| `7703768` | RAR-R27 | `6253027` | the LMR correction term capped at one ply as the search default, version `2.7.0-dev+d16gate3`; reproduces the arm's tree (`f82869d2…`); the throwaway branch `d16-gate3` is deleted |
| `d120-rar-p63-counts` | RAR-P63 | `f5430b3` | never an arm: D.12.0's census, 46 counters behind `diag` at the kernel's board call sites (makes, check masks, exchange tests, generations by site; the recapturer searches that cannot change an exchange answer); `f5430b3` is on `d12`; proved 2026-11-30 through a temporary index to apply and give the tree `4db6f8cd…` (SHA-256 `b7dc557e…f552`) |
| `d14-rar-r39-screen` | RAR-R39 | `6c2df60` | never an arm: D.14's screen, six counters behind `diag` at the root's soft-stop vote (searches at four threads under a clock, those with a vote, those in which a thread that voted would have withdrawn, the events, the votes, the stops that rested on such a vote); proved 2026-12-01 through a temporary index to apply and give the tree `c5b56ffe…` (SHA-256 `cfe9fa29…dd9c`) |

**Added 2026-11-04 (D.1's gate arms):** the six rows from `082a780` to
`7703768` are D.1's arms, whose patches were written when each arm was
built. Each was proved, through a temporary index, to apply to its base
and reproduce the arm commit's tree exactly
(`analysis/artifacts/ref-prune-2026-11-04/prove_patches.sh`); every base
is on `d1`, held under PR #12 (`refs/pull/12/head`). The citing
documents name the recipe, and the six throwaway branches were then
deleted (maintainer decision 2026-11-04: a recipe in Git, not a branch
or a tag, carries an arm).

**Added 2026-10-04 (B.10's ref review):** the last three rows came from the
throwaway branches `diag/b23-theta3900`, `b33-block1-probe` and `b33-gate`,
each one diagnostic commit on a parent `dev` contains. Each was captured with
`git diff <base> <arm>` and proved, through a temporary index, to apply to its
base and reproduce the commit's tree exactly
(`analysis/artifacts/b10-release/save_branch_patches.sh`), so the branches
are no longer the only carriers. Their bases were then reachable from `dev`.

**Updated 2026-10-05 (B.10's *Ref review after the release*, `docs/archive/PLAN-closed-2026-10-05.md`):** the
`arm/*` tags are retired. The first six rows' bases (`1155ec3`, `db19aef`,
`dfa965e`, `090dedc`, `05ba633`, `e2fd4e0`) are on no ref and restore from
the 2026-09-27 bundle (`../ledger_commits_2026-09-27.md`), where they sit
under `refs/tags/arm/*`:
`git fetch analysis/artifacts/git-history-2026-09-27/rarog-full-history.bundle "refs/tags/arm/*:refs/archive/arm/*"`
(proved 2026-10-05 into an empty repository: all six patches apply). A
prune may drop them from the working repository, so fetch them before
applying one of those patches. Those arms change the
2.4.0 search, which B.8 deleted. The RAR-S76, RAR-S82 and RAR-S84 rows'
bases (`df6308e`, `7ba3a1b`, `f5d16d8`) left `dev` when it was reset to
`master` after the 2.5.0 squash merge; they are held
under PR #2 (`refs/pull/2/head`), whose tag `archive/pr2-version-2.5.0`
was deleted on 2026-10-22.

## What was deliberately NOT preserved, and why

**Thirteen cited commits touched no `src/` file.** They are registration,
record and tooling commits whose content is already in the tracked documents
they edited. The citation is a date-stamp on a record, not a pointer to an
artifact, so there is nothing to reconstruct.

**Nine further cited commits sit deep on a 113-commit development line that
forked from `a5fd288` (Version 2.3.1) and was never merged** — the Phase-4.2,
4.3a and 10.x era. A diff from a reachable base to any of them runs 4,500 to
14,000 lines and is a whole-branch snapshot, not a recipe. Their rows are
closed results whose value is the finding; several say in terms not to retry
the mechanism. `ba3170b` (RAR-S20) is the one with a parameter recipe, and it
already carries all seven values and both bench fingerprints inline in its row.

That line is **not** removed by `git gc`: it is unreachable from any ref but
still held by the reflog, and only expiring the reflog would drop it. Nothing
in this clean-up expired a reflog.

**Superseded 2026-09-27:** the reflog is no longer the safeguard. That line
and every other unreachable commit are preserved in the bundle recorded in
`../ledger_commits_2026-09-27.md`, which also lists every cited commit outside
the refs, so the reflog may be expired without losing anything the bundle
holds. The six patches here still apply: their bases are in the bundle
(the `arm/*` tags that also held them were retired on 2026-10-05).
