#!/usr/bin/env python3
"""Every menu on the screens is Showtime's <st-menu> (sanity check seed 402, K1).

The browser's own dropdown, <select>, came onto the screens one screen at a
time, 162 of them, each dressed by its screen's own rules. So a menu looked and
worked differently from page to page, and a fix to one reached one page only.
Showtime now has one menu, <st-menu>, built by stMenu() in
ui/showtime/showtime.js (ui/showtime/README.md, "Menu"). This check fails on
every way back to the old one:

- a <select>, <optgroup> or <option> tag in a page or a script. An <option> on
  a line about a <datalist> is fine: those are names a text box suggests as
  you type, not a menu;
- a script that makes one or asks for one: createElement("select"),
  new Option(...), HTMLSelectElement and its kin, a "SELECT" tag name, or a
  selector that names the select tag;
- a style rule whose selector names the select tag;
- an <st-menu> written by hand outside Showtime, or made with createElement:
  every menu comes from stMenu(), so one helper decides its markup;
- a copy of Showtime's script or styles in the game or the World Reader that
  differs from ui/showtime.

Showtime's script (showtime.js and its copies) is the menu itself, so the tag
rules skip it. Docs (.md) may name <select> freely.

Run from anywhere in the repository: python3 .github/scripts/no_select.py
(`--root DIR` reads another tree; the tests use it). Exits 1 on a find.
"""

import argparse
import os
import re
import subprocess
import sys

FOLDERS = ["app/ui", "reader/ui", "ui/showtime"]
KINDS = (".css", ".js", ".html")

# Showtime's script, with the copies the game and the World Reader load.
SCRIPT = "ui/showtime/showtime.js"
SCRIPT_COPIES = ["app/ui/showtime.js", "reader/ui/showtime.js"]
# Showtime's styles and the game's copy: the same file less its first line,
# the web font @import (the game ships its own fonts).
STYLES = "ui/showtime/showtime.css"
STYLES_COPY = "app/ui/showtime.css"
MENU_FILES = {SCRIPT, *SCRIPT_COPIES}

HOW = "every menu is Showtime's: stMenu(attrs, items, value), ui/showtime/README.md \"Menu\""

TAG_SELECT = re.compile(r"</?select\b", re.I)
TAG_OPTGROUP = re.compile(r"</?optgroup\b", re.I)
TAG_OPTION = re.compile(r"</?option\b", re.I)
DATALIST = re.compile(r"datalist", re.I)
MAKE = re.compile(r"""createElement\(\s*['"`](?:select|option|optgroup)['"`]|\bnew\s+Option\s*\(""", re.I)
KIN = re.compile(r"\bHTML(?:Select|Option|OptGroup)Element\b|\bHTMLOptionsCollection\b")
# The tag's name as a script reads it: "SELECT", 'OPTION', or inside a
# regular expression such as /^(INPUT|SELECT)$/.
TAG_NAME = re.compile(r"""['"`](?:SELECT|OPTION|OPTGROUP)['"`]|(?<=[(|])(?:SELECT|OPTION|OPTGROUP)(?=[|)])""")
LOWER_NAME = re.compile(
    r"""(?:localName|nodeName|tagName)(?:\.toLowerCase\(\))?\s*[!=]==?\s*['"`](?:select|option|optgroup)['"`]"""
    r"""|['"`](?:select|option|optgroup)['"`]\s*[!=]==?\s*\w+\.(?:localName|nodeName|tagName)""",
    re.I,
)
HAND_MENU = re.compile(r"""</?st-menu\b|createElement\(\s*['"`]st-menu['"`]""", re.I)

