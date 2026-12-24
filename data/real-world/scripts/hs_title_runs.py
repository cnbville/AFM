"""How often real high schools repeat as state champions (hs_title_runs.json).

Reads Wikipedia's "List of <state> state high school football champions"
wikitext (saved by hand, one page a state, as wp_<State>.txt) and counts the
seasons 1996-2025: how many titles one school won, and how often a champion
wins again some years later. Usage:
python3 -I hs_title_runs.py <folder of pages> <out.json>
"""
import collections
import json
import re
import sys

LO, HI = 1996, 2025
STATES = ["Arkansas", "Louisiana", "Massachusetts", "Missouri", "Oklahoma", "Tennessee"]
LAGS = [1, 2, 3, 5, 8, 10, 12, 15, 20]


def clean(c):
    c = re.sub(r"<ref.*?(/>|</ref>)", "", c, flags=re.S)
    c = re.sub(r"\{\{.*?\}\}", "", c, flags=re.S)
    c = re.sub(r"\[\[(?:[^\]|]*\|)?([^\]]*)\]\]", r"\1", c)
    c = re.sub(r"<[^>]+>", " ", c).replace("'''", "").replace("''", "")
    return re.sub(r'^\s*(?:[a-z\-]+="?[^|"]*"?\s*)+\|', "", c).strip()


def tables(t):
    for tb in re.findall(r"\{\|(.*?)\n\s*\|\}", t, flags=re.S):
        rows = []
        for r in re.split(r"\n\s*\|-[^\n]*", tb):
            cells = []
            for ln in re.split(r"\n\s*(?=[|!])", r):
                ln = ln.strip()
                if ln and ln[0] in "|!":
                    cells += [clean(x) for x in re.split(r"\|\||!!", ln[1:])]
            if cells:
                rows.append(cells)
        yield rows


def by_year(t):
    """A row a season, a column a class: (season, champion)."""
    for rows in tables(t):
        head = False
        for r in rows:
            if r[0].lower().startswith(("year", "season")):
                head = True
                continue
            m = re.match(r"(\d{4})", r[0])
            if head and m:
                for c in r[1:]:
                    c = re.sub(r"\s*\(.*?\)|\s*\d+[-–]\d+.*$|\*", "", c).strip()
                    if len(c) > 2:
                        yield int(m[1]), c


def by_class(t):
    """Missouri: a row a class, the season on its first row."""
    y = None
    for rows in tables(t):
        for r in rows:
            m = re.match(r"(\d{4})$", r[0].strip())
            if m:
                y, r = int(m[1]), r[1:]
            if y and len(r) > 1 and re.search(r"Class|[Mm]an|^\d", r[0]):
                yield y, re.sub(r"\s*\(.*", "", r[1]).strip()


def main(folder, out):
    won, classes, states = set(), 0.0, {}
    for s in STATES:
        t = open(f"{folder}/wp_{s}.txt", encoding="utf-8").read()
        d = {(n, y) for y, n in (by_class if s == "Missouri" else by_year)(t) if LO <= y <= HI}
        c = collections.Counter(n for n, _ in d)
        per = len(d) / len({y for _, y in d})
        classes += per
        states[s] = {"titles": len(d), "titles_a_season": round(per, 1), "most": c.most_common(3)}
        won |= {((s, n), y) for n, y in d}

    def window(a, b, marks):
        c = collections.Counter(h for h, y in won if a <= y <= b)
        return {f"{k}+": round(100 * sum(v >= k for v in c.values()) / classes, 1) for k in marks}

    again = {}
    for k in LAGS:
        v = [(h, y + k) in won for h, y in won if y + k <= HI]
        again[str(k)] = round(sum(v) / len(v), 3)
    json.dump(
        {
            "source": "Wikipedia, List of <state> state high school football champions, read 2026-12-24",
            "seasons": [LO, HI],
            "classes": round(classes, 1),
            "states": states,
            "champion_wins_again_after_years": again,
            "schools_per_100_classes_30_seasons": window(LO, HI, (10, 15, 20, 25)),
            "schools_per_100_classes_12_seasons": {
                f"{a}-{a + 11}": window(a, a + 11, (6, 8, 10, 12)) for a in (1996, 2002, 2014)
            },
        },
        open(out, "w", encoding="utf-8"),
        indent=1,
        ensure_ascii=False,
    )


main(*sys.argv[1:3])
