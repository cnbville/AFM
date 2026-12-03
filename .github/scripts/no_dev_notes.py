#!/usr/bin/env python3
"""The game's screens carry no notes meant for us (sanity check seed 402, H2).

Our docs mark a value nobody has agreed yet as "proposed, not confirmed", and
the code's comments say it too. Twice that mark reached a player: the roads
step of a new career read "Starting values proposed, not confirmed." under
the reputation scale, beside a note on what the totals were before a change
("Totals were 174 to 239 when the road was one pool"). A comment is the
place for such a note; what a player reads is not. This check fails when one
of our marks is in text the game can show:

- the game's screens (app/ui): a script, a page or a style file, anywhere
  but a comment;
- the game's Rust (crates/afm-game/src and crates/afm-engine/src): any string
  literal, since those write the screens' words, the mail and the talks.
  Comments and doc comments may carry the marks. Test files are left out.

The World Reader (reader/ui, crates/afm-reader) is a tool for measuring the
world and shows which knobs are agreed on purpose, so it isn't read.

The marks: "not confirmed" (so "proposed, not confirmed" too), "Claude's pick"
and "Cain's to change", in any case.

Run from anywhere in the repository: python3 .github/scripts/no_dev_notes.py
(`--root DIR` reads another tree; the tests use it). Exits 1 on a find.
"""

import argparse
import os
import re
import subprocess
import sys

SCREENS = ["app/ui"]
SCREEN_KINDS = (".js", ".html", ".css")
RUST = ["crates/afm-game/src", "crates/afm-engine/src"]

MARKS = re.compile(r"not\s+confirmed|claude['’]s\s+pick|cain['’]s\s+to\s+change", re.I)

HOW = "a note meant for us belongs in a comment or the docs, never in what a player reads"

# A style sheet's or a shader's block comment inside a template literal.
STYLE_COMMENT = re.compile(r"/\*\s")

# A keyword after which a slash starts a regular expression, not a division.
REGEX_AFTER_WORD = {"return", "typeof", "case", "in", "of", "new", "delete", "void", "throw", "else", "do", "await", "yield"}


def files_of(root, folders, kinds):
    """The folders' files of these kinds, tracked or new (every file when the tree isn't a repository)."""
    try:
        out = subprocess.run(
            ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", *folders],
            cwd=root, capture_output=True, check=True, text=True,
        ).stdout
        found = sorted({f for f in out.split("\0") if f and os.path.isfile(os.path.join(root, f))})
    except (OSError, subprocess.CalledProcessError):
        found = []
    if not found:
        for folder in folders:
            for dirpath, _, names in os.walk(os.path.join(root, folder)):
                for name in names:
                    found.append(os.path.relpath(os.path.join(dirpath, name), root).replace(os.sep, "/"))
        found.sort()
    return [f for f in found if f.endswith(kinds)]


def read(root, rel):
    with open(os.path.join(root, rel), encoding="utf-8", errors="replace") as f:
        return f.read()


def js_shown(text):
    """A script with its comments blanked (line breaks kept, so lines still
    count): what is left is code, strings and template text."""
    out = list(text)
    i, n = 0, len(text)
    # Open template literals, each with the depth of braces of the `${`
    # code inside it.
    templates = []
    prev = ""  # the last significant character or word in code

    def blank(a, b):
        for k in range(a, b):
            if out[k] != "\n":
                out[k] = " "

    while i < n:
        c = text[i]
        if templates and templates[-1] is None:
            # Inside a template literal's text. A shader or a style sheet
            # written in one keeps its own comments: a `//` that starts its
            # line and a `/* */`.
            if c == "\\":
                i += 2
                continue
            if c == "/" and text.startswith("//", i) and not text[text.rfind("\n", 0, i) + 1:i].strip():
                end = text.find("\n", i)
                end = n if end < 0 else end
                blank(i, end)
                i = end
                continue
            # "/* " with space round it: not a path ("image/*") or a URL.
            if c == "/" and STYLE_COMMENT.match(text, i) and (i == 0 or text[i - 1] in " \t\n;{}"):
                end = text.find("*/", i + 2)
                tick = text.find("`", i)
                if end >= 0 and (tick < 0 or end < tick):
                    blank(i, end + 2)
                    i = end + 2
                    continue
            if c == "`":
                templates.pop()
                prev = "`"
                i += 1
                continue
            if c == "$" and text.startswith("${", i):
                templates[-1] = 0
                prev = "{"
                i += 2
                continue
            i += 1
            continue
        if c == "/" and text.startswith("//", i):
            end = text.find("\n", i)
            end = n if end < 0 else end
            blank(i, end)
            i = end
            continue
        if c == "/" and text.startswith("/*", i):
            end = text.find("*/", i + 2)
            end = n if end < 0 else end + 2
            blank(i, end)
            i = end
            continue
        if c == "/" and (prev == "" or prev in "(,=:[!&|?{};+-*%<>~^" or prev in REGEX_AFTER_WORD):
            # A regular expression: to its closing slash, past a class.
            j, klass = i + 1, False
            while j < n and text[j] != "\n":
                if text[j] == "\\":
                    j += 2
                    continue
                if text[j] == "[":
                    klass = True
                elif text[j] == "]":
                    klass = False
                elif text[j] == "/" and not klass:
                    break
                j += 1
            i = j + 1
            prev = "/"
            continue
        if c in "'\"":
            j = i + 1
            while j < n and text[j] != c and text[j] != "\n":
                j += 2 if text[j] == "\\" else 1
            i = j + 1
            prev = c
            continue
        if c == "`":
            templates.append(None)
            i += 1
            continue
        if templates and c == "{":
            templates[-1] += 1
        elif templates and c == "}":
            if templates[-1] == 0:
                templates[-1] = None
                i += 1
                continue
            templates[-1] -= 1
        if c.isalnum() or c in "_$":
            j = i
            while j < n and (text[j].isalnum() or text[j] in "_$"):
                j += 1
            prev = text[i:j]
            i = j
            continue
        if not c.isspace():
            prev = c
        i += 1
    return "".join(out)


