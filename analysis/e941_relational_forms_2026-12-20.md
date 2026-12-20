# E.9.4.1 — Relational forms: which terms that price two things together are worth a build

The card PLAN E.9.4.1 asks for: zero games, no engine change. It says which
families are read, what each must show before any engine code, what it may
cost, and how the fit and the gate are run. The screen it registers is
RAR-E85, which holds every line, gate and statistic. This text is the card
after its independent review (the last section); nothing was read before it.

## Decision needed

Whether E.9.4.2 builds anything, and what. The answer after this card: **only
what RAR-E85's screen admits, and only families that cost next to no time.**
The screen runs in the tools on the corpus of E.9.3's first cycle, over the
surface that cycle leaves. With no cluster admitted E.9.4 closes `NO_CHANGE`
and E.9.4.2 and E.9.4.3 are dropped.

## Known evidence

- **Rarog's own.** No measured defect names a relational term. One family has
  a signal here: ring and flank attacks as 14 linear counts a king gain
  +0.140% ± 0.012 of held-out loss beside the refitted king danger (RAR-E81).
  Only the danger was free there; the port's `flank_attacks` and
  `pawnless_flank`, linear weights on the same flank, were held, so part of
  that gain may be a refit of them.
- **A static screen finds gain easily** (RAR-E83): 26 family scales fitted on
  the port's own games predict 85,156 field games better by 0.384% ± 0.037.
  That is a refit of levels, not a form, and only a gate says whether any of
  it is strength.
- **Basilisk, the same forms on the same ported evaluation** (priors; its
  BAS-O26 and BAS-E72, 2026-12-08). Nets over a freed control, in its
  tuner's units of 1e-5 of loss, which do not convert to Rarog's percent:
  pawn pairs by file, own +15.0 and enemy +10.6; the king with own pawns
  +12.0 and with enemy pawns +6.4; square tables with the queens off +13.6;
  the passer's blocker +3.0; mobility with the queens off +2.6. Under its
  lines: tempo by material, a piece by either king, pieces by a king's wing,
  the opposition. A cluster of five (queenless mobility, both pawn-pair
  tables, the passer's blocker, the queenless square tables; joint net +42.8)
  was gated at **+1.5 ± 3.1 Elo over 8,000 pairs and not kept**. The gated
  code cost 8.8 ns a node against a budget of 5.0 and a counted estimate of
  5.4, and ran 2.06% fewer nodes a second in the games.
- **The price of time:** 1.67 Elo a percent of nodes a second, RAR-M92's on
  the kernel before the rebuild, a prior here. The node is about 330 ns after
  E.6 (RAR-P82, RAR-P83; inferred), so 1 ns is about 0.3%.
- **What the port's caches cost, counted for this card** (2026-12-20, a
  throwaway build of `e990da2` whose `bench` prints the counts; `bench 13`
  reproduced at 1,951,663 nodes, `bench 16` at 9,371,837;
  `local/analysis/artifacts/e94-card-2026-12-20/`). A node: 0.48 evaluations,
  0.44 on the full path, 0.037 at the lazy exit; **0.028 pawn-table misses**;
  **0.23 king-safety recomputations**, 26% of the times a king's safety is
  asked for (28% at depth 16).

Read together: Basilisk's cluster gave back in time most of what it held,
and the king's cache is not the cheap place it looks. A term kept in the pawn
entry costs a thirty-fifth of its price a node; one kept beside the king's
safety a quarter.

## Unknowns

- Whether a family's net survives the surface cycle 1 leaves: each overlaps
  weights the cycle fits.
- The exchange rate from held-out loss to Elo. There is none (RAR-X03); the
  lines are admission lines for a build, not predictions of strength.

## Hypotheses

- *H1.* The pawn-pair tables, the queenless mobility and the other families
  that cost next to nothing hold enough to be seen in games.
- *H2, the leading competitor.* The existing terms hold most of what a pair
  table can say, the nets are refits of old values under a new name, and the
  gate reads zero as Basilisk's did.
- *H3.* The gain sits in the families that cost time, which this card
  refuses, and what is left is too small to see.

## The families read