# A string on one line of a script: "...", '...' or `...`.
QUOTED = r"""(?:"((?:[^"\\\n]|\\.)*)"|'((?:[^'\\\n]|\\.)*)'|`((?:[^`\\\n]|\\.)*)`)"""
STRING = re.compile(QUOTED)
# A selector handed straight to the page's selector calls.
SELECTOR_CALL = re.compile(r"(?:querySelector(?:All)?|closest|matches|\$\$?|qsa?)\(\s*" + QUOTED)
# The select tag in a selector: not a class, an id or part of a longer name.
SELECT_TAG = re.compile(r"(?<![\w#.-])select(?![\w-])", re.I)
# One compound selector: a tag (or *), then classes, ids, attributes, pseudos.
COMPOUND = re.compile(r"^(?:[a-z][a-z0-9-]*|\*)?(?:[.#][\w-]+|\[[^\]]*\]|::?[\w-]+(?:\([^)]*\))?)*$")
TAG_WORD = re.compile(r"^[a-z][a-z0-9-]*")
# The tags a selector may name beside select. A word that is no tag reads as
# prose ("Pick one to select"), not as a selector.
TAGS = {
    "a", "abbr", "article", "aside", "b", "body", "button", "dd", "details", "dialog", "div", "dl", "dt",
    "em", "fieldset", "figure", "footer", "form", "h1", "h2", "h3", "h4", "header", "html", "i", "img",
    "input", "label", "legend", "li", "main", "nav", "ol", "p", "section", "small", "span", "strong",
    "summary", "svg", "table", "tbody", "td", "textarea", "tfoot", "th", "thead", "tr", "ul",
}
CSS_COMMENT = re.compile(r"/\*.*?\*/", re.S)
STYLE_BLOCK = re.compile(r"<style\b[^>]*>(.*?)</style>", re.S | re.I)


def files_of(root):
    """The screens' files, tracked or new (every file when the tree isn't a repository)."""
    try:
        out = subprocess.run(
            ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard", "--", *FOLDERS],
            cwd=root, capture_output=True, check=True, text=True,
        ).stdout
        found = sorted({f for f in out.split("\0") if f and os.path.isfile(os.path.join(root, f))})
    except (OSError, subprocess.CalledProcessError):
        found = []
    if not found:
        for folder in FOLDERS:
            for dirpath, _, names in os.walk(os.path.join(root, folder)):
                for name in names:
                    found.append(os.path.relpath(os.path.join(dirpath, name), root).replace(os.sep, "/"))
        found.sort()
    # Third-party code kept as published (app/ui/vendor/: the Rive runtime) is not ours to restyle.
    return [f for f in found if f.endswith(KINDS) and "/vendor/" not in f]


def read(root, rel):
    with open(os.path.join(root, rel), encoding="utf-8", errors="replace") as f:
        return f.read()


def blank(text, pattern):
    """A pattern's matches blanked, line breaks kept, so lines still count."""
    return pattern.sub(lambda m: re.sub(r"[^\n]", " ", m.group(0)), text)


def css_rules(css):
    """Each rule's selector (or at-rule prelude) with the line it starts on."""
    css = blank(css, CSS_COMMENT)
    start = 0
    for i, ch in enumerate(css):
        if ch in "{};":
            if ch == "{":
                prelude = css[start:i]
                lead = len(prelude) - len(prelude.lstrip())
                yield prelude.strip(), css.count("\n", 0, start + lead) + 1
            start = i + 1


def selector_names_select(sel):
    sel = re.sub(r"\[[^\]]*\]", "", sel)
    sel = re.sub(r"""(['"]).*?\1""", "", sel)
    return bool(SELECT_TAG.search(sel))


def string_names_select(text):
    """A string that reads as a selector list with the select tag in it:
    "input, select, textarea", ".gd-form select", "select.field". The word
    alone is an action's name as often as a selector, so it counts only
    beside more selector."""
    items = [i.strip() for i in text.split(",")]
    for item in items:
        tokens = [t for t in re.split(r"\s*[>+~]\s*|\s+", item) if t]
        if not tokens or not any(selector_names_select(t) for t in tokens):
            continue
        if not all(COMPOUND.match(t) for t in tokens):
            continue
        words = [m.group(0) for m in (TAG_WORD.match(t) for t in tokens) if m]
        if any(w not in TAGS and w != "select" for w in words):
            continue
        if len(items) == 1 and tokens == ["select"]:
            continue
        return True
    return False


