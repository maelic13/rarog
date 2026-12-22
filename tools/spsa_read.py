"""Whether a tune still has gradient: the verdict on a run at a checkpoint.

    python tools/spsa_read.py RUN [--at K]                  read it, running or not
    python tools/spsa_read.py RUN --at K --record           at a checkpoint, as colosseum.py spsa does
    python tools/spsa_read.py RUN --accept-faults "why"     the maintainer's, after a FAULT

Every figure is the runner's, from `spsa read` over the last --window iterations:
each coordinate's z on the signs the runner drew, the excess sum(z^2) - n, the
tune's own cross-fitted read of its gain, the faults. This tool holds the lines
they are judged by:

    live      some |z| passes the familywise 5% line for n coordinates, or the
              excess is at least 2 * sqrt(2n); otherwise the window is quiet
    floor     what quiet rules out: the line times a coordinate's standard error,
              and twice the forecast's SD
    rails     a centre within one perturbation of a bound with its z pushing outward
              past the line: the window would stay live for a coordinate that cannot
              move. An outward z of 2 or more is named and decides nothing
    forecast  the next segment's gain at most, if the excess held; written down, and
              scored against the runner's gain read once the segment has been played

At a checkpoint (--first, then every --every, and the ceiling) the verdict is FAULT,
STOP_RAIL, STOP_QUIET, STOP_CEILING or CONTINUE, in that order; anywhere else it is
INTERIM and decides nothing. A quiet window before --quiet-from reads CONTINUE. A
stop writes theta, the runner's rounded centres, as theta-<K>.txt and .toml, and so
does --write-theta where the maintainer stops a live tune.

--record keeps the read in RUN/spsa-read.jsonl and spsa-read.txt, once a checkpoint;
the same read again changes nothing. --accept-faults writes RUN/faults-accepted.json
with the faults of the last read, a FAULT. That checkpoint then gets its real
verdict, and any further fault reads FAULT again.

Shared by the engine projects that measure with Colosseum CLI (tools/harness.py).
"""

from __future__ import annotations

import argparse
import datetime
import json
import math
import pathlib
import statistics
from dataclasses import dataclass
from statistics import NormalDist
from typing import Callable

from harness import Refused, Runner, load_json, pinned_cli, run_tool

FORECAST_SPAN = 2000
RAIL_CANDIDATE_Z = 2.0
NULL_REPS = 40
SCHEMA = "spsa-read-v3"
RUNNER_SCHEMA = "colosseum-spsa-read-v1"
ACCEPTED = "faults-accepted.json"
ACCEPT_SCHEMA = "spsa-faults-accepted-v1"  # earlier files name a project before it


def familywise_line(n: int, family: float = 0.05) -> float:
    """|z| that some of n independent coordinates passes with probability `family`."""
    per = 1.0 - (1.0 - family) ** (1.0 / n)
    return NormalDist().inv_cdf(1.0 - per / 2.0)


@dataclass(frozen=True)
class Schedule:
    """The runner's gain schedule, from the run's spsa-schedule.json."""

    iterations: int
    alpha: float
    gamma: float
    stability: float
    r_end: float
    bounds: dict[str, tuple[float, float]]

    @staticmethod
    def load(run: pathlib.Path) -> Schedule:
        plan = load_json(run / "spsa-schedule.json")
        stated = plan["schedule"]
        return Schedule(stated["iterations"], stated["alpha"], stated["gamma"], stated["stability_constant"],
                        plan["r_end"], {knob["name"]: (knob["min"], knob["max"]) for knob in plan["knobs"]})

    def perturbation(self, k: int) -> float:
        """Iteration k's perturbation over the first one's."""
        return (k + 1) ** -self.gamma

    def ratio(self, k: int) -> float:
        n, a = self.iterations, self.stability
        return self.r_end * ((k + 1) / n) ** (2 * self.gamma) * ((a + n) / (a + k + 1)) ** self.alpha


def forecast_factor(schedule: Schedule, window: range, segment: range, mean_d2: float, elo: float) -> float:
    """Elo gained over `segment` for each unit of the window's excess.

    A gradient of g Elo across one perturbation adds g^2 * W / (elo^2 * mean D^2) to
    E[z^2], and moves its centre by g times the gain at every iteration. The
    perturbation's size cancels, so one factor serves every coordinate.
    """
    if not segment:
        return 0.0
    move = sum(schedule.ratio(k) * schedule.perturbation(k) ** 2 for k in segment)
    held = statistics.mean(schedule.perturbation(k) ** 2 for k in window)
    return move * mean_d2 * elo / (2.0 * held * len(window))


def mean_d2(figures: dict) -> float:
    """The window's mean squared score, from the runner's standard error E * sqrt(sum D^2) / W."""
    width = figures["window"][1] - figures["window"][0]
    return (figures["coordinate_se_elo"] * width / figures["elo_per_unit_score"]) ** 2 / width


