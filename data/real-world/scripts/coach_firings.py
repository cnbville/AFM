"""FBS head coach firings against the program's own bar, 2010-2025.

Reads each "YEAR NCAA Division I FBS football season" Wikipedia page's
"Coaching changes" tables (Team, Outgoing coach, Date, Reason, Replacement)
and the sportsdataverse cfb_schedules release (CFBD data,
https://github.com/sportsdataverse/sportsdataverse-data/releases/tag/cfb_schedules,
cfb_schedules_YEAR.parquet 2005-2025) for every FBS team's season.

A season is "forced out" when the head coach's row says Fired, Mutual,
parted ways, Contract not renewed, Reassigned or Bought out, dated from
15 August of the season to 31 January after it (so offseason scandal
firings in spring and summer are left out and counted apart). Resigned
and Retired are counted apart. Interim coaches' rows are left out.

The program's bar here is a plain stand-in: its win share over the five
seasons before (2010 reads 2005-09). Power = SEC, Big Ten, Big 12, ACC,
Pac-12 through 2023, Big East through 2012, and Notre Dame.

Usage: python3 -I coach_firings.py WIKI_DIR SCHED_DIR OUT_JSON
(WIKI_DIR holds YEAR.txt, each page's wikitext from the API's
action=parse&prop=wikitext; SCHED_DIR the parquet files.)
"""

import json
import os
import re
import sys
import unicodedata

import pandas as pd

YEARS = range(2010, 2026)
LINK = re.compile(r"\[\[([^\]|]+)(?:\|([^\]]+))?\]\]")
FORCED = ("fired", "mutual", "parted", "not renewed", "reassigned", "bought out", "dismissed", "terminated")

ALIAS = {
    "miami fl": "miami",
    "miami florida": "miami",
    "miami ohio": "miami oh",
    "san jose state": "san jose state",
    "hawaii": "hawaii",
    "hawai i": "hawaii",
    "louisiana monroe": "ul monroe",
    "ulm": "ul monroe",
    "louisiana lafayette": "louisiana",
    "appalachian state": "app state",
    "massachusetts": "umass",
    "southern mississippi": "southern miss",
    "connecticut": "uconn",
    "texas san antonio": "utsa",
    "central florida": "ucf",
    "florida international": "fiu",
    "florida atlantic": "florida atlantic",
    "brigham young": "byu",
    "southern california": "usc",
    "louisiana state": "lsu",
    "texas christian": "tcu",
    "southern methodist": "smu",
    "texas el paso": "utep",
    "nevada las vegas": "unlv",
    "unlv": "unlv",
    "alabama birmingham": "uab",
    "north carolina state": "nc state",
    "middle tennessee state": "middle tennessee",
    "sam houston state": "sam houston",
}


def norm(name):
    name = name.replace("{{okina}}", "").replace("–", " ").replace("ʻ", "").replace("'", "")
    s = unicodedata.normalize("NFKD", name).encode("ascii", "ignore").decode().lower()
    s = re.sub(r"[^a-z0-9 ]", " ", s)
    s = re.sub(r"\s+", " ", s).strip()
    return ALIAS.get(s, s)


def clean(cell):
    cell = re.sub(r"<ref[^>]*/>", "", cell)
    cell = re.sub(r"<ref[^>]*>.*?</ref>", "", cell, flags=re.S)
    cell = re.sub(r"\{\{[Rr]efn\|.*?\}\}\}\}", "", cell, flags=re.S)
    return cell.strip()


