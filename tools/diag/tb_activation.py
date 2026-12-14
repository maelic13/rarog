#!/usr/bin/env python3
"""Read a tablebase-enabled Colosseum run: activation, conversion, time.

For each side of a finished run directory (`games.pgn`) it reports:

- moves played from a tablebase root (the position before the move is in the
  tables), as a count and a share;
- conversion: every game in which the side to move stood on a clean
  tablebase win (WDL win and distance to zeroing plus the rule-50 counter
  within 100) at any of its moves, and whether that side won it;
- the clock, rebuilt from the moves' times (`t=`): the lowest it fell to and
  the moves that took longer than it held, at tablebase roots and elsewhere;
- for the sides named by `--own-clock`, the moves that ran past the maximum
  Rarog's time manager sets (`src/search/timeman.rs`, its constants read from
  `src/search/params.rs`) by more than the variation's walk through the
  tables may take, half of `Move Overhead`, and a millisecond. Another
  engine's clock has another maximum, so it is not held to this one;
- terminations, time losses included.

  python tools/diag/tb_activation.py --run local/tools/results/<dir> \\
      --syzygy D:/chess/tablebases/syzygy3456 --own-clock <side> [--json out.json]

Exit status 1 when a clean win was not won or a game ended on time.
"""

from __future__ import annotations

import argparse
import functools
import json
import math
import re
import sys
from collections import defaultdict
from pathlib import Path

import chess
import chess.pgn
import chess.syzygy

TIME = re.compile(r"\bt=(\d+)ms")

PARAMS_RS = Path(__file__).resolve().parents[2] / "src" / "search" / "params.rs"
# The time manager's parameters for a clock without or with moves to go.
CLOCK_PARAMETERS = (
    "tm_mtg_cap", "tm_short_clock_ms", "tm_short_mtg_rate", "tm_overhead_moves",
    "tm_adjust_log_mul", "tm_adjust_offset", "tm_opt_const_base", "tm_opt_const_log",
    "tm_opt_const_max", "tm_max_const_base", "tm_max_const_log", "tm_max_const_min",
    "tm_opt_scale_base", "tm_opt_scale_ply_offset", "tm_opt_scale_ply_exp",
    "tm_opt_scale_time_cap", "tm_max_scale_cap", "tm_max_scale_ply_div",
    "tm_mtg_opt_base", "tm_mtg_opt_ply_div", "tm_mtg_opt_time_cap", "tm_mtg_max_base",
    "tm_mtg_max_per_move", "tm_time_advantage_mul", "tm_max_time_share",
)


@functools.lru_cache(maxsize=None)
def clock_parameters(source: Path = PARAMS_RS) -> dict[str, float]:
    """The time manager's parameters at their defaults, from their
    declarations (`name = 5 / 100.0, "Option", range;`), each found once."""
    text = source.read_text(encoding="utf-8")
    values = {}
    for name in CLOCK_PARAMETERS:
        found = re.findall(rf'^ *{name} = ([0-9_]+)(?: / ([0-9_.]+))?, "', text, re.M)
        if len(found) != 1:
            raise SystemExit(f"{source}: expected one `{name}` declaration, found {len(found)}")
        value, unit = found[0]
        values[name] = int(value.replace("_", "")) / float((unit or "1").replace("_", ""))
    return values


