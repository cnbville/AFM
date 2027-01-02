#!/usr/bin/env python3
"""Every class on the screens has one owner (thread "Stop screens sharing style names").

Every style file of the game loads into one page, so a class two files style
is styled by both wherever it shows. Home's crowd bar and a coach read's bar
on his Ratings tab were both `.hr-bar`: Home's 4-pixel height cut every read
on the tab to a blank strip. Ground took game day's `gd-` and `gp-`, the depth
overview and the player's Development tab both styled `.dv-strip`, and Hero
and Hiring, Training and Trends, the portal day and the drag helper each
shared a prefix (GAPS.md, "Screens share class names").

So each style file owns the classes under its own prefixes, OWNERS below:
`gd-` is game day's, `grd-` Ground's, a root word such as `tnd` (the
Trends page) its file's alone. Showtime's parts (`st-`) are the design system's:
any screen places and colours them, and the other checks say how far. This
check fails when:

- a style file isn't in OWNERS, or OWNERS names a file that isn't there;
- two files claim one prefix or root word;
- a rule names a part (a class with a hyphen) under a prefix no file owns;
- a rule styles an element by a class another file owns. The element a
  selector styles is named by its last compound that carries an owned class,
  and every owned class there must be the file's own. Another file's class
  may name only where the element sits: an element around it, or inside
  :not() and :has(). So a rule that styles game day's form inside Training
  lives in game day's file (`.tr-edit .gd-form`), beside the form's own rules;
- a screen's rule styles no class of its own: `.dim` or `.st-label.gold`
  in a screen's file reaches every screen. Only the shared files (Showtime's
  styles, app.css and core.css) style bare words for every screen, and a
  screen's `:root` rule may set only its own custom properties (`--nb-w`).
  A screen's rule that reaches every screen on purpose says why in a
  comment in its paragraph, `/* every screen: ... */`; the few left are
  in GAPS.md, to move to core.css.

The scripts aren't read: a script that puts another screen's class on its
own element still gets that screen's rules (GAPS.md).

Run from anywhere in the repository: python3 .github/scripts/one_owner.py
(`--root DIR` reads another tree; the tests use it). Exits 1 on a find.
"""

import argparse
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import no_select  # noqa: E402  (the screens' files)
import tabs_switches  # noqa: E402  (style rules and their declarations)

HOW = "each class has one owner: name a screen's parts with its own prefix (OWNERS in .github/scripts/one_owner.py), and style another file's part in that file"

FOLDER = "app/ui/"
# Showtime's parts: the design system's own, placed and coloured anywhere.
PARTS = "st-"
# The shared layer: Showtime's styles, the app's frame and the screens' core
# parts. They style bare words (.muted, .panel, .on) for every screen.
SHARED = {"showtime.css", "app.css", "screens/core.css"}

