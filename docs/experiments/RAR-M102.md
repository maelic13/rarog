# RAR-M102 — What a move-similarity test says about Rarog: 23 engines on 8,000 game positions at depth 1, at 100 ms by SIM03's method and at 200,000 nodes — OBSERVED 2026-12-22: at 100 ms the head reads as a classical Stockfish version, 64% to 68% with three of them

Indexed under *2. Measurement, harness and tuning* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-22. The maintainer asked for it; the
  design is the main session's (R3), the tool and the read another session's.
  RAR-M101 is taken on the branch `e9-evaluation-fit`.
- Disposition: observation — read 2026-12-22 on the amended panel of 12, no fault: at 100 ms the head agrees with Stockfish 16 hand-crafted on **67.65%** of 2,000 positions, with Stockfish 10 on 65.60% and with Stockfish 11 on 64.45%, as closely as those three agree with one another (64.35% to 66.05%), where unrelated pairs average 58.91% and Rarog 2.8.0 read 57.70% to 59.35% against the same three; at depth 1 **60.17%** with Stockfish 11 on 8,000 positions, 52.01% for 2.8.0.
- **Kind:** an observation by a new instrument. It accepts and rejects no
  engine change. Evidence layer: move agreement, which is not Elo.
- **Use:** what a tester's similarity check will show for the current Rarog,
  so that the README and any announcement describe it truthfully; and the
  baseline for the same read after the constants' refit (E.10) and after the
  first network of Rarog's own (Phase G).
- **The card:** `analysis/similarity_test_2026-12-22.md` owns the community's
  method and its published figures, the three arms (D1, T100, N), the rules for
  the positions, the controls, the frozen reading rule and what was settled at
  the build.
- **Earlier answers:** none. No record here has measured move agreement
  between whole engines as a test of kinship. RAR-O10 to RAR-O12 scored moves
  against Stockfish 19's, for strength.

## Panel

