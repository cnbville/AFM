#!/usr/bin/env python3
"""Tests for one_number_helper.py: run with python3 .github/scripts/test_one_number_helper.py"""

import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import one_number_helper  # noqa: E402


def tree(files):
    """A folder that isn't a repository, so every file in it counts."""
    root = tempfile.mkdtemp()
    for rel, text in files.items():
        path = os.path.join(root, rel)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8") as f:
            f.write(text)
    return root


def finds(text, rel="app/ui/screens/a.js"):
    return [line for _, line, _ in one_number_helper.check_file(rel, text)]


class BrowserNumbers(unittest.TestCase):
    def test_toLocaleString_in_any_form(self):
        self.assertEqual(finds('n.toLocaleString()\nNumber(v).toLocaleString("en-US")\nnew Intl.NumberFormat("de-DE")'), [1, 2, 3])

    def test_the_helpers_are_fine(self):
        self.assertEqual(finds('`${numText(n)} seats`\nmoney(v, { sign: true })\nmoneyFull(v, 2)\ncountShort(f)'), [])


class MoneyOfItsOwn(unittest.TestCase):
    def test_a_dollar_glued_on(self):
        self.assertEqual(finds('const m = (v) => "$" + Number(v).toFixed(2);\n"Spend against the $" + cap'), [1])

    def test_a_dollar_before_a_rounded_figure(self):
        self.assertEqual(finds('`$${Math.round(v / 1e3)}K`\n`${s}$${(a / 1e6).toFixed(1)}M`\n`$${Number(c).toFixed(3)}`'), [1, 2, 3])

    def test_a_dollar_before_the_games_text_is_fine(self):
        self.assertEqual(finds('`of $${st.cap}`\n`${esc(r.pay)}`'), [])


class SizesOfItsOwn(unittest.TestCase):
    def test_a_scaled_figure_with_a_mark(self):
        text = 'const f = (n) => (n >= 1e6 ? (n / 1e6).toFixed(1) + "M" : Math.round(n / 1e3) + "k");\n`${(n / 1e6).toFixed(1)}M`\n`${Math.round(n / 1e3)}K`'
        self.assertEqual(finds(text), [1, 2, 3])

    def test_a_scale_for_an_input_or_a_unit_word_is_fine(self):
        text = 'value="${(d.apy / 1e6).toFixed(2)}"\nconst s = Math.round((Date.now() - t0) / 1000);\n`${(mb / 1000).toFixed(2)} GB`'
        self.assertEqual(finds(text), [])

    def test_comments_are_skipped(self):
        self.assertEqual(finds('// n.toLocaleString() wrote "1.250"\n/*\n "$" + v\n*/'), [])


class TheTree(unittest.TestCase):
    def test_the_helper_showtime_and_the_whats_new_text_are_left_alone(self):
        root = tree({
            "app/ui/numbers.js": 'new Intl.NumberFormat("en-US")',
            "app/ui/showtime.js": 'Number(k).toLocaleString("en-US")',
            "app/ui/changelog.js": '"Money reads $1.2M"',
            "app/ui/screens/views/three.min.js": "n.toLocaleString()",
            "app/ui/screens/a.js": "n.toLocaleString()",
            "app/ui/notes.md": "n.toLocaleString()",
        })
        self.assertEqual([(f, n) for f, n, _ in one_number_helper.check(root)], [("app/ui/screens/a.js", 1)])

    def test_a_missing_helper_is_a_find(self):
        root = tree({"app/ui/screens/a.js": "const a = 1;"})
        self.assertEqual([f for f, _, _ in one_number_helper.check(root)], ["app/ui/numbers.js"])

    def test_the_repository_passes(self):
        here = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
        self.assertEqual(one_number_helper.check(here), [])


if __name__ == "__main__":
    unittest.main()
