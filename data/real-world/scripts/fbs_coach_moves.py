"""FBS head coach hires and the state they came from, 2010-2025 cycles.

Reads each "YEAR NCAA Division I FBS football season" Wikipedia page's
"Coaching changes" > "End of season" table (School, Outgoing coach, Date,
Reason, Replacement, Previous position) and maps the school and the
replacement's previous employer to a state: colleges by `colleges.csv` and
`colleges_lower.csv` (the link's shown name), NFL clubs by `nfl_teams.csv`
with their old names, the same school when the previous post names it.
A hire whose previous post names no school or club (a TV booth, out of
football) is left out. The cycle is the season the page covers: its
end-of-season hires coach the next one.

Usage: python3 -I fbs_coach_moves.py CACHE_DIR OUT_JSON
(downloads the 16 pages in one API request into CACHE_DIR/seasons.json
once; later runs read the cache).
"""

import csv
import json
import os
import re
import sys
import urllib.parse
import urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
DATA = os.path.dirname(HERE)
UA = "AFM-data-research/1.0 (https://github.com/cnbville/AFM; football sim research)"
YEARS = range(2010, 2026)

# Shown names Wikipedia uses for schools `colleges.csv` names otherwise.
ALIAS = {"Louisiana–Monroe": "ULM", "Louisiana-Monroe": "ULM", "Miami": "Miami (FL)", "Miami (Ohio)": "Miami (OH)"}

# NFL clubs under their old names, state where the club played.
NFL_OLD = {
    "Oakland Raiders": "CA",
    "San Diego Chargers": "CA",
    "St. Louis Rams": "MO",
    "Washington Redskins": "MD",
    "Washington Football Team": "MD",
}


def fetch(cache):
    path = os.path.join(cache, "seasons.json")
    if not os.path.exists(path):
        titles = "|".join(f"{y} NCAA Division I FBS football season" for y in YEARS)
        q = urllib.parse.urlencode(
            {
                "action": "query",
                "prop": "revisions",
                "rvprop": "content",
                "rvslots": "main",
                "format": "json",
                "titles": titles,
            }
        )
        req = urllib.request.Request("https://en.wikipedia.org/w/api.php?" + q, headers={"User-Agent": UA})
        with urllib.request.urlopen(req, timeout=60) as r:
            open(path, "wb").write(r.read())
    pages = json.load(open(path))["query"]["pages"].values()
    return {int(p["title"][:4]): p["revisions"][0]["slots"]["main"]["*"] for p in pages}


def places():
    """Shown name -> state for every college, and club name -> state."""
    colleges = {}
    for f in ("colleges.csv", "colleges_lower.csv"):
        for row in csv.DictReader(open(os.path.join(DATA, f))):
            colleges[row["name"]] = row["state"]
    nfl = {row["team"]: row["state"] for row in csv.DictReader(open(os.path.join(DATA, "nfl_teams.csv")))}
    nfl.update(NFL_OLD)
    return colleges, nfl


def clean(cell):
    cell = re.sub(r"<ref[^>]*/>", "", cell)
    cell = re.sub(r"<ref[^>]*>.*?</ref>", "", cell, flags=re.S)
    cell = re.sub(r"\{\{[^{}]*\}\}", "", cell)
    return cell.strip()


LINK = re.compile(r"\[\[([^\]|]+)(?:\|([^\]]+))?\]\]")


def employer(cell, colleges, nfl):
    """The first college program or NFL club the cell links, with its state."""
    for target, shown in LINK.findall(cell):
        target, shown = target.strip(), (shown or target).strip()
        shown = ALIAS.get(shown, shown)
        if target.startswith("Miami RedHawks"):
            shown = "Miami (OH)"
        if target in nfl:
            return target, nfl[target], "NFL"
        if "football" in target or target in colleges or shown in colleges:
            if shown in colleges:
                return shown, colleges[shown], "college"
            base = re.sub(r"\s+football$", "", target)
            for name, st in colleges.items():
                if base.startswith(name + " "):
                    return name, st, "college"
    # A post written without a link ("Kent State offensive coordinator"):
    # the longest school name it starts with.
    plain = LINK.sub(lambda m: m.group(2) or m.group(1), cell).strip()
    best = max((n for n in colleges if plain.startswith(n + " ")), key=len, default=None)
    if best:
        return best, colleges[best], "college"
    return None


def end_table(text):
    i = text.find("oaching changes")
    m = re.compile(r"=+\s*End of season\s*=+").search(text, max(i, 0))
    if i < 0 or not m:
        return None
    k = text.find("{|", m.end())
    e = text.find("\n|}", k)
    return text[k:e]


def rows(table):
    for chunk in table.split("\n|-")[1:]:
        body = chunk.strip()
        if body.startswith("!"):
            continue
        body = re.sub(r"^\|\|?", "", body)
        cells = [clean(c) for c in re.split(r"\|\||\n\|", body)]
        if len(cells) >= 6:
            yield cells


def main():
    cache, out = sys.argv[1], sys.argv[2]
    os.makedirs(cache, exist_ok=True)
    colleges, nfl = places()
    hires, skipped = [], []
    for year, text in sorted(fetch(cache).items()):
        table = end_table(text)
        if not table or "Previous position" not in table:
            skipped.append({"cycle": year, "why": "no end-of-season table with previous positions"})
            continue
        for cells in rows(table):
            school, _, _, reason, who, prev = cells[:6]
            to = employer(school, colleges, nfl)
            fr = employer(prev, colleges, nfl)
            if to is None:
                skipped.append({"cycle": year, "school": school[:60], "why": "school not mapped"})
                continue
            if fr is None:
                skipped.append({"cycle": year, "school": to[0], "prev": re.sub(LINK, r"\1", prev)[:80], "why": "previous post names no school or club"})
                continue
            plain = LINK.sub(lambda m: m.group(2) or m.group(1), prev)
            head = "head coach" in plain.lower() and "assistant head coach" not in plain.lower()
            kind = "NFL" if fr[2] == "NFL" else ("same school" if fr[0] == to[0] else ("head coach" if head else "assistant"))
            hires.append(
                {
                    "cycle": year,
                    "school": to[0],
                    "state": to[1],
                    "coach": LINK.sub(lambda m: m.group(2) or m.group(1), who).split("(")[0].strip(),
                    "previous": plain[:120],
                    "from": fr[0],
                    "from_state": fr[1],
                    "kind": kind,
                    "other_state": fr[1] != to[1],
                }
            )
    n = len(hires)
    cross = sum(h["other_state"] for h in hires)
    by_kind = {}
    for h in hires:
        k = by_kind.setdefault(h["kind"], [0, 0])
        k[0] += 1
        k[1] += h["other_state"]
    summary = {
        "hires": n,
        "other_state": cross,
        "share_other_state": round(cross / n, 3) if n else None,
        "by_previous_post": {k: {"hires": v[0], "other_state": v[1], "share": round(v[1] / v[0], 3)} for k, v in sorted(by_kind.items())},
    }
    json.dump(
        {
            "source": "Wikipedia, 'YEAR NCAA Division I FBS football season', Coaching changes > End of season, cycles 2010-2025 (read 2026-12-09)",
            "summary": summary,
            "hires": hires,
            "left_out": skipped,
        },
        open(out, "w"),
        indent=1,
    )
    print(json.dumps(summary, indent=1))
    print("left out:", len(skipped))


if __name__ == "__main__":
    main()
