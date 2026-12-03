#!/usr/bin/env python3
"""Tests for one_table.py: run with python3 .github/scripts/test_one_table.py"""

import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import one_table  # noqa: E402


def tree(files):
    """A folder that isn't a repository, so every file in it counts."""
    root = tempfile.mkdtemp()
    for rel, text in files.items():
        path = os.path.join(root, rel)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8") as f:
            f.write(text)
    return root


def finds(rel, text):
    return [(f, line) for f, line, _ in one_table.check_file(rel, text)]


SCREEN = "app/ui/screens/a.js"
STYLES = "app/ui/screens/a.css"


class ByHand(unittest.TestCase):
    def test_a_tables_tags(self):
        text = 'const a = 1;\nreturn `<table class="x"><thead>${h}</thead>`;\nreturn `<tbody>${b}</tbody></table>`;\n`<caption>A</caption>`'
        self.assertEqual(finds(SCREEN, text), [(SCREEN, 2), (SCREEN, 3), (SCREEN, 4)])

    def test_rows_and_cells_go_to_the_part(self):
        text = 'return stTable(\'class="warm"\', `<tr><th>Name</th></tr>`, rows.map((r) => `<tr><td class="l">${r}</td></tr>`).join(""));'
        self.assertEqual(finds(SCREEN, text), [])

    def test_a_script_that_makes_them(self):
        text = 'const t = document.createElement("table");\nconst c = row.insertCell(0);\nconst s = document.createElement(\'st-table\');\nt.createTHead();'
        self.assertEqual(finds(SCREEN, text), [(SCREEN, 1), (SCREEN, 2), (SCREEN, 3), (SCREEN, 4)])

    def test_the_part_written_by_hand(self):
        self.assertEqual(finds(SCREEN, 'return `<st-table class="st-table" data-pin="1">`;'), [(SCREEN, 1)])

    def test_the_part_in_a_selector_is_fine(self):
        self.assertEqual(finds(SCREEN, 'el.closest("st-table");\nview.querySelectorAll(".st-table tbody tr");'), [])

    def test_the_reader_and_pages_count_too(self):
        self.assertEqual(finds("reader/ui/r.js", 'return `<table>`;'), [("reader/ui/r.js", 1)])
        self.assertEqual(finds("app/ui/index.html", '<body>\n<table></table>'), [("app/ui/index.html", 2)])

    def test_showtime_writes_them(self):
        text = 'return `<st-table ${a}><div class="st-table-box"><table><thead>${head}</thead>`;'
        for rel in ("ui/showtime/showtime.js", "app/ui/showtime.js", "reader/ui/showtime.js", "ui/showtime/examples/Table.html"):
            self.assertEqual(finds(rel, text), [])


class RetiredNames(unittest.TestCase):
    def test_a_class_attribute(self):
        self.assertEqual(finds(SCREEN, '`<div class="tbl">`\n`<tr class="x grouprow">`\n`<th class="sorted-2 sorted-desc">`'),
                         [(SCREEN, 1), (SCREEN, 2), (SCREEN, 3), (SCREEN, 3)])

    def test_a_templated_class(self):
        self.assertEqual(finds(SCREEN, '`<tr class="${on ? "on" : ""} tsec">`'), [(SCREEN, 1)])

    def test_a_class_list_call_and_a_selector(self):
        self.assertEqual(finds(SCREEN, 'th.classList.toggle("sorted-asc", up);\nview.querySelectorAll(".pickcol input");'),
                         [(SCREEN, 1), (SCREEN, 2)])

    def test_new_names_that_start_the_same_are_fine(self):
        self.assertEqual(finds(SCREEN, '`<div class="tblx tbl-wrap grouprows">`\nel.closest(".tsec-new")'), [])

    def test_a_style_rule(self):
        css = ".a { color: red; }\n.tbl { overflow: auto; }\n@media (max-width: 9px) { .x .tsec { margin: 0; } }"
        self.assertEqual(finds(STYLES, css), [(STYLES, 2), (STYLES, 3)])

    def test_the_reader_keeps_no_retired_names(self):
        self.assertEqual(finds("reader/ui/reader.css", ".tbl { overflow-x: auto; }"), [("reader/ui/reader.css", 1)])


class Dressing(unittest.TestCase):
    def test_a_screen_sets_the_tables_colours_and_place(self):
        css = ("st-table.p3-t { --st-table-zebra: transparent; --st-table-pad: 4px 8px; margin-top: 12px; }\n"
               ".x tr.hot { --st-row: rgba(255, 0, 0, .1); --st-mark: red; }\n"
               ".x td.name { color: var(--fg); font-weight: 700; white-space: nowrap; width: 120px; cursor: pointer; }\n"
               ".x th.old { display: none; }")
        self.assertEqual(finds(STYLES, css), [])

    def test_a_screen_dresses_the_table(self):
        css = (".x td { padding: 0; }\n"
               ".y st-table { border: 1px solid; }\n"
               ".z .st-table-find { height: 40px; }\n"
               ".w tbody tr:hover td.n { background: red; }\n"
               ".v th { font-size: 14px; display: block; }")
        self.assertEqual(finds(STYLES, css), [(STYLES, 1), (STYLES, 2), (STYLES, 3), (STYLES, 4), (STYLES, 5), (STYLES, 5)])

    def test_what_sits_in_a_cell_is_the_screens_own(self):
        css = ".x td .chip { padding: 2px 6px; background: gold; }\n.y th > small { font-size: 10px; }"
        self.assertEqual(finds(STYLES, css), [])

    def test_a_not_or_has_is_not_the_table(self):
        css = ".warm:not(st-table) { padding: 4px; }\n.row:has(td.on) { background: gold; }"
        self.assertEqual(finds(STYLES, css), [])

    def test_a_style_sheet_a_script_writes(self):
        self.assertEqual(finds(SCREEN, 'const s = 1;\nreturn `<style>\n.pg td { padding: 0 }\n</style>`;'), [(SCREEN, 3)])

    def test_showtime_and_the_reader_draw_the_part(self):
        css = ".st-table td { padding: 12px 10px; border-bottom: 1px solid; }\nst-table.pbp td { vertical-align: top; }"
        for rel in ("ui/showtime/showtime.css", "app/ui/showtime.css", "reader/ui/reader.css", "ui/showtime/examples/x.css"):
            self.assertEqual(finds(rel, css), [])

    def test_comments_are_read_past(self):
        self.assertEqual(finds(STYLES, "/* .tbl td { padding: 0 } */\n.a { color: red; }"), [])


class Whole(unittest.TestCase):
    def test_a_clean_tree_passes_and_a_bad_one_fails(self):
        good = tree({
            "app/ui/screens/a.js": 'return stTable(\'class="a-t"\', `<tr><th>A</th></tr>`, rows, { pin: 2 });',
            "app/ui/screens/a.css": "st-table.a-t { --st-table-pad: 4px 8px; margin-top: 8px; }",
        })
        self.assertEqual(one_table.check(good), [])
        bad = tree({"app/ui/screens/a.js": 'return `<div class="tbl"><table>${rows}</table></div>`;'})
        self.assertEqual([(f, n) for f, n, _ in one_table.check(bad)], [("app/ui/screens/a.js", 1), ("app/ui/screens/a.js", 1)])

    def test_this_repository_passes(self):
        root = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
        self.assertEqual(one_table.check(root), [])


if __name__ == "__main__":
    unittest.main()
