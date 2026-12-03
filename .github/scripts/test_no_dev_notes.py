#!/usr/bin/env python3
"""Tests for no_dev_notes.py: run with python3 .github/scripts/test_no_dev_notes.py"""

import os
import sys
import tempfile
import unittest

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import no_dev_notes  # noqa: E402


def tree(files):
    """A folder that isn't a repository, so every file in it counts."""
    root = tempfile.mkdtemp()
    for rel, text in files.items():
        path = os.path.join(root, rel)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8") as f:
            f.write(text)
    return root


SCREEN = "app/ui/screens/a.js"
RUST = "crates/afm-game/src/a.rs"


def screen(text, rel=SCREEN):
    return [line for _, line, _ in no_dev_notes.check_screen(rel, text)]


def rust(text, rel=RUST):
    return [line for _, line, _ in no_dev_notes.check_rust(rel, text)]


class Screens(unittest.TestCase):
    def test_the_setup_note_that_reached_a_player(self):
        text = 'const a = 1;\nreturn `<p class="sub">Starting values proposed, not confirmed.</p>`;'
        self.assertEqual(screen(text), [2])

    def test_every_mark_in_any_case(self):
        text = '"Not Confirmed"\n"Claude\'s pick"\n"Claude’s pick"\n`cain\'s to change`\n"not\n'
        self.assertEqual(screen(text), [1, 2, 3, 4])

    def test_a_comment_may_carry_the_marks(self):
        text = "// Sizes proposed, not confirmed.\n/* Claude's pick,\n   Cain's to change. */\nconst x = 2; // not confirmed\n"
        self.assertEqual(screen(text), [])

    def test_a_string_after_a_comment_still_counts(self):
        self.assertEqual(screen('/* a */ const s = "not confirmed";'), [1])

    def test_a_slash_in_a_string_or_a_division_is_no_comment(self):
        text = 'const u = "https://x.org/a"; const s = "not confirmed";\nconst h = w / 2; const t = "not confirmed";'
        self.assertEqual(screen(text), [1, 2])

    def test_a_regular_expression_is_no_string(self):
        text = "const re = /it's \"/g; const s = 'not confirmed';\nif (/[/\"]/.test(x)) y = \"not confirmed\";"
        self.assertEqual(screen(text), [1, 2])

    def test_a_template_and_the_code_inside_it(self):
        text = "const a = `${b ? \"x\" : `y ${c}`} and not confirmed`;\nconst d = `${ {k: 1}.k } ok`; const e = 'not confirmed';"
        self.assertEqual(screen(text), [1, 2])

    def test_a_shader_or_style_sheet_in_a_template_keeps_its_comments(self):
        text = "const fs = `\n  // the light, not confirmed\n  float a = 1.0; /* not confirmed */\n  gl_FragColor = vec4(a);\n`;"
        self.assertEqual(screen(text), [])

    def test_a_file_pattern_in_a_template_is_no_comment(self):
        text = '`<input type="file" accept="image/*">\n<p>Starting values proposed, not confirmed.</p>`'
        self.assertEqual(screen(text), [2])

    def test_a_link_in_a_template_is_no_comment(self):
        self.assertEqual(screen("`<a href=\"https://x.org\">not confirmed</a>`"), [1])

    def test_a_page_and_its_script_and_styles(self):
        page = "<!-- not confirmed -->\n<p>Not confirmed</p>\n<script>\n// not confirmed\nconst a = 'not confirmed';\n</script>\n<style>/* not confirmed */ .a{}</style>"
        self.assertEqual(screen(page, "app/ui/index.html"), [2, 5])

    def test_a_style_file(self):
        css = "/* proposed, not confirmed */\n.a::after { content: \"not confirmed\"; }"
        self.assertEqual(screen(css, "app/ui/a.css"), [2])


class Rust(unittest.TestCase):
    def test_a_string_the_game_can_show(self):
        text = 'fn a() -> String {\n    let x = 1;\n    format!("Sizes proposed, not confirmed ({x})")\n}'
        self.assertEqual(rust(text), [3])

    def test_comments_and_doc_comments_may_carry_the_marks(self):
        text = "/// Proposed, not confirmed.\n//! Claude's pick.\n// Cain's to change.\n/* not confirmed /* nested */ still a comment */\nfn a() {}\n"
        self.assertEqual(rust(text), [])

    def test_raw_and_byte_strings(self):
        text = 'let a = r#"say "not confirmed""#;\nlet b = b"not confirmed";\nlet c = br"not confirmed";'
        self.assertEqual(rust(text), [1, 2, 3])

    def test_a_string_across_lines_names_the_marks_line(self):
        text = 'let a = "first line\\n\\\n    second, not confirmed";'
        self.assertEqual(rust(text), [2])

    def test_chars_and_lifetimes_are_no_strings(self):
        text = "fn a<'b>(x: &'b str) -> char { let q = '\"'; let e = '\\''; 'x' }\nconst S: &str = \"not confirmed\";"
        self.assertEqual(rust(text), [2])

    def test_a_quote_in_a_comment_starts_no_string(self):
        text = '// a "quote\nlet a = 1; // and "not confirmed\nlet b = "ok";'
        self.assertEqual(rust(text), [])

    def test_a_name_ending_in_r_or_b_starts_no_raw_string(self):
        self.assertEqual(rust('let r = 1; let ab = r; let s = "ok"; let t = "not confirmed";'), [1])


class Tree(unittest.TestCase):
    def test_what_is_read_and_what_is_left_out(self):
        note = '"Proposed, not confirmed."'
        root = tree({
            "app/ui/screens/a.js": f"const a = {note};\n",
            "app/ui/screens/b.js": "// Proposed, not confirmed.\n",
            "app/ui/notes.md": "Proposed, not confirmed.",
            "crates/afm-game/src/a.rs": f"const A: &str = {note};\n",
            "crates/afm-engine/src/world/b.rs": f"fn b() {{\n    let _ = {note};\n}}\n",
            "crates/afm-engine/src/tests/c.rs": f"const C: &str = {note};\n",
            "crates/afm-game/tests/d.rs": f"const D: &str = {note};\n",
            "crates/afm-engine/src/world/e_tests.rs": f"const E: &str = {note};\n",
            "crates/afm-reader/src/f.rs": f"const F: &str = {note};\n",
            "reader/ui/g.js": f"const g = {note};\n",
        })
        self.assertEqual([(f, line) for f, line, _ in no_dev_notes.check(root)], [
            ("app/ui/screens/a.js", 1),
            ("crates/afm-engine/src/world/b.rs", 2),
            ("crates/afm-game/src/a.rs", 1),
        ])


if __name__ == "__main__":
    unittest.main(verbosity=1)
