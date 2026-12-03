import contextlib
import importlib.util
import io
import json
import pathlib
import sys
import tempfile
import unittest
from types import SimpleNamespace
from unittest import mock

BUILD = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(BUILD))
spec = importlib.util.spec_from_file_location('series', BUILD.parent / 'series.py')
series = importlib.util.module_from_spec(spec)
spec.loader.exec_module(series)

BASE_TEXT = ''.join(f'line {n}\n' for n in range(1, 9))
AFTER_FIRST = BASE_TEXT.replace('line 4\n', 'LINE 4\n')
PATCHED = AFTER_FIRST.replace('line 5\n', 'LINE 5\n')

FIRST = """--- a/chrome/sample.txt
+++ b/chrome/sample.txt
@@ -1,7 +1,7 @@
 line 1
 line 2
 line 3
-line 4
+LINE 4
 line 5
 line 6
 line 7
"""

SECOND = """--- a/chrome/sample.txt
+++ b/chrome/sample.txt
@@ -2,7 +2,7 @@
 line 2
 line 3
 LINE 4
-line 5
+LINE 5
 line 6
 line 7
 line 8
"""


class SeriesApplyTests(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.root = pathlib.Path(scratch.name)
        self.series_dir = self.root / 'series'
        (self.series_dir / 'build').mkdir(parents=True)
        (self.series_dir / 'series').write_text('chromium first.patch\nchromium second.patch\n')
        (self.series_dir / 'first.patch').write_text(FIRST)
        (self.series_dir / 'second.patch').write_text(SECOND)
        game = self.series_dir / 'build' / 'game-resource.sh'
        game.write_text('#!/bin/sh\nexit 0\n')
        game.chmod(0o755)
        self.base = self.root / 'base'
        (self.base / 'chrome').mkdir(parents=True)
        (self.base / 'chrome' / 'sample.txt').write_text(BASE_TEXT)
        (self.base / '.ardia-series-target').write_text(json.dumps({'platform': 'mac', 'cpu': 'arm64'}, sort_keys=True) + '\n')
        self.tree = self.root / 'tree'
        (self.tree / 'chrome').mkdir(parents=True)

    def set_tree(self, text):
        (self.tree / 'chrome' / 'sample.txt').write_text(text)

    def tree_text(self):
        return (self.tree / 'chrome' / 'sample.txt').read_text()

    def apply(self):
        out = io.StringIO()
        with mock.patch.multiple(series, HERE=str(self.series_dir), SRC=str(self.tree), BASE=str(self.base),
                                 TARGET_OS='mac', TARGET_CPU='arm64'):
            with contextlib.redirect_stdout(out):
                series.cmd_apply(SimpleNamespace())
        return out.getvalue().splitlines()

    def test_apply_on_an_already_patched_tree_changes_nothing(self):
        self.set_tree(PATCHED)
        self.assertEqual(self.apply(), ['already applied first.patch', 'already applied second.patch'])
        self.assertEqual(self.tree_text(), PATCHED)

    def test_apply_finishes_a_partly_patched_tree(self):
        self.set_tree(AFTER_FIRST)
        self.assertEqual(self.apply(), ['already applied first.patch', 'applied chromium second.patch'])
        self.assertEqual(self.tree_text(), PATCHED)

    def test_apply_on_an_unpatched_tree_applies_the_whole_series(self):
        self.set_tree(BASE_TEXT)
        self.assertEqual(self.apply(), ['applied chromium first.patch', 'applied chromium second.patch'])
        self.assertEqual(self.tree_text(), PATCHED)


if __name__ == '__main__':
    unittest.main()
