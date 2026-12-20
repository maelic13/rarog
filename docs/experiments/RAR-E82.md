# RAR-E82 — The bishop-and-knight mate valued below every richer win: does lowering its corner table end the knight promotions and the given-up pawns without hurting the mate? — REGISTERED 2026-12-20

Indexed under *5. Evaluation and data experiments* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-20 by the agent (PLAN E.8, item 5),
  before the repaired engine was built. Zero games, minutes.
- **Kind:** a correctness repair of the evaluation, with its activation and
  correctness read. It claims no strength.
- Disposition: retained — read 2026-12-20: confined to its ending, `bench 13`
  unchanged; promotions to a minor fall from 185 and 172 of 200 won positions
  to none, and the mate is found more often, not less. A correctness repair;
  no strength is claimed.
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

## RESULT — read 2026-12-20: every rule held, the repair lands

The repair is `74cd347`; the parity fixture's 69 rows of the ending and the
parity tools follow in `fb52929`, from which the arm was built
(`rarog-e82kbnk-pext-nopgo.exe`, `30A6C2F2…4EAEC8`). `bench 13` is
**1,951,663, unchanged**. Both scripts ran at their registered hashes.

1. **The contract holds:** over every placement of the two kings KBN-K is worth
   at most 7,815 search units, and the same men with a pawn at least 7,941.
   The test fails on the old table and on one lowered by 4,480.
2. **Confined.** *Static:* of the pool's 356,719 rows the 913 of KBN-K move by
   exactly 4,800 and no other moves. *Tree:* none of the 240 positions moves;
   KBN-K is met in none of the 40 and in 2 of the 200.
3. **The promotion is mended.** Positions with a promotion to a minor at some
   depth from 1 to 12, of 200 each:

   | | Base | Repair |
   |---|---:|---:|
   | KBP-K | 185 | **0** |
   | KNP-K | 172 | **0** |
   | KBNP-K | 0 | 0 |

   The fault was not the shallow one recorded: at depth 12 the base still
   promotes to a minor in 74 of KBP-K's 200 and 72 of KNP-K's. The old text's
   "depths 1 to 3" was the compact kernel's search.
4. **The mate is not hurt; it is better.** Won positions mated, White with the
   engine and Black with the tables:

   | | Nodes a move | Base | Repair | Mean plies, where both mate |
   |---|---:|---:|---:|---:|
   | KBN-K | 10,000 | 156 of 400 | **256** | 59.9 → 56.3 |
   | KBN-K | 100,000 | 400 of 400 | 400 | 55.0 → 52.1 |
   | KBNP-K | 10,000 | 176 of 200 | **199** | 20.5 → 17.1 |
   | KBP-K | 10,000 | 152 of 200 | **199** | 34.2 → 21.4 |
   | KNP-K | 10,000 | 136 of 200 | **199** | 37.4 → 23.6 |

   At 10,000 nodes KBN-K is mated only by the repair in 144 positions and only
   by the base in 44. In the three sets with a pawn the base alone mates none.
   What is not mated is drawn.
5. **No explosion.** None of the 280 positions is unfinished, and the two
   iterations that jump are the base's two, node for node. Four searches differ
   by depth 20, all four endings; in each the first depth that differs is one
   where the base meets KBN-K (`met.py`, written after the read).

**By rule 5** it is case 1 of the gating rules and lands without a strength
gate. No strength is claimed: 10,000 nodes is about a fourteenth of a move's
budget at `3+0.03`, at 100,000 both engines mate all 400, and RAR-E80 found no
promotion that cost a result.

**Why the mate itself improved is not tested.** Its differences are the old
ones; what shrank with its level is the aspiration window, the clock's share
and the material's. Any of the three may be the cause.

**What stays.** At 10,000 nodes a move the bishop-and-knight mate is still
missed in 144 of 400 positions, within the fifty moves. The contract now binds
any later fit that moves the piece values, `known_win` or the two drive
tables: the test names it.

Outputs (ignored): `promote.json` `08ECD6DA…032DA5`, `convert.json`
`8E3BB2D0…A3A866`, `confine.json` `8205600F…D4F4F2`,
`growth.json` `3FC5C1E8…7C7DB7`.

## PREDICTION CALIBRATION

