"""Which constants a tune's analysis owes a line (tools/spsa_theta_audit.py)."""

import pathlib
import sys
import unittest
from unittest import mock

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parents[1]))
import spsa_theta_audit as audit  # noqa: E402
from harness import Refused  # noqa: E402
from spsa_surface import Coordinate, Surface  # noqa: E402


def surface(*names, seed=50) -> Surface:
    return Surface("s", pathlib.Path("config_s.json"), [Coordinate(name, seed, 0, 100, 10.0, seed) for name in names],
                   {}, None)


class TheLists(unittest.TestCase):
    def found(self, *centres) -> dict[str, bool]:
        lists = audit.classify(surface("a"), [list(centres)], [10.0])
        return {name: bool(items) for name, items in lists.items()}

    def test_movers(self):
        self.assertTrue(self.found(50, 60)["full-step movers"])
        self.assertTrue(self.found(50, 40)["full-step movers"])
        self.assertFalse(self.found(50, 59.9)["full-step movers"])

    def test_rails(self):
        self.assertIn("a 100 at 100", audit.classify(surface("a"), [[50, 99.8]], [10.0])["rails"])
        self.assertIn("a 10 near 0", audit.classify(surface("a"), [[50, 10.2]], [10.0])["rails"])
        self.assertFalse(self.found(50, 89)["rails"])

    def test_reversals(self):
        for centres, turned in (((50, 40, 55), True), ((50, 65, 54), True), ((50, 60, 40), True), ((50, 35, 46), True),
                                ((50, 45, 60), False), ((50, 60, 55), False), ((50, 58, 40), False)):
            with self.subTest(centres):
                self.assertEqual(self.found(*centres)["reversals"], turned)


class TheRun(unittest.TestCase):
    def load(self, at=2, knobs=("a", "b"), seed=50):
        rows = [{"centers": [50, 50]}, {"centers": [51, 49]}, {"centers": [52, 48]}, {"centers": [90, 9]}]
        runner = mock.Mock(json=lambda _: (0, {"report": {"knobs": list(knobs), "completed_iterations": 3, "rows": rows}}))
        return audit.load_path(runner, pathlib.Path("run"), surface("a", "b", seed=seed), at)

    def test_the_path_to_the_checkpoint(self):
        self.assertEqual(self.load(), [[50, 51, 52], [50, 49, 48]])

    def test_another_tune_is_refused(self):
        for changes, reason in (({"knobs": ("a", "c")}, "other coordinates"), ({"at": 4}, "3 completed"),
                                ({"seed": 40}, "did not start")):
            with self.subTest(reason), self.assertRaisesRegex(Refused, reason):
                self.load(**changes)


if __name__ == "__main__":
    unittest.main()
