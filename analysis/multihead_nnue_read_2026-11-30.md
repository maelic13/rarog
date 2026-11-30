# A quiet/noisy NNUE head: a published proposal read, 2026-11-30

A reading of Alan Yuan's article "Engineering Multi-Head Architecture for
Search-Based Chess" (Medium, published about 2026-11-26) and of its post in
r/ComputerChess, for whether it can help Rarog's network phase (maintainer
request 2026-11-30). The article was read in full in a browser. The Reddit
thread's comments could not be read, since both fetch tools refuse the host,
so only the post the maintainer pasted is used. The author's repository was
not opened, and nothing here comes from its code. The article is a proposal:
it reports one classifier accuracy and no game, speed or search measurement.
PLAN owns what this produced: a clause in F.0, a note in F.3 and the
optional rung F.7.2.

## What the article proposes

- The engine: Rust; a HalfKA network mirrored horizontally (32 king
  squares) with castling flags; negamax with quiescence, null move, LMR and
  late futility; Lazy SMP over a lockless table.
- **The head.** The value network's first layer is frozen (256 per
  perspective, concatenated to 512) and a 512 → 16 → 1 head is trained on
  it by binary cross-entropy to output a noisy logit, its bias started at
  the prior's logit. As published there is no activation between the two
  dense layers, so the head is a linear read of the first layer's output.
- **The labels.** Positions with neither king in check, searched by a
  depth-4 negamax: 0 (quiet) when the side to move gains nothing, 1 when it
  gains 50 cp or more (the text says "set to 0", read as a typo), and an
  exponential ramp between, so that about 95% of the labels are exactly 0
  or 1. What the gain is measured from (the static evaluation, presumably)
  is not stated.
- **The data.** About 10 billion positions of the Lichess fishnet
  evaluation set (Stockfish evaluations); every noisy position and 20% of
  the quiet ones are kept for about a 50-50 balance, about 1 billion.
- **The result.** "99%+" accuracy, with no split named and no confusion
  matrix, precision or recall at the threshold used; no Elo and no NPS.
- **The use.** In quiescence, out of check, a noisy probability of at most
  0.2 returns the stand pat at once, before the stand pat is compared with
  beta and before any capture is generated; otherwise quiescence runs as
  before. The cost is estimated at about 33 ns a call on an Apple M4 from
  an operation count, close to one SEE, and not timed in an engine. A false
  quiet is asserted to cost about 60 cp, not 200.
- **Its other proposal (data).** Against injecting synthetic positions into
  rarely visited king buckets: train on the natural distribution, with the
  centipawn label mapped to a win rate by a sigmoid and an MSE loss. In late
  epochs, drop positions at random with keep probability
  1 − s·(1 − 1/(1 + (cp/360)²)), s a strength. Argued, not measured. It
  warns, without a source, that nets which discarded positions above 500 cp
  lost a disproportionate share of promotions.
- **Zugzwang** appears only as an argument for keeping lopsided positions
  in the data. The article proposes no zugzwang head; the Reddit post asks
  whether the approach could detect zugzwang.

## Derived from the article's numbers

