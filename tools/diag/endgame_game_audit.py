#!/usr/bin/env python3
"""Audit the endings of stored games against Syzygy, family by family.

Every official game of a PGN is walked once. A position of at most
`--max-men` men belongs to a family: its material signature with the
stronger side first (KRPP-KRP), whatever the colours. The report gives, for
each family:

  occurrence  games that reach it, its positions, and the largest share of
              them one game holds (a family reached in 2% of games matters
              more than one met 500 times inside a single drawn ending);
  entry       the tablebase verdict at the first position of the family in a
              game, from the stronger side's view, and those games' results;
  discards    moves that lower the mover's tablebase verdict (a win to a draw
              or a loss, a draw to a loss), counted in half points against
              the engine that played them, in the family the move was played
              from;
  undropped   games drawn in the family while the last position was still a
              win: no move gave it away, the game ended in a repetition;
  net         for each engine, the half points its games' results fall short
              of the first verdict a game reached: what the discards of both
              sides left on the score sheet;
  to move     for each engine, the won and the drawn positions it had to move
              in: what it could discard, so two engines' discards compare as
              rates and not only as counts;
  swap        for the engine that discards more half points than its
              opponents in the family, the probability of a margin at least
              as large when each game's two engines trade places at random.
              A game is the unit, so three discards in one ending count as
              one game's margin. A family under --swap-line (0.05) is
              flagged; with --candidate, only where that engine is the one
              behind.

Positions with at most two non-king pieces besides pawns are also counted by
ending class (pawns only, rook against rook, bishops of opposite colours and
so on) at any number of men, for occurrence alone.

Verdicts are WDL probes, and a cursed win counts as a draw. Discards also
read the game's fifty-move counter, through the DTZ table: a win that can no
longer be forced before the counter runs out is a draw. So the move that let
a win run out is its discard, and a move on the counter's last ply, which
ends the game drawn whatever it leaves on the board, is none. A DTZ value can
be one ply off, so a verdict within a ply of the counter's edge is uncertain.
Entry verdicts and the --positions export are the plain WDL verdict: the
position's value, whatever the game's counter says.
A family without a table (seven men, the installed ones apart) has
occurrence and no verdicts.

This is a diagnostic layer. It says where half points were lost in games
that were played; it accepts nothing.

    python tools/diag/endgame_game_audit.py games.pgn --tables DIR [--tables DIR]
           [--candidate NAME] [--swap-line 0.05] [--max-men 7] [--workers N]
           [--out report.json] [--positions rows.tsv]

--positions writes every position that has a verdict, for a static read of
the evaluation against the tables: FEN, the verdict from White's side (1, 0.5
or 0), the family, the stronger side, whether the side to move is in check or
the move played from it captures or promotes, the game and the ply.
"""

from __future__ import annotations

import argparse
import concurrent.futures
import hashlib
import io
import json
import os
import sys
from collections import Counter
from fractions import Fraction
from pathlib import Path

import chess
import chess.pgn
import chess.syzygy

SCHEMA = "rarog-endgame-game-audit-v1"
ORDER = (chess.QUEEN, chess.ROOK, chess.BISHOP, chess.KNIGHT, chess.PAWN)
LETTER = {chess.QUEEN: "Q", chess.ROOK: "R", chess.BISHOP: "B", chess.KNIGHT: "N", chess.PAWN: "P"}
VALUE = {chess.QUEEN: 9, chess.ROOK: 5, chess.BISHOP: 3, chess.KNIGHT: 3, chess.PAWN: 1}
RESULTS = ("1-0", "0-1", "1/2-1/2")
DROP_KIND = {(1, 0): "WD", (1, -1): "WL", (0, -1): "DL"}
POSITION_COLUMNS = ("fen", "white_verdict", "family", "strong", "loud", "game", "ply")
SWAP_LINE = 0.05


def side_key(board: chess.Board, color: chess.Color):
    counts = tuple(chess.popcount(board.pieces_mask(pt, color)) for pt in ORDER)
    return sum(c * VALUE[pt] for c, pt in zip(counts, ORDER)), counts


