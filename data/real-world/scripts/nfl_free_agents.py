#!/usr/bin/env python3
"""When NFL free agents sign, and what veterans' deals look like year by year.

Writes `nfl_free_agents.json`: of the unrestricted free agents of 2017-2026
whose clubs' Wikipedia season pages list them with the day they signed, the
share signed a week and two weeks into the league year, by the draft, by June
1 and by the first game, by their share of last season's snaps and by what
they were paid.
Writes `nfl_deal_shape.json`: what real veterans' deals of two years or more
count and pay in year one, by size, since 2011, what extensions count in the
year they are signed and the three after it, and what the clubs' books hold
beside the cap.

  python3 -I nfl_free_agents.py <work folder>

Needs pandas, pyarrow, lxml and html5lib. The work folder keeps the downloads:
nflverse's `historical_contracts.parquet` (OverTheCap), its snap counts and
about 320 Wikipedia pages, asked for politely (`--user-agent` below).
"""
import concurrent.futures as cf
import io
import json
import os
import re
import subprocess
import sys

import numpy as np
import pandas as pd

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
NFLVERSE = "https://github.com/nflverse/nflverse-data/releases/download"
CAP = {2011: 120.375, 2012: 120.6, 2013: 123, 2014: 133, 2015: 143.28, 2016: 155.27, 2017: 167, 2018: 177.2,
       2019: 188.2, 2020: 198.2, 2021: 182.5, 2022: 208.2, 2023: 224.8, 2024: 255.4, 2025: 279.2, 2026: 301.2}
OPEN = {2017: 309, 2018: 314, 2019: 313, 2020: 318, 2021: 317, 2022: 316, 2023: 315, 2024: 313, 2025: 312, 2026: 311}
DRAFT = {2017: 427, 2018: 426, 2019: 425, 2020: 423, 2021: 429, 2022: 428, 2023: 427, 2024: 425, 2025: 424, 2026: 423}
TEAMS = """Arizona Cardinals,Atlanta Falcons,Baltimore Ravens,Buffalo Bills,Carolina Panthers,Chicago Bears,
Cincinnati Bengals,Cleveland Browns,Dallas Cowboys,Denver Broncos,Detroit Lions,Green Bay Packers,Houston Texans,
Indianapolis Colts,Jacksonville Jaguars,Kansas City Chiefs,Las Vegas Raiders,Los Angeles Chargers,Los Angeles Rams,
Miami Dolphins,Minnesota Vikings,New England Patriots,New Orleans Saints,New York Giants,New York Jets,
Philadelphia Eagles,Pittsburgh Steelers,San Francisco 49ers,Seattle Seahawks,Tampa Bay Buccaneers,Tennessee Titans,
Washington Commanders""".replace("\n", "").split(",")
MONTHS = {m: i + 1 for i, m in enumerate("January February March April May June July August September October November December".split())}


def fetch(url, path):
    if not os.path.exists(path) or os.path.getsize(path) < 20000:
        subprocess.run(["curl", "-sSL", "--user-agent", "research-script/1.0", "--retry", "4", "--retry-delay", "5", "-o", path, url], check=False)
    return path


def key(name):
    s = re.sub(r"[^a-z ]", "", re.sub(r"\[.*?\]|\(.*?\)", "", str(name)).lower())
    return re.sub(r"\b(jr|sr|ii|iii|iv|v)\b", "", s).replace(" ", "")


def deals(path):
    """One row a deal and one row a man, club and season, from OverTheCap's records."""
    rows, seasons = [], []
    for r in pd.read_parquet(path).drop_duplicates("otc_id").itertuples():
        if r.season_history is None or r.contract_history is None:
            continue
        for y in r.season_history:
            if str(y["year"]).isdigit() and y["team"] != "Total" and y["cap_number"] is not None:
                seasons.append((r.otc_id, int(y["year"]), y["team"], y["prorated_bonus"], y["cap_number"], y["cash_paid"], y["option_bonus"] or 0))
        for c in r.contract_history:
            y = c["year_signed"]
            if y is not None and not np.isnan(y) and y > 0:
                rows.append((r.otc_id, r.player, c["contract_type"], c["team"], int(y), c["yrs"], c["apy"], c["guarantees"]))
    d = pd.DataFrame(rows, columns="id player type team y yrs apy gtd".split())
    d["share"] = d.apy / d.y.map(CAP)
    return d, pd.DataFrame(seasons, columns="id y team pro hit cash option".split())


