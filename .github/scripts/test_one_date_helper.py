#!/usr/bin/env python3
"""Tests for one_date_helper.py: run with python3 .github/scripts/test_one_date_helper.py"""

import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import one_date_helper  # noqa: E402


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
    return [line for _, line, _ in one_date_helper.check_file(rel, text)]


class BrowserDates(unittest.TestCase):
    def test_the_browsers_date_words(self):
        self.assertEqual(finds('d.toLocaleDateString("en-US", { month: "short" })\nt.toLocaleTimeString()\nnew Intl.DateTimeFormat("en")'), [1, 2, 3])

    def test_a_number_written_with_toLocaleString_is_fine(self):
        self.assertEqual(finds('n.toLocaleString("en-US")\nx.toLocaleString(undefined, { maximumFractionDigits: 1 })'), [])

    def test_a_toLocaleString_with_a_date_in_its_options(self):
        self.assertEqual(finds('d.toLocaleString("en-US", { weekday: "long", hour: "numeric" })'), [1])

    def test_the_browsers_date_and_its_getters(self):
        text = 'const d = new Date(iso + "T12:00:00");\nd.getMonth()\nd.toISOString().slice(0, 10)\nDate.UTC(2026, 0, 1)\nd.setUTCDate(1)'
        self.assertEqual(finds(text), [1, 2, 3, 4, 5])

    def test_a_timer_may_read_the_clock(self):
        self.assertEqual(finds("const t0 = Date.now();\nperformance.now()"), [])


class Tables(unittest.TestCase):
    def test_a_month_table(self):
        self.assertEqual(finds('const M = ["Jan", "Feb", "Mar", "Apr"];'), [1])

    def test_a_weekday_table_in_capitals(self):
        self.assertEqual(finds('const wd = ["SUN", "MON", "TUE"][d];'), [1])

    def test_two_names_are_not_a_table(self):
        self.assertEqual(finds('const pair = ["March", "April"];\nif (s === "May") {}'), [])


class Cuts(unittest.TestCase):
    def test_a_year_cut_off_the_games_text(self):
        self.assertEqual(finds('esc(e.date.replace(/ \\d{4}$/, ""))'), [1])

    def test_a_weekday_cut_off_the_games_text(self):
        self.assertEqual(finds('String(s).replace(/^[A-Z][a-z]{2} \\d{1,2} /, "")'), [1])

    def test_an_iso_pattern_for_data_is_fine(self):
        self.assertEqual(finds('/^\\d{4}-\\d{2}-\\d{2}T\\d{2}:\\d{2}/.test(stamp)'), [])


class Words(unittest.TestCase):
    def test_a_date_written_month_first(self):
        self.assertEqual(finds('`Requests close December 10.`\n"Signed for June 1"\n`by Mar 4`'), [1, 2, 3])

    def test_day_first_and_months_with_their_year_are_fine(self):
        self.assertEqual(finds('`Requests close 10 December.`\n"March 2026"\n`by 4 Mar`'), [])

    def test_the_leagues_term_keeps_its_name(self):
        self.assertEqual(finds('`Post-June 1 designation · ${d}`\n"a post-June 1 release"'), [])

    def test_an_hour_in_another_form(self):
        self.assertEqual(finds('"until 4 p.m. the next day"\n`at 7:30 pm`'), [1, 2])

    def test_the_one_hour_form_is_fine(self):
        self.assertEqual(finds('"until 4 PM ET the next day"\n`at 7:30 PM`'), [])

    def test_a_clock_of_its_own(self):
        self.assertEqual(finds('return `${h % 12 || 12}:${mi} ${h < 12 ? "am" : "pm"}`;'), [1])

    def test_a_class_named_am_is_no_clock(self):
        self.assertEqual(finds('`<span class="bar${late ? " am" : ""}">`'), [])


class Places(unittest.TestCase):
    def test_comments_may_name_dates(self):
        text = "// The Jan 1 start (Cain 2026-11-08)\n/*\n new Date(x)\n*/\n * June 1\nconst a = 1;"
        self.assertEqual(finds(text), [])

    def test_the_helper_and_the_whats_new_text_are_left_alone(self):
        root = tree({
            "app/ui/dates.js": 'const MONTH_NAMES = ["January", "February", "March"];\nnew Date(0);',
            "app/ui/changelog.js": '"Fixed on June 1"',
            "app/ui/screens/views/three.min.js": "new Date()",
            "app/ui/screens/a.js": 'const d = new Date();',
            "app/ui/notes.md": "new Date() on June 1",
        })
        self.assertEqual([(f, n) for f, n, _ in one_date_helper.check(root)], [("app/ui/screens/a.js", 1)])

    def test_a_missing_helper_is_a_find(self):
        root = tree({"app/ui/screens/a.js": "const a = 1;"})
        self.assertEqual([f for f, _, _ in one_date_helper.check(root)], ["app/ui/dates.js"])

    def test_the_repository_passes(self):
        here = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
        self.assertEqual(one_date_helper.check(here), [])


if __name__ == "__main__":
    unittest.main()
