"""How many undrafted men become starters, Pro Bowlers and All-Pros, when, at
which positions and by which road.

Reads nflverse-data releases, saved in DOWNLOADS_DIR: `players.csv`,
`draft_picks.csv`, `advstats_season_def.csv`, `roster_weekly_YEAR.csv`
(2002-2025) and `snap_counts_YEAR.csv` (2013-2025); and two answers of Wikipedia's API
(action=query, prop=revisions, rvprop=content, rvslots=main, formatversion=2),
`ap.json` for the pages "YEAR All-Pro Team" of 2002-2025 and `pb.json` for
"YEAR Pro Bowl" of 2003-2022 and "YEAR Pro Bowl Games" of 2023-2026. Writes
data/real-world/undrafted_breakouts.json (`figures` says what each number is).

A man counts as undrafted when no file has a draft number for him. A starter
plays half his side's snaps over the whole season, missed games included. A
class is the men on a club's weekly list in the regular season at least once,
practice squad and reserve included, by the year they came into the league.
Kickers, punters and long snappers are left out unless a name says otherwise.

`tools/gen2/undrafted.py` reads the same figures from a world with `figures`.

Usage: python3 -I undrafted_breakouts.py DOWNLOADS_DIR [out.json]
Development checks only, never in-game tuning.
"""

import collections
import json
import re
import sys
import unicodedata

import numpy as np
import pandas as pd

GROUP = {
    "QB": "QB", "RB": "RB", "FB": "RB", "HB": "RB", "WR": "WR", "TE": "TE", "T": "OL", "G": "OL", "C": "OL",
    "OL": "OL", "OT": "OL", "OG": "OL", "IOL": "OL", "DE": "DL", "DT": "DL", "NT": "DL", "DL": "DL", "EDGE": "DL",
    "LB": "LB", "OLB": "LB", "ILB": "LB", "MLB": "LB", "CB": "DB", "DB": "DB", "S": "DB", "FS": "DB", "SS": "DB",
    "SAF": "DB", "K": "ST", "P": "ST", "LS": "ST",
}  # fmt: skip


def figures(m, classes, years, counted, squads=True):
    """Every figure of one league. `m` has a row a man and season: id, season,
    entry, pos (a group), undrafted, share (of his side's snaps over the
    season), pb, ap (1 first team, 2 second), active (weeks), squad (practice
    squad weeks). `classes` the first and last class followed, each for
    `years` seasons; `counted` the first and last season of the league-wide
    shares; `squads` whether the practice squad's weeks are known."""
    m = m.assign(nfl_year=m.season - m.entry + 1)
    special = m.pos == "ST"
    f = {}
    league = m[m.season.between(*counted)]
    seasons = counted[1] - counted[0] + 1
    st = league[(league.share >= 0.5) & (league.pos != "ST")]
    per = lambda n, d: round(float(n) / d, 2)  # noqa: E731
    hundred = lambda x: round(100.0 * float(x), 1) if len_ok(x) else 0.0  # noqa: E731
    f["starters a season"] = per(len(st), seasons)
    f["starters, undrafted in 100"] = hundred(st.undrafted.mean())
    for name, d in [("starters, undrafted in 100, by position", st)]:
        f[name] = {p: hundred(x) for p, x in d.groupby("pos").undrafted.mean().items()}
    for name, d in [
        ("All-Pro first team", league[league.ap == 1]),
        ("All-Pro second team", league[league.ap == 2]),
        ("Pro Bowl", league[league.pb > 0]),
    ]:
        d = d[d.pos != "ST"]
        f[f"{name}, undrafted a season"] = per(d.undrafted.sum(), seasons)
        f[f"{name}, undrafted in 100"] = hundred(d.undrafted.mean())
    lo, hi = classes
    n = hi - lo + 1
    c = m[m.entry.between(lo, hi) & m.nfl_year.between(1, years) & ~special]
    for name, d in [("undrafted", c[c.undrafted]), ("drafted", c[~c.undrafted])]:
        s = d[d.share >= 0.5]
        by = s.groupby("id").agg(first=("nfl_year", "min"), seasons=("season", "size"), pos=("pos", "first"))
        g = {
            "men": per(d.id.nunique(), n),
            "ever start a season": per(len(by), n),
            "start two or more": per((by.seasons >= 2).sum(), n),
            "start three or more": per((by.seasons >= 3).sum(), n),
            "Pro Bowlers": per(d[d.pb > 0].id.nunique(), n),
            "All-Pro first team": per(d[d.ap == 1].id.nunique(), n),
            "All-Pro, either team": per(d[d.ap > 0].id.nunique(), n),
            "first start season, in 100 by NFL year": {
                int(k): hundred(v) for k, v in by["first"].value_counts(normalize=True).sort_index().items()
            },
            "ever start, by position": {p: per(k, n) for p, k in by.groupby("pos").size().items()},
            "play six games or more, by NFL year": per_year(d[d.active >= 6], n, years),
            "on a list, by NFL year": per_year(d, n, years),
            "start, by NFL year": per_year(s, n, years),
            "a quarter of the snaps or more, by NFL year": per_year(d[d.share >= 0.25], n, years),
        }
        f[f"a class, first {years} years, {name}"] = g
        if not squads:
            continue
        squad = d[d.nfl_year <= d.id.map(by["first"])].groupby("id").squad.sum()
        g["starters with a week on a practice squad first, in 100"] = hundred((squad > 0).mean())
        g["starters with eight weeks or more there first, in 100"] = hundred((squad >= 8).mean())
    return f