def outward(coordinate: dict, low: float, high: float) -> float:
    """Its z towards a bound that one perturbation reaches, 0 when none is that
    near. Near both ends of a narrow range either push is outward."""
    near, far = coordinate["distance_to_bound"], (high - low) - coordinate["distance_to_bound"]
    if near > coordinate["perturbation"]:
        return 0.0
    return abs(coordinate["z"]) if far <= coordinate["perturbation"] else coordinate["outward_z"]


# --- the read ----------------------------------------------------------------


@dataclass(frozen=True)
class Rule:
    """A registration's checkpoints; rule 7c's by default."""

    window: int = 1000
    first: int = 2000
    every: int = 1000
    quiet_from: int = 0

    def is_checkpoint(self, at: int, ceiling: int) -> bool:
        return at == ceiling or at >= self.first and (at - self.first) % self.every == 0


def runner_figures(runner: Runner, run: pathlib.Path, low: int | None = None, high: int | None = None) -> dict:
    """`spsa read` over [low, high), by default the last 1,000 iterations. The runner
    first replays the run against its own record of the centres."""
    span = [] if low is None else ["--from", low, "--to", high]
    status, answer = runner.json(["spsa", "read", run, "--json", "--null-reps", NULL_REPS, *span])
    if status != 0:
        raise Refused(f"colosseum-cli spsa read exited {status} on {run}: {json.dumps(answer)[:400]}")
    figures = answer["report"]
    if figures["schema"] != RUNNER_SCHEMA:
        raise Refused(f"the runner's read is {figures['schema']}; this tool knows {RUNNER_SCHEMA}")
    if figures["integrity"]["worst_deviation"] > figures["integrity"]["tolerance"]:
        raise Refused(f"the journal of {run} does not replay to the centres it recorded")
    return figures


def judge(figures: dict, schedule: Schedule, rule: Rule, accepted: dict | None = None) -> dict:
    """The verdict at the end of the window the figures cover."""
    low, at = figures["window"]
    ceiling, coordinates, n = figures["planned_iterations"], figures["coordinates"], len(figures["coordinates"])
    if at - low != rule.window:
        raise Refused(f"the read covers {at - low} iterations, not the window of {rule.window}")
    if [coordinate["name"] for coordinate in coordinates] != list(schedule.bounds) or ceiling != schedule.iterations:
        raise Refused("the runner's read and the run's schedule describe different tunes")
    line, sd = familywise_line(n), math.sqrt(2.0 * n)
    over = [coordinate["name"] for coordinate in coordinates if abs(coordinate["z"]) >= line]
    live = bool(over) or figures["excess"] >= 2.0 * sd
    push = {coordinate["name"]: outward(coordinate, *schedule.bounds[coordinate["name"]]) for coordinate in coordinates}
    rails = [name for name, z in push.items() if z >= line]
    allowed = (accepted or {}).get("faults", {})
    unaccepted = {kind: count for kind, count in figures["faults"].items() if count > allowed.get(kind, 0)}
    if unaccepted:
        verdict = "FAULT"
    elif not rule.is_checkpoint(at, ceiling):
        verdict = "INTERIM"
    elif rails:
        verdict = "STOP_RAIL"
    elif not live and (at >= rule.quiet_from or at == ceiling):
        verdict = "STOP_QUIET"
    else:
        verdict = "STOP_CEILING" if at == ceiling else "CONTINUE"
    segment = range(at, min(at + FORECAST_SPAN, ceiling))
    factor = forecast_factor(schedule, range(low, at), segment, mean_d2(figures), figures["elo_per_unit_score"])
    gain = figures["gain"]["since_start"]
    return {
        "schema": SCHEMA, "at": at, "ceiling": ceiling, "window": [low, at], "first": rule.first, "every": rule.every,
        "quiet_from": rule.quiet_from, "run_status": figures["run_status"], "verdict": verdict, "live": live,
        "familywise_line": round(line, 4), "max_abs_z": round(figures["max_abs_z"], 4), "over_line": over,
        "excess": round(figures["excess"], 3), "excess_sd": round(figures["excess"] / sd, 3),
        "excess_line": round(2.0 * sd, 3),
        "floor": {"coordinate_elo": round(line * figures["coordinate_se_elo"], 2),
                  "coordinate_se_elo": round(figures["coordinate_se_elo"], 3),
                  "forecast_two_sd_elo": round(2.0 * factor * sd, 2) if segment else None},
        "gain": {"elo": round(gain["elo"], 2), "null_sd": round(gain["null_sd"], 2), "span": gain["span"]},
        "forecast": {"segment": [segment.start, segment.stop], "elo": round(factor * figures["excess"], 2),
                     "sd": round(factor * sd, 2)},
        "rails": rails, "rail_candidates": [name for name, z in push.items() if RAIL_CANDIDATE_Z <= z < line],
        "faults": figures["faults"], "faults_unaccepted": unaccepted,
        "faults_accepted": accepted if accepted and any(figures["faults"].values()) and not unaccepted else None,
        "coordinates": [{"name": coordinate["name"], "z": round(coordinate["z"], 4),
                         "elo_across_perturbation": round(coordinate["elo_across_perturbation"], 3),
                         "start": coordinate["start"], "centre": coordinate["centre"], "theta": int(coordinate["value"]),
                         "perturbation": coordinate["perturbation"], "outward_z": round(coordinate["outward_z"], 4),
                         "distance_to_bound": coordinate["distance_to_bound"],
                         "arm_clamped_share": round(coordinate["clamp_share"], 5)} for coordinate in coordinates],
    }


