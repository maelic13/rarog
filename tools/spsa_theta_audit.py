"""The fitted constants whose line a tune's analysis owes before its bake.

    python tools/spsa_theta_audit.py RUN SURFACE --at K [--unit-from OTHER_SURFACE]

RUN is a stopped tune, K the checkpoint its theta was taken at, SURFACE the name of
its registered surface. Every coordinate named here gets a line in the tune's
written analysis, saying what it shows of the mechanism: a term tuned towards off,
two that cancel, a margin that makes up for a mis-scaled input, a rail that hides a
wanted value. The lists never change theta; a finding is registered on its own.

    full-step movers  moved by a full registered step or more
    rails             ended at a range's end, or within a step of it
    reversals         went a full step the other way first, or a step past their end
                      and back

The unit is the surface's `step`, or --unit-from's where a run's steps were scaled.
The centres are the runner's (`spsa history`).

Shared by the engine projects that measure with Colosseum CLI (tools/harness.py).
"""

from __future__ import annotations

import argparse
import pathlib

from harness import Refused, Runner, load_project, pinned_cli, run_tool
from spsa_surface import Surface, load_surface


def load_path(runner: Runner, run: pathlib.Path, surface: Surface, at: int) -> list[list[float]]:
    """Every coordinate's centres from its seed to iteration `at`."""
    status, answer = runner.json(["spsa", "history", run, "--json"])
    if status != 0:
        raise Refused(f"colosseum-cli spsa history exited {status} on {run}")
    history = answer["report"]
    if history["knobs"] != [knob.name for knob in surface.coordinates]:
        raise Refused(f"{run} tuned other coordinates than {surface.path.name} names")
    if not 0 < at <= history["completed_iterations"]:
        raise Refused(f"{run} has {history['completed_iterations']} completed iterations, not {at}")
    path = [list(centres) for centres in zip(*(row["centers"] for row in history["rows"][:at + 1]))]
    if [centres[0] for centres in path] != [knob.seed for knob in surface.coordinates]:
        raise Refused(f"{run} did not start at the seeds of {surface.path.name}")
    return path


def classify(surface: Surface, path: list[list[float]], units: list[float]) -> dict[str, list[str]]:
    movers, rails, reversals = [], [], []
    for knob, centres, unit in zip(surface.coordinates, path, units):
        travel = [(centre - centres[0]) / unit for centre in centres]
        net, lowest, highest = travel[-1], min(travel), max(travel)
        if abs(net) >= 1:
            movers.append(f"{knob.name} {net:+.2f}")
        theta = round(centres[-1])
        end = min(knob.minimum, knob.maximum, key=lambda bound: abs(theta - bound))
        if abs(theta - end) <= unit:
            rails.append(f"{knob.name} {theta} {'at' if theta == end else 'near'} {end}")
        # Turned: a step against the side it ended on, or a step beyond its end.
        if (lowest <= -1 or highest >= net + 1) if net >= 0 else (highest >= 1 or lowest <= net - 1):
            reversals.append(f"{knob.name} {net:+.2f}, between {lowest:+.2f} and {highest:+.2f}")
    return {"full-step movers": movers, "rails": rails, "reversals": reversals}


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("run", type=pathlib.Path)
    parser.add_argument("surface", help="as in config_<surface>.json")
    parser.add_argument("--at", type=int, required=True)
    parser.add_argument("--surfaces", type=pathlib.Path, help="another directory of surfaces")
    parser.add_argument("--unit-from", metavar="SURFACE", help="take the steps from this surface")
    args = parser.parse_args(argv)
    project = load_project()
    surface = load_surface(args.surface, project, args.surfaces)
    steps = {knob.name: knob.step for knob in
             (load_surface(args.unit_from, project, args.surfaces) if args.unit_from else surface).coordinates}
    if missing := [knob.name for knob in surface.coordinates if knob.name not in steps]:
        raise Refused(f"{args.unit_from} has no step for {', '.join(missing)}")
    path = load_path(pinned_cli(), args.run, surface, args.at)
    print(f"{len(path)} coordinates, {args.at} iterations")
    for name, found in classify(surface, path, [steps[knob.name] for knob in surface.coordinates]).items():
        print(f"{name} ({len(found)}): {'; '.join(found) or 'none'}")
    return 0


if __name__ == "__main__":
    run_tool(main)
