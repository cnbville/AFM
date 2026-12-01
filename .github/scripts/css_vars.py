#!/usr/bin/env python3
"""Every colour name the screens use must exist (sanity check seed 402, K6).

CSS says nothing when a var(--name) names a custom property nobody defines.
Without a fallback the property computes to `unset`: text takes its parent's
colour and a background goes clear, which is how the signs in "The stands"
came out white on white. With a fallback it quietly shows the fallback, a fixed
colour that never follows the light theme. So a var(--name) whose name nobody
defines is an error here, fallback or not.

Each page is read on its own: the game (app/ui, with its copy of Showtime in
app/ui/showtime.css), the World Reader (reader/ui) and Showtime with its
examples (ui/showtime). A name counts as defined when the page's own files set
it: a Showtime token (`:root` in showtime.css), a rule in a style file
(`--name: ...`), or a script that sets it on an element (`style="--name: ..."`
in a template, or `style.setProperty("--name", ...)`). A name set on a screen's
root (the Press Box `.sl` names, say) can be used by every screen whose root
carries that class.

Run from anywhere in the repository: python3 .github/scripts/css_vars.py
(`--root DIR` reads another tree; the tests use it). Exits 1 on a missing name.
"""

import argparse
import os
import re
import subprocess
import sys

# The pages, each with the folders its files come from.
PAGES = {
    "the game": ["app/ui"],
    "the World Reader": ["reader/ui"],
    "Showtime": ["ui/showtime"],
}
KINDS = (".css", ".js", ".html")

USE = re.compile(r"var\(\s*(--[A-Za-z0-9_-]+)")
# `--name:` in a rule, an inline style or a style object's key.
DEFINE = re.compile(r"(?<![A-Za-z0-9_-])(--[A-Za-z0-9_-]+)\s*:")
SET = re.compile(r"""setProperty\(\s*['"`](--[A-Za-z0-9_-]+)['"`]""")
CSS_COMMENT = re.compile(r"/\*.*?\*/", re.S)


def blank_comments(text):
    """CSS comments out, with their line breaks kept so lines still count."""
    return CSS_COMMENT.sub(lambda m: re.sub(r"[^\n]", " ", m.group(0)), text)


def tracked(root, folders):
    """The page's files that git tracks (every file when the tree isn't a repository)."""
    try:
        out = subprocess.run(
            ["git", "ls-files", "-z", "--", *folders],
            cwd=root, capture_output=True, check=True, text=True,
        ).stdout
        files = [f for f in out.split("\0") if f]
    except (OSError, subprocess.CalledProcessError):
        files = []
        for folder in folders:
            for dirpath, _, names in os.walk(os.path.join(root, folder)):
                files += [os.path.relpath(os.path.join(dirpath, n), root) for n in names]
    return sorted(f for f in files if f.endswith(KINDS))


def check_page(root, folders):
    """Every use of a name the page never defines, as (name, file, line)."""
    defined = set()
    uses = []
    for rel in tracked(root, folders):
        with open(os.path.join(root, rel), encoding="utf-8", errors="replace") as f:
            text = f.read()
        if rel.endswith(".css"):
            text = blank_comments(text)
        defined.update(DEFINE.findall(text))
        defined.update(SET.findall(text))
        for number, line in enumerate(text.split("\n"), 1):
            uses += [(name, rel, number) for name in USE.findall(line)]
    return defined, [u for u in uses if u[0] not in defined]


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("--root", default=None, help="the tree to read (default: this repository)")
    args = parser.parse_args()
    root = args.root or subprocess.run(
        ["git", "rev-parse", "--show-toplevel"], capture_output=True, text=True, check=True
    ).stdout.strip()

    failed = False
    for page, folders in PAGES.items():
        defined, missing = check_page(root, folders)
        if not missing:
            print(f"{page}: every var(--name) is defined ({len(defined)} names).")
            continue
        failed = True
        names = sorted({m[0] for m in missing})
        print(f"{page}: {len(missing)} uses of {len(names)} names nobody defines:")
        for name in names:
            places = ", ".join(f"{f}:{n}" for m, f, n in missing if m == name)
            print(f"  {name}  {places}")
    if failed:
        print(
            "\nUse a Showtime token (ui/showtime/README.md, \"Color\": ground, raised, lift, "
            "fill-1 to fill-3, hair, edge, fg, fg2, fg3, on-fg for text on an fg fill, live, good, gold, "
            "accent), the World Reader's own (reader/ui/reader.css, :root), or define the name on your "
            "screen's root in its style file."
        )
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