| | Family | Shape | Where, against the lazy exit | Cost a node, doubled |
|---|---|---|---|---|
| A | Two own pawns | file distance 0, 1 or 2; both relative ranks; a pair and its mirror image one cell: 297 cells a half | `pawns.rs`, `evaluate_side`, kept in `PawnEntry.score`: before the exit, which it moves | 0.2 ns (a miss in 35 nodes) |
| B | An own and an enemy pawn | the own pawn's file folded, the enemy pawn's file distance toward the centre or the edge, both ranks: 612 cells a half | the same | 0.2 ns |
| E | Mobility with both queens off | the knight's, bishop's and rook's tables again: 38 cells a half | `pieces.rs`, `Maps::pieces`: one table chosen an evaluation; after the exit | 0 |
| F | Threats on a defended piece | `threat_by_minor` and `threat_by_rook` again for a victim its side defends: 10 cells a half | `pieces.rs`, `Maps::threats`; after the exit | 0.2 ns |
| G | The king's flank as linear counts | attacked, attacked twice, defended, defended twice: 4 cells a half | `pieces.rs`, `Maps::king`, which already counts three of the four; after the exit | 0.1 ns |
| I | The man ahead of a passed pawn | its kind and colour by the pawn's rank 4 to 7: 44 cells a half | `pieces.rs`, `Maps::passed`; after the exit | 0.2 ns |

Together 0.9 ns, about 0.3% of the node. RAR-E85 names each family's
control slot by slot.

**Mechanism, interactions, invariants and falsifier.**

- **A, B.** *Mechanism:* chains, duos, hanging pawns, rams and levers priced
  by where both pawns stand; the port prices one pawn's rank and a few flags.
  *Interactions:* the lazy exit reads the pawn score, so the exit's share is
  audited before any game; the initiative and the scale factor read the
  endgame half after every family. *Invariants:* colour and file mirror; the
  pawn entry stays valid for the two pawn sets alone. *Falsifier:* the net
  over the pawn terms and the pawn's square table freed.
- **E.** *Mechanism:* a move's worth differs once the queens are gone.
  *Interactions:* the mobility difference is an input of the king danger. The
  chosen table feeds it too, so that no second sum is kept; with both queens
  off each danger carries `danger_no_queen`, −873 against a threshold of
  100, and the tuner's trace carries the danger's derivative, so the screen
  models the engine exactly. *Invariants:* the choice is by material alone;
  each piece's table is fitted with its cells summing to zero by row count,
  so that it holds no piece value. *Falsifier:* the net.
- **F.** *Mechanism:* an attack on a defended piece is not one on a loose
  piece; `hanging` and `restricted_piece` hold part of it. *Falsifier:* the
  net over the threat tables, `hanging`, `restricted_piece` and
  `threat_by_king` freed.
- **G.** *Mechanism:* pressure on the king's flank beside what the square
  holds. *Interactions:* `flank_attacks` and `pawnless_flank`, linear on the
  same flank, and the danger, all in its control. *Falsifier:* the net.
- **I.** *Mechanism:* what blocks a passer matters by what it is; the port
  grades the path by attack and defence only. Basilisk's read of it passed
  over the same control. *Falsifier:* the net over the passed-pawn slots.

## Closed by cost, not read

The budget below admits no family over 2.1 ns beside the six above.

- **The king and an own pawn, the king and an enemy pawn** (a pawn's offset
  from a king). They would sit beside the king's safety, recomputed 0.23
  times a node: eight lookups each time is about 1.8 ns a node a table, 3.6
  doubled. They would need their own fields in `PawnEntry`, read at the
  king's actual square, since what is stored in `king_safety` feeds the
  danger and chooses among the castled squares.
- **The squares of the king's two rings attacked by each kind of man** (ten
  of RAR-E81's 14 counts): about ten masked counts a king on 0.44 full
  evaluations a node, 6 to 12 ns.
- **Square tables with the queens off:** a second kept sum on the board; the
  first costs 0.53% of the node (RAR-P82), about 1.75 ns, 3.5 doubled.

*Retry:* a form of any of them that costs under 1 ns a node, counted first.

## Not read, each for its cause

- *Tempo by material:* under Basilisk's line, and a tempo meets every margin
  the search compares a static evaluation with: E.9.5's.
- *A piece by its own or the enemy king, pieces by a king's wing, the
  opposition:* each under Basilisk's line on the same form; the first two
  sit in the piece loop.
- *King terms by the enemy queen's presence:* the danger holds it
  (`danger_no_queen`), and a split of the shelter would sit in the king's
  cache at its price.