def tables(work):
    """Every free agent table of the clubs' season pages."""
    jobs = []
    for y in range(2017, 2027):
        for t in TEAMS:
            n = t
            if t == "Las Vegas Raiders" and y < 2020:
                n = "Oakland Raiders"
            if t.startswith("Washington"):
                n = "Washington Redskins" if y < 2020 else "Washington Football Team" if y < 2022 else t
            jobs.append((y, t, f"https://en.wikipedia.org/wiki/{y}_{n.replace(' ', '_')}_season", os.path.join(work, f"{y}_{t.replace(' ', '_')}.html")))
    with cf.ThreadPoolExecutor(4) as pool:
        list(pool.map(lambda j: fetch(j[2], j[3]), jobs))
    out = []
    for y, t, _, path in jobs:
        try:
            found = pd.read_html(io.StringIO(open(path).read()))
        except (ValueError, OSError):
            continue
        for b in found:
            b.columns = [" ".join(dict.fromkeys(map(str, c))) if isinstance(c, tuple) else str(c) for c in b.columns]
            low = {c.lower(): c for c in b.columns}
            pick = lambda f: next((c for l, c in low.items() if f(l)), None)
            tag = pick(lambda l: "tag" in l or l in ("status", "type", "fa type"))
            date, who = pick(lambda l: "date" in l), pick(lambda l: "player" in l or l == "name")
            to = pick(lambda l: "team" in l)
            if tag and date and who and b[tag].astype(str).str.contains("FA").any():
                out += [(y, t, r[who], r[tag], r[date], r[to] if to else "") for r in b.to_dict("records")]
    return pd.DataFrame(out, columns="y old player tag date new".split())


def day(text):
    m = re.search("(" + "|".join(MONTHS) + r")\s+(\d+)", str(text))
    return MONTHS[m[1]] * 100 + int(m[2]) if m else np.nan


def signing(work, d):
    f = tables(work)
    f = f[f.tag.astype(str).str.strip().str.match(r"^UFA($|\[)") & f.player.notna()].copy()
    f["k"], f["d"], f["season"] = f.player.map(key), f.date.map(day), f.y - 1
    s = pd.concat(pd.read_csv(fetch(f"{NFLVERSE}/snap_counts/snap_counts_{y}.csv", os.path.join(work, f"snaps_{y}.csv"))) for y in range(2016, 2026))
    s = s[s.game_type == "REG"]
    s = s.assign(pct=s[["offense_pct", "defense_pct"]].max(axis=1)).groupby(["season", "player"]).pct.sum().reset_index()
    s["snaps"] = s.pct / np.where(s.season >= 2021, 17, 16)
    s["k"] = s.player.map(key)
    s = s.sort_values("snaps").drop_duplicates(["season", "k"], keep="last")
    m = f.merge(s[["season", "k", "snaps"]], on=["season", "k"], how="left").drop_duplicates(["y", "k"])
    x = d[~d.type.isin(["Practice", "UDFA", "Drafted"])].assign(k=d.player.map(key)).sort_values("apy").drop_duplicates(["y", "k"], keep="last")
    m = m.merge(x[["y", "k", "share"]], on=["y", "k"], how="left")
    op, dr = m.y.map(OPEN), m.y.map(DRAFT)
    by = {"before_the_league_year": m.d < op, "a_week_in": m.d <= op + 7, "two_weeks_in": m.d <= op + 15, "by_the_draft": m.d < dr, "by_june_1": m.d < 601, "by_the_first_game": m.d < 905}
    own = pd.Series([str(a).split("[")[0].split()[-1:] == o.split()[-1:] for a, o in zip(m.new, m.old)], index=m.index)

    def row(q):
        return {"men": int(q.sum()), **{k: round(float(v[q].mean()), 3) for k, v in by.items()}, "own_club": round(float(own[q].mean()), 3)}

    return {
        "everyone": row(m.y > 0),
        "by_share_of_the_seasons_snaps": {f"{int(c * 100)}%+": row(m.snaps >= c) for c in (0.5, 0.6, 0.65, 0.8)},
        "half_the_snaps_by_pay_over_the_cap": {f"{a * 100:g}-{b * 100:g}%": row((m.snaps >= 0.5) & (m.share > a) & (m.share <= b)) for a, b in ((0, 0.01), (0.01, 0.02), (0.02, 0.03), (0.03, 0.05), (0.05, 0.4))},
    }