def side_name(counts) -> str:
    return "K" + "".join(LETTER[pt] * c for c, pt in zip(counts, ORDER))


def signature(board: chess.Board):
    """The material signature, stronger side first, and that side's colour.

    Stronger is more material at 9/5/3/3/1, then more of the heavier piece;
    White where the two sides hold the same.
    """
    white, black = side_key(board, chess.WHITE), side_key(board, chess.BLACK)
    strong = chess.WHITE if white >= black else chess.BLACK
    first, second = (white, black) if strong == chess.WHITE else (black, white)
    return f"{side_name(first[1])}-{side_name(second[1])}", strong


def ending_class(board: chess.Board):
    """The class by the pieces besides kings and pawns, or None beyond two."""
    pieces = board.occupied & ~board.pawns & ~board.kings
    if chess.popcount(pieces) > 2:
        return None
    sides = []
    for color in (chess.WHITE, chess.BLACK):
        sides.append("".join(LETTER[pt] * chess.popcount(board.pieces_mask(pt, color)) for pt in ORDER[:4]))
    worth = {letter: VALUE[pt] for pt, letter in LETTER.items()}
    sides.sort(key=lambda s: (-sum(worth[c] for c in s), s))
    a, b = sides
    if not a:
        return "pawns only"
    if a == "B" and b == "B":
        light = chess.popcount(board.bishops & chess.BB_LIGHT_SQUARES)
        return "bishops, opposite colours" if light == 1 else "bishops, one colour"
    return f"{a} v {b}" if b else f"{a} v none"


def verdict(wdl: int) -> int:
    """A WDL probe as win, draw or loss; a cursed win is a draw."""
    return 1 if wdl == 2 else -1 if wdl == -2 else 0


def own_table(board: chess.Board, tables) -> bool:
    """Whether the table of this position's own material is installed.

    A probe of a position without one can still answer, from a winning
    capture into a smaller table. That would give a family verdicts for its
    wins by capture and for nothing else, so such a position has no verdict.
    """
    installed = getattr(tables, "wdl", None)
    return installed is None or chess.syzygy.calc_key(board) in installed


def probe(board: chess.Board, tables):
    """The side to move's verdict, or None where no table answers."""
    if board.castling_rights:
        return None
    if board.is_checkmate():
        return -1
    if board.is_stalemate() or board.is_insufficient_material():
        return 0
    if not own_table(board, tables):
        return None
    try:
        return verdict(tables.probe_wdl(board))
    except KeyError:
        return None


def under_counter(board: chess.Board, tables, theory):
    """A decisive verdict with the game's fifty-move counter read.

    A win holds only while a capture or a pawn move can still be forced
    before the counter reaches a hundred plies; the DTZ table says in how
    many. Without that table the verdict stands as given.
    """
    if not theory or board.halfmove_clock == 0 or board.is_checkmate():
        return theory
    try:
        dtz = tables.probe_dtz(board)
    except KeyError:
        return theory
    return theory if abs(dtz) + board.halfmove_clock <= 100 else 0


def draw_kind(board: chess.Board) -> str:
    if board.halfmove_clock >= 100:
        return "fifty moves"
    if board.is_repetition(3):
        return "repetition"
    return "other"


