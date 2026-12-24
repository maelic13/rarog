"""Tests for phase_sweep.py: what a sweep keeps, and how links to swept files are rewritten."""
import unittest

import phase_sweep


class KeepSet(unittest.TestCase):
    TREE = {
        "src/main.rs": "fn main() {}",
        "README.md": "See `tools/run.ps1`.",
        "docs/PLAN.md": "Open step: RAR-S2, `analysis/open_card.md`, [a hold](../analysis/held_card.md).",
        "docs/HISTORY.md": "Done: RAR-S1 and [the old card](../analysis/old_card.md).",
        "docs/EXPERIMENTS.md": (
            "| [RAR-S1](experiments/RAR-S1.md) | closed |\n"
            "## 9. Open retry map\n| RAR-S3 | retry when | F.6 |\n## 10. Other\nRAR-S1\n"),
        "docs/experiments/RAR-S1.md": "closed; cites RAR-S4",
        "docs/experiments/RAR-S2.md": "open; cites RAR-S4 and `analysis/cited_by_record.md`",
        "docs/experiments/RAR-S3.md": "retry",
        "docs/experiments/RAR-S4.md": "cited only by records",
        "analysis/open_card.md": "card",
        "analysis/held_card.md": "named by a link from docs/ alone",
        "analysis/old_card.md": "old",
        "analysis/cited_by_record.md": "x",
        "tools/run.ps1": "python tools/diag/helper.py; python tools/other/reader.py",
        "tools/diag/helper.py": ("import shared_lib\nDATA = here / 'positions_v1.json'\n"
                                 "NOTE = root / 'analysis' / 'joined_note.md'\n"),
        "analysis/joined_note.md": "a note a test reads",
        "tools/diag/positions_v1.json": "{}",
        "tools/diag/positions_v1.json.manifest.txt": "sha",
        "tools/diag/unread_v1.json": "{}",
        "tools/diag/README.md": "",
        "tools/other/README.md": "",
        "tools/other/reader.py": "see README.md",
        "tools/diag/shared_lib.py": "",
        "tools/diag/test_helper.py": "",
        "tools/diag/closed_study.py": "",
        "tools/diag/test_closed_study.py": "",
        "tools/diag/test_engine_contract.py": "",
    }

    def setUp(self):
        self.kept, self.why = phase_sweep.keep_set(set(self.TREE), self.TREE.__getitem__)

    def test_roots_and_what_they_name_are_kept(self):
        for path in ("src/main.rs", "docs/PLAN.md", "docs/experiments/RAR-S2.md",
                     "analysis/open_card.md", "analysis/held_card.md", "tools/run.ps1"):
            self.assertIn(path, self.kept)

    def test_the_retry_map_keeps_and_the_index_rows_do_not(self):
        self.assertIn("docs/experiments/RAR-S3.md", self.kept)
        self.assertNotIn("docs/experiments/RAR-S1.md", self.kept)

    def test_history_keeps_nothing(self):
        self.assertNotIn("analysis/old_card.md", self.kept)

    def test_a_kept_record_does_not_keep_what_it_cites(self):
        self.assertNotIn("docs/experiments/RAR-S4.md", self.kept)
        self.assertNotIn("analysis/cited_by_record.md", self.kept)

    def test_kept_code_keeps_its_code_and_its_test(self):
        for path in ("tools/diag/helper.py", "tools/diag/shared_lib.py", "tools/diag/test_helper.py"):
            self.assertIn(path, self.kept)
        self.assertEqual(self.why["tools/diag/helper.py"], "tools/run.ps1")

    def test_kept_code_keeps_the_data_it_reads_by_name_and_its_sidecar(self):
        self.assertIn("tools/diag/positions_v1.json", self.kept)
        self.assertIn("tools/diag/positions_v1.json.manifest.txt", self.kept)
        self.assertNotIn("tools/diag/unread_v1.json", self.kept)
        self.assertIn("analysis/joined_note.md", self.kept)

    def test_a_name_several_files_share_keeps_none_of_them(self):
        self.assertNotIn("tools/diag/README.md", self.kept)

    def test_an_unnamed_study_goes_with_its_test(self):
        self.assertNotIn("tools/diag/closed_study.py", self.kept)
        self.assertNotIn("tools/diag/test_closed_study.py", self.kept)

    def test_a_test_without_a_tools_subject_stays(self):
        self.assertIn("tools/diag/test_engine_contract.py", self.kept)


class Unlink(unittest.TestCase):
    def test_a_link_to_a_swept_file_becomes_its_text(self):
        text = "| [RAR-S1](experiments/RAR-S1.md) | and [kept](experiments/RAR-S2.md) |\r\n"
        new, count = phase_sweep.unlink(text, "docs", {"docs/experiments/RAR-S1.md"})
        self.assertEqual(new, "| RAR-S1 | and [kept](experiments/RAR-S2.md) |\r\n")
        self.assertEqual(count, 1)

    def test_a_relative_link_resolves_from_the_citing_file(self):
        new, count = phase_sweep.unlink("[card](../analysis/old.md#top)", "docs",
                                        {"analysis/old.md"})
        self.assertEqual((new, count), ("card", 1))

    def test_a_web_link_is_left(self):
        text = "[site](https://example.org/analysis/old.md)"
        self.assertEqual(phase_sweep.unlink(text, "docs", {"analysis/old.md"}), (text, 0))


class DanglingLinks(unittest.TestCase):
    def test_a_link_to_an_untracked_file_is_reported_and_a_folder_is_not(self):
        tree = {"docs/a.md": "[gone](b.md) [here](c.md) [folder](sub/) [web](https://x.org/y.md)",
                "docs/c.md": "", "docs/sub/d.md": ""}
        found = phase_sweep.dangling_links(set(tree), tree.__getitem__)
        self.assertEqual(found, ["docs/a.md: link to b.md, not tracked"])


if __name__ == "__main__":
    unittest.main()
