#!/usr/bin/env python3
"""Tests for tabs_switches.py: run with python3 .github/scripts/test_tabs_switches.py"""

import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tabs_switches  # noqa: E402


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
    return [(f, line) for f, line, _ in tabs_switches.check_file(rel, text)]


SCREEN = "app/ui/screens/a.js"
STYLES = "app/ui/screens/a.css"


class Roles(unittest.TestCase):
    def test_a_tab_row_by_hand(self):
        text = 'const a = 1;\nreturn `<div class="row" role="tablist"><button role="tab" aria-selected="${on}">A</button></div>`;'
        self.assertEqual(finds(SCREEN, text), [(SCREEN, 2)])

    def test_moving_the_mark_by_hand(self):
        self.assertEqual(finds(SCREEN, 'b.setAttribute("aria-selected", "true");'), [(SCREEN, 1)])

    def test_a_table_is_no_tab(self):
        self.assertEqual(finds(SCREEN, '`<div class="sb-rt" role="table">`'), [])

    def test_the_reader_and_pages_count_too(self):
        self.assertEqual(finds("reader/ui/r.js", '`<a role="tab" href="#/x">`'), [("reader/ui/r.js", 1)])
        self.assertEqual(finds("app/ui/index.html", '<body>\n<nav role="tablist"></nav>'), [("app/ui/index.html", 2)])

    def test_showtime_writes_them(self):
        text = 'return `<div ${a} role="tablist"><button role="tab" aria-selected="${on}">`;'
        for rel in ("ui/showtime/showtime.js", "app/ui/showtime.js", "reader/ui/showtime.js", "ui/showtime/examples/Tabs.html"):
            self.assertEqual(finds(rel, text), [])


class RetiredNames(unittest.TestCase):
    def test_a_class_attribute(self):
        self.assertEqual(finds(SCREEN, '`<div class="seg">`\n`<div class="x tabsline y">`\n`<span class="dr-seg dr-tabs">`'),
                         [(SCREEN, 1), (SCREEN, 2), (SCREEN, 3), (SCREEN, 3)])

    def test_a_templated_class(self):
        self.assertEqual(finds(SCREEN, '`<div class="${wide ? "big" : ""} fm-seg">`'), [(SCREEN, 1)])

    def test_a_class_list_call_and_a_selector(self):
        self.assertEqual(finds(SCREEN, 'el.classList.add("seg");\nroot.querySelectorAll(".vw-side-tabs button");'),
                         [(SCREEN, 1), (SCREEN, 2)])

    def test_new_names_that_start_the_same_are_fine(self):
        self.assertEqual(finds(SCREEN, '`<div class="fm-acts segment tabs-x switcher">`\nel.closest(".tabsline-new")'), [])

    def test_a_style_rule(self):
        css = ".a { color: red; }\n.p3 .seg button { padding: 0; }\n@media (max-width: 9px) { .x .tabsline { margin: 0; } }"
        self.assertEqual(finds(STYLES, css), [(STYLES, 2), (STYLES, 3)])

    def test_a_style_sheet_a_script_writes(self):
        self.assertEqual(finds(SCREEN, 'const s = 1;\nreturn `<style>\n.pg-seg { gap: 0 }\n</style>`;'), [(SCREEN, 3)])


class Parts(unittest.TestCase):
    def test_a_screen_places_a_part(self):
        css = (".dp-head > .st-tabs { align-self: flex-end; margin-left: 14px; }\n"
               ".pg-filters > .st-switch { width: auto; margin: 8px; flex: none; order: 3; grid-column: 1 / -1; }\n"
               ".vw-inline .st-switch { display: none; }")
        self.assertEqual(finds(STYLES, css), [])

    def test_a_screen_sets_a_parts_colours(self):
        css = ".dp { --st-tab-mark: var(--dp-gold); }\n.pp-room .st-tabs, .pp-room .st-switch { --fg: #fff; --hair: rgba(255, 255, 255, .12); }"
        self.assertEqual(finds(STYLES, css), [])

    def test_a_screen_dresses_a_part(self):
        css = ".p3 .st-tabs button { font-size: 14px; }\n.a > .st-switch { border-color: red; margin: 0; }\n.b .st-toggle > i { background: gold; }"
        self.assertEqual(finds(STYLES, css), [(STYLES, 1), (STYLES, 2), (STYLES, 3)])

    def test_other_rules_are_the_screens_own(self):
        self.assertEqual(finds(STYLES, ".fm-acts { display: flex; gap: 8px; }\n.st-btn.glass { color: #fff; }"), [])

    def test_showtime_and_the_reader_draw_the_parts(self):
        css = ".st-tabs > button { padding: 10px 0; }\n.st-switch { border: 1px solid; }"
        for rel in ("ui/showtime/showtime.css", "app/ui/showtime.css", "reader/ui/reader.css"):
            self.assertEqual(finds(rel, css), [])

    def test_the_reader_keeps_no_retired_names(self):
        self.assertEqual(finds("reader/ui/reader.css", ".tabs a.on { color: red; }"), [("reader/ui/reader.css", 1)])

    def test_comments_are_read_past(self):
        self.assertEqual(finds(STYLES, "/* .seg { } and .st-tabs { color: red } */\n.a { color: red; }"), [])


class Whole(unittest.TestCase):
    def test_a_clean_tree_passes_and_a_bad_one_fails(self):
        good = tree({
            "app/ui/screens/a.js": 'return stTabs("", ["A", "B"], "A", { act: "t" });',
            "app/ui/screens/a.css": ".x > .st-tabs { margin: 0; }",
        })
        self.assertEqual(tabs_switches.check(good), [])
        bad = tree({"app/ui/screens/a.js": '`<div class="seg"><button aria-pressed="true">A</button></div>`'})
        self.assertEqual([(f, n) for f, n, _ in tabs_switches.check(bad)], [("app/ui/screens/a.js", 1)])

    def test_this_repository_passes(self):
        root = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
        self.assertEqual(tabs_switches.check(root), [])


if __name__ == "__main__":
    unittest.main()