def audit_game(game: chess.pgn.Game, tables, max_men: int = 7, keep_positions: bool = False) -> dict:
    """One game's families, discards and end status."""
    headers = game.headers
    names = {chess.WHITE: headers.get("White", "?"), chess.BLACK: headers.get("Black", "?")}
    result = headers.get("Result", "*")
    board = game.board()
    families: dict[str, dict] = {}
    classes: dict[str, int] = {}
    events = []
    positions = []
    first = None        # the first verdict of the game, from White's side
    node = game
    ply = 0
    here = probe(board, tables) if chess.popcount(board.occupied) <= max_men else None
    real = under_counter(board, tables, here)       # the verdict discards are read on
    sig = None
    while True:
        small = chess.popcount(board.occupied) <= max_men
        sig = None
        if small:
            sig, strong = signature(board)
            family = families.get(sig)
            if family is None:
                entry = None if here is None else here if board.turn == strong else -here
                family = families[sig] = {"first_ply": ply, "plies": 0, "strong": strong, "entry": entry,
                                          "to_move": {}}
            family["plies"] += 1
        klass = ending_class(board)
        if klass is not None:
            classes[klass] = classes.get(klass, 0) + 1
        if here is not None and first is None:
            first = here if board.turn == chess.WHITE else -here
        nxt = node.next()
        if keep_positions and here is not None and sig is not None:
            loud = board.is_check() or (nxt is not None and (board.is_capture(nxt.move) or nxt.move.promotion))
            white = here if board.turn == chess.WHITE else -here
            positions.append((board.fen(), (white + 1) / 2, sig, "w" if families[sig]["strong"] else "b",
                              int(bool(loud)), headers.get("GameNumber", headers.get("Round", "?")), ply))
        if nxt is None:
            break
        mover = board.turn
        fen = board.fen() if small else None
        if sig is not None and real is not None and real >= 0:
            held = families[sig]["to_move"].setdefault(names[mover], {"win": 0, "draw": 0})
            held["win" if real > 0 else "draw"] += 1
        board.push(nxt.move)
        after = probe(board, tables) if chess.popcount(board.occupied) <= max_men else None
        after_real = under_counter(board, tables, after)
        if real is not None and after_real is not None and -after_real < real:
            events.append({
                "game": headers.get("GameNumber", headers.get("Round", "?")),
                "ply": ply,
                "engine": names[mover],
                "family": sig,
                "kind": DROP_KIND[(real, -after_real)],
                "half_points": real + after_real,
                "fen": fen,
                "move": nxt.move.uci(),
                "comment": nxt.comment,
            })
        here, real = after, after_real
        node = nxt
        ply += 1

    undropped = None
    if result == "1/2-1/2" and real and sig is not None:
        winner = board.turn if real > 0 else not board.turn
        undropped = {"family": sig, "engine": names[winner], "kind": draw_kind(board),
                     "game": headers.get("GameNumber", headers.get("Round", "?"))}
    return {
        "white": names[chess.WHITE],
        "black": names[chess.BLACK],
        "result": result,
        "termination": headers.get("Termination", "?"),
        "plies": ply,
        "families": families,
        "classes": classes,
        "events": events,
        "undropped": undropped,
        "first_verdict": first,
        "positions": positions,
    }


def strong_result(result: str, strong: chess.Color) -> str:
    if result == "1/2-1/2":
        return "D"
    return "W" if (result == "1-0") == (strong == chess.WHITE) else "L"


def swap_probability(margins) -> float:
    """The chance of a total at least sum(margins) when each margin's sign is random.

    `margins` are one engine's half points discarded in a game less its
    opponent's, one per game. Trading the two engines' places in a game
    flips that game's sign. The distribution is exact, by convolution.
    """
    total = sum(margins)
    sizes = [abs(m) for m in margins if m]
    counts = {0: 1}
    for size in sizes:
        step: dict[int, int] = {}
        for value, ways in counts.items():
            step[value + size] = step.get(value + size, 0) + ways
            step[value - size] = step.get(value - size, 0) + ways
        counts = step
    at_least = sum(ways for value, ways in counts.items() if value >= total)
    return float(Fraction(at_least, 2 ** len(sizes)))


def swap_read(margins_by_engine: dict) -> dict | None:
    """The engine furthest behind in a family, its margin and its swap probability."""
    behind = [(sum(margins), name) for name, margins in margins_by_engine.items() if sum(margins) > 0]
    if not behind:
        return None
    margin, name = max(behind, key=lambda pair: (pair[0], pair[1]))
    return {"engine": name, "margin": margin, "games": sum(1 for m in margins_by_engine[name] if m),
            "probability": swap_probability(margins_by_engine[name])}