def shape(d, s):
    m = d[(d.yrs >= 2) & (d.share >= 0.01) & d.type.isin(["UFA", "SFA", "Extension"])].merge(s, on=["id", "y", "team"])
    m = m[(m.hit > 0) & (m.cash > 0) & m.y.isin(CAP)]
    cap = m.y.map(CAP)
    m = m.assign(hit_1=m.hit / m.apy, cash_1=m.cash / m.apy, salary_1=(m.hit - m.pro) / cap)
    m["size"] = pd.cut(m.share, [0.01, 0.02, 0.03, 0.05, 0.08, 0.4], labels=["1-2%", "2-3%", "3-5%", "5-8%", "8%+"])
    m["era"] = pd.cut(m.y, [2010, 2014, 2017, 2020, 2022, 2026], labels=["2011-14", "2015-17", "2018-20", "2021-22", "2023-26"])
    out = {"deals": len(m)}
    for name, q in (("new_deals", m.type != "Extension"), ("extensions", m.type == "Extension")):
        out[name] = {}
        for (era, size), g in m[q].groupby(["era", "size"], observed=True):
            out[name].setdefault(era, {})[size] = {"deals": len(g), "cap_hit_over_apy": round(g.hit_1.median(), 2), "cash_over_apy": round(g.cash_1.median(), 2), "salary_over_cap": round(g.salary_1.median(), 4)}
    out["extensions_by_year"] = by_year(d, s)
    # The books: every man listed with his club that season, on his deal of the time.
    by = {i: g.sort_values("y") for i, g in d[d.type != "Practice"].groupby("id")}
    rows = []
    for r in s[(s.cash > 0) & s.y.isin(CAP)].itertuples():
        g = by.get(r.id)
        g = g[(g.y <= r.y) & (g.team == r.team)] if g is not None else None
        if g is not None and len(g) and g.iloc[-1].y + (g.iloc[-1].yrs or 1) + 1 >= r.y:
            rows.append((r.y, g.iloc[-1].apy, r.hit, r.cash, r.pro))
    b = pd.DataFrame(rows, columns=["y", "yearly_averages", "hits", "cash", "bonus_shares"])
    b = (b.groupby("y").sum().div(pd.Series(CAP), axis=0) / 32).round(3)
    out["books_over_cap_a_club"] = {int(y): v for y, v in b.loc[2016:].to_dict("index").items()}
    return out


def by_year(d, s):
    """Extensions at 3% of the cap or more signed in the last year of the old
    deal: what they count over their yearly average in the year of the
    signature and the three after it, and that year's cash, old salary in it:
    the middle deal, and the average under "mean" (what `signing_check` prints).
    Apart, those with an option bonus in the second year (since 2018; under
    "option_bonus", with its average size over the yearly average), and
    men up to four years after their first deal beside the veterans;
    `up_front` is the share that counts over 0.8 in the first year."""
    d = d.sort_values(["id", "y"])
    prev = d.groupby("id")[["y", "yrs", "apy"]].shift()
    old = d.assign(ends=prev.y + prev.yrs - 1, was=prev.apy / d.apy, first=d.y - d.groupby("id").y.transform("min") <= 4)
    m = old[(old.type == "Extension") & (old.yrs >= 2) & (old.share >= 0.03) & (old.ends == old.y) & old.y.isin(CAP)]
    at = s.groupby(["id", "y"])[["hit", "cash", "option"]].sum()
    rows = []
    for r in m.itertuples():
        x = [at.loc[(r.id, r.y + k)] / r.apy if (r.id, r.y + k) in at.index else None for k in range(4)]
        if x[0] is None or not 0 < x[0].hit < 3 or x[0].cash <= 0:
            continue
        hits = {f"hit_{k + 1}": v.hit if v is not None else np.nan for k, v in enumerate(x)}
        rows.append({"y": r.y, "share": r.share, "first": r.first, "was": r.was, "cash_1": x[0].cash, "option": x[1] is not None and x[1].option > 0.005, "option_2": x[1].option if x[1] is not None else 0.0, **hits})
    b = pd.DataFrame(rows)
    b["era"] = pd.cut(b.y, [2010, 2015, 2017, 2020, 2026], labels=["2011-15", "2016-17", "2018-20", "2021-26"])
    b["size"] = pd.cut(b.share, [0.0299, 0.05, 0.08, 0.4], labels=["3-5%", "5-8%", "8%+"])
    cols = ["was", "cash_1", "hit_1", "hit_2", "hit_3", "hit_4"]
    line = lambda g: {"deals": len(g), "up_front": round((g.hit_1 > 0.8).mean(), 2), "with_option": round(g.option.mean(), 2), **g[cols].median().round(2).to_dict(), "mean": g[cols].mean().round(2).to_dict()}
    out = {}
    for era, g in b.groupby("era", observed=True):
        out[era] = {"all": line(g), "without_option": line(g[~g.option]), "option_bonus": {who: line(q) | {"option_2": round(q.option_2.mean(), 2)} for who, q in (("off_a_rookie_deal", g[g.option & g["first"]]), ("veterans", g[g.option & ~g["first"]])) if len(q)}, "off_a_rookie_deal": line(g[g["first"]]), "veterans": line(g[~g["first"]])}
        out[era].update({size: line(q) for size, q in g.groupby("size", observed=True)})
    # The last year's deals carry their later years as written, before any
    # restructure: what a new AFM deal is read against.
    last = b[~b.option & (b.y == b.y.max())]
    out[f"{b.y.max()}_as_written"] = {"off_a_rookie_deal": line(last[last["first"]]), "veterans": line(last[~last["first"]])}
    return out


def main():
    work = sys.argv[1]
    os.makedirs(work, exist_ok=True)
    d, s = deals(fetch(f"{NFLVERSE}/contracts/historical_contracts.parquet", os.path.join(work, "contracts.parquet")))
    for name, data in (("nfl_deal_shape", shape(d, s)), ("nfl_free_agents", signing(work, d))):
        with open(os.path.join(HERE, f"{name}.json"), "w") as f:
            json.dump(data, f, indent=1)
            f.write("\n")


main()