def date_of(cell, page):
    """(year, month, day); a date written without its year is read from the page's season."""
    m = re.search(r"\{\{\s*dts\s*\|\s*(\d{4})\s*\|\s*(\d{1,2})\s*\|\s*(\d{1,2})", cell)
    if m:
        return int(m.group(1)), int(m.group(2)), int(m.group(3))
    text = re.sub(r"\{\{\s*dts\s*\|", "", cell).lower()
    months = "january february march april may june july august september october november december".split()
    for i, mo in enumerate(months):
        if mo in text or (mo[:3] + " ") in text:
            y = re.search(r"(\d{4})", text)
            rest = re.sub(r"\d{4}", "", text)
            d = re.search(r"\b(\d{1,2})\b", rest)
            year = int(y.group(1)) if y else (page if i + 1 >= 5 else page + 1)
            return year, i + 1, int(d.group(1)) if d else 15
    return None


def shown(cell):
    for target, show in LINK.findall(cell):
        return (show or target).strip(), target.strip()
    return cell.strip(), cell.strip()


def changes(text):
    m = re.search(r"\n==\s*Coaching changes\s*==", text)
    if not m:
        return
    i = m.start() + 1
    end = text.find("\n==", text.find("\n", i) + 1)
    while end > 0 and text[end : end + 3] == "\n==" and text[end + 3] == "=":
        end = text.find("\n==", end + 3)
    block = text[i : end if end > 0 else len(text)]
    for t in re.finditer(r"\{\|(.*?)\n\|\}", block, flags=re.S):
        table = t.group(1)
        head = [h.strip().lower() for h in re.findall(r"^!\s*(?:[^|\n]*\|)?([^\n]*)$", table, flags=re.M)]
        want = ["team", "outgoing", "date", "reason", "replacement"]
        idx = []
        for w in want:
            hit = [i for i, h in enumerate(head) if w in h or (w == "team" and h.startswith("school"))]
            idx.append(hit[0] if hit else None)
        if None in idx:
            idx = [0, 1, 2, 3, 4]
        for chunk in table.split("\n|-")[1:]:
            body = chunk.strip()
            if not body or body.startswith("!"):
                continue
            body = re.sub(r"^\|\|?", "", body)
            cells = [clean(c) for c in re.split(r"\|\||\n\s*\|", body)]
            if len(cells) > max(idx):
                yield [cells[i] for i in idx]


def season_records(sched_dir):
    frames = [pd.read_parquet(os.path.join(sched_dir, f"cfb_schedules_{y}.parquet")) for y in range(2005, 2026)]
    s = pd.concat(frames)
    s = s[s.completed == True]  # noqa: E712
    rows = {}
    for side, other in (("home", "away"), ("away", "home")):
        part = s[s[f"{side}_division"] == "fbs"]
        for r in part.itertuples(index=False):
            team = getattr(r, f"{side}_team")
            key = (r.season, norm(team))
            d = rows.setdefault(key, {"team": team, "w": 0, "l": 0, "bowl": False, "cfp": False, "conf": None})
            pf, pa = getattr(r, f"{side}_points"), getattr(r, f"{other}_points")
            if pd.isna(pf) or pd.isna(pa):
                continue
            if pf > pa:
                d["w"] += 1
            elif pa > pf:
                d["l"] += 1
            if r.season_type == "postseason":
                d["bowl"] = True
                if isinstance(r.playoff_competition, str) or (isinstance(r.notes, str) and "Playoff" in r.notes):
                    d["cfp"] = True
            conf = getattr(r, f"{side}_conference")
            if isinstance(conf, str) and r.season_type == "regular":
                d["conf"] = conf
    return rows


def power(conf, team, year):
    if norm(team) == "notre dame":
        return True
    if conf in ("SEC", "Big Ten", "Big 12", "ACC"):
        return True
    if conf == "Pac-12" and year <= 2023:
        return True
    if conf == "Big East" and year <= 2012:
        return True
    return False


def band(x, edges):
    for lo, hi in edges:
        if lo <= x < hi:
            return f"{lo:.2f}-{hi:.2f}"
    return None