def summarize(records, candidate: str | None = None, swap_line: float = SWAP_LINE) -> dict:
    """The report over audited games; independent of their order."""
    games = reaching = 0
    engines: dict[str, Counter] = {}
    families: dict[str, dict] = {}
    classes: dict[str, Counter] = {}
    terminations: Counter = Counter()
    event_list = []
    undropped_list = []
    margins: dict[str, dict[str, list[int]]] = {}    # family -> engine -> a margin per game
    for rec in records:
        if rec["result"] not in RESULTS:
            continue
        games += 1
        terminations[rec["termination"]] += 1
        for name in (rec["white"], rec["black"]):
            engines.setdefault(name, Counter())["games"] += 1
        if rec["families"]:
            reaching += 1
        if rec["first_verdict"] is not None:
            # White's shortfall against the first verdict, in half points;
            # negative where Black fell short.
            shortfall = rec["first_verdict"] + 1 - {"1-0": 2, "1/2-1/2": 1, "0-1": 0}[rec["result"]]
            engines[rec["white"]]["games_with_verdict"] += 1
            engines[rec["black"]]["games_with_verdict"] += 1
            if shortfall:
                engines[rec["white"] if shortfall > 0 else rec["black"]]["net_half_points"] += abs(shortfall)
        for sig, fam in rec["families"].items():
            row = families.setdefault(sig, {
                "games": 0, "plies": 0, "max_game_plies": 0,
                "entry": Counter(), "entry_results": {}, "discards": {}, "undropped": {}, "to_move": {},
            })
            for name, held in fam.get("to_move", {}).items():
                row["to_move"].setdefault(name, Counter()).update(held)
            row["games"] += 1
            row["plies"] += fam["plies"]
            row["max_game_plies"] = max(row["max_game_plies"], fam["plies"])
            entry = {1: "win", 0: "draw", -1: "loss", None: "unknown"}[fam["entry"]]
            row["entry"][entry] += 1
            row["entry_results"].setdefault(entry, Counter())[strong_result(rec["result"], fam["strong"])] += 1
        for klass, plies in rec["classes"].items():
            row = classes.setdefault(klass, Counter())
            row["games"] += 1
            row["plies"] += plies
        for event in rec["events"]:
            by = families[event["family"]]["discards"].setdefault(event["engine"], Counter())
            by[event["kind"]] += 1
            by["half_points"] += event["half_points"]
            engines[event["engine"]]["discards"] += 1
            engines[event["engine"]]["half_points"] += event["half_points"]
            event_list.append(event)
        in_game: dict[str, Counter] = {}
        for event in rec["events"]:
            in_game.setdefault(event["family"], Counter())[event["engine"]] += event["half_points"]
        for sig, lost in in_game.items():
            for name, other in ((rec["white"], rec["black"]), (rec["black"], rec["white"])):
                margins.setdefault(sig, {}).setdefault(name, []).append(lost[name] - lost[other])
        if rec["undropped"]:
            u = rec["undropped"]
            families[u["family"]]["undropped"].setdefault(u["engine"], Counter())[u["kind"]] += 1
            engines[u["engine"]]["undropped"] += 1
            undropped_list.append(u)
    flagged = []
    for sig, row in families.items():
        row["share_of_games"] = row["games"] / games if games else 0.0
        row["max_game_share_of_plies"] = row["max_game_plies"] / row["plies"] if row["plies"] else 0.0
        row["swap"] = swap_read(margins.get(sig, {}))
        if row["swap"] and row["swap"]["probability"] < swap_line \
                and candidate in (None, row["swap"]["engine"]):
            flagged.append(sig)
    event_list.sort(key=lambda e: (str(e["game"]), e["ply"]))
    undropped_list.sort(key=lambda u: str(u["game"]))
    return {
        "games": games,
        "games_reaching": reaching,
        "terminations": dict(terminations),
        "engines": {k: dict(v) for k, v in sorted(engines.items())},
        "families": {k: _plain(v) for k, v in sorted(families.items(), key=lambda kv: (-kv[1]["games"], kv[0]))},
        "classes": {k: dict(v) for k, v in sorted(classes.items(), key=lambda kv: (-kv[1]["games"], kv[0]))},
        "events": event_list,
        "undropped": undropped_list,
        "candidate": candidate,
        "swap_line": swap_line,
        "flagged": sorted(flagged),
    }