def css_shown(text):
    """A style file with its comments blanked."""
    return re.sub(r"/\*.*?\*/", lambda m: re.sub(r"[^\n]", " ", m.group(0)), text, flags=re.S)


def html_shown(text):
    """A page with its comments blanked, and its scripts' and styles' too."""
    text = re.sub(r"<!--.*?-->", lambda m: re.sub(r"[^\n]", " ", m.group(0)), text, flags=re.S)
    text = re.sub(r"(<script\b[^>]*>)(.*?)(</script>)", lambda m: m.group(1) + js_shown(m.group(2)) + m.group(3), text, flags=re.S | re.I)
    return re.sub(r"(<style\b[^>]*>)(.*?)(</style>)", lambda m: m.group(1) + css_shown(m.group(2)) + m.group(3), text, flags=re.S | re.I)


def rust_strings(text):
    """Each string literal in Rust source with the line it starts on: plain,
    byte and raw strings; comments, doc comments, char literals and
    lifetimes are skipped."""
    found = []
    i, n = 0, len(text)
    line = 1
    while i < n:
        c = text[i]
        if c == "\n":
            line += 1
            i += 1
            continue
        if text.startswith("//", i):
            end = text.find("\n", i)
            i = n if end < 0 else end
            continue
        if text.startswith("/*", i):
            depth, j = 1, i + 2
            while j < n and depth:
                if text.startswith("/*", j):
                    depth, j = depth + 1, j + 2
                elif text.startswith("*/", j):
                    depth, j = depth - 1, j + 2
                else:
                    j += 1
            line += text.count("\n", i, j)
            i = j
            continue
        m = re.match(r"(?:b|c)?r(#*)\"", text[i:i + 300]) if c in "bcr" and (i == 0 or not (text[i - 1].isalnum() or text[i - 1] == "_")) else None
        if m:
            close = '"' + m.group(1)
            start = i + m.end()
            end = text.find(close, start)
            end = n if end < 0 else end
            found.append((line, text[start:end]))
            line += text.count("\n", i, end)
            i = end + len(close)
            continue
        if c == '"' or (c == "b" and text.startswith('b"', i) and (i == 0 or not (text[i - 1].isalnum() or text[i - 1] == "_"))):
            start = i + (2 if c == "b" else 1)
            j = start
            while j < n and text[j] != '"':
                j += 2 if text[j] == "\\" else 1
            found.append((line, text[start:j]))
            line += text.count("\n", i, j)
            i = j + 1
            continue
        if c == "'":
            # A char literal ('a', '"', '\n', '\u{1F600}') or a lifetime.
            if text.startswith("\\", i + 1):
                end = text.find("'", i + 2)
                i = n if end < 0 else end + 1
            elif i + 2 < n and text[i + 2] == "'":
                i += 3
            else:
                i += 1
            continue
        if c.isalnum() or c == "_":
            j = i
            while j < n and (text[j].isalnum() or text[j] == "_"):
                j += 1
            i = j
            continue
        i += 1
    return found


def check_screen(rel, text):
    shown = html_shown(text) if rel.endswith(".html") else css_shown(text) if rel.endswith(".css") else js_shown(text)
    finds = []
    for k, line in enumerate(shown.splitlines(), 1):
        m = MARKS.search(line)
        if m:
            finds.append((rel, k, f'"{m.group(0)}" where a player can read it'))
    return finds


def check_rust(rel, text):
    finds = []
    for line, s in rust_strings(text):
        m = MARKS.search(s)
        if m:
            finds.append((rel, line + s.count("\n", 0, m.start()), f'"{m.group(0)}" in a string the game can show'))
    return finds


def is_test(rel):
    parts = rel.split("/")
    return "tests" in parts or parts[-1] in ("tests.rs", "test.rs") or parts[-1].endswith("_tests.rs")


def check(root):
    finds = []
    for rel in files_of(root, SCREENS, SCREEN_KINDS):
        finds += check_screen(rel, read(root, rel))
    for rel in files_of(root, RUST, (".rs",)):
        if not is_test(rel):
            finds += check_rust(rel, read(root, rel))
    return finds


def main():
    ap = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ap.add_argument("--root", default=None, help="the tree to read (default: this repository)")
    args = ap.parse_args()
    root = args.root or os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
    finds = check(root)
    for rel, line, why in finds:
        print(f"{rel}:{line}: {why}")
    if finds:
        print(f"\n{len(finds)} find(s): {HOW}.", file=sys.stderr)
        return 1
    print("No notes meant for us on the screens.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