# Each style file (under app/ui) and the class prefixes ("gd-") and root
# words ("gd") it owns. A prefix owns every class that starts with it; a root
# word is a page's own class, styled bare (`.tn { --tn1: ... }`).
OWNERS = {
    "app.css": ["as-", "ask-", "busy-", "for-", "host-", "l7-", "page-", "pot-", "setup", "setup-", "side", "side-", "truth-"],
    "pregame.css": ["pg", "pg-"],
    "screens/ai.css": ["ai-"],
    "screens/attrs.css": ["at", "at-"],
    "screens/calendar.css": ["cb", "cb-"],
    "screens/calm.css": ["cm-"],
    "screens/capital.css": ["cap-"],
    "screens/capitalcampus.css": ["cc", "cc-"],
    "screens/capitaldonors.css": ["cpd", "cpd-"],
    "screens/capitaldrive.css": ["cdr", "cdr-"],
    "screens/capitalpecking.css": ["cpk", "cpk-"],
    "screens/compliance.css": ["cmpl", "cmpl-"],
    "screens/capitalproject.css": ["cpj", "cpj-"],
    "screens/capitalseat.css": ["cps", "cps-"],
    "screens/cfl.css": ["cf", "cf-"],
    "screens/coachdev.css": ["cd", "cd-"],
    "screens/headhunter.css": ["hh-"],
    "screens/contract.css": ["ctr", "ctr-"],
    "screens/trades.css": ["trc", "trc-"],
    "screens/convo.css": ["cv", "cv-"],
    "screens/core.css": ["beside", "beside-", "bk-", "bm", "bm-", "cal-", "cert", "cert-", "clip", "clip-", "cmp-", "em-", "face", "face-", "feed", "feed-", "find-", "fn-", "goto", "goto-", "has-", "hbar", "hbar-", "head-", "hof", "hof-", "hol-", "holiday-", "home-", "hs", "hs-", "ib-", "kind-", "letter-", "lh", "lh-", "loud-", "lr-", "lt-", "memo-", "need-", "notes-", "ns-", "phead", "phead-", "phero", "phero-", "pin", "pin-", "pj-", "pk-", "poster", "poster-", "rc-", "reveal-", "sbx-", "story", "story-", "tp-", "tree", "tree-", "trk", "trk-", "wk", "wk-", "yw", "yw-"],
    "screens/data.css": ["dt", "dt-", "pdt", "pdt-", "td-", "tl-"],
    "screens/daystop.css": ["ds-"],
    "screens/depth-field.css": ["df-"],
    "screens/depthview.css": ["dvw", "dvw-"],
    "screens/desk.css": ["dk", "dk-"],
    "screens/draftclass.css": ["dc-"],
    "screens/draftroom.css": ["dr", "dr-"],
    "screens/editor.css": ["edt", "edt-"],
    "screens/evaluate.css": ["ev", "ev-"],
    "screens/faces.css": ["fce-", "fp-"],
    "screens/portraits.css": ["pt-"],
    "screens/film.css": ["fm", "fm-"],
    "screens/find.css": ["fr", "fr-", "frm", "frm-", "frr", "frr-"],
    "screens/finder.css": ["p3", "p3-"],
    "screens/firstweek.css": ["fw", "fw-", "n-", "s-"],
    "screens/fo-college.css": ["fc-"],
    "screens/fo-nfl.css": ["fo", "fo-"],
    "screens/fo-school.css": ["fs-"],
    "screens/frontoffice.css": [],
    "screens/gameboards.css": ["bd", "bd-"],
    "screens/gameday.css": ["gd-", "gp-", "lv-", "ma", "ma-", "pb-"],
    "screens/gameplan.css": ["dp", "dp-"],
    "screens/ground.css": ["grd", "grd-"],
    "screens/groundleads.css": ["gl", "gl-"],
    "screens/groundperson.css": ["gpe-"],
    "screens/groundreport.css": ["gr", "gr-"],
    "screens/groundrival.css": ["rv-"],
    "screens/groundstaff.css": ["gk", "gk-", "gs", "gs-"],
    "screens/groundvisit.css": ["gv-"],
    "screens/groundweek.css": ["gw", "gw-"],
    "screens/groundwinter.css": ["grw-"],
    "screens/groundzero.css": ["gz", "gz-"],
    "screens/handbook.css": ["hb8", "hb8-"],
    "screens/errands.css": ["er", "er-"],
    "screens/handoff.css": ["ho", "ho-"],
    "screens/help.css": ["hp-"],
    "screens/hero.css": ["hr", "hr-"],
    "screens/hiring.css": ["hrg", "hrg-"],
    "screens/hunt.css": ["hn", "hn-"],
    "screens/legacy.css": ["lg", "lgy-"],
    "screens/life.css": ["lf", "lf-"],
    "screens/logos.css": ["lgo", "lgo-"],
    "screens/money.css": ["lg-", "mn", "mn-"],
    "screens/notebook.css": ["nb-", "notebook"],
    "screens/people.css": ["l5-", "pp-"],
    "screens/pointerdrag.css": ["pd-"],
    "screens/rive.css": ["rvs", "rvs-"],
    "screens/portalday.css": ["pdy-"],
    "screens/planned.css": ["pmv", "pmv-"],
    "screens/nflground.css": ["ng", "ng-"],
    "screens/pulls.css": ["pl", "pl-"],
    "screens/quickfilter.css": ["qf", "qf-"],
    "screens/ratings.css": ["rr", "rr-"],
    "screens/rostercount.css": ["rcn", "rcn-"],
    "screens/schedule.css": ["k-", "sch", "sch-", "yr", "yr-"],
    "screens/scouting.css": ["sc-"],
    "screens/signingday.css": ["sg-"],
    "screens/situations.css": ["sx", "sx-"],
    "screens/squadboards.css": ["sb", "sb-", "v-"],
    "screens/stories.css": ["so-"],
    "screens/storylines.css": ["r-", "sl", "sl-"],
    "screens/talk.css": ["room-", "tk", "tk-"],
    "screens/training.css": ["dv", "dv-", "g-", "tr-", "tw", "tw-"],
    "screens/trends.css": ["sf", "sf-", "tnd", "tnd-"],
    "screens/views.css": ["vw", "vw-", "vw3-"],
    "screens/worth.css": ["pwv", "pwv-"],
    "screens/yourdeal.css": ["ydeal", "yd-"],
    "showtime.css": ["st", "st-"],
    "versions.css": ["ver-"],
}


