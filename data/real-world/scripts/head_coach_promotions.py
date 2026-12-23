"""How often a new head coach comes from the team's own staff, by level and by
why the job opened: the FBS 2010-2025, the FCS 2012-2025 (without 2014 and
2020), Divisions II and III 2022-2025, the NAIA 2023-2025, the NFL 2007-2025.

The FBS season pages name each hire's previous job only from 2021, so an FBS
hire is read from his own page: his infobox lists every job with its years, and
a job at the same school in the hiring cycle, with the role in brackets, makes
him the school's own man (a head coach's job there has no bracket). A hire whose
page or infobox isn't there was looked up by hand: twelve the read misses came
from the staff (`MISSED`, summer and later-year changes among them), the others
from outside. Two it reads wrong are dropped (`WRONG`). Below the FBS the season pages' Previous position cell says
it (`coach_changes_lower.py`). The NFL's 132 hires were read by hand from its
season pages' coaching changes. Interims' rows are left out; an interim who got
the job counts with the reason the man before him left.

WIKI_DIR holds each page's wikitext as TITLE.txt, every character but letters,
digits, `.`, `_` and `-` an underscore
(`https://en.wikipedia.org/w/index.php?title=TITLE&action=raw`, one page every
few seconds): the season pages, and the page of every coach that `--names`
prints.

Usage: python3 -I head_coach_promotions.py WIKI_DIR OUT_JSON
       python3 -I head_coach_promotions.py WIKI_DIR --names
"""

import collections
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import coach_changes_lower as lower  # noqa: E402
import coach_firings as cf  # noqa: E402

WHY = ("forced", "hired elsewhere", "retired", "resigned", "other")
# (cycle, school, coach, why the job opened)
MISSED = [
    (2010, "Stanford", "David Shaw", "hired elsewhere"),
    (2010, "Vanderbilt", "Robbie Caldwell", "retired"),
    (2012, "Oregon", "Mark Helfrich", "hired elsewhere"),
    (2015, "Illinois", "Bill Cubit", "forced"),
    (2017, "Oklahoma", "Lincoln Riley", "retired"),
    (2017, "Ole Miss", "Matt Luke", "resigned"),
    (2019, "Washington", "Jimmy Lake", "resigned"),
    (2021, "Notre Dame", "Marcus Freeman", "hired elsewhere"),
    (2021, "Ohio", "Tim Albin", "retired"),
    (2023, "UCLA", "DeShaun Foster", "hired elsewhere"),
    (2023, "Boise State", "Spencer Danielson", "forced"),
    (2025, "Northern Illinois", "Rob Harley", "hired elsewhere"),
]
WRONG = [(2011, "Arkansas"), (2019, "Florida Atlantic")]
NFL = {"forced": (117, 16), "left of his own accord": (15, 6)}


def page(wiki, title):
    path = os.path.join(wiki, re.sub(r"[^\w.-]", "_", title) + ".txt")
    return open(path, encoding="utf-8").read() if os.path.exists(path) else ""


def clean(cell):
    for pattern in (r"<ref[^>]*/>", r"<ref.*?</ref>", r"<!--.*?-->"):
        cell = re.sub(pattern, "", cell, flags=re.S)

    def sortname(m):
        parts = m.group(1).split("|")
        named = dict(x.split("=", 1) for x in parts if "=" in x)
        plain = [x.strip() for x in parts if "=" not in x]
        name = " ".join(plain[:2])
        link = plain[2] if len(plain) > 2 and plain[2] else name + (f" ({named['dab']})" if "dab" in named else "")
        return f"[[{link}|{name}]]"

    cell = re.sub(r"\{\{[Ss]ort ?name\|([^{}]*)\}\}", sortname, cell)
    cell = re.sub(r"\{\{(?:dts|start date|date|[Nn]owrap)\|([^{}]*)\}\}", r"\1", cell)
    return re.sub(r"<br ?/?>", " ; ", re.sub(r"'''?", "", cell)).strip()