def by_round(m, classes, years=5):
    """How many of a class start and how many play a quarter of the snaps in
    each NFL year, by the round they went in (`round`, 0 the undrafted)."""
    n = classes[1] - classes[0] + 1
    c = m.assign(year=m.season - m.entry + 1)
    c = c[c.entry.between(*classes) & c.year.between(1, years) & (c.pos != "ST")]
    out = {}
    for name, bar in [("start", 0.5), ("a quarter of the snaps or more", 0.25)]:
        g = c[c.share >= bar].groupby(["round", "year"]).id.nunique()
        out[name] = {
            "undrafted" if k == 0 else f"round {k}": [round(float(g.get((k, y), 0)) / n, 1) for y in range(1, years + 1)]
            for k in [*range(1, 8), 0]
        }
    return out


def len_ok(x):
    return x == x  # noqa: PLR0124 (a mean of nothing is not a number)


def per_year(d, n, years):
    k = d.groupby("nfl_year").id.nunique()
    return {y: round(float(k.get(y, 0)) / n, 1) for y in range(1, years + 1)}


def norm(n):
    if not isinstance(n, str):
        return "?"
    n = unicodedata.normalize("NFKD", n).encode("ascii", "ignore").decode().lower()
    n = re.sub(r"\(.*?\)", "", n)
    n = re.sub(r"[^a-z ]", "", n.replace("-", " "))
    return "".join(re.sub(r"\b(jr|sr|ii|iii|iv|v)\b", "", n).split())


LINK = re.compile(r"\[\[([^\]|]+)(?:\|([^\]]+))?\]\]")
TEMPLATE = re.compile(r"\{\{NFLplayer\|[^|]*\|\s*([^|}]+?)\s*[|}]")


def honours(folder, men, players):
    """The All-Pros and Pro Bowlers of each season, matched to nflverse's men
    by name among those on a club's list that season."""
    alias = collections.defaultdict(set)
    for r in players.itertuples():
        for n in (
            r.display_name,
            f"{r.football_name} {r.last_name}",
            f"{r.first_name} {r.last_name}",
            f"{r.common_first_name} {r.last_name}",
        ):
            alias[norm(n)].add(r.gsis_id)
    active = {y: dict(zip(g.id, g.active, strict=True)) for y, g in men.groupby("season")}

    def find(year, names):
        for n in names:
            hit = [i for i in sorted(alias.get(norm(n), ())) if i in active[year]]
            if hit:
                return max(hit, key=active[year].get)
        return None

    def pages(name):
        with open(f"{folder}/{name}.json") as f:
            return {p["title"]: p["revisions"][0]["slots"]["main"]["content"] for p in json.load(f)["query"]["pages"]}

    out = set()
    all_pro = pages("ap")
    for y in active:
        for part in re.split(r"<br */?>|\n", all_pro[f"{y} All-Pro Team"]):
            who, by = LINK.search(part), re.search(r"\(([^()]*AP[^()]*)\)\s*(?:<ref.*)?$|\((AP[^()]*)\)", part)
            if not who or not by:
                continue
            said = [x.strip() for x in (by.group(1) or by.group(2)).split(",")]
            first = any(x in ("AP", "AP-1", "AP-1t", "APt") for x in said)
            if first or any(x.startswith("AP-2") for x in said):
                out.add((y, find(y, [who.group(2) or who.group(1), who.group(1)]), "first" if first else "second"))
    for title, text in pages("pb").items():
        y = int(title[:4]) - 1
        if y not in active:
            continue
        start = re.search(r"\n== *(AFC|Rosters?|American|Full rosters?)[^=\n]*==", text).start()
        end = re.search(
            r"\n== *(Number of|References|Officials|Broadcast|Game summary|See also|Entertainment|Selected)[^=\n]*==",
            text[start + 5 :],
        )
        body = text[start : start + 5 + end.start() if end else None]
        names = [[x.group(2) or x.group(1), x.group(1)] for x in LINK.finditer(body)]
        names += [[x.group(1)] for x in TEMPLATE.finditer(body)]
        out |= {(y, find(y, n), "bowl") for n in names}
    h = pd.DataFrame([x for x in out if x[1]], columns=["season", "id", "kind"])
    return h.assign(yes=1).pivot_table(index=["season", "id"], columns="kind", values="yes", aggfunc="max", fill_value=0)