- *Pawn pairs on the king's wing:* nests A; read only after A passes, by a
  registration of its own.
- *Typed blockers in the king danger:* a split of one input whose weight a
  refit put near zero (RAR-E81); read only if cycle 1's joint arm lands.
- *The imbalance as a full table:* Basilisk's cross terms ran onto their
  bounds (its BAS-O17); no regulariser is designed here.
- *Threats by side to move, a second mobility area, a defender's duties:*
  priors of about +2 from another engine's own tests or none; the duty count
  sits in the piece loop. Phase H's list.

## The budget

**3 ns a node for the cluster,** about 0.9% of the node, set before the
screen. By the estimates the six families take 0.9 of it. After E.9.4.2
builds the cluster and before any game, pooled nodes a second are read by
PROCESS's method (four PGO builds an arm, the two-step read): a point
estimate past −0.9% allows one change, the dearest family by the profile
taken out and the cluster fitted again, and one more read; past the line
again, `NO_CHANGE`.

## Prospective prediction (frozen with RAR-E85)

There.

## Falsifiers and stop conditions

- A method gate fails: back to research, no family read.
- No family passes, or the cluster's joint net is under its line: `NO_CHANGE`.
- The built cluster is past the time line twice: `NO_CHANGE`.
- The gate reads H0: the switch's code leaves the tree, the families go to
  Phase H's list with their tables, and no second gate is played on them.

## The fit, for E.9.4.3

- By E.9.1's objective, K linear in the phase, held at the surface's values.
- A prior toward zero on every new cell, its strength from RAR-E85's grid on
  the folds; a cell seen in fewer than 2,000 train rows or 1,000 starts
  stays at zero. The control carries the grid's weakest prior.
- Folds by the hash of the game's start. The corpus's test split is read by
  no screen and no selection.

## Decision

`MORE_RESEARCH` until RAR-E85 is read. The handoff to E.9.4.2 is then the
admitted cluster with its tables, or `NO_CHANGE`.

**The agent's recommendation.** I recommend against building anything of
E.9.4 before the screen, and against expecting much after it. The one gate
played on these forms, on a sibling of this evaluation, read +1.5 ± 3.1 Elo
and cost 2% of the nodes. What Rarog does differently here is refuse every
family that costs time. What would change the recommendation: a joint net of
the six at twice the cluster's line.

## Review (2026-12-20, before any read)

An independent reviewer read the first draft against the code, the cited
records and Basilisk's two. Its findings, and what each changed:

1. *No admission line, unit, bound or bootstrap was stated.* RAR-E85 states
   them; the card points there.
2. *None of Basilisk's method amendments were carried:* the method gates,
   the free constant for White, the control's prior, the grid and its edge
   flag, the counts' equality, the lazy-exit audit. All are in RAR-E85.
3. *Controls were incomplete* (`flank_attacks`, `pawnless_flank`,
   `restricted_piece`, `threat_by_king`), named by wildcard over divisors
   that are not linear slots, and the mobility table had no anchor. Fixed
   here and slot by slot in RAR-E85.
4. *The king-pawn tables were said both to live in `king_safety` and not to
   feed the danger,* which the code does not allow. They are closed by cost,
   with the fields they would need named.
5. *The cost estimates had no basis in Rarog.* The counts above were read,
   and they close three families.
6. *The budget could not do what the prediction said.* The estimates are now
   points, the time line has an instrument and a cap of one change.
7. *Queenless mobility at no cost contradicted keeping the danger on the
   first table.* The chosen table now feeds the danger, modelled exactly.
8. *The passer's blocker was left out against a passing read on the same
   port;* it is family I. Two of PLAN's candidates were missing; both are
   under *Not read* with their cause.
9. *Statements beyond the evidence:* single nets added as if they were
   joint, an Elo figure at equal nodes not marked as inferred, "a tenth of a
   node" for 2.06%, the estimate confused with the budget, RAR-E83's scales
   described as fitted on field games, RAR-M92's price not marked as the old
   kernel's. Each is corrected or removed.
10. *The fit section mixed units and left the base surface unsaid.* The unit
    is the start; RAR-E85 says what both arms share.

Sound by the review: where each family lives, the names of the weights, the
caches' validity, every number quoted, and the boundary, which no family
breaches.