`D:\chess\engines\` unless a full path is given; hashed 2026-12-22.

| Engine | File | SHA-256 |
|---|---|---|
| Rarog head | `rarog\rarog-dev-20261222-fb617dee-windows-x64-pext.exe`, built from `fb617dee`, `bench 13` 1,951,663 | `610D1C99D55D55293686EC6D7338651285ADA3BA7052C4BE2A45938C8B82BEBD` |
| Rarog 2.8.0 | `rarog\rarog-2.8.0-windows-x64-pext.exe` | `4AF183CB3DC3510EBDB8C143956DC56271F73263E3961E959AD5917F41206D8C` |
| Rarog 2.4.0 | `rarog\rarog-v2.4.0-windows-pext-pgo.exe` | `FDECF86B82408AA4A3780DB65005D2C36ACE0CBA1ECED8FDD580EDBB8D6894C5` |
| Basilisk 1.12.0 | `basilisk\basilisk-1.12.0-windows-x64-pext.exe` | `009755EC083112AD9073B62D54CBB5C54800B96EC1086C935E32BCEF82146E38` |
| Basilisk 1.13.0 | `D:\code\basilisk\tools\test_engines\basilisk-1.13.0-pext-pgo.exe` | `50D24DB194A4B141822102071F581C27EBBB71CD78AC1C6186B42FD4780BB741` |
| Stockfish 10 | `stockfish\stockfish-10-x64-bmi2.exe` | `25108B8C3DB1F9E54B06722BA0049FC7BA3CD425B401F21DB818E00214ABA0F4` |
| Stockfish 11 | `stockfish\stockfish-11-x64-bmi2.exe` | `271B62DCE0226789433A86CBAD8A5A14A1DD06E846974D9501CFD82DD1DA5B02` |
| Stockfish 15.1 | `stockfish\stockfish-15.1-x64-bmi2.exe` | `CCB8B79B1A234D9E24063676003718BFCB239C5F406CBC3C7F6A83C29DC0D9F3` |
| Stockfish 16 hand-crafted | `stockfish-16-x64-bmi2-classical-pgo.exe` | `041396A4B14EC25BAE0B57F90E917A17E7FCEB1FBBAB80859EE2EC3774D25442` |
| Stockfish 18 | `stockfish\stockfish-18-windows-x86-64-bmi2.exe` | `BF2D8BF60AC6F3BA58DF08B1B0C5F4DEC759B994D8F4532B07FE62986DC03288` |
| Stockfish 19 | `stockfish\stockfish-19-windows-x86-64-universal.exe` | `45BC8E4969147DB9C2EB533810637994619BFF0EACC81CCFD9854394901BCBD0` |
| Ethereal 14.40 | `Ethereal-14.40-pext-pgo.exe` | `317A21DBE9A3C37D8E7B86843712CE061569CB8FC7BD94B0E08DA1B69F74BCD8` |
| Berserk 4.7.0 | `berserk-4.7.0-hce-native-pgo.exe` | `2F1D85FA6E86315D1E03610E539E448AA750C9F697322C252BEA73AD1E4257BF` |
| Weiss 2.1-dev | `weiss-2.1-dev-c735b8f-pext-pgo.exe` | `EC81CD42E580B4FC03114C7440927AF41C9CF2D19B3376BD4C9AE92BE3E41B9F` |
| Sirius dev | `sirius-dev-c2abbc57-native-pgo.exe` | `554BCE836FED837A6FCD881DBE1CACE58AF4DFA1331EB61B108ECFA4C4AA951B` |
| Koivisto 4.83 | `Koivisto_4.83-x64-windows-popcnt-avx.exe` | `A42384F33EAB487671A4B49B1F7C5A846985BB60BE7CDBC2859168C04EFC44D4` |
| Fruit 2.1 | `fruit_21.exe` | `7F321A960887AF6C52B5768A2C5B5A85720358398A8790FD8DEB281FE2CB2565` |
| Fire 8.3 | `Fire_8.3_x64_bmi2.exe` | `C2967A3DF8824EF65B8E1FD8CBDC92E5DC9B2ECEEF48A3AE34E1661ADFAA1D9A` |
| Critter 1.6a | `Critter_1.6a_64bit.exe` | `A8988AC94B0513B29A4F91DB9618F412B01DACCBAC0B32C2E98205D05B3E63D2` |
| Komodo 14.1 | `komodo\komodo-14.1-64bit-bmi2.exe` | `0D32BCBD0D4276219C74F1CA0AAAAAA004248E2C6F31C74A53F5B7697B4A77FD` |
| Houdini 6.03 | `houdini\Houdini_6.03_Pro_pext_x64.exe` | `E5C0FDC5A8115387350AB484C78959E6BD68ACA32A9F67DF8BE03584041B7CBB` |
| Deep Rybka 4.1 | `rybka\Deep Rybka 4.1 SSE42 x64.exe` | `15901A12179EBD773871AE556CCFC05CAB85C30D014345F6EA64B77F44DC9923` |
| Reckless 0.10.0-dev | `reckless\reckless-dev-20261126-8d7d1dd8-windows-avx2-pgo.exe` | `427673F9B11C51966DA2562A228636144BEED3C9503476DA8C78098802A0AA8D` |

Options sent: Hash 64 and one thread to all (`Threads`; Rybka's `Max CPUs`;
Fruit has one thread and no option). The clock's reserve at its minimum:
`Move Overhead` 0 for Rarog, Basilisk, Stockfish and Houdini, `MoveOverhead` 0
for Ethereal, Berserk and Reckless and 1 for Sirius, `Overhead ms` 0 for
Komodo, `TC Buffer` 0 for Rybka; no arm has a clock, so it should not matter.
`Use NNUE` false for Stockfish 16. Books off: `OwnBook` false for Koivisto,
Fruit, Critter and Komodo, `Own Book` for Houdini, `NoobBook` for Weiss.
Tablebases off: no path is set, `Use Syzygy` false for Komodo, `Tablebase
Usage` `Disable` for Critter. `Ponder` false for Komodo, whose default is on;
`NUMA Enabled` false for Houdini. Everything else is at its default.

## Conditions

- One engine process on one physical core of its own, pinned, one logical CPU
  of it; the core of CPU 0 left free. T100 runs at most 8 engines at once on
  this 16-core host, D1 and N up to 15.
- An idle host by the harness's own check. If another harness, engine or build
  appears during the read, the read stops, keeps what is complete and says so.
- Order: D1, then N, then T100 with its second pass. Over three hours of wall
  time in all, D1 and N are read in full and T100 for the Rarog, Basilisk and
  Stockfish engines and four others, and the rest is named as left out. The
  read is not shortened for any other reason once a number is seen.
- Outputs: `local/tools/results/rar-m102-*`.

## The run

One command, the maintainer's (their direction of 2026-12-22): about 2.5 hours
of an idle host, by the smoke's rates: D1 8 minutes, N 45, T100 with its second
pass 95. It waits for an idle host before each arm. The same command resumes
it after a stop. It is started in the worktree or checkout that holds this
branch, from PowerShell or a terminal with the system's ordinary PATH: Houdini
does not start from Git Bash.

```powershell
D:\code\rarog\.venv\Scripts\python.exe tools\similarity.py run d1 nodes t100 --out rar-m102
```

Then `tools/similarity.py report` on each arm's directory, seconds each, with
`--engine rarog-head` and the controls as `--pair`.

The building session had started D1 and stopped it on that direction, with
54,458 of its 184,000 searches answered. They are kept and the command goes on
from them; no agreement was counted on them.

## Amendment, 2026-12-22, before the read

By the maintainer's direction, given before any agreement was counted: the
read is cut to what the question needs. The registered panel of 23 and its
2.5 hours were the main session's design and more than the use asks for.

- **Panel, 12 engines:** the Rarog head, Rarog 2.8.0, Stockfish 10, 11, 16
  hand-crafted and 19, Basilisk 1.13.0, and five of other families: Ethereal
  14.40, Berserk 4.7.0, Weiss 2.1-dev, Sirius dev and Reckless 0.10.0-dev.
  Their files, hashes and options are the table's above.
- **Arms:** D1 on all 8,000 positions; T100 on the first 2,000 positions of
  the set, one pass. N and T100's second pass are not run. A pair in T100
  is then read to about ±2.2 points at 95%.
- **Reading rule:** unchanged. The families are the same; the unrelated
  pairs are the 51 pairs of the 12 whose engines are of different families.
- **Predictions:** unchanged; each of the nine pairs is in this panel.
- **Controls kept:** Stockfish 10 against 11. The known old families and the
  self-agreement pass are not read.
- **The earlier start:** the 54,458 depth-1 answers of the registered run
  stay in `local/tools/results/rar-m102-d1`, unread and unused; this read
  writes `rar-m102a-d1` and `rar-m102a-t100`.

The command, about 10 minutes of an idle host, from PowerShell in the
checkout that holds this branch; it replaces the one above:

```powershell
D:\code\rarog\.venv\Scripts\python.exe tools\similarity.py run d1 --engines rarog-head,rarog-280,sf10,sf11,sf16-hce,sf19,basilisk-1130,ethereal,berserk,weiss,sirius,reckless --out D:\code\rarog\local\tools\results\rar-m102a && D:\code\rarog\.venv\Scripts\python.exe tools\similarity.py run t100 --engines rarog-head,rarog-280,sf10,sf11,sf16-hce,sf19,basilisk-1130,ethereal,berserk,weiss,sirius,reckless --limit 2000 --passes 1 --out D:\code\rarog\local\tools\results\rar-m102a
```

## Prediction, frozen

The card's table, *Predictions, frozen before any run*: nine pairs with 80%
bands. The two that carry the question are the Rarog head against Stockfish 11,
**62%** [55, 70] in T100 and **78%** [65, 90] in D1, with a probability of 0.6
and 0.8 that the pair is in the derivative band.

## Proving the instrument, before the read

1. Unit tests of the position filter and of the agreement count.
2. A smoke on 50 positions with three engines in every arm.
3. Arm N twice on 200 positions for the Rarog head gives the same moves.
4. An engine against itself in N scores 100%, and Stockfish 11 against
   Stockfish 19 visibly less.
5. The driver's moves in N equal those of `colosseum-cli suite --nodes` on the
   same positions.

### Proved 2026-12-22, before the read

- *The set:* `tools/similarity_positions_v1.jsonl`, 8,000 positions, SHA-256
  `8FD59CFAEE789F452D5A44733349C2AA70743D8180EE7310A518A85B68FDA1C4`, seed
  20261222. 9,059 games were drawn from: 718 positions in check, 339 with seven
  pieces or fewer, one with a single legal move and one duplicate were
  rejected. 5,374 come from RAR-M100, 1,611 from RAR-R53, 1,015 from RAR-M99.
- *The smoke* took the whole panel, not three engines: 50 positions in every
  arm, no fault. Fruit 2.1, Komodo 14.1 and Deep Rybka 4.1 do not implement
  `go nodes` and searched until the 30 s limit; by the card's rule they are
  left out of N, which has 20 engines.
- *Determinism:* the Rarog head, Stockfish 11 and Stockfish 19 each gave the
  same 200 moves twice in N.
- *The wire:* those are the self-agreements of 100%; Stockfish 11 against
  Stockfish 19 agreed on 111 of the 200.
- *Against the runner's `suite`,* 50 positions: the same moves for all 23
  engines at depth 1 and for 19 of 20 at 200,000 nodes. Fire 8.3 gave 45 of 50,
  and it differs from itself: 91 of 100 on two passes of this driver, with
  other node counts. N is not deterministic for Fire.
- *The timed arm:* `stop` left 100.3 ms after `go` at the median for every
  engine and 101.0 ms at the latest; every answer came within 4.2 ms of it.
- *Unit tests:* `tools/diag/test_similarity.py`, 26 on Windows. On Linux (WSL2,
  Ubuntu 24.04) the 22 of the position rules, the driver, the pinning and the
  whole run with stand-in engines passed; the count and the report need numpy,
  which that system lacks, and wait for CI. macOS was not run: it cannot pin a
  process, which the tool then writes into the manifest.

## Result

Read 2026-12-22 by the amended plan, the maintainer's run: D1 from 21:06 to
21:11 UTC on 15 pinned cores, T100 from 21:11 to 21:18 on 8, an idle host by
the tool's check (1.5% and 0.7% busy), Colosseum CLI 0.7.0 beside it. Every
answer is there, 96,000 in D1 and 24,000 in T100, and no engine has a fault.
In T100 each engine's answer took 100 or 101 ms at the median and 101 or 102
at the 99th percentile. The figures below are the tool's `report`, quoted.

**The Rarog head against each engine.** Deviations are from the mean of the
51 unrelated pairs, in their standard deviations.

| Against | T100, 2,000 positions | Deviations | D1, 8,000 positions | Deviations |
|---|---|---|---|---|
| Stockfish 16 hand-crafted | **67.65%** [65.60, 69.75] | +3.52 | 53.96% [52.89, 55.08] | +1.00 |
| Stockfish 10 | 65.60% [63.50, 67.65] | +2.70 | 55.96% [54.85, 57.05] | +1.19 |
| Stockfish 11 | 64.45% [62.45, 66.50] | +2.23 | **60.17%** [59.10, 61.26] | +1.58 |
| Basilisk 1.13.0 | 63.15% [61.05, 65.25] | +1.71 | 49.83% [48.73, 50.89] | +0.62 |
| Berserk 4.7.0 | 61.60% [59.50, 63.75] | +1.09 | 45.98% [44.86, 47.09] | +0.26 |
| Sirius dev | 60.85% [58.75, 62.85] | +0.78 | 46.86% [45.80, 47.95] | +0.34 |
| Rarog 2.8.0 | 59.75% [57.55, 62.00] | +0.34 | 44.38% [43.31, 45.53] | +0.11 |
| Ethereal 14.40 | 59.75% [57.65, 61.85] | +0.34 | 28.00% [27.05, 28.95] | −1.41 |
| Stockfish 19 | 58.50% [56.40, 60.70] | −0.16 | 36.40% [35.37, 37.50] | −0.63 |
| Reckless 0.10.0-dev | 58.45% [56.35, 60.60] | −0.18 | 35.01% [33.96, 36.09] | −0.76 |
| Weiss 2.1-dev | 58.05% [55.85, 60.10] | −0.34 | 42.23% [41.17, 43.39] | −0.09 |

**The baseline and the pairs beside it.**

| | T100 | D1 |
|---|---|---|
| Unrelated pairs, mean and standard deviation | 58.91%, 2.48 (54.00% to 69.60%) | 43.15%, 10.76 (21.61% to 57.56%) |
| Stockfish 10 and 11, the control | 66.05% | 80.38% |
| Stockfish 11 and 16 hand-crafted | 64.35% | 67.34% |
| Stockfish 10 and 16 hand-crafted | 64.65% | 64.81% |
| Basilisk 1.13.0 and Stockfish 16 hand-crafted | 62.30% | 68.08% |
| Rarog 2.8.0 and Stockfish 11 | 57.70% | 52.01% |
| Rarog 2.8.0 and Stockfish 10, 16 hand-crafted | 59.35%, 58.20% | 53.0%, 53.1% |
| Stockfish 19 and Reckless | 69.60% | 57.56% |

### What it shows

- **At 100 ms the head sits inside the classical Stockfish family.** It agrees
  with Stockfish 10, 11 and 16 hand-crafted on 64.45% to 67.65%, and those
  three agree with one another on 64.35% to 66.05%. The test does not tell
  the head from a classical Stockfish version.
- **The port did it.** Rarog 2.8.0, the engine before the port, reads 57.70%
  to 59.35% against the same three, inside the unrelated pairs' 58.91% ±
  2.48. The head is about 6 to 9 points above 2.8.0 against each.
- **At depth 1 the trace is the evaluation's source.** The head agrees most
  with Stockfish 11, 60.17%, eight points above 2.8.0's 52.01% and five
  above the highest of the other families' hand-crafted engines with
  Stockfish 11 (26.0% to 55.1%), and below what the Stockfish versions read among themselves
  (64.81% to 80.38%). Against today's Stockfish and Reckless it reads 36.40%
  and 35.01%, below the unrelated mean.
- **Basilisk shows the other pattern:** 68.08% with Stockfish 16 hand-crafted
  at depth 1, 62.30% at 100 ms.

### What the rule said, and where the rule is wrong

By the frozen rule the head is *in the derivative band* against Stockfish 11
in both arms, on the raw line of 60%: 60.17% in D1, whose interval holds 60,
and 64.45% in T100. By deviations no pair of the head reaches 5; one, with
Stockfish 16 hand-crafted in T100, is above 3.

Two parts of the rule do not work on this read, and they are recorded as
faults of the instrument's design, not repaired after the fact:

1. *The raw 60% line is the community's, on its positions.* On this set the
   unrelated pairs average 58.91% at 100 ms, so 22 of the 66 pairs are at 60%
   or above, Berserk and Weiss among them. The control says the same:
   Stockfish 10 and 11 read 66.05% here against the published 60.39%. A raw
   figure from this set is not comparable with a tester's.
2. *The deviations are weak in both arms.* In D1 the unrelated pairs spread
   from 21.61% to 57.56% (Ethereal answers a depth-1 search in six nodes and
   agrees with nobody; the two engines with networks agree with each other),
   so 5 deviations is 96.95%, above the control's 80.38%. In T100 the
   control itself is only 2.88 deviations up.

What stands without the rule is the comparison inside the panel: the head
against the classical Stockfish versions, beside those versions against one
another and beside 2.8.0.

### What it does not show

- Not what a tester's own run will print: their positions and their panel
  differ. A depth-1 check against today's engines alone would not single the
  head out here; one that includes Stockfish 11 or a classical build would.
- Strong engines agree because both find the best move: Stockfish 19 and
  Reckless read 69.60% at 100 ms, the highest pair. The head's agreement with
  the classical Stockfish versions is above Basilisk's with them by 4.3 to
  5.4 points at 100 ms, so strength alone does not carry it, but its share is
  not separated.
- One pass, no self-agreement: the noise ceiling of T100 is not read. A pair
  at 2,000 positions is good to about ±2.2 points.
- The fixed-node arm, the meter for later reads, was not run.

### Calibration of the predictions

| Pair | Predicted | Read | |
|---|---|---|---|
| Head and Stockfish 11, T100 | 62% [55, 70] | 64.45% | inside |
| Head and Stockfish 10, T100 | 58% [51, 66] | 65.60% | inside, at the top |
| Head and Stockfish 16 hand-crafted, T100 | 57% [50, 64] | 67.65% | above |
| Head and Basilisk 1.13.0, T100 | 54% [47, 61] | 63.15% | above |
| Head and Stockfish 19, T100 | 47% [41, 54] | 58.50% | above |
| Head and Ethereal, T100 | 49% [43, 55] | 59.75% | above |
| Head and Rarog 2.8.0, T100 | 48% [42, 55] | 59.75% | above |
| Rarog 2.8.0 and Stockfish 11, T100 | 48% [42, 54] | 57.70% | above |
| Head and Stockfish 11, D1 | 78% [65, 90] | 60.17% | below |

- *Instrument:* six of the eight T100 misses are one miss. The predictions
  took the community's scale, where unrelated engines read near 50%; on
  positions from engine games they read near 59%. The head's lead over the
  baseline against Stockfish 11 was predicted at about 13 points and read 5.5.
- *Mechanism:* the D1 figure was predicted from the weights alone, 924 of 989
  equal. A depth-1 move also passes through quiescence and the root's
  ordering, which are six years apart in the two engines; and the head's
  closest classical relative at 100 ms is Stockfish 16, not 11, which the
  prediction had the other way round.
- *Confidence:* the two band probabilities, 0.8 and 0.6, both came true by
  the rule's letter and neither means what was intended, for the first fault
  above.

**Artifacts:** `local/tools/results/rar-m102a-d1` and `rar-m102a-t100`
(answers by engine, `manifest.json`, `report.md`, `matrix.tsv`);
`rar-m102a-smoke-*`, the command's rehearsal on 20 positions; `rar-m102-d1`,
the registered run's 54,458 answers, unread.

**Retry trigger or `closed`:** closed as an observation. Read again, with
the same 12 engines and arms, after E.10's refit and after the first network
of Rarog's own; the fixed-node arm joins then if a repeatable figure is
wanted. A read meant to predict a tester's number needs the tester's
positions.