def owner_map(owners):
    """Each prefix and root word with its file, and every claim made twice."""
    owner, twice = {}, []
    for rel, claims in owners.items():
        for claim in claims:
            if claim in owner and owner[claim] != rel:
                twice.append((claim, owner[claim], rel))
            owner.setdefault(claim, rel)
    return owner, twice


def owner_of(name, owner):
    """The file that owns a class or id (None for a bare word nobody owns)."""
    if not name.endswith("-") and name in owner:
        return owner[name]
    if "-" in name:
        return owner.get(name.split("-", 1)[0] + "-")
    return None


def screen_part(name, owner):
    """A class a screen's file owns. Showtime's parts and the shared files'
    classes are everyone's: any screen uses them, and varies them under a
    class of its own."""
    theirs = owner_of(name, owner)
    return theirs is not None and theirs[len(FOLDER):] not in SHARED


def split_top(text, seps):
    """Split on separators outside brackets and parentheses."""
    out, buf, depth = [], [], 0
    for ch in text:
        if ch in "([":
            depth += 1
        elif ch in ")]":
            depth -= 1
        if depth == 0 and ch in seps:
            out.append("".join(buf))
            buf = []
            continue
        buf.append(ch)
    out.append("".join(buf))
    return out


def complex_selectors(sel):
    return [s.strip() for s in split_top(sel, ",") if s.strip()]


ALTERNATIVES = re.compile(r":(is|where|matches)\(")


def alternatives(selector):
    """A selector once for each alternative inside :is(), :where() and
    :matches(): each one names an element of its own."""
    m = ALTERNATIVES.search(selector)
    if not m:
        return [selector]
    depth, j = 1, m.end()
    while j < len(selector) and depth:
        depth += {"(": 1, ")": -1}.get(selector[j], 0)
        j += 1
    alts = [a.strip() for a in split_top(selector[m.end() : j - 1], ",") if a.strip()]
    if len(alts) <= 1:
        return [selector[:j] + rest for rest in alternatives(selector[j:])]
    return [s for a in alts for s in alternatives(f"{selector[: m.start()]}:{m.group(1)}({a}){selector[j:]}")]


def compounds(selector):
    """A complex selector's compounds, left to right (combinators dropped)."""
    text = re.sub(r"\s*([>+~])\s*", " ", selector.strip())
    return [c for c in split_top(text, " \t\n") if c]


NAME = re.compile(r"[.#](-?[A-Za-z_][\w-]*)")
FUNCTION = re.compile(r"::?([\w-]+)\(")
# Alternatives for the element itself; the rest only say where it is.
SAME_ELEMENT = {"is", "where", "matches"}
KEYFRAME = re.compile(r"^(?:from|to|\d+(?:\.\d+)?%)(?:\s*,\s*(?:from|to|\d+(?:\.\d+)?%))*$")
ROOT_ONLY = re.compile(r"^(?::root|html|body)(?:\[[^\]]*\])*$")
# A rule that reaches every screen on purpose says so in a comment above it,
# /* every screen: why */, in its paragraph (no blank line between them).
ON_PURPOSE = re.compile(r"/\*(?:(?!\*/).)*\bevery screen:", re.S)
PARAGRAPH = re.compile(r"\n[ \t]*\n")