def main():
    wiki, sched, out = sys.argv[1:4]
    rec = season_records(sched)
    teams = {k[1] for k in rec}
    events, unmatched = [], []
    starts = {}  # school -> list of (first season, coach)
    for y in YEARS:
        text = open(os.path.join(wiki, f"{y}.txt")).read()
        for cells in changes(text):
            school_cell, coach_cell, date_cell, reason, repl = cells[:5]
            school, target = shown(school_cell)
            key = norm(school)
            if key not in teams:
                key2 = norm(re.sub(r"\s+football$", "", target))
                key2 = " ".join(key2.split()[:-1]) if key2 not in teams else key2
                key = key2 if key2 in teams else key
            d = date_of(date_cell, y)
            coach = LINK.sub(lambda m: m.group(2) or m.group(1), coach_cell).strip()
            rname = LINK.sub(lambda m: m.group(2) or m.group(1), repl).strip()
            if key not in teams or d is None:
                unmatched.append({"page": y, "school": school, "coach": coach[:40], "date": date_cell[:30]})
                continue
            yy, mm, _ = d
            # The season the change belongs to.
            season = yy if mm >= 8 else yy - 1
            # A permanent replacement's first season.
            if rname and "interim" not in rname.lower():
                first = yy + 1 if mm >= 8 else yy
                starts.setdefault(key, []).append((first, rname))
            if "interim" in coach.lower():
                continue
            r = reason.lower()
            kind = "forced" if any(f in r for f in FORCED) else ("resigned" if "resign" in r else ("retired" if "retir" in r else "left"))
            offseason = 2 <= mm <= 7 or (mm == 8 and d[2] < 15)
            in_season = (mm >= 8 and not offseason) and (mm < 11 or (mm == 11 and d[2] <= 22))
            events.append({"school": key, "coach": coach, "date": f"{yy}-{mm:02d}-{d[2]:02d}", "season": season, "kind": kind, "offseason": offseason, "in_season": in_season, "reason": re.sub(r"\s+", " ", LINK.sub(lambda m: m.group(2) or m.group(1), reason))[:80]})
    seen = set()
    uniq = []
    for e in events:
        k = (e["school"], e["coach"], e["kind"])
        if k in seen:
            continue
        seen.add(k)
        uniq.append(e)
    events = uniq
    out_by_season = {(e["school"], e["season"]): e for e in events if not e["offseason"]}

    def tenure(school, season):
        firsts = [f for f, _ in starts.get(school, []) if f <= season]
        return season - max(firsts) + 1 if firsts else None

    table = []
    for y in YEARS:
        for (s, t), d in rec.items():
            if s != y or d["w"] + d["l"] < 6:
                continue
            past = [rec.get((y - k, t)) for k in range(1, 6)]
            past = [p for p in past if p and p["w"] + p["l"] >= 6]
            if len(past) < 3:
                continue
            bar = sum(p["w"] for p in past) / sum(p["w"] + p["l"] for p in past)
            bowls = sum(p["bowl"] for p in past) / len(past)
            wp = d["w"] / (d["w"] + d["l"])
            prev = rec.get((y - 1, t))
            # His seasons above the bar in the two before (the goodwill test).
            def above(k):
                r0 = rec.get((y - k, t))
                past0 = [rec.get((y - k - j, t)) for j in range(1, 6)]
                past0 = [q for q in past0 if q and q["w"] + q["l"] >= 6]
                if not r0 or r0["w"] + r0["l"] < 6 or len(past0) < 3:
                    return None
                return r0["w"] / (r0["w"] + r0["l"]) - sum(q["w"] for q in past0) / sum(q["w"] + q["l"] for q in past0)
            banked = [above(1), above(2)]
            e = out_by_season.get((t, y))
            table.append(
                {
                    "season": y,
                    "team": d["team"],
                    "key": t,
                    "power": power(d["conf"], d["team"], y),
                    "w": d["w"],
                    "l": d["l"],
                    "wp": wp,
                    "bar": bar,
                    "bowl_bar": bowls,
                    "bowl": d["bowl"],
                    "cfp": d["cfp"],
                    "prev_wp": prev["w"] / (prev["w"] + prev["l"]) if prev and prev["w"] + prev["l"] else None,
                    "tenure": tenure(t, y),
                    "banked": None if None in banked else sum(banked),
                    "out": e["kind"] if e else None,
                    "in_season": bool(e and e["in_season"]),
                }
            )

    def rate(rows, kind="forced"):
        n = len(rows)
        k = sum(r["out"] == kind for r in rows)
        return {"seasons": n, "forced": k, "rate": round(k / n, 3) if n else None}

    wp_edges = [(0, 0.25), (0.25, 0.4), (0.4, 0.5), (0.5, 0.6), (0.6, 0.7), (0.7, 0.8), (0.8, 1.01)]
    gap_edges = [(-1, -0.3), (-0.3, -0.2), (-0.2, -0.1), (-0.1, 0), (0, 0.1), (0.1, 0.2), (0.2, 1)]
    bar_edges = [(0, 0.4), (0.4, 0.55), (0.55, 0.7), (0.7, 1.01)]
    res = {"goodwill": {}, "progress": {}, "by_tier_and_record": {}, "by_tier_and_gap": {}, "by_bar_and_record": {}, "by_tenure": {}, "bowl_vs_bar": {}}
    for tier, rows in (("power", [r for r in table if r["power"]]), ("group_of_5", [r for r in table if not r["power"]])):
        res["by_tier_and_record"][tier] = {band(lo, wp_edges): rate([r for r in rows if lo <= r["wp"] < hi]) for lo, hi in wp_edges}
        res["by_tier_and_gap"][tier] = {band(lo, gap_edges): rate([r for r in rows if lo <= r["wp"] - r["bar"] < hi]) for lo, hi in gap_edges}
        res["by_tier_and_record"][tier]["all"] = rate(rows)
    for blo, bhi in bar_edges:
        rows = [r for r in table if blo <= r["bar"] < bhi]
        res["by_bar_and_record"][f"bar {blo:.2f}-{bhi:.2f}"] = {band(lo, wp_edges): rate([r for r in rows if lo <= r["wp"] < hi]) for lo, hi in wp_edges}
    for lo, hi, name in ((1, 2, "1"), (2, 3, "2"), (3, 4, "3"), (4, 6, "4-5"), (6, 99, "6+")):
        rows = [r for r in table if r["tenure"] is not None and lo <= r["tenure"] < hi and r["season"] >= 2014]
        res["by_tenure"][name] = {
            "all": rate(rows),
            "under_bar_0.1+": rate([r for r in rows if r["wp"] - r["bar"] < -0.1]),
            "record_under_0.40": rate([r for r in rows if r["wp"] < 0.4]),
        }
    for tier, rows in (("power", [r for r in table if r["power"]]), ("group_of_5", [r for r in table if not r["power"]])):
        hi_bar = [r for r in rows if r["bowl_bar"] >= 0.8]
        lo_bar = [r for r in rows if r["bowl_bar"] <= 0.4]
        res["bowl_vs_bar"][tier] = {
            "bowl_most_years_missed_bowl": rate([r for r in hi_bar if not r["bowl"]]),
            "bowl_most_years_made_bowl": rate([r for r in hi_bar if r["bowl"]]),
            "bowl_rare_made_bowl": rate([r for r in lo_bar if r["bowl"]]),
            "bowl_rare_missed_bowl": rate([r for r in lo_bar if not r["bowl"]]),
        }
    # Goodwill and progress: seasons 0.1+ under the bar, his third season or later.
    under = [r for r in table if r["wp"] - r["bar"] < -0.1 and (r["tenure"] is None or r["tenure"] >= 3)]
    res["goodwill"] = {
        "two_seasons_before_0.2+_over_the_bar_in_sum": rate([r for r in under if r["banked"] is not None and r["banked"] >= 0.2]),
        "two_seasons_before_near_the_bar": rate([r for r in under if r["banked"] is not None and -0.2 < r["banked"] < 0.2]),
        "two_seasons_before_0.2+_under_the_bar_in_sum": rate([r for r in under if r["banked"] is not None and r["banked"] <= -0.2]),
    }
    losing = [r for r in table if r["wp"] < 0.5 and r["prev_wp"] is not None and (r["tenure"] is None or r["tenure"] >= 2)]
    res["progress"] = {
        "losing_record_0.15+_better_than_last_season": rate([r for r in losing if r["wp"] - r["prev_wp"] >= 0.15]),
        "losing_record_about_the_same": rate([r for r in losing if -0.15 < r["wp"] - r["prev_wp"] < 0.15]),
        "losing_record_0.15+_worse_than_last_season": rate([r for r in losing if r["wp"] - r["prev_wp"] <= -0.15]),
        "under_bar_but_0.15+_better_than_last_season": rate([r for r in under if r["prev_wp"] is not None and r["wp"] - r["prev_wp"] >= 0.15]),
        "under_bar_and_no_better_than_last_season": rate([r for r in under if r["prev_wp"] is not None and r["wp"] - r["prev_wp"] <= 0.0]),
    }
    # Winning seasons that still cost the job.
    winners = sorted(
        [{k: r[k] for k in ("season", "team", "w", "l", "bar", "tenure", "in_season")} for r in table if r["out"] == "forced" and r["wp"] >= 0.5],
        key=lambda r: (r["season"], r["team"]),
    )
    for r in winners:
        r["bar"] = round(r["bar"], 3)
    # Bad seasons that were kept: under 0.40 in a coach's 3rd+ season.
    kept_bad = [r for r in table if r["wp"] < 0.34 and r["out"] is None and (r["tenure"] or 9) >= 3]
    counts = {
        "seasons": len(table),
        "forced": sum(r["out"] == "forced" for r in table),
        "forced_in_season": sum(r["out"] == "forced" and r["in_season"] for r in table),
        "resigned": sum(r["out"] == "resigned" for r in table),
        "retired": sum(r["out"] == "retired" for r in table),
        "left_for_another_job": sum(r["out"] == "left" for r in table),
        "offseason_firings_left_out": sum(e["offseason"] and e["kind"] == "forced" for e in events),
        "kept_after_under_0.34_in_3rd_season_or_later": len(kept_bad),
    }
    teams_wanted = {"clemson": "Clemson", "boise state": "Boise State", "james madison": "James Madison", "vanderbilt": "Vanderbilt", "penn state": "Penn State", "lsu": "LSU", "texas a m": "Texas A&M", "florida": "Florida", "georgia": "Georgia", "auburn": "Auburn"}
    paths = {}
    for k, name in teams_wanted.items():
        rows = sorted([v | {"season": s} for (s, t), v in rec.items() if t == k], key=lambda r: r["season"])
        paths[name] = [{"season": r["season"], "w": r["w"], "l": r["l"], "bowl": r["bowl"], "cfp": r["cfp"]} for r in rows if r["season"] >= 2010]
    json.dump(
        {
            "source": "Wikipedia 'YEAR NCAA Division I FBS football season' coaching changes (read 2026-12-10) and sportsdataverse cfb_schedules 2005-2025 (CFBD); scripts/coach_firings.py",
            "note": "forced = fired, mutual parting, not renewed, reassigned; offseason (Feb-mid Aug) firings left out of the season tables; bar = the program's win share over the five seasons before (at least 3 of them FBS); seasons with 6+ games",
            "counts": counts,
            **res,
            "fired_with_winning_record": winners,
            "program_paths": paths,
            "events": events,
            "unmatched": unmatched,
        },
        open(out, "w"),
        indent=1,
        default=str,
    )
    print(json.dumps(counts, indent=1))
    print("unmatched", len(unmatched))


if __name__ == "__main__":
    main()
