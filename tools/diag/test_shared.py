"""tools/diag/check_shared.py finds a change here, a change there, and a missing file."""

import contextlib
import io
import json
import pathlib
import sys
import tempfile
import unittest
from unittest import mock

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import check_shared  # noqa: E402


class SharedTools(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.here, self.there = (pathlib.Path(folder.name) / name for name in ("here", "there"))
        for root, ending in ((self.here, b"\n"), (self.there, b"\r\n")):
            (root / "tools").mkdir(parents=True)
            (root / "tools/a.py").write_bytes(b"one" + ending + b"two" + ending)
            (root / "tools/b.epd").write_bytes(b"data\n")
            (root / check_shared.LIST).write_text(
                json.dumps({"version": 1, "text": {"tools/a.py": ""}, "data": {"tools/b.epd": ""}}), encoding="utf-8")
        patch = mock.patch.object(check_shared, "ROOT", self.here)
        patch.start()
        self.addCleanup(patch.stop)
        self.check("--write")
        (self.there / check_shared.LIST).write_bytes((self.here / check_shared.LIST).read_bytes())

    def check(self, *args) -> tuple[int, str]:
        said = io.StringIO()
        with contextlib.redirect_stdout(said), contextlib.redirect_stderr(said):
            return check_shared.main(list(map(str, args))), said.getvalue()

    def test_line_endings_do_not_count_and_the_version_rises_once(self):
        self.assertEqual(self.check("--against", self.there)[0], 0)
        self.check("--write")
        self.assertIn("version 2:", self.check()[1])

    def test_a_change_here(self):
        (self.here / "tools/a.py").write_bytes(b"one\nthree\n")
        self.assertEqual(self.check(), (1, "here, tools/a.py: differs\n"))

    def test_changes_there(self):
        (self.there / "tools/b.epd").write_bytes(b"data\r\n")
        (self.there / "tools/a.py").unlink()
        listed = json.loads((self.there / check_shared.LIST).read_text(encoding="utf-8"))
        listed["version"], listed["text"]["tools/c.py"] = 7, "x"
        (self.there / check_shared.LIST).write_text(json.dumps(listed), encoding="utf-8")
        status, said = self.check("--against", self.there)
        self.assertEqual(status, 1)
        for part in ("tools/b.epd: differs", "tools/a.py: missing", "has version 7, here 2", "listed only in"):
            self.assertIn(part, said)

    def test_a_missing_file_cannot_be_listed(self):
        (self.here / "tools/a.py").unlink()
        self.assertEqual(self.check("--write")[0], 1)


if __name__ == "__main__":
    unittest.main()