def real(folder):
    read = lambda name, **k: pd.read_csv(f"{folder}/{name}.csv", low_memory=False, **k)  # noqa: E731
    players, picks = read("players"), read("draft_picks")
    cols = ["season", "position", "depth_chart_position", "status", "gsis_id", "pfr_id", "week", "game_type",
            "entry_year", "draft_number"]  # fmt: skip
    w = pd.concat([read(f"roster_weekly_{y}", usecols=cols) for y in range(2002, 2026)])
    w = w[(w.game_type == "REG") & w.gsis_id.notna()].rename(columns={"gsis_id": "id"})
    w["pos"] = w.depth_chart_position.map(GROUP).fillna(w.position.map(GROUP))
    w["active"], w["squad"] = w.status == "ACT", w.status == "DEV"
    m = w.groupby(["season", "id"]).agg(
        pos=("pos", "first"), pfr=("pfr_id", "first"), entry=("entry_year", "first"), draft=("draft_number", "first"),
        active=("active", "sum"), squad=("squad", "sum"),
    ).reset_index()  # fmt: skip
    known = players.drop_duplicates("gsis_id").set_index("gsis_id")
    drafted = set(picks.gsis_id.dropna()) | set(known.index[known.draft_pick.notna()]) | set(m[m.draft.notna()].id)
    m["undrafted"] = ~m.id.isin(drafted)
    rounds = picks.dropna(subset=["gsis_id"]).drop_duplicates("gsis_id").set_index("gsis_id")["round"]
    m["round"] = m.id.map(rounds).fillna(0).astype(int).where(~m.undrafted, 0)
    m.loc[(m["round"] == 0) & ~m.undrafted, "round"] = 8
    entry = m.groupby("id").entry.min()
    came = entry.fillna(entry.index.to_series().map(known.rookie_season)).fillna(m.groupby("id").season.min())
    m["entry"] = m.id.map(came)
    m["pfr"] = m.pfr.fillna(m.id.map(known.pfr_id))
    s = pd.concat([read(f"snap_counts_{y}") for y in range(2013, 2026)])
    s = s[s.game_type == "REG"]
    s["share"] = s[["offense_pct", "defense_pct"]].max(axis=1).fillna(0) / np.where(s.season >= 2021, 17, 16)
    s = s.groupby(["season", "pfr_player_id"]).share.sum().reset_index().rename(columns={"pfr_player_id": "pfr"})
    m = m.merge(s, on=["season", "pfr"], how="left").fillna({"share": 0.0})
    m = m.merge(honours(folder, m, players), on=["season", "id"], how="left")
    m = m.fillna({"first": 0, "second": 0, "bowl": 0})
    m["ap"], m["pb"] = np.where(m["first"] > 0, 1, np.where(m["second"] > 0, 2, 0)), m.bowl
    return m


def edges_apart(folder, m):
    """Starters undrafted in 100 with the edge rushers out of the linebackers.
    Clubs in a three-man front list their edge rushers as linebackers, and the
    game never does. A listed linebacker with as many pressures as throws at
    him, or more, is an edge rusher (PFR's counts, from 2018)."""
    adv = pd.read_csv(f"{folder}/advstats_season_def.csv", low_memory=False)
    adv = adv.rename(columns={"pfr_id": "pfr"})[["season", "pfr", "prss", "tgt"]].drop_duplicates(["season", "pfr"])
    st = m[(m.share >= 0.5) & m.pos.isin(["LB", "DL"])].merge(adv, on=["season", "pfr"])
    st = st[st.tgt.notna()]
    lb = (st.pos == "LB") & (st.prss < st.tgt)
    share = lambda d: {"starters": len(d), "undrafted in 100": round(100 * float(d.undrafted.mean()), 1)}  # noqa: E731
    by = {int(y): round(100 * float(x), 1) for y, x in st[lb].groupby("season").undrafted.mean().items()}
    return {"LB": share(st[lb]), "DL": share(st[~lb]), "LB, by season": by}


def main(folder, out):
    m = real(folder)
    # The files count snaps from 2013 and practice squads from 2017.
    found = {
        "classes of 2013 to 2021": figures(m, (2013, 2021), 5, (2013, 2025), squads=False),
        "classes of 2013 to 2017": figures(m, (2013, 2017), 9, (2013, 2025), squads=False),
        "classes of 2017 to 2021": figures(m, (2017, 2021), 5, (2017, 2025)),
    }
    found["a class by round and NFL year, classes of 2013 to 2021"] = by_round(m, (2013, 2021))
    st = m[(m.share >= 0.5) & (m.pos != "ST")]
    found["starters, undrafted in 100, by season"] = {
        int(y): round(100 * float(x), 1) for y, x in st.groupby("season").undrafted.mean().items()
    }
    honoured = m[m.undrafted & (m.pos != "ST") & (m.entry >= 2002) & ((m.ap > 0) | (m.pb > 0))]
    first = (honoured.season - honoured.entry + 1).groupby(honoured.id).min()
    found["undrafted men first honoured, in 100 by NFL year, classes from 2002"] = {
        int(y): round(100 * float(x), 1) for y, x in first.value_counts(normalize=True).sort_index().items()
    }
    found["starters by position, edge rushers out of the linebackers, 2018 to 2025"] = edges_apart(folder, m)
    with open(out, "w") as f:
        json.dump(found, f, indent=1)
        f.write("\n")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else "data/real-world/undrafted_breakouts.json")