def grid(table):
    """The table's rows with row spans filled in: (is a header, cells)."""
    rows, span = [], {}
    for chunk in re.split(r"\n\|-[^\n]*", table):
        marks = []
        for m in re.finditer(r"(?:^|\n)\s*([|!])(?!\}|\+)(.*?)(?=\n\s*[|!]|\Z)", chunk, flags=re.S):
            marks += [(m.group(1), x) for x in re.split(r"\|\|" if m.group(1) == "|" else r"\|\||!!", m.group(2))]
        if not marks:
            continue
        cells = []
        for _, x in marks:
            n = 1
            m = re.match(
                r"^([^\[\]{}|]*?(?:rowspan|align|style|class|scope|data-sort|colspan|bgcolor)[^\[\]{}|]*)\|(.*)$",
                x, flags=re.S)
            if m:
                r = re.search(r"rowspan\s*=\s*\"?(\d+)", m.group(1))
                n, x = (int(r.group(1)) if r else 1), m.group(2)
            cells.append((clean(x), n))
        row, col, i = [], 0, 0
        while i < len(cells) or col in span:
            if col in span:
                text, n = span.pop(col)
            else:
                text, n = cells[i]
                i += 1
            row.append(text)
            if n > 1:
                span[col] = (text, n - 1)
            col += 1
        rows.append((all(t == "!" for t, _ in marks), row))
    return rows


def shown(cell):
    return re.sub(r"\[\[(?:([^|\]]*)\|)?([^\]]*)\]\]", r"\2", cell).strip(" |\n")


def link(cell):
    m = re.search(r"\[\[([^|\]]*)", cell)
    return m.group(1).split("#")[0].strip() if m else re.sub(r"\(.*?\)", "", cell).split(";")[0].strip()


def fbs_hires(wiki):
    """Every permanent FBS hire with why the man before him left."""
    rows = []
    for y in range(2010, 2026):
        text = page(wiki, f"{y} NCAA Division I FBS football season")
        m = re.search(r"\n==\s*Coach(ing)? changes\s*==\n?", text)
        if not m:
            sys.exit(f"{y}: no coaching changes")
        end = re.search(r"\n==[^=]", text[m.end():])
        section = text[m.end():m.end() + end.start()] if end else text[m.end():]
        for table in re.findall(r"\{\|(.*?)\n\|\}", section + "\n|}", flags=re.S):
            g = grid(table)
            head = next(([shown(c).lower() for c in r] for h, r in g if h), [])

            def at(*words):
                return next((i for i, x in enumerate(head) if any(w in x for w in words)), None)

            ix = [at("team", "school"), at("outgoing"), at("reason"), at("replacement")]
            if None in ix:
                continue
            for h, r in g:
                if not h and len(r) > max(ix):
                    rows.append((y, *(shown(r[i]) for i in ix), link(r[ix[3]].split(" ; ")[-1])))
    first, seen, hires = {}, set(), []
    for y, school, out, reason, new, who in rows:
        key = (y, school)
        if "interim" not in out.lower() and not reason.lower().startswith("permanent"):
            first[key] = reason
        name = re.sub(r"\{\{efn.*?\}\}", "", new).lower().strip()
        if "interim" in name and "permanent" not in name:
            first.setdefault(key, reason)
            continue
        if not who or name in ("", "tbd", "tba", "vacant") or (key, who) in seen:
            continue
        seen.add((key, who))
        hires.append((y, school, first.get(key, reason), who))
    return hires


def why(reason):
    r = reason.lower()
    if any(k in r for k in ("fired", "forced", "part ways", "parted", "mutual", "dismiss", "terminat", "not renewed",
                            "contract", "relieved", "buyout", "reassign")):
        return "forced"
    if "resign" in r or "stepp" in r:
        return "resigned"
    if any(k in r for k in ("retire", "health", "medical", "death", "died")):
        return "retired"
    if any(k in r for k in ("hired", "accept", "took", "left", "named", "became", "coach at", "join")):
        return "hired elsewhere"
    return "other"


def jobs(text):
    """The infobox's coaching jobs: (first year, last year, as shown)."""
    found = collections.defaultdict(dict)
    for m in re.finditer(r"\|\s*coach_?(years?|team)_?(\d+)\s*=\s*(.*?)(?=\n\s*\||\n\}\})", text, flags=re.S):
        found[int(m.group(2))][m.group(1)[0]] = m.group(3)
    out = []
    for _, d in sorted(found.items()):
        when = re.sub(r"<.*?>|\{\{0\}\}", "", d.get("y", ""))
        years = [int(x) for x in re.findall(r"(?:19|20)\d\d", when)]
        if years:
            last = years[-1] if len(years) > 1 else 2026 if re.search(r"present|[–-]\s*$", when) else years[0]
            out.append((years[0], last, shown(re.sub(r"<ref.*?(</ref>|/>)", "", d.get("t", ""), flags=re.S))))
    return out