def compound_names(compound):
    """A compound's classes and ids on the element itself, and those that only
    say where it is (inside :not(), :has() and the like)."""
    text = re.sub(r"""\[(?:[^\]"']|"[^"]*"|'[^']*')*\]""", "", compound)
    own, place, plain, i = [], [], [], 0
    while i < len(text):
        m = FUNCTION.match(text, i)
        if not m:
            plain.append(text[i])
            i += 1
            continue
        depth, j = 1, m.end()
        while j < len(text) and depth:
            depth += {"(": 1, ")": -1}.get(text[j], 0)
            j += 1
        body = text[m.end() : j - 1]
        (own if m.group(1) in SAME_ELEMENT else place).extend(NAME.findall(body))
        i = j
    own.extend(NAME.findall("".join(plain)))
    return own, place


def rules(css):
    """Each plain style rule: its selector, its declarations, the line it
    starts on and the text before it (comments kept), at-rules read through."""
    blank = no_select.blank(css, no_select.CSS_COMMENT)
    stack, start = [], 0
    for i, ch in enumerate(blank):
        if ch == "{":
            prelude = blank[start:i]
            lead = len(prelude) - len(prelude.lstrip())
            stack.append((prelude.strip(), i + 1, blank.count("\n", 0, start + lead) + 1, css[:start + lead], False))
            start = i + 1
        elif ch == "}":
            if stack:
                sel, body, line, before, nested = stack.pop()
                if not nested and sel and not sel.startswith("@"):
                    yield sel, blank[body:i], line, before
                if stack:
                    stack[-1] = stack[-1][:4] + (True,)
            start = i + 1
        elif ch == ";":
            start = i + 1


def check_rule(rel, sel, body, before, owner):
    """Why a rule's selector breaks the ownership, one line each."""
    finds = []
    if KEYFRAME.match(sel):
        return finds
    shared = rel[len(FOLDER):] in SHARED
    mine = {c for c, f in owner.items() if f == rel}
    for selector in (s for cx in complex_selectors(sel) for s in alternatives(cx)):
        parts = [compound_names(c) for c in compounds(selector)]
        named = [n for own, place in parts for n in own + place]
        for name in named:
            if "-" in name and not name.startswith(PARTS) and owner_of(name, owner) is None:
                finds.append(f"the class .{name} has no owner: give its prefix to one file in OWNERS ({selector})")
        # The element styled: the last compound that names a screen's class.
        element = next(([n for n in own if screen_part(n, owner)] for own, _ in reversed(parts) if any(screen_part(n, owner) for n in own)), None)
        if element is not None:
            if not any(owner_of(n, owner) == rel for n in element):
                theirs = sorted({owner_of(n, owner)[len(FOLDER):] for n in element})
                finds.append(f"styles .{element[0]}, {' and '.join(theirs)}'s part: move the rule to its owner, or give the element a class of this file's own ({selector})")
            continue
        if shared or any(owner_of(n, owner) == rel for n in named):
            continue
        if len(parts) == 1 and ROOT_ONLY.match(compounds(selector)[0]):
            props = [p for p, _ in tabs_switches.declarations(body)]
            stems = [c[:-1] for c in mine if c.endswith("-")]
            if props and all(any(p.startswith(f"--{m}-") for m in stems) for p in props):
                continue
        if ON_PURPOSE.search(PARAGRAPH.split(before)[-1]):
            continue
        finds.append(f"styles no class of its own, so it reaches every screen: scope it under this file's own part, or say why above it (/* every screen: ... */) ({selector})")
    return finds


def style_files(root):
    return [f for f in no_select.files_of(root) if f.startswith(FOLDER) and f.endswith(".css")]


def check(root, owners=None):
    owners = OWNERS if owners is None else owners
    full = {FOLDER + rel: claims for rel, claims in owners.items()}
    owner, twice = owner_map(full)
    finds = []
    for claim, first, second in twice:
        finds.append((second, 0, f"claims {claim}, which {first[len(FOLDER):]} owns"))
    files = style_files(root)
    for rel in sorted(set(full) - set(files)):
        finds.append((rel, 0, "is in OWNERS but isn't there"))
    for rel in files:
        if rel not in full:
            finds.append((rel, 0, "isn't in OWNERS: give it a prefix no other file uses"))
            continue
        css = no_select.read(root, rel)
        for sel, body, line, before in rules(css):
            for why in check_rule(rel, sel, body, before, owner):
                finds.append((rel, line, why))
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
    print("Every class on the screens has one owner.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