- Keeping every noisy position and a fifth of the quiet ones to reach 50-50
  puts the noisy share of the source near 0.2 / 1.2 ≈ 17% (Talkchess, below,
  gives 20% to 40% for the trainers' cruder filter). Accuracy on the
  rebalanced set says little about the error rate at the gating threshold
  on the source distribution, and nothing about the positions quiescence
  visits, most of which follow a capture. That is the gap between the
  training stream and the evaluated positions that F.4 measures (TD-10).
- The gate matters only at nodes whose stand pat is below beta. At or above
  beta, Rarog's quiescence already returns before generating a move
  (`src/search/compact/quiescence.rs:83-86`), and the article's own baseline
  does the same. Below beta is where a missed winning capture changes the
  returned score, so the gate's saving and its errors fall on one
  population of nodes.
- Below beta, Rarog's quiescence already computes a verdict of the same
  kind: whether any noisy move clears the SEE threshold, which reads
  alpha − eval, the correction and the history
  (`rules::q_see_threshold`, `src/search/compact/rules.rs:2079-2090`). The
  head's question is whether it says more than that verdict, or the same
  thing more cheaply.

## Prior art

Searched on 2026-11-30 (the web, Talkchess, the local Stockfish clone and
the local trainer). Not found: an engine or a paper with a quiet/noisy head
on an NNUE accumulator, or a learned predictor of zugzwang or of the null
move's safety. That means "not found", not "untried": Discord, Fishtest's
test names and OpenBench instances were not searched.

- **The donor's nearest precedent.** Stockfish 19's network has two
  outputs, a PSQT term and a positional term, and their disagreement,
  `nnueComplexity = |psqt − positional|`, scales the optimism up and the
  evaluation down (`git show sf_19:src/evaluate.cpp`, lines 54-57; sf_19 is
  `edb0d9db`). At the dev commit `1e7e6bde` (2026-11-14), after the PSQT
  output was removed, the same idea is the correlation between the network
  and a material count (`scale_evaluation`, lines 59-74). A second
  network-derived quantity has therefore run in the primary donor, used
  softly in the evaluation's scaling and never as a gate on quiescence.
- **Training filters.** nnue-pytorch's `--smart-fen-skipping` skips
  positions in check or whose best move is a capture (from fork READMEs;
  the official source was not read). The local trainer's
  `tools/extract_nnue.py` (`D:/code/net_trainer`) skips positions whose
  played move is a capture or a promotion. The noisy positions a head
  needs are the ones the value net's data drops.
- **Talkchess** ("Why NNUE trainer requires an online qsearch on each
  training position?"). A developer of Stockfish's trainer recalled that
  training on non-quiet positions made nets significantly worse, about 100
  Elo from memory, with no record linked. Another reported linear models
  trained with non-quiet positions 60 to 80 Elo worse in Senpai 2
  experiments, with 20% to 40% of positions skipped as non-quiet depending
  on the source. These are forum recollections.
- **Multi-head networks.** Lc0 carries policy, value and moves-left heads
  on one body. KataGo's paper credits its auxiliary ownership and score
  targets with further gains in training efficiency (arXiv 1902.10565; the
  ablation numbers were not read). Both are large networks; an NNUE's first
  layer holds most of its capacity, and a second target competes for it.
- **This record's negative prior.** Triumviratus's policy network inside
  alpha-beta lost in four forms, −22.8 to −85 (TN-6, PLAN F.0): a static
  verdict from the network loses to histories that adapt to the subtree.
  The quiet gate is a static verdict that replaces a search, so the same
  caution applies.
- **Zugzwang.** The classical guards are a material floor and a
  verification search (verified null-move pruning, David-Tabibi and
  Netanyahu, arXiv 0808.1125). Rarog has both: the null move's material
  floor (`nmp_gate`, `src/search/compact/rules.rs:1238-1249`) and its
  verification (`NullOutcome::Verify`, `rules.rs:1317`), with a soundness
  suite (`tests/zugzwang.rs:197`).

## What it could do for Rarog

Three forms, in order of risk; PLAN F.7.2 holds the card.

1. **A probe**, the article's own form: what the frozen first layer already
   encodes about the side to move's tactical gain, read as a classifier on
   the positions quiescence visits, beside Rarog's SEE verdict on the same
   positions. Information only, and the cheapest.
2. **A training target**: the head trained with the value net and dropped
   at inference, so it can shape the first layer at no cost in play. It is
   judged by the value's held-out loss, which can refuse, and by an SPRT,
   which alone accepts.
3. **A search signal**: the hard gate, or, after the donor's precedent, a
   soft input to the quiescence SEE threshold or to the futility margins.
   It is bounded first by the quiescence work it could save, read with the
   `probes` and `pricing` builds at PROCESS's rate of roughly 2 Elo per 1%
   NPS at `3+0.03`.

Zugzwang has low expected value: a count of the null-move cutoffs that a
deeper search overturns comes first, and its positives would be rare.

Not usable as it stands: the article's data (Stockfish evaluations of
Lichess positions) under Phase F's own-data rule, its weights, and its code,
which was not read. The late-epoch curriculum is a recipe variant for F.3
only if F.3's reads show lopsided rows costing the central band; F.4
already measures the stream's shape rather than assuming it.

## Sources

- Alan Yuan, "Engineering Multi-Head Architecture for Search-Based Chess",
  Medium, November 2026:
  https://medium.com/@alan0408yuan/multi-head-architecture-for-search-based-chess-dc67949f6fe0
- The Reddit post (comments not read):
  https://www.reddit.com/r/ComputerChess/comments/1y6emc9/multihead_architecture_for_searchbased_chess/
- Stockfish: `sf_19:src/evaluate.cpp` and `1e7e6bde:src/evaluate.cpp` in
  the local clone.
- nnue-pytorch fork README on smart FEN skipping:
  https://github.com/SFisGOD/nnue-pytorch
- Talkchess, "Why NNUE trainer requires an online qsearch on each training
  position?": https://talkchess.com/viewtopic.php?p=916873
- D. J. Wu, "Accelerating Self-Play Learning in Go":
  https://arxiv.org/abs/1902.10565
- O. David-Tabibi and N. S. Netanyahu, "Verified Null-Move Pruning":
  https://arxiv.org/abs/0808.1125
