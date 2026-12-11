#!/usr/bin/env python3
"""Tests for one_owner.py: run with python3 .github/scripts/test_one_owner.py"""

import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import one_owner  # noqa: E402

OWNERS = {
    "showtime.css": [],
    "app.css": ["side", "side-"],
    "screens/core.css": ["hs", "hs-"],
    "screens/gameday.css": ["gd-", "gp-"],
    "screens/ground.css": ["grd", "grd-"],
    "screens/hero.css": ["hr", "hr-"],
}


def finds(files, owners=OWNERS):
    """The check's finds on a tree of style files, as (file, line, first word of why)."""
    base = {rel: "" for rel in OWNERS}
    base.update(files)
    with tempfile.TemporaryDirectory() as root:
        for rel, text in base.items():
            path = os.path.join(root, "app", "ui", rel)
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "w", encoding="utf-8") as f:
                f.write(text)
        return [(rel[len("app/ui/"):], line, why.split(" ")[0]) for rel, line, why in one_owner.check(root, owners)]


class Owners(unittest.TestCase):
    def test_the_real_table_is_whole(self):
        # every file once, every claim once
        _, twice = one_owner.owner_map(one_owner.OWNERS)
        self.assertEqual(twice, [])

    def test_a_prefix_claimed_twice(self):
        owners = dict(OWNERS, **{"screens/trends.css": ["gd-"]})
        self.assertEqual(finds({"screens/trends.css": ""}, owners), [("screens/trends.css", 0, "claims")])

    def test_a_file_not_in_the_table(self):
        self.assertEqual(finds({"screens/new.css": ".nw-a { color: red; }"}), [("screens/new.css", 0, "isn't")])

    def test_a_file_the_table_names_that_is_gone(self):
        owners = dict(OWNERS, **{"screens/old.css": ["old-"]})
        self.assertEqual(finds({}, owners), [("screens/old.css", 0, "is")])

    def test_a_root_word_and_a_prefix(self):
        owner, _ = one_owner.owner_map({"app/ui/a.css": ["grd", "grd-"], "app/ui/b.css": ["gd-"]})
        self.assertEqual(one_owner.owner_of("grd", owner), "app/ui/a.css")
        self.assertEqual(one_owner.owner_of("grd-room", owner), "app/ui/a.css")
        self.assertEqual(one_owner.owner_of("gd-room", owner), "app/ui/b.css")
        self.assertIsNone(one_owner.owner_of("gd", owner))
        self.assertIsNone(one_owner.owner_of("muted", owner))


class Rules(unittest.TestCase):
    def test_own_parts_are_fine(self):
        css = ".grd-room { padding: 0; }\n.grd .grd-note.dim { color: red; }\n.grd-chip:hover > i { opacity: 1; }"
        self.assertEqual(finds({"screens/ground.css": css}), [])

    def test_the_old_clash_another_screens_part(self):
        # Ground styling game day's room: the clash this check stops
        self.assertEqual(finds({"screens/ground.css": ".gd-room { padding: 20px; }"}), [("screens/ground.css", 1, "styles")])
        self.assertEqual(finds({"screens/hero.css": "\n\n.hs .gp-line b { color: red; }"}), [("screens/hero.css", 3, "styles")])

    def test_another_screens_part_as_the_place_is_fine(self):
        # game day's file styles its own form inside Ground's panel
        css = ".grd-panel .gd-form { gap: 4px; }\n.grd .gd-form > .st-switch { margin: 0; }"
        self.assertEqual(finds({"screens/gameday.css": css}), [])

    def test_a_variant_with_an_own_class_is_fine(self):
        # hero's root on core's .hs, game day's chip on Ground's chip
        self.assertEqual(finds({"screens/hero.css": ".hs.hr { padding: 0; }"}), [])
        self.assertEqual(finds({"screens/gameday.css": ".grd-chip.gd-amb { color: red; }"}), [])

    def test_inside_not_and_has_is_the_place(self):
        css = ".gd-row:not(.grd-chip) { color: red; }\n.gd-row:has(.hr-bar) { gap: 0; }"
        self.assertEqual(finds({"screens/gameday.css": css}), [])
        self.assertEqual(finds({"screens/gameday.css": ":is(.hr-bar, .gd-row) { gap: 0; }"}), [("screens/gameday.css", 1, "styles")])

    def test_a_class_nobody_owns(self):
        self.assertEqual(finds({"screens/gameday.css": ".gd-a .xy-b { color: red; }"}), [("screens/gameday.css", 1, "the")])

    def test_showtime_and_shared_parts_are_everyones(self):
        css = ".gd-hero .st-label { color: red; }\n.gd-hero .hs-stat { margin: 0; }\n.gd-hero .side-nav { gap: 0; }"
        self.assertEqual(finds({"screens/gameday.css": css}), [])

    def test_a_screens_bare_word_reaches_every_screen(self):
        css = ".muted { color: grey; }\n.st-pill.good { color: green; }\n[data-x] { cursor: help; }"
        self.assertEqual(finds({"screens/gameday.css": css}), [("screens/gameday.css", 1, "styles"), ("screens/gameday.css", 2, "styles"), ("screens/gameday.css", 3, "styles")])

    def test_a_bare_word_under_an_own_part_is_fine(self):
        css = ".gd-hero .muted { color: grey; }\n.gd-hero .st-pill.good { color: green; }"
        self.assertEqual(finds({"screens/gameday.css": css}), [])

    def test_every_screen_said_above_it(self):
        css = "/* every screen: muted words */\n.muted { color: grey; }\n.up { color: green; }\n\n.down { color: red; }"
        self.assertEqual(finds({"screens/gameday.css": css}), [("screens/gameday.css", 5, "styles")])

    def test_shared_files_style_bare_words(self):
        css = ".muted { color: grey; }\nkbd { font-size: 10px; }"
        self.assertEqual(finds({"screens/core.css": css, "app.css": css}), [])

    def test_a_screens_root_sets_only_its_own_custom_properties(self):
        self.assertEqual(finds({"screens/ground.css": ":root { --grd-w: 380px; }"}), [])
        self.assertEqual(finds({"screens/ground.css": ":root { --w: 380px; }"}), [("screens/ground.css", 1, "styles")])

    def test_at_rules_comments_and_keyframes(self):
        css = "/* .gd-room in a comment */\n@media (max-width: 900px) {\n  .grd-room { padding: 0; }\n  .gd-room { padding: 0; }\n}\n@keyframes grd-pulse { from { opacity: 0; } 50% { opacity: .5; } to { opacity: 1; } }"
        self.assertEqual(finds({"screens/ground.css": css}), [("screens/ground.css", 4, "styles")])

    def test_ids_have_owners_too(self):
        self.assertEqual(finds({"screens/ground.css": "#gd-clock { color: red; }"}), [("screens/ground.css", 1, "styles")])
        self.assertEqual(finds({"screens/gameday.css": ".grd-stat #gd-clock.out { color: red; }"}), [])


class TheTree(unittest.TestCase):
    def test_the_screens_pass(self):
        root = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
        self.assertEqual(one_owner.check(root), [])


if __name__ == "__main__":
    unittest.main()
