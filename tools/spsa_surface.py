"""A registered tune surface turned into the runner's tune file.

    python tools/spsa_surface.py NAME --ceiling 6000      show it, with each seed's room

`<surfaces>/config_<name>.json` states each coordinate's seed (`value`), range
(`min_value`, `max_value`) and `step`, the unit of "a step" in every reading. The
seed is the engine's own default; where a registration starts elsewhere, the
coordinate states that default as `engine_default`. The runner's file states
`c_end`, the perturbation at the end of the run:

    c_end = perturbation * ceiling ** -0.102

The perturbation is two steps where the seed has the room for them inside its
range, otherwise the most the room allows, never under one step. c_end is
rounded down, so that no first arm plays at the end of its range.

Two files beside it are optional: `fixed_<name>.json`, options both arms play
over the project's `tune_fixed_options`, and `clock_<name>.json` ({"base_ms", "increment_ms"}), another control
than the usual one. tools/colosseum.py makes the tune file from these for each
run, so no generated file is kept.

Shared by the engine projects that measure with Colosseum CLI (tools/harness.py).
"""

from __future__ import annotations

import argparse
import math
import pathlib
from dataclasses import dataclass

from harness import Refused, load_json, load_project, run_tool

GAMMA = 0.102
R_END = 0.00155


@dataclass(frozen=True)
class Coordinate:
    name: str
    seed: int
    minimum: int
    maximum: int
    step: float
    default: int  # the engine's own value: the seed, unless the surface says otherwise

    @property
    def room(self) -> float:
        """Steps from the seed to the nearer end of its range."""
        return min(self.seed - self.minimum, self.maximum - self.seed) / self.step

    @property
    def perturbation(self) -> float:
        return self.step * min(2.0, max(1.0, self.room))

    def c_end(self, ceiling: int) -> float:
        return math.floor(self.perturbation * ceiling**-GAMMA * 1e4) / 1e4


@dataclass(frozen=True)
class Surface:
    name: str
    path: pathlib.Path
    coordinates: list[Coordinate]
    fixed: dict[str, str]
    clock: tuple[int, int] | None


def load_surface(name: str, project: dict, directory: pathlib.Path | None = None) -> Surface:
    directory = directory or project["surfaces_dir"]
    path = directory / f"config_{name}.json"
    if not path.is_file():
        raise Refused(f"no surface at {path}")
    coordinates = [Coordinate(knob, int(spec["value"]), int(spec["min_value"]), int(spec["max_value"]),
                              float(spec["step"]), int(spec.get("engine_default", spec["value"])))
                   for knob, spec in load_json(path).items()]
    if not coordinates:
        raise Refused(f"{path} has no coordinate")
    for knob in coordinates:
        if not (knob.minimum <= knob.seed <= knob.maximum and knob.minimum < knob.maximum and knob.step > 0):
            raise Refused(f"{path}: {knob.name} has seed {knob.seed} in [{knob.minimum}, {knob.maximum}], "
                          f"step {knob.step:g}")
    fixed_path, clock_path = directory / f"fixed_{name}.json", directory / f"clock_{name}.json"
    fixed = {**project["tune_fixed_options"], **(load_json(fixed_path) if fixed_path.is_file() else {})}
    clock = None
    if clock_path.is_file():
        stated = load_json(clock_path)
        if set(stated) != {"base_ms", "increment_ms"}:
            raise Refused(f"{clock_path} states {sorted(stated)}, not base_ms and increment_ms")
        clock = (int(stated["base_ms"]), int(stated["increment_ms"]))
    return Surface(name, path, coordinates, {knob: str(value) for knob, value in fixed.items()}, clock)


def tune_file(surface: Surface, ceiling: int) -> str:
    lines = [f"# {surface.path.name} at a ceiling of {ceiling} iterations (tools/spsa_surface.py)."]
    for knob in surface.coordinates:
        lines += ["", "[[parameters]]", f'name = "{knob.name}"', f"initial = {knob.seed}", f"min = {knob.minimum}",
                  f"max = {knob.maximum}", f"c_end = {knob.c_end(ceiling):.4f}"]
    return "\n".join(lines) + "\n"


def check_surface(surface: Surface, options: dict[str, dict], ceiling: int) -> None:
    """The surface belongs to this binary and still moves its coordinates at the end.
    A knob perturbed by under half a unit rounds to its centre and tunes nothing."""
    for knob in surface.coordinates:
        option = options.get(knob.name)
        if option is None or option["kind"] != "spin":
            raise Refused(f"the engine has no spin option {knob.name}")
        if knob.default != option["default"]:
            raise Refused(f"{knob.name} has the default {option['default']} in this engine, {knob.default} in the "
                          "surface")
        if knob.minimum < option["min"] or knob.maximum > option["max"]:
            raise Refused(f"{knob.name} ranges over [{knob.minimum}, {knob.maximum}], outside the engine's "
                          f"[{option['min']}, {option['max']}]")
        if knob.c_end(ceiling) < 0.5:
            raise Refused(f"{knob.name} is perturbed by {knob.c_end(ceiling)} at iteration {ceiling}, "
                          "which rounds to nothing")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("name", help="as in config_<name>.json")
    parser.add_argument("--ceiling", type=int, required=True, help="the registered ceiling in iterations")
    args = parser.parse_args()
    surface = load_surface(args.name, load_project())
    print(tune_file(surface, args.ceiling))
    for knob in surface.coordinates:
        if knob.room < 2:
            print(f"# room: {knob.name}, seed {knob.seed} in [{knob.minimum}, {knob.maximum}], has {knob.room:.2f} "
                  f"steps and is perturbed by {knob.perturbation / knob.step:g}")
    return 0


if __name__ == "__main__":
    run_tool(main)