def check_css(rel, css, offset=0):
    finds = []
    for sel, line in css_rules(css):
        if sel.startswith("@") or not sel:
            continue
        if selector_names_select(sel):
            finds.append((rel, line + offset, f"a style rule for the select tag: {sel[:80]}"))
    return finds


def check_file(rel, text):
    finds = []
    menu_file = rel in MENU_FILES
    in_showtime = rel.startswith("ui/showtime/")
    if rel.endswith(".css"):
        finds += check_css(rel, text)
    if rel.endswith(".html"):
        for m in STYLE_BLOCK.finditer(text):
            finds += check_css(rel, m.group(1), text.count("\n", 0, m.start(1)))
    if rel.endswith(".js"):
        # A style sheet a script writes (`<style>...</style>` in a template).
        for m in STYLE_BLOCK.finditer(text):
            finds += check_css(rel, m.group(1), text.count("\n", 0, m.start(1)))
    if menu_file:
        return finds
    for n, line in enumerate(text.splitlines(), 1):
        def find(why):
            finds.append((rel, n, why))
        if TAG_SELECT.search(line):
            find("a <select> tag")
        if TAG_OPTGROUP.search(line):
            find("an <optgroup> tag")
        if TAG_OPTION.search(line) and not DATALIST.search(line):
            find("an <option> outside a <datalist>")
        if MAKE.search(line):
            find("a script that makes a select or its options")
        if KIN.search(line):
            find("a script that asks for a select (HTMLSelectElement and its kin)")
        if TAG_NAME.search(line) or LOWER_NAME.search(line):
            find("a script that reads the select tag's name")
        if not in_showtime and not rel.endswith(".css") and HAND_MENU.search(line):
            find("an <st-menu> made by hand: build it with stMenu()")
        if rel.endswith((".js", ".html")):
            called = False
            for m in SELECTOR_CALL.finditer(line):
                sel = next(g for g in m.groups() if g is not None)
                if selector_names_select(sel):
                    find(f"a selector with the select tag: {sel[:80]}")
                    called = True
            if not called:
                for m in STRING.finditer(line):
                    text = next(g for g in m.groups() if g is not None)
                    if string_names_select(text):
                        find(f"a selector with the select tag: {text[:80]}")
                        break
    return finds


def check_copies(root):
    """Showtime's script and styles are the same file wherever a page loads them."""
    finds = []
    script = os.path.join(root, SCRIPT)
    if not os.path.isfile(script):
        return [(SCRIPT, 1, "Showtime's script is missing")]
    source = read(root, SCRIPT)
    for copy in SCRIPT_COPIES:
        folder = os.path.dirname(copy)
        if not os.path.isdir(os.path.join(root, folder)):
            continue
        if not os.path.isfile(os.path.join(root, copy)):
            finds.append((copy, 1, f"missing: copy {SCRIPT} here"))
        elif read(root, copy) != source:
            finds.append((copy, 1, f"differs from {SCRIPT}: copy it again"))
    if os.path.isfile(os.path.join(root, STYLES)) and os.path.isfile(os.path.join(root, STYLES_COPY)):
        lines = read(root, STYLES).splitlines(keepends=True)
        want = "".join(lines[1:]) if lines and lines[0].lstrip().startswith("@import") else "".join(lines)
        if read(root, STYLES_COPY) != want:
            finds.append((STYLES_COPY, 1, f"differs from {STYLES} (less its font @import): copy it again"))
    return finds


def check(root):
    finds = check_copies(root)
    for rel in files_of(root):
        finds += check_file(rel, read(root, rel))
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
    print("No browser dropdowns: every menu is Showtime's.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
