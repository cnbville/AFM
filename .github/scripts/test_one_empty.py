#!/usr/bin/env python3
"""Tests for one_empty.py: run with python3 .github/scripts/test_one_empty.py"""

import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import one_empty  # noqa: E402


def finds(rel, text):
    return [(f, line) for f, line, _ in one_empty.check_file(rel, text)]


SCREEN = "app/ui/screens/a.js"
STYLES = "app/ui/screens/a.css"


class Lines(unittest.TestCase):
    def test_the_old_lines(self):
        text = 'a\nreturn `<div class="empty">Nothing.</div>`;\nreturn `<p class="gd-empty">None</p>`;\nreturn \'<span class="ver-none">x</span>\';'
        self.assertEqual(finds(SCREEN, text), [(SCREEN, 2), (SCREEN, 3), (SCREEN, 4)])

    def test_with_other_classes(self):
        self.assertEqual(finds(SCREEN, 'return `<div class="panel empty small">x</div>`;'), [(SCREEN, 1)])

    def test_the_part_is_fine(self):
        text = 'return stEmpty("", "No offers yet.", "The first one is remembered.", { label: "Open", screen: "x" });'
        self.assertEqual(finds(SCREEN, text), [])

    def test_the_table_row_and_the_slot_state_are_fine(self):
        text = 'return `<tr class="st-empty"><td>x</td></tr>`;\nreturn `<div class="tr-slot ${sel} empty">`;\nreturn `<div class="pl-row empty">`;'
        self.assertEqual(finds(SCREEN, text), [])

    def test_a_class_list_call_and_a_selector(self):
        text = 'el.classList.add("empty");\nview.querySelector(".gd-empty");\nview.querySelector(".tr-slot.empty");'
        self.assertEqual(finds(SCREEN, text), [(SCREEN, 1), (SCREEN, 2)])

    def test_a_failed_call_drawn_as_empty(self):
        one = 'try { x = await api("a"); } catch (e) { return stEmpty("", esc(e.message)); }'
        self.assertEqual(finds(SCREEN, one), [(SCREEN, 1)])
        many = 'try {\n  x = await api("a");\n} catch (e) {\n  title("A", "");\n  return `<div>${scEmpty("No file.")}</div>`;\n}'
        self.assertEqual(finds(SCREEN, many), [(SCREEN, 5)])
        self.assertEqual(finds(SCREEN, 'const x = await api("a").catch((e) => evEmpty(e.message));'), [(SCREEN, 1)])

    def test_a_failed_call_as_the_error_part_is_fine(self):
        text = 'try { x = await api("a"); } catch (e) { return panelFailed(e); }\nif (x.none) return stEmpty("", esc(x.none));\nconst y = await api("b").catch(() => null);\nif (!y) return stEmpty("", "Nothing yet.");'
        self.assertEqual(finds(SCREEN, text), [])
        known = 'try { x = await api("a"); } catch (e) {\n  // failed-as-empty: the call answers "not yet" as an error (GAPS.md).\n  return stEmpty("", "Not yet.");\n}'
        self.assertEqual(finds(SCREEN, known), [])

    def test_the_part_by_hand(self):
        self.assertEqual(finds(SCREEN, 'return `<div class="st-none"><b>x</b></div>`;'), [(SCREEN, 1)])
        for rel in ("ui/showtime/showtime.js", "app/ui/showtime.js", "reader/ui/showtime.js"):
            self.assertEqual(finds(rel, 'return `<div class="st-none"><b>x</b></div>`;'), [])


class Styles(unittest.TestCase):
    def test_a_rule_for_a_retired_class(self):
        self.assertEqual(finds(STYLES, ".gd-empty { color: red; }\n.dp .empty { padding: 4px; }"), [(STYLES, 1), (STYLES, 2)])
        self.assertEqual(finds(STYLES, ".tr-slot.empty { background: red; }\n.pl-row.empty .pl-name { color: red; }"), [])

    def test_colours_and_place_only(self):
        ok = ".dp .st-none { --st-none-fg2: var(--dp-dim); color: red; margin: auto; align-self: center; }"
        self.assertEqual(finds(STYLES, ok), [])
        self.assertEqual(finds(STYLES, ".dp .st-none { padding: 20px; }"), [(STYLES, 1)])
        self.assertEqual(finds(STYLES, ".dp .st-none b { font-size: 20px; }"), [(STYLES, 1)])

    def test_the_part_and_the_reader_draw_their_own(self):
        css = ".st-none { padding: 14px 4px; display: grid; }"
        for rel in ("ui/showtime/showtime.css", "app/ui/showtime.css", "reader/ui/reader.css"):
            self.assertEqual(finds(rel, css), [])

    def test_a_style_block_in_a_page(self):
        text = "<style>\n.empty { color: red; }\n</style>"
        self.assertEqual(finds("app/ui/index.html", text), [("app/ui/index.html", 2)])


if __name__ == "__main__":
    unittest.main()
