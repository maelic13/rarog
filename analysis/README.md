# Analysis and local evidence

Git holds the analyses that open work, a rule, PROCESS or kept code still
names: decisions, designs, recipes and result summaries. Everything else is
under `local/`, which Git ignores and the maintainer backs up outside Git
(PROCESS, *Phase close and the local folder*; `docs/rules/evidence.md`):

- `local/analysis/`: the analyses, arm recipes and archives of closed
  phases, each at the path it had here;
- `local/analysis/artifacts/`: raw results, manifests, frozen experimental
  adapters, candidate patches and vectors, validation logs and evidence
  bundles;
- `local/tools/results/`: run outputs, executables and profiling traces;
- `local/hybrid/`: the frozen oracle package the ledger's oracle rows ran.

A path that an analysis or a ledger record names and this tree lacks is
read under `local/`; a fresh clone does not have it. Keep the recipe, the
source and binary identity and the result in the tracked analysis or the
EXPERIMENTS ledger, and never force-add a raw bundle to make its path work
on another machine.

Required fixtures under `tests/data/`, frozen ranking and floor inputs that
diagnostic tools consume, reusable scripts and vendor source with its
licences remain tracked. A generated origin alone does not make a required
test input disposable.

**Every file in `logo/` stays tracked, used by the README or not.** The logos
are for users, not for code, so "unreferenced" is not a reason to remove one.
Never untrack, ignore or delete a logo file (maintainer decision, restated
2026-09-14 after B.2.0.1 untracked six variants and they were restored).

## What is tracked here

    python tools/diag/phase_sweep.py --list analysis

prints every tracked analysis with the document or code that keeps it. An
analysis stays while something kept names it and leaves in its phase's
closing sweep. There is no hand-kept index any more: the last one had 131
rows on 2026-12-03 and by then no row for 17 tracked files. It is in Git at
`70c1d71` and in `local/analysis/README-index-2026-12-03.md`.