def bounds_ms(time_ms: int, inc_ms: int, opponent_ms: int, game_ply: int, movestogo: int,
              adjust: float | None, overhead_ms: int = 10) -> tuple[int, int, float | None]:
    """`TimeManagement::init` for the side to move: its optimum, its maximum
    and the game's adjustment, None until its first clock without `movestogo`."""
    p = clock_parameters()
    moves = min(movestogo, int(p["tm_mtg_cap"])) if movestogo else int(p["tm_mtg_cap"])
    scaled = max(time_ms, 1)
    if scaled < p["tm_short_clock_ms"] and not movestogo:
        moves = int(scaled * p["tm_short_mtg_rate"])
    left = max(time_ms + inc_ms * (moves - 1)
               - overhead_ms * (int(p["tm_overhead_moves"]) + moves), 1)
    if movestogo:
        share = min((p["tm_mtg_opt_base"] + game_ply / p["tm_mtg_opt_ply_div"]) / moves,
                    p["tm_mtg_opt_time_cap"] * time_ms / left)
        most = p["tm_mtg_max_base"] + p["tm_mtg_max_per_move"] * moves
    else:
        if adjust is None:
            adjust = p["tm_adjust_log_mul"] * math.log10(left) - p["tm_adjust_offset"]
        seconds = math.log10(scaled / 1000)
        rate = min(p["tm_opt_const_base"] + p["tm_opt_const_log"] * seconds, p["tm_opt_const_max"])
        share = adjust * min(
            p["tm_opt_scale_base"]
            + (game_ply + p["tm_opt_scale_ply_offset"]) ** p["tm_opt_scale_ply_exp"] * rate,
            p["tm_opt_scale_time_cap"] * time_ms / left)
        most = min(p["tm_max_scale_cap"],
                   max(p["tm_max_const_base"] + p["tm_max_const_log"] * seconds, p["tm_max_const_min"])
                   + game_ply / p["tm_max_scale_ply_div"])
    if movestogo != 1:
        behind = min((time_ms - opponent_ms) / (1 + time_ms + opponent_ms), 0)
        share *= 1 + p["tm_time_advantage_mul"] * behind
    optimum = int(max(share * left, 1))
    maximum = int(max(optimum, min(p["tm_max_time_share"] * time_ms - overhead_ms, most * optimum)))
    return optimum, maximum, adjust


def clean_win(tables: chess.syzygy.Tablebase, board: chess.Board) -> bool:
    """Whether the side to move has a win the rule-50 counter cannot spoil."""
    try:
        return tables.probe_wdl(board) == 2 and 0 < tables.probe_dtz(board) <= 100 - board.halfmove_clock
    except (KeyError, chess.syzygy.MissingTableError):
        return False


def in_tables(tables: chess.syzygy.Tablebase, board: chess.Board) -> bool:
    if board.castling_rights:
        return False
    try:
        tables.probe_wdl(board)
    except (KeyError, chess.syzygy.MissingTableError):
        return False
    return True


def analyse(run: Path, tables: chess.syzygy.Tablebase, base_ms: int, inc_ms: int, overhead_ms: int,
            own_clock: set[str]) -> dict:
    sides: dict[str, dict] = defaultdict(lambda: {
        "moves": 0, "tb_root_moves": 0, "tb_root_ms": [], "lowest_clock_ms": base_ms,
        "past_clock": [], "past_maximum_tb": [], "past_maximum_other": [],
        "won_positions_games": 0, "won_positions_converted": 0, "unconverted_games": [],
    })
    terminations: dict[str, int] = defaultdict(int)
    games = 0
    with open(run / "games.pgn", encoding="utf-8") as handle:
        while (game := chess.pgn.read_game(handle)) is not None:
            games += 1
            names = {chess.WHITE: game.headers["White"], chess.BLACK: game.headers["Black"]}
            terminations[game.headers.get("Termination", "?")] += 1
            winner = {"1-0": chess.WHITE, "0-1": chess.BLACK}.get(game.headers["Result"])
            board = game.board()
            clock = {chess.WHITE: base_ms, chess.BLACK: base_ms}
            adjust: dict[bool, float | None] = {chess.WHITE: None, chess.BLACK: None}
            stood_won = {chess.WHITE: False, chess.BLACK: False}
            for node in game.mainline():
                mover = board.turn
                side = sides[names[mover]]
                side["moves"] += 1
                spent = TIME.search(node.comment or "")
                if spent is None:
                    raise SystemExit(f"{run}: game {games} has a move without its time: {node.comment!r}")
                spent_ms = int(spent.group(1))
                at_root = in_tables(tables, board)
                if at_root:
                    side["tb_root_moves"] += 1
                    side["tb_root_ms"].append(spent_ms)
                    stood_won[mover] = stood_won[mover] or clean_win(tables, board)
                if names[mover] in own_clock:
                    ply = 2 * (board.fullmove_number - 1) + (board.turn == chess.BLACK)
                    _, maximum, adjust[mover] = bounds_ms(
                        max(clock[mover], 1), inc_ms, max(clock[not mover], 1), ply, 0,
                        adjust[mover], overhead_ms)
                    if spent_ms > maximum + overhead_ms / 2 + 1:
                        kind = "past_maximum_tb" if at_root else "past_maximum_other"
                        side[kind].append({"game": games, "clock": clock[mover], "maximum": maximum,
                                           "spent": spent_ms, "fen": board.fen()})
                if spent_ms > clock[mover]:
                    side["past_clock"].append({"game": games, "clock": clock[mover], "spent": spent_ms,
                                               "fen": board.fen()})
                clock[mover] = max(clock[mover] - spent_ms, 0)
                side["lowest_clock_ms"] = min(side["lowest_clock_ms"], clock[mover])
                clock[mover] += inc_ms
                board.push(node.move)
            for colour in (chess.WHITE, chess.BLACK):
                if stood_won[colour]:
                    side = sides[names[colour]]
                    side["won_positions_games"] += 1
                    if winner == colour:
                        side["won_positions_converted"] += 1
                    else:
                        side["unconverted_games"].append(
                            {"game": games, "result": game.headers["Result"],
                             "start": game.headers.get("FEN", "startpos")})
    unknown = own_clock - set(sides)
    if unknown:
        raise SystemExit(f"--own-clock names no side: {sorted(unknown)} of {sorted(sides)}")
    report = {"run": str(run), "games": games, "terminations": dict(terminations), "sides": {}}
    for name, side in sides.items():
        times = side.pop("tb_root_ms")
        side["tb_root_share"] = side["tb_root_moves"] / side["moves"] if side["moves"] else 0.0
        side["tb_root_ms_mean"] = sum(times) / len(times) if times else 0.0
        side["tb_root_ms_max"] = max(times, default=0)
        report["sides"][name] = side
    return report


