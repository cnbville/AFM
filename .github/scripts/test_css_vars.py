#!/usr/bin/env python3
"""Tests for css_vars.py: run with python3 .github/scripts/test_css_vars.py"""

import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import css_vars  # noqa: E402


def tree(files):
    """A folder that isn't a repository, so every file in it counts."""
    root = tempfile.mkdtemp()
    for rel, text in files.items():
        path = os.path.join(root, rel)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8") as f:
            f.write(text)
    return root


def missing(files, folders=("app/ui",)):
    return [(n, f, line) for n, f, line in css_vars.check_page(tree(files), list(folders))[1]]


class CssVars(unittest.TestCase):
    def test_a_name_nobody_defines_is_named_with_its_place(self):
        self.assertEqual(
            missing({"app/ui/a.css": ".x { color: var(--fg); }\n.y { color: var(--bg); }"}),
            [("--fg", "app/ui/a.css", 1), ("--bg", "app/ui/a.css", 2)],
        )

    def test_a_fallback_does_not_excuse_it(self):
        self.assertEqual(
            missing({"app/ui/a.css": ".x { color: var(--amber, #d08a2c); }"}),
            [("--amber", "app/ui/a.css", 1)],
        )

    def test_a_name_another_file_of_the_page_sets_is_fine(self):
        self.assertEqual(missing({
            "app/ui/showtime.css": ":root { --fg: #fff; }",
            "app/ui/screens/a.css": ".sl { --sl-bad: #f0a35e; }",
            "app/ui/screens/b.css": ".b { color: var(--fg); border-color: var(--sl-bad); }",
        }), [])

    def test_a_name_a_script_sets_is_fine(self):
        self.assertEqual(missing({
            "app/ui/screens/a.js": 'const h = `<div style="--c1:${c}">`; el.style.setProperty("--n", 3);',
            "app/ui/screens/a.css": ".a { background: var(--c1); width: calc(var(--n) * 1px); }",
            "app/ui/screens/b.js": "const s = `<td style=\"color:var(--c1)\">`;",
        }), [])

    def test_comments_neither_define_nor_use(self):
        self.assertEqual(
            missing({"app/ui/a.css": "/* --bg: #000; was var(--old) */\n.x { color: var(--bg); }"}),
            [("--bg", "app/ui/a.css", 2)],
        )

    def test_another_page_s_names_do_not_count(self):
        files = {
            "reader/ui/reader.css": ":root { --text-2: #b1b6c0; }",
            "app/ui/a.css": ".x { color: var(--text-2); }",
        }
        self.assertEqual(missing(files, ("app/ui",)), [("--text-2", "app/ui/a.css", 1)])
        self.assertEqual(missing(files, ("reader/ui",)), [])


if __name__ == "__main__":
    unittest.main()