def _plain(value):
    if isinstance(value, dict):
        return {k: _plain(v) for k, v in value.items()}
    return value


def game_offsets(path: Path) -> list[int]:
    """Byte offsets of every game's first header line."""
    offsets = []
    position = 0
    with path.open("rb") as handle:
        for line in handle:
            if line.startswith(b"[Event "):
                offsets.append(position)
            position += len(line)
    return offsets


def audit_range(path: str, start: int, end: int, table_dirs: list[str], max_men: int,
                keep_positions: bool = False) -> list[dict]:
    with open(path, "rb") as handle:
        handle.seek(start)
        text = handle.read(end - start).decode("utf-8", errors="replace")
    stream = io.StringIO(text)
    out = []
    tables = chess.syzygy.Tablebase()
    try:
        for directory in table_dirs:
            tables.add_directory(directory)
        while (game := chess.pgn.read_game(stream)) is not None:
            if game.headers.get("ColosseumSample", "official") != "official":
                continue
            out.append(audit_game(game, tables, max_men, keep_positions))
    finally:
        tables.close()
    return out


def sha256_of(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            digest.update(chunk)
    return digest.hexdigest().upper()


def print_report(report: dict, top: int) -> None:
    games = report["games"]
    print(f"{games} games; {report['games_reaching']} reach {report['max_men']} men or fewer "
          f"({100.0 * report['games_reaching'] / max(1, games):.1f}%)")
    for name, row in report["engines"].items():
        print(f"  {name}: {row.get('games', 0)} games, {row.get('discards', 0)} discards, "
              f"{row.get('half_points', 0)} half points "
              f"({1000.0 * row.get('half_points', 0) / 2 / max(1, row.get('games', 0)):.2f} points per 1000 games), "
              f"{row.get('undropped', 0)} undropped draws; net {row.get('net_half_points', 0)} half points "
              f"short of the first verdict in {row.get('games_with_verdict', 0)} games")
    print(f"\n{'family':12} {'games':>6} {'share':>7} {'plies':>8} {'top game':>8}  "
          f"{'entry W/D/L/?':>18}  {'won entries W/D/L':>18}  discards (half points) / undropped")
    for sig, row in list(report["families"].items())[:top]:
        entry = row["entry"]
        won = row["entry_results"].get("win", {})
        lost = "; ".join(f"{name}: {by.get('half_points', 0)}" for name, by in sorted(row["discards"].items()))
        und = sum(sum(by.values()) for by in row["undropped"].values())
        print(f"{sig:12} {row['games']:6d} {100.0 * row['share_of_games']:6.2f}% {row['plies']:8d} "
              f"{100.0 * row['max_game_share_of_plies']:7.1f}%  "
              f"{entry.get('win', 0):5d}/{entry.get('draw', 0)}/{entry.get('loss', 0)}/{entry.get('unknown', 0):<5d} "
              f"{won.get('W', 0):6d}/{won.get('D', 0)}/{won.get('L', 0):<6d} {lost or '-'} / {und}")
    print_swaps(report)
    print(f"\n{'class':28} {'games':>6} {'share':>7} {'plies':>9}")
    for klass, row in report["classes"].items():
        print(f"{klass:28} {row['games']:6d} {100.0 * row['games'] / max(1, games):6.2f}% {row['plies']:9d}")


def print_swaps(report: dict) -> None:
    """The families an engine is behind in by more than one game's margin, and the flagged ones.

    A margin from a single game reads 0.5 and says nothing; the report file
    holds every family's.
    """
    rows = sorted(((row["swap"]["probability"], sig, row) for sig, row in report["families"].items()
                   if row.get("swap") and row["swap"]["probability"] < 0.5), key=lambda item: (item[0], item[1]))
    whose = f"against {report['candidate']}" if report.get("candidate") else "against either engine"
    print(f"\nfamilies an engine is behind in; flagged under {report['swap_line']:g} {whose}")
    print(f"{'family':12} {'behind':28} {'margin':>6} {'games':>6} {'swap p':>8}  per 1000 to move: wins discarded, draws discarded")
    for probability, sig, row in rows:
        swap = row["swap"]
        rates = []
        for name in sorted(row["to_move"]):
            held, lost = row["to_move"][name], row["discards"].get(name, {})
            wins = 1000.0 * (lost.get("WD", 0) + lost.get("WL", 0)) / held["win"] if held.get("win") else 0.0
            draws = 1000.0 * lost.get("DL", 0) / held["draw"] if held.get("draw") else 0.0
            rates.append(f"{name}: {wins:.1f} of {held.get('win', 0)}, {draws:.1f} of {held.get('draw', 0)}")
        mark = "  FLAGGED" if sig in report["flagged"] else ""
        print(f"{sig:12} {swap['engine']:28} {swap['margin']:6d} {swap['games']:6d} {probability:8.3f}  "
              f"{'; '.join(rates)}{mark}")
    print(f"flagged: {', '.join(report['flagged']) if report['flagged'] else 'none'}")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("pgn", type=Path)
    parser.add_argument("--tables", action="append", required=True, help="a Syzygy directory; repeatable")
    parser.add_argument("--candidate", help="flag only the families this engine is behind in (a gate's candidate)")
    parser.add_argument("--swap-line", type=float, default=SWAP_LINE,
                        help="the swap probability under which a family is flagged")
    parser.add_argument("--max-men", type=int, default=7)
    parser.add_argument("--workers", type=int, default=max(1, (os.cpu_count() or 2) - 2))
    parser.add_argument("--top", type=int, default=40, help="families printed")
    parser.add_argument("--out", type=Path)
    parser.add_argument("--positions", type=Path, help="write every position with a verdict (TSV)")
    args = parser.parse_args()
    if not args.pgn.is_file():
        parser.error(f"no such PGN: {args.pgn}")
    for directory in args.tables:
        if not Path(directory).is_dir():
            parser.error(f"no such table directory: {directory}")

    offsets = game_offsets(args.pgn)
    if not offsets:
        parser.error("the PGN holds no game")
    size = args.pgn.stat().st_size
    chunks = min(len(offsets), max(1, args.workers) * 8)
    bounds = [offsets[len(offsets) * i // chunks] for i in range(chunks)] + [size]
    records: list[dict] = []
    with concurrent.futures.ProcessPoolExecutor(max_workers=max(1, args.workers)) as pool:
        futures = [pool.submit(audit_range, str(args.pgn), bounds[i], bounds[i + 1], args.tables, args.max_men,
                               args.positions is not None)
                   for i in range(chunks)]
        for future in futures:
            records.extend(future.result())

    if args.positions:
        args.positions.parent.mkdir(parents=True, exist_ok=True)
        with args.positions.open("w", encoding="utf-8", newline="\n") as handle:
            handle.write("\t".join(POSITION_COLUMNS) + "\n")
            for rec in records:
                for row in rec["positions"]:
                    handle.write("\t".join(str(cell) for cell in row) + "\n")

    report = {"schema": SCHEMA, "pgn": str(args.pgn), "pgn_sha256": sha256_of(args.pgn),
              "tables": args.tables, "max_men": args.max_men, "games_in_pgn": len(offsets)}
    report.update(summarize(records, args.candidate, args.swap_line))
    if args.candidate and args.candidate not in report["engines"]:
        parser.error(f"no engine named {args.candidate}: {', '.join(report['engines'])}")
    print_report(report, args.top)
    if args.out:
        args.out.parent.mkdir(parents=True, exist_ok=True)
        args.out.write_text(json.dumps(report, indent=1) + "\n", encoding="utf-8")
        print(f"\nwrote {args.out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