def worst(moves: list[dict]) -> str:
    if not moves:
        return "0"
    most = max(moves, key=lambda m: m["spent"] - m["maximum"])
    return f"{len(moves)} (most {most['spent'] - most['maximum']} ms, at {most['clock']} ms in game {most['game']})"


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    parser.add_argument("--run", required=True, type=Path)
    parser.add_argument("--syzygy", required=True)
    parser.add_argument("--own-clock", action="append", default=[],
                        help="a side that runs this tree's time manager; repeat for both")
    parser.add_argument("--base-ms", type=int, default=3000)
    parser.add_argument("--inc-ms", type=int, default=30)
    parser.add_argument("--overhead-ms", type=int, default=10)
    parser.add_argument("--json", type=Path)
    args = parser.parse_args()
    with chess.syzygy.open_tablebase(args.syzygy) as tables:
        report = analyse(args.run, tables, args.base_ms, args.inc_ms, args.overhead_ms,
                         set(args.own_clock))
    print(f"games {report['games']}  terminations {report['terminations']}")
    for name, side in sorted(report["sides"].items()):
        print(
            f"{name}: moves {side['moves']}, tablebase-root moves {side['tb_root_moves']} "
            f"({100 * side['tb_root_share']:.1f}%), mean {side['tb_root_ms_mean']:.0f} ms, "
            f"max {side['tb_root_ms_max']} ms; clean-win games {side['won_positions_games']}, "
            f"converted {side['won_positions_converted']}, unconverted {len(side['unconverted_games'])}; "
            f"lowest clock {side['lowest_clock_ms']} ms, moves past the clock {len(side['past_clock'])}"
        )
        if name in args.own_clock:
            print(f"  past the maximum and the walk's share: at tablebase roots "
                  f"{worst(side['past_maximum_tb'])}, elsewhere {worst(side['past_maximum_other'])}")
    if args.json:
        args.json.write_text(json.dumps(report, indent=1), encoding="utf-8")
    unconverted = sum(len(side["unconverted_games"]) for side in report["sides"].values())
    on_time = sum(n for kind, n in report["terminations"].items() if "time" in kind.lower())
    return 1 if unconverted or on_time else 0


if __name__ == "__main__":
    sys.exit(main())
