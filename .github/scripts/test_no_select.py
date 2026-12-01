#!/usr/bin/env python3
"""Tests for no_select.py: run with python3 .github/scripts/test_no_select.py"""

import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import no_select  # noqa: E402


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
    return [(f, line) for f, line, _ in no_select.check_file(rel, text)]


SCREEN = "app/ui/screens/a.js"


class Tags(unittest.TestCase):
    def test_a_select_is_named_with_its_place(self):
        self.assertEqual(finds(SCREEN, 'const a = 1;\nreturn `<select data-act="x">${o}</select>`;'), [(SCREEN, 2)])

    def test_an_option_or_a_group_outside_a_datalist(self):
        self.assertEqual(finds(SCREEN, '`<option value="1">One</option>`\n`<optgroup label="G">`'), [(SCREEN, 1), (SCREEN, 2)])

    def test_a_datalist_keeps_its_suggestions(self):
        self.assertEqual(finds(SCREEN, 'const datalistOptions = (n) => n.map((x) => `<option value="${x}">`).join("");'), [])

    def test_the_reader_and_html_pages_count_too(self):
        self.assertEqual(finds("reader/ui/r.js", '`<select class="field">`'), [("reader/ui/r.js", 1)])
        self.assertEqual(finds("app/ui/index.html", "<body>\n<select id=a></select>"), [("app/ui/index.html", 2)])

    def test_showtime_script_writes_the_menus_choices(self):
        text = 'return `<optgroup label="${g}">`; const o = `<option value="1">`; if (n.tagName === "OPTION") {}'
        for rel in ("ui/showtime/showtime.js", "app/ui/showtime.js", "reader/ui/showtime.js"):
            self.assertEqual(finds(rel, text), [])


class Scripts(unittest.TestCase):
    def test_making_one(self):
        self.assertEqual(finds(SCREEN, 'document.createElement("select");\nsel.add(new Option("A", "a"));'), [(SCREEN, 1), (SCREEN, 2)])

    def test_asking_for_one(self):
        self.assertEqual(finds(SCREEN, "if (el instanceof HTMLSelectElement) {}"), [(SCREEN, 1)])

    def test_reading_its_tag_name(self):
        self.assertEqual(finds(SCREEN, 'el.tagName === "SELECT"\n/^(INPUT|SELECT|TEXTAREA)$/.test(t)\nel.localName == "select"'),
                         [(SCREEN, 1), (SCREEN, 2), (SCREEN, 3)])

    def test_a_query_in_a_string_is_no_tag(self):
        self.assertEqual(finds("reader/ui/r.js", 'api("sql", { q: "SELECT name FROM people" });'), [])

    def test_a_selector_naming_select(self):
        text = '\n'.join([
            'el.closest("input, select, textarea")',
            'box.querySelectorAll(".gd-form select")',
            '$("select.field")',
            'const SKIP = "a,button,input,select,code";',
            'const ROW = "tr > select[data-k]";',
        ])
        self.assertEqual(finds(SCREEN, text), [(SCREEN, n) for n in range(1, 6)])

    def test_words_and_names_that_are_no_selector(self):
        text = '\n'.join([
            'const hint = "Pick one to select";',
            'if (act === "select") pick(row);',
            'el.closest(".select-row, #select, [data-act=select]")',
            'const t = "Select a player, then compare";',
            'el.closest("input, st-menu, textarea")',
        ])
        self.assertEqual(finds(SCREEN, text), [])

    def test_a_menu_made_by_hand(self):
        self.assertEqual(finds(SCREEN, 'return `<st-menu data-act="x">${o}</st-menu>`;\ndocument.createElement("st-menu");'), [(SCREEN, 1), (SCREEN, 2)])

    def test_showtime_and_its_examples_may_write_the_tag(self):
        self.assertEqual(finds("ui/showtime/examples/Menu.html", "<st-menu><option>One</option></st-menu>"), [("ui/showtime/examples/Menu.html", 1)])
        self.assertEqual(finds("ui/showtime/examples/Menu.html", '<p>stMenu builds <code>st-menu</code>; <st-menu id="x"></st-menu></p>'), [])


class Styles(unittest.TestCase):
    def test_a_rule_for_the_tag(self):
        css = ".a { color: red; }\nselect.field { padding: 0; }\n.gd-form select,\n.x { height: 2px; }\n.y:not(select) {}"
        self.assertEqual(finds("app/ui/a.css", css), [("app/ui/a.css", 2), ("app/ui/a.css", 3), ("app/ui/a.css", 5)])

    def test_names_that_only_look_like_it(self):
        css = "/* the old select rules went */\n.tr-sel, .select-row, #select, [data-k=select] { user-select: none; }\n::selection { color: red; }\n@media (max-width: 600px) { .ssel { width: 1px; } }"
        self.assertEqual(finds("app/ui/a.css", css), [])

    def test_a_comment_may_name_the_menu(self):
        self.assertEqual(finds("app/ui/a.css", "/* The menu (<st-menu>, built by stMenu()) */\nst-menu.small { height: 26px; }"), [])

    def test_a_style_sheet_in_a_page_or_a_script(self):
        self.assertEqual(finds("ui/showtime/examples/A.html", "<style>\nbody{margin:0}\nselect{height:3px}\n</style>"), [("ui/showtime/examples/A.html", 3)])
        self.assertEqual(finds(SCREEN, "const s = `<style>\n.x select { color: red; }</style>`;"), [(SCREEN, 2)])


class Copies(unittest.TestCase):
    SCRIPT = "customElements.define('st-menu', StMenu);\n"
    STYLES = '@import url("https://fonts.example/archivo");\n:root{--fg:#fff}\nst-menu{height:32px}\n'

    def test_the_same_files_pass(self):
        root = tree({
            "ui/showtime/showtime.js": self.SCRIPT, "app/ui/showtime.js": self.SCRIPT, "reader/ui/showtime.js": self.SCRIPT,
            "ui/showtime/showtime.css": self.STYLES, "app/ui/showtime.css": ":root{--fg:#fff}\nst-menu{height:32px}\n",
        })
        self.assertEqual(no_select.check_copies(root), [])

    def test_a_copy_that_differs_or_is_missing(self):
        root = tree({
            "ui/showtime/showtime.js": self.SCRIPT, "app/ui/showtime.js": self.SCRIPT + "// mine\n",
            "reader/ui/reader.js": "",
            "ui/showtime/showtime.css": self.STYLES, "app/ui/showtime.css": ":root{--fg:#fff}\nst-menu{height:30px}\n",
        })
        self.assertEqual([(f, why.split(":")[0]) for f, _, why in no_select.check_copies(root)], [
            ("app/ui/showtime.js", "differs from ui/showtime/showtime.js"),
            ("reader/ui/showtime.js", "missing"),
            ("app/ui/showtime.css", "differs from ui/showtime/showtime.css (less its font @import)"),
        ])

    def test_the_whole_tree(self):
        root = tree({
            "ui/showtime/showtime.js": self.SCRIPT, "app/ui/showtime.js": self.SCRIPT,
            "app/ui/screens/a.js": 'const m = stMenu(\'data-act="x"\', [[1, "One"]], 1);',
            "app/ui/screens/b.js": "const s = `<select>`;",
            "app/ui/screens/notes.md": "The browser's <select> is gone.",
        })
        self.assertEqual([(f, line) for f, line, _ in no_select.check(root)], [("app/ui/screens/b.js", 1)])


if __name__ == "__main__":
    unittest.main(verbosity=1)