def score_forecasts(records: list[dict], at: int, gain_over: Callable[[int, int], dict]) -> list[dict]:
    """Each earlier forecast whose segment has been played, against the runner's gain
    read over it. That read is itself noisy, so the two SDs combine."""
    scored = []
    # One a checkpoint: a read after accepted faults repeats the FAULT read's.
    for record in {record["at"]: record for record in records if record["at"] < at}.values():
        (low, high), forecast = record["forecast"]["segment"], record["forecast"]
        if low < high <= at:
            gain = gain_over(low, high)
            combined = math.hypot(forecast["sd"], gain["null_sd"])
            scored.append({"made_at": record["at"], "segment": [low, high], "forecast": forecast["elo"],
                           "gain_read": round(gain["elo"], 2), "combined_sd": round(combined, 2),
                           "within_two_sd": abs(gain["elo"] - forecast["elo"]) <= 2.0 * combined})
    return scored


def forecast_status(scored: list[dict]) -> str:
    if len(scored) < 3:
        return f"decides nothing: {len(scored)} of 3 scored"
    if all(item["within_two_sd"] for item in scored[:3]):
        return "the first three each fell within 2 combined SD: it may be used"
    return "decides nothing: one of the first three fell outside 2 combined SD"


def read_run(runner: Runner, run: pathlib.Path, at: int, rule: Rule) -> dict:
    """The verdict at `at`, by default the last completed iteration."""
    at = at or runner_figures(runner, run)["completed_iterations"]
    if at < rule.window:
        raise Refused(f"iteration {at} is before the end of the first window of {rule.window}")
    figures = runner_figures(runner, run, at - rule.window, at)
    result = {"run": str(run), **judge(figures, Schedule.load(run), rule, load_accepted(run))}
    result["scored_forecasts"] = score_forecasts(
        load_records(run), at, lambda low, high: runner_figures(runner, run, low, high)["gain"]["window"])
    result["forecast_status"] = forecast_status(result["scored_forecasts"])
    return result


# --- the record --------------------------------------------------------------


def load_records(run: pathlib.Path) -> list[dict]:
    path = run / "spsa-read.jsonl"
    return [json.loads(line) for line in path.read_text(encoding="utf-8").splitlines() if line.strip()] \
        if path.is_file() else []


def load_accepted(run: pathlib.Path) -> dict | None:
    if not (run / ACCEPTED).is_file():
        return None
    accepted = load_json(run / ACCEPTED)
    if not str(accepted.get("schema")).endswith(ACCEPT_SCHEMA):
        raise Refused(f"{run / ACCEPTED} is no acceptance of faults this tool knows")
    return accepted