def same(school, team):
    school = {"Louisiana-Lafayette": "Louisiana", "Louisiana–Lafayette": "Louisiana", "Connecticut": "UConn"}.get(
        school, school)

    def norm(s):
        return re.sub(r"[^a-z&]", "", re.sub(r"\(.*?\)", "", s).lower().replace("state", "st"))

    return norm(school) != "" and norm(school) == norm(team)


def main():
    wiki, out = sys.argv[1:3]
    hires = fbs_hires(wiki)
    if out == "--names":
        print("\n".join(sorted({h[3] for h in hires})))
        return
    levels = {}
    n, own, unread, names = collections.Counter(), collections.Counter(), 0, []
    for y, school, reason, who in hires:
        text = page(wiki, who)
        m = re.match(r"\s*#REDIRECT\s*\[\[([^\]#]*)", text, flags=re.I)
        found = jobs(page(wiki, m.group(1)) if m else text)
        if any(c[:2] == (y, school) for c in MISSED):
            continue
        n[why(reason)] += 1
        unread += not found
        if (y, school) not in WRONG and any(a <= y <= b and "(" in t and same(school, t) for a, b, t in found):
            own[why(reason)] += 1
            names.append(f"{y} {school}: {who}")
    for y, school, who, k in MISSED:
        n[k] += 1
        own[k] += 1
        names.append(f"{y} {school}: {who}")
    levels["fbs"] = {"seasons": "2010-2025", "read_by_hand": unread + len(MISSED), "n": n, "own": own, "names": sorted(names)}
    for div, (title, years) in lower.PAGES.items():
        n, own, roles = collections.Counter(), collections.Counter(), collections.Counter()
        for y in years:
            seen, first = set(), {}
            for s, c, r, new, prev in lower.rows(page(wiki, f"{y} " + title.replace("_", " "))):
                school, coach = lower.plain(cf.shown(s)[0]), lower.plain(c)
                k = lower.why(r)
                if "interim" in coach or "permanent" in r.lower():
                    k = first.get(school, "other")
                else:
                    first.setdefault(school, k)
                came = lower.came_from(prev, school)
                if (school, coach) in seen or "interim" in lower.plain(new) or came == "not given":
                    continue
                seen.add((school, coach))
                n[k] += 1
                if came == "same school":
                    own[k] += 1
                    roles["coordinator" if "coordinator" in lower.plain(prev) else "position or associate"] += 1
        levels[div] = {"seasons": ", ".join(map(str, years)), "n": n, "own": own, "own_job": roles}
    levels["nfl"] = {
        "seasons": "2007-2025",
        "n": {k: v[0] for k, v in NFL.items()},
        "own": {k: v[1] for k, v in NFL.items()},
    }
    table = {}
    for level, d in levels.items():
        n, own = d.pop("n"), d.pop("own")
        keys = [k for k in (*WHY, *NFL) if n.get(k)]
        table[level] = {
            **{k: v for k, v in d.items() if k != "names"},
            "hires": sum(n.values()),
            "own_staff": sum(own.values()),
            "share": round(sum(own.values()) / sum(n.values()), 3),
            "why": {k: {"hires": n[k], "own_staff": own.get(k, 0), "share": round(own.get(k, 0) / n[k], 3)}
                    for k in dict.fromkeys(keys)},
            **({"names": d["names"]} if "names" in d else {}),
        }
    note = "New permanent head coaches whose job before was on the same team's staff, by why the man before them left."
    source = "Wikipedia season pages' coaching changes and, for the FBS, each coach's infobox, read 2026-12-22"
    with open(out, "w", encoding="utf-8") as f:
        json.dump({"source": source, "note": note, "levels": table}, f, indent=1, ensure_ascii=False)
        f.write("\n")
    for level, d in table.items():
        print(level, d["hires"], d["share"], {k: (v["hires"], v["share"]) for k, v in d["why"].items()}, d.get("own_job"))


if __name__ == "__main__":
    main()
