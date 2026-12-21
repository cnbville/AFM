#!/usr/bin/env python3
"""Tests for one_number_text.py: run with python3 .github/scripts/test_one_number_text.py"""

import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import one_number_text  # noqa: E402


def finds(text, rel="crates/afm-engine/src/world/a.rs"):
    return [line for _, line, _ in one_number_text.check_file(rel, text)]


class Copies(unittest.TestCase):
    def test_money_by_hand(self):
        self.assertEqual(
            finds('format!("${:.2}M", d / 1e6)\nformat!("{s}${x:.0}")\nformat!("${}", n)\nlet a = "$".to_string() + &n;'),
            [1, 2, 3, 4],
        )

    def test_sizes_by_hand(self):
        self.assertEqual(finds('format!("{:.1}M", f)\nformat!("{} million followers", n)\nformat!("{k}K")'), [1, 2, 3])

    def test_thousands_by_hand(self):
        self.assertEqual(finds('if k > 0 && (s.len() - k).is_multiple_of(3) {\nformat!("{},{:03}", n / 1000, n % 1000)'), [1, 2])

    def test_the_helper_and_plain_text_pass(self):
        self.assertEqual(
            finds('format!("He\'d come for {} a year.", numbers::money_said(s))\nformat!("{} sacks in {} games", a, b)\n// "${:.1}M" in a comment'),
            [],
        )

    def test_test_modules_are_left_alone(self):
        text = 'fn a() {}\n#[cfg(test)]\nmod tests {\n    fn b() { assert_eq!(x, format!("${}", 1)); }\n}\nfn c() { format!("${}", 2); }\n'
        self.assertEqual(finds(text), [6])

    def test_tree(self):
        root = tempfile.mkdtemp()
        for rel, text in {
            "crates/afm-engine/src/numbers.rs": 'format!("${body}")',
            "crates/afm-engine/src/world/x.rs": 'format!("${:.1}M", v)',
            "crates/afm-engine/src/world/x_tests.rs": 'format!("${:.1}M", v)',
            "crates/afm-game/src/live_talk/checks/cost.rs": 'format!("${:.4}", c)',
            "crates/afm-game/src/bin/tool.rs": 'format!("{} B", n)',
        }.items():
            path = os.path.join(root, rel)
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "w", encoding="utf-8") as f:
                f.write(text)
        self.assertEqual([(r, n) for r, n, _ in one_number_text.check(root)], [("crates/afm-engine/src/world/x.rs", 1)])


if __name__ == "__main__":
    unittest.main()