def accept_faults(run: pathlib.Path, reason: str) -> dict:
    records, reason = load_records(run), " ".join(reason.split())
    if len(reason) < 10:
        raise Refused("say what the faults were and why they are accepted")
    if not records or records[-1]["verdict"] != "FAULT":
        raise Refused("the run's last recorded read is not a FAULT; faults are accepted at the checkpoint that read them")
    accepted = {"schema": ACCEPT_SCHEMA, "at": records[-1]["at"], "faults": records[-1]["faults"], "reason": reason,
                "accepted_utc": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%d %H:%M:%SZ")}
    (run / ACCEPTED).write_text(json.dumps(accepted, indent=2) + "\n", encoding="utf-8", newline="\n")
    return accepted


def keep(run: pathlib.Path, result: dict) -> None:
    """Add the read to the run's record, unless it is there already."""
    records = load_records(run)
    if same := [record for record in records if record["at"] == result["at"]]:
        if same[-1]["verdict"] != "FAULT" or result["verdict"] == "FAULT":
            if any(same[-1][key] != result[key] for key in ("verdict", "excess", "max_abs_z", "forecast")):
                raise Refused(f"{run} already records another read at {result['at']}")
            return
    with open(run / "spsa-read.jsonl", "a", encoding="utf-8", newline="\n") as stream:
        stream.write(json.dumps(result) + "\n")
    with open(run / "spsa-read.txt", "a", encoding="utf-8", newline="\n") as stream:
        stream.write(render(result) + "\n")


def write_theta(run: pathlib.Path, result: dict) -> None:
    theta = {coordinate["name"]: coordinate["theta"] for coordinate in result["coordinates"]}
    stem = run / f"theta-{result['at']}"
    stem.with_suffix(".txt").write_text(
        "".join(f"setoption name {name} value {value}\n" for name, value in theta.items()), encoding="utf-8", newline="\n")
    stem.with_suffix(".toml").write_text(
        "[engine.options]\n" + "".join(f"{name} = {theta[name]}\n" for name in sorted(theta)), encoding="utf-8",
        newline="\n")


def render(result: dict) -> str:
    named = lambda names: ", ".join(names) or "none"
    floor, forecast, gain = result["floor"], result["forecast"], result["gain"]
    lines = [
        f"{result['run']} at iteration {result['at']} of {result['ceiling']}: {result['verdict']}",
        f"  window {result['window'][0]} to {result['window'][1]}: {'LIVE' if result['live'] else 'quiet'}; max |z| "
        f"{result['max_abs_z']:.2f} against {result['familywise_line']:.2f}, over it: {named(result['over_line'])}; "
        f"excess {result['excess']:+.1f} ({result['excess_sd']:+.1f} SD) against {result['excess_line']:.1f}",
        f"  floor: no coordinate above {floor['coordinate_elo']:.1f} Elo across a perturbation (SE "
        f"{floor['coordinate_se_elo']:.2f})"
        + (f"; the forecast's 2 SD is {floor['forecast_two_sd_elo']:.1f} Elo" if floor["forecast_two_sd_elo"] else ""),
        f"  its own read of its gain so far: {gain['elo']:+.1f} Elo (null SD {gain['null_sd']:.1f})",
        f"  rails: {named(result['rails'])}; pushing that way: {named(result['rail_candidates'])}; arms clamped in over "
        f"1% of iterations: {named([c['name'] for c in result['coordinates'] if c['arm_clamped_share'] > 0.01])}",
        f"  faults: {named([f'{kind} {count}' for kind, count in result['faults'].items() if count])}"
        + (f", accepted at {result['faults_accepted']['at']}: {result['faults_accepted']['reason']}"
           if result["faults_accepted"] else ""),
    ]
    if forecast["segment"][0] < forecast["segment"][1]:
        lines.append(f"  forecast for {forecast['segment'][0]} to {forecast['segment'][1]}: at most "
                     f"{forecast['elo']:+.1f} +/- {forecast['sd']:.1f} Elo; {result['forecast_status']}")
    lines += [f"  forecast made at {item['made_at']}: {item['forecast']:+.1f}, gain read {item['gain_read']:+.1f}, "
              f"{'within' if item['within_two_sd'] else 'outside'} 2 combined SD ({item['combined_sd']:.1f})"
              for item in result["scored_forecasts"]]
    lines.append("  z, Elo across one perturbation, centre, theta:")
    lines += [f"    {c['name']:32} {c['z']:+6.2f} {c['elo_across_perturbation']:+7.2f} {c['centre']:14.4f}  {c['theta']}"
              for c in sorted(result["coordinates"], key=lambda c: -abs(c["z"]))]
    return "\n".join(lines) + "\n"


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("run", type=pathlib.Path)
    parser.add_argument("--at", type=int, default=0, help="default: the last completed iteration")
    for name, value in vars(Rule()).items():
        parser.add_argument(f"--{name.replace('_', '-')}", type=int, default=value)
    parser.add_argument("--record", action="store_true")
    parser.add_argument("--write-theta", action="store_true", help="the maintainer stops the tune at this checkpoint")
    parser.add_argument("--json", action="store_true")
    parser.add_argument("--accept-faults", metavar="REASON")
    args = parser.parse_args(argv)
    if args.accept_faults is not None:
        accepted = accept_faults(args.run, args.accept_faults)
        print(f"Accepted at iteration {accepted['at']}: {accepted['faults']}. The tune's command goes on.")
        return 0
    result = read_run(pinned_cli(), args.run, args.at, Rule(args.window, args.first, args.every, args.quiet_from))
    if args.record and result["verdict"] != "INTERIM":
        keep(args.run, result)
        if result["verdict"] in ("STOP_QUIET", "STOP_CEILING") or args.write_theta and result["verdict"] == "CONTINUE":
            write_theta(args.run, result)
    print(json.dumps(result, indent=2) if args.json else render(result), end="\n" if args.json else "")
    return 0


if __name__ == "__main__":
    run_tool(main)
