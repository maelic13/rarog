# RAR-E82 — The bishop-and-knight mate valued below every richer win: does lowering its corner table end the knight promotions and the given-up pawns without hurting the mate? — REGISTERED 2026-12-20

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-20 by the agent (PLAN E.8, item 5),
  before the repaired engine was built. Zero games, minutes.
- **Kind:** a correctness repair of the evaluation, with its activation and
  correctness read. It claims no strength.
- Disposition: open
- **The defect.** A bishop and a knight against a bare king are worth 10,000
  plus a table of 3,520 to 6,400 that draws the king to the bishop's corner,
  in all 13,530 to 16,500. Any richer material against a bare king goes by
  another rule: 11,849 at the least with a pawn more, 13,349 at the least for a
  queen beside either minor. So the evaluation gains up to 4,481 by giving the
  pawn away and prefers a knight to a queen. Both are Stockfish 11's. Today's
  engine plays `f7f8n` at depth 3 from `1B6/5P2/8/2k2K2/8/8/8/8 w`.
- **Exposure** (RAR-E80): a bishop and a pawn against a king in 93 of 6,000
  games at `3+0.03`, KBN-K in 39 of 7,000; 63 knight promotions, none of which
  lowered a tablebase verdict. No game's result is known to turn on it.

## The repair

`push_to_corners` lowered by 4,800 on every square: 1,600 in the corner, −1,280
at the least, the whole ending 8,730 to 11,700. Nothing else changes.

- **Why 4,800:** 4,652 is the least that puts every value of the ending below
  every value of the same men and one more, wherever the kings stand, and the
  table moves in steps of 320.
- **Mechanism:** a comparison between two won endings is settled by material
  again. Every difference inside the table is kept, so the drive to the corner
  is the one that was there.
- **Set aside:** a flatter table weakens that drive; raising the bare-king rule
  moves the value of every won ending against a bare king.
- **Interactions.** The search reads the level in three places: the aspiration
  window opens with the square of the score, the halfmove clock takes a share
  of it, and material scales it. All three shrink with it. The correction
  history learns in the same units. So the mate is played out again (read 4).
- **Contract:** every value of KBN-K lies below every value of the same men
  with one more, and above every value that is not a known win's that it can
  come from. The values stay symmetric by colour and the evaluator never reads
  the clock.

## Reads

Base: `rarog-e8base-pext-nopgo.exe` (`35D7FFBA…69C156`), whose engine
source is this commit's. Repair: the same build of the repair's commit. One
thread, node or depth limits, no tables in the engine. `reads.py`
`6BCF5B69…62BD06`, `growth82.py` `205A6F15…79F0E9` in
`local/analysis/artifacts/e82-kbnk-2026-12-20/` (ignored); run once with the
base on both sides, every answer equal, its figures not looked at.

1. **The contract,** as a test over every placement of the two kings.
2. **Confinement.** *Static:* the 356,719 positions of RAR-E76's pool. *Tree:*
   the 40 bench positions at depth 13 and 200 game positions at depth 12, a
   fresh process each, beside the base built with its counters.
3. **The promotion.** 200 won positions each of KBP-K, KNP-K and KBNP-K, the
   pawn on the seventh and free to queen with the win kept; depths 1 to 12, the
   table cleared before each. Counted: a promotion to a knight or a bishop.
4. **The mate.** The engine with White against the tables' longest defence, at
   10,000 nodes a move: 400 won KBN-K, and 200 each of KBNP-K, KBP-K and KNP-K
   with the pawn on ranks 2 to 6; KBN-K at 100,000 too. Mate, or a draw by any
   rule; the plies to mate.
5. **No explosion:** the standing contract's 280 positions at depth 20.

## The rules, frozen

1. **Confined** means: in the pool every row but KBN-K's keeps its value and
   every KBN-K row moves by 4,800 toward zero; and no position's tree moves
   unless the base met KBN-K in it. Anything else is not this repair, and it
   goes back to research.
2. **It must mend what it is for:** no set of read 3 has more positions with a
   minor promotion than the base, and KBP-K and KNP-K have fewer. Otherwise it
   does not land.
3. **It must not cost the mate.** It is withdrawn if in any of read 4's five
   cells fewer positions are mated, or the mates both reach come later by over
   5% of the mean plies, by an exact two-sided sign test at 1%.
4. An iteration that jumps or a position unfinished, where the base has none,
   is carded before it lands.
5. **All held:** it is case 1 of `docs/rules/gating.md`, a change confined to
   its domain, and lands without a strength gate. If `bench 13` moves, the
   fingerprint's record moves with it.

**Stop rule:** one run. No other lowering is tried after a figure is seen; a
failed rule sends the item back to research. A defect of the script is fixed,
recorded, and its read repeated whole.

## PRE-REGISTERED PREDICTION (frozen 2026-12-20)

| Reading | Prediction, 80% band |
|---|---|
| Confined, static and tree | 0.97 |
| `bench 13` stays at 1,951,663 | 0.6 |
| Positions of the 240 that meet KBN-K; that move | 5 [1, 15]; 3 [0, 10] |
| Base: KBP-K with a minor promotion; KNP-K | 60% [30, 90]; 50% [20, 90] |
| Base: KBNP-K with one | 0% [0, 3] |
| Repair: each set | 0% [0, 1] |
| KBN-K mated at 10,000 nodes, base; the repair's change | 97% [80, 100]; 0 [−2, +2] points |
| KBN-K's mean plies to mate, the change | −1% [−5, +4] |
| KBNP-K through KBN-K, base; repair | 40% [15, 70]; 5% [0, 20] |
| KBNP-K's mean plies to mate, the change | −15% [−35, 0] |
| All rules held | 0.88 |

- *Basis:* the constants, RAR-E35's playouts of the old evaluation (KBNP-K
  without its pawn in 80%), and the old test's record of depths 1 to 3.
- *Exposure before this:* the constants; one search of the base, the move above.
- *Most likely failure:* the smaller aspiration window or the clock's share
  changes the mate at 10,000 nodes more than expected, either way.
