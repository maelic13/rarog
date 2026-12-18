"""Tests for the comment check: each failure it exists for is built here and
must be reported, and plain comments must pass."""

import pathlib
import sys
import unittest

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import check_comments as cc  # noqa: E402

FILES = {"src/lib.rs", "tests/wac.rs"}


def found(line, name="src/lib.rs"):
    return cc.check_text(name, line, FILES)


class Comments(unittest.TestCase):
    def test_plain_comments_pass(self):
        for line in (
            "// Late move pruning: after enough moves for this depth, no more quiets.",
            "let step = 2; // one ply at a time",
            "/// A square from a1 to h8; `tests/wac.rs` covers it.",
            "//! UCI over stdin and stdout: the transport is the process's.",
            'const FEN: &str = "8/8/8/8/8/8/8/8 w - - 0 1";',
        ):
            self.assertEqual(found(line), [], line)

    def test_each_problem_is_reported(self):
        for line, why in (
            ("// As Stockfish does it.", "another engine"),
            ('const NAME: &str = "reckless";', "another engine"),
            ("// Kept after RAR-S54.", "cites"),
            ('#[ignore = "D.6.25: not repaired"]', "cites"),
            ("// PLAN says why.", "cites"),
            ("// Step 14. Loop through the moves.", "came from"),
            ("// The donor's form of the margin.", "came from"),
            ("/// Equal to the reference search.", "came from"),
            ("// See `src/search/time.rs`.", "does not exist"),
        ):
            problems = found(line)
            self.assertEqual(len(problems), 1, (line, problems))
            self.assertIn(why, problems[0])

    def test_code_is_not_read_as_a_comment(self):
        self.assertEqual(found("let donor_step = plan.port;"), [])

    def test_a_long_shared_run_is_found_and_a_short_one_is_not(self):
        theirs = ["// Do not return unproven mate or TB scores from a null search\n"]
        copied = "// Do not return unproven mate or TB scores from a null search\n"
        runs = cc.shared_runs({"src/a.rs": copied}, theirs)
        self.assertEqual([length for length, _ in runs], [12])
        self.assertEqual(cc.shared_runs({"src/a.rs": "// A win after passing proves nothing here.\n"}, theirs), [])


if __name__ == "__main__":
    unittest.main()
