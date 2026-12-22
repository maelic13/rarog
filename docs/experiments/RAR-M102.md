# RAR-M102 — What a move-similarity test says about Rarog: 23 engines on 8,000 game positions at depth 1, at 100 ms by SIM03's method and at 200,000 nodes — REGISTERED 2026-12-22, before the tool was written and before any search

Indexed under *2. Measurement, harness and tuning* in [`docs/EXPERIMENTS.md`](../EXPERIMENTS.md).

- **Date / owner:** registered 2026-12-22. The maintainer asked for it; the
  design is the main session's (R3), the tool and the read another session's.
  RAR-M101 is taken on the branch `e9-evaluation-fit`.
- Disposition: open — registered 2026-12-22; the tool is built and proved, and the read is the maintainer's one command (*The run*).
- **Kind:** an observation by a new instrument. It accepts and rejects no
  engine change. Evidence layer: move agreement, which is not Elo.
- **Use:** what a tester's similarity check will show for the current Rarog,
  so that the README and any announcement describe it truthfully; and the
  baseline for the same read after the constants' refit (E.10) and after the
  first network of Rarog's own (Phase F).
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

Not read.
