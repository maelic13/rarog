"""Tests for fit_port.py: what each of the neutral plan's steps is given."""

import re
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import fit_port

MAIN_RS = fit_port.ROOT / "tools" / "texel-tuner" / "src" / "main.rs"


class FakeRun:
    """Records each step's command and writes the files the plan reads next."""

    def __init__(self, out: Path) -> None:
        self.out = out
        self.commands: list[list[str]] = []

    def step(self, _name: str, command: list[str]) -> int:
        self.commands.append(command)
        if command[1] == "--grid":
            out = Path(command[command.index("--out") + 1])
            (out / "l2-1e-9").mkdir(parents=True)
            (out / "l2-1e-9" / "vector.txt").write_text("tempo 0 28\n", encoding="utf-8")
            (out / "best.txt").write_text("1e-9\n", encoding="utf-8")
            (out / "grid.txt").write_text("best\n", encoding="utf-8")
        if command[1] == "--coordinates":
            out = Path(command[command.index("--out") + 1])
            out.mkdir(parents=True)
            (out / "report.txt").write_text("fit loss 0.6 -> 0.5; validation 0.6 -> 0.5\n", encoding="utf-8")
        return 0


def options_of_coordinates() -> set[str]:
    """The options the tuner's one-at-a-time step accepts, from its source."""
    source = MAIN_RS.read_text(encoding="utf-8")
    arm = source[source.index('"--coordinates" => {'):]
    return set(re.findall(r'"(--[a-z0-9-]+)"', arm[arm.index("args.only(&["):arm.index("]);")]))


class NeutralPlanTests(unittest.TestCase):
    def test_a_fits_option_reaches_the_fits_alone(self):
        with tempfile.TemporaryDirectory() as directory:
            run = FakeRun(Path(directory))
            status = fit_port.plan_neutral(run, {}, ["tuner"], ["train.csv"], ["--split-field", "2"],
                                           ["--optimiser", "lbfgs"], Path("seeds.txt"))
        self.assertEqual(status, 0)
        by_step = {command[1]: command for command in run.commands}
        self.assertEqual(set(by_step), {"--neutral", "--fit", "--coordinates", "--grid", "--blend"})
        for step, command in by_step.items():
            self.assertEqual("lbfgs" in command, step in ("--fit", "--grid"), step)
            self.assertEqual("--split-field" in command, step != "--neutral", step)
        given = {word for word in by_step["--coordinates"][2:] if word.startswith("--")}
        self.assertLessEqual(given, options_of_coordinates())


if __name__ == "__main__":
    unittest.main()