| Reading | Predicted, 80% band | Read | |
|---|---|---:|---|
| Confined | 0.97 | yes | |
| `bench 13` stays | 0.6 | yes | |
| Of 240, meet KBN-K; move | 5 [1, 15]; 3 [0, 10] | 2; 0 | inside, both |
| Base, KBP-K with a minor promotion | 60% [30, 90] | 92.5% | **outside, above** |
| Base, KNP-K | 50% [20, 90] | 86% | inside |
| Base, KBNP-K | 0% [0, 3] | 0% | inside |
| Repair, each set | 0% [0, 1] | 0% | inside |
| KBN-K mated at 10,000, base | 97% [80, 100] | 39% | **outside, far below** |
| the repair's change | 0 points [−2, +2] | +25 | **outside, above** |
| KBN-K's mean plies, the change | −1% [−5, +4] | −6.0% | **outside, better** |
| KBNP-K through KBN-K, base; repair | 40% [15, 70]; 5% [0, 20] | 19%; 1% | inside, both |
| KBNP-K's mean plies, the change | −15% [−35, 0] | −16.9% | inside |
| All rules held | 0.88 | yes | |

The misses share one false assumption, that the mate was nearly always found at
10,000 nodes and that its level did not matter to the search. The likeliest
failure named was the right place, the window and the clock's share, and the
sign was the good one.

**Retry trigger:** none. A missed bishop-and-knight mate in a game at a real
budget would open the drive's own card.

## ADDENDUM — registered 2026-12-20, after reads 1 to 5 and before read 6

Reads 1 to 5 say that the trees which move are those that meet KBN-K. They do
not say whether the moves chosen there are as good. Read 6 does, and **it can
only take the repair out**.

6. **Nearby endings.** Fifteen families one or two steps from KBN-K, White with
   the bishop or the knight or two pawns: KBN against a pawn, a knight, a
   bishop, a rook and two pawns; KBNP against a pawn, a knight and a bishop;
   KBP and KNP against a pawn, KBP against a knight, KNP against a bishop;
   KBPP, KNPP and KPP against a bare king. Each: 100 won positions with White
   to move, 50 drawn with White and 50 drawn with Black to move, the clock at
   0, at random by a fixed seed. Both engines choose a move at 10,000 and at
   100,000 nodes, the table fresh, no tables in the engine. A move *keeps the
   result* when its mover's Syzygy verdict stays what it was. `nearby.py`
   `87D5B021…7B98F1`; the base is the build with counters
   (`975AA4A7…0241B1`), whose trees equalled the base's in read 2. Run once
   with the base on both sides, every answer equal.

- **Rule, frozen:** the repair is withdrawn from its branch if at either budget
  the positions where only the base keeps the result outnumber those where only
  the repair does, by an exact two-sided sign test at 5% over all positions, or
  at 1% in any one family. Otherwise it stands. One run, no other family.
- **What it can see:** a move that throws a result away. Not a slower win, nor
  a difference in a handful of positions.
- **Prediction, frozen:** at 100,000 nodes the two searches differ in 15% of
  the positions [5, 40] and the moves in 3% [1, 10]; the base keeps the result
  in 99% [97, 100]; only the base or only the repair in at most 10 together
  (0.8). The repair is withdrawn: 0.03.

### Result of read 6 — read 2026-12-20: the repair stands

Run once, after the addendum's commit `92e69d5`; `nearby.json`
`42C186E7…3E0D8F`. 2,975 positions and not 3,000: KNPP-K gave 25 of its 50
draws with White to move within the script's number of tries.

| Nodes a move | Searches that differ | Moves that differ | Keep the result, base → repair | Only base | Only repair | p |
|---:|---:|---:|---:|---:|---:|---:|
| 10,000 | 1,117 | 288 | 2,944 → 2,945 | 4 | 5 | 1.000 |
| 100,000 | 1,779 | 502 | 2,959 → 2,961 | 1 | 3 | 0.625 |

No family has more than two positions that only the base keeps, and none reads
under p = 0.5. By the frozen rule the repair stands. The moves do change here,
in a sixth of the positions at 100,000 nodes, and as many results are kept as
before. The read does not see a win made slower.

**Calibration.** Searches that differ, 15% [5, 40] predicted, 60% read, and
moves, 3% [1, 10] predicted, 17% read: both **outside, above**; this near the
ending most trees meet it. The base keeps 99% [97, 100] predicted, 99.5% read;
at most 10 discordant, 4 read: inside. Not withdrawn, at 0.97.
