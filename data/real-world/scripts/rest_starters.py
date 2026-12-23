"""Who NFL teams rest once a game changes nothing, and when a beaten team starts its young quarterback.

Usage: python3 -I scripts/rest_starters.py [DIR] [OUT]   (from data/real-world; downloads into DIR, writes OUT)
Sources (nflverse): nfldata games.csv; nflverse-data snap_counts, injuries, depth_charts (2015-2024) and players.
Seasons 2015-2025, regular season.

What a team still plays for is read before each game day of the last nine weeks: the games left are flipped like coins
DRAWS times and each team keeps every seed it got (head to head, division and conference records break ties, then a
coin). "locked": one seed only; "seed_only": in, with its bye and its home game settled; "place_open": in, with one of
them open; "out": in fewer than 1 in 50; "alive": the rest.
A regular played 60% or more of his side's snaps over the last five games (three at least) and a quarter of them last
week. "Short": under half of that share this week; "sat": no snap. Men listed out or doubtful are left out.
The young quarterback: a team out of the race behind a healthy starter in his fourth year or later, with a healthy
quarterback on its depth chart in his first three years and under 16 career starts. The share of weeks one gets the
next start, by the draft round of the highest pick among them.
"""
import collections, json, os, random, sys, urllib.request
import numpy as np, pandas as pd

ARGS = [a for a in sys.argv[1:] if not a.startswith("-")]
D = ARGS[0] if ARGS else "/tmp/nfl"
HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = ARGS[1] if len(ARGS) > 1 else os.path.join(HERE, "rest_starters.json")
YEARS, DRAWS = range(2015, 2026), 200
REL = "https://github.com/nflverse/nflverse-data/releases/download/"
FIX = {"OAK": "LV", "SD": "LAC", "STL": "LA"}
DIVS = {"AE": "BUF MIA NE NYJ", "AN": "BAL CIN CLE PIT", "AS": "HOU IND JAX TEN", "AW": "DEN KC LAC LV",
        "NE": "DAL NYG PHI WAS", "NN": "CHI DET GB MIN", "NS": "ATL CAR NO TB", "NW": "ARI LA SF SEA"}
DIV = {t: d for d, ts in DIVS.items() for t in ts.split()}
RND = random.Random(5)


def table(name, url):
    path = os.path.join(D, name)
    if not os.path.exists(path):
        os.makedirs(D, exist_ok=True)
        urllib.request.urlretrieve(url, path)
    return pd.read_csv(path, low_memory=False)


def by_year(kind, years=YEARS):
    d = pd.concat([table(f"{kind}_{y}.csv", f"{REL}{kind}/{kind}_{y}.csv") for y in years])
    return d.assign(team=d["club_code" if kind == "depth_charts" else "team"].replace(FIX))


def seeds(res, per):
    won, n, div, conf = (collections.Counter() for _ in range(4))
    met = collections.Counter()
    for h, a, r in res:
        x = 1 if r > 0 else 0.5 if r == 0 else 0
        for t, o, v in ((h, a, x), (a, h, 1 - x)):
            n[t] += 1
            won[t] += v
            met[t, o] += v - 0.5
            div[t] += (v - 0.5) * (DIV[t] == DIV[o])
            conf[t] += (v - 0.5) * (DIV[t][0] == DIV[o][0])

    def order(ts, wild):
        by = collections.defaultdict(list)
        for t in ts:
            by[round(won[t] / max(1, n[t]), 6)].append(t)
        out = []
        for k in sorted(by, reverse=True):
            key = lambda t: (sum(met[t, o] for o in by[k]), 0 if wild else div[t], conf[t], RND.random())
            out += sorted(by[k], key=key, reverse=True)
        return out

    s = {}
    for c in "AN":
        top = [order([t for t in DIV if DIV[t] == c + d], False)[0] for d in "ENSW"]
        rest = [t for t in DIV if DIV[t][0] == c and t not in top]
        for i, t in enumerate((order(top, True) + order(rest, True))[:per]):
            s[t] = i + 1
    return s


def races(g):
    """(season, week, team): (what it plays for, weeks left)."""
    out = {}
    for y, gy in g.groupby("season"):
        last, per, bye = gy.week.max(), 7 if y >= 2020 else 6, 1 if y >= 2020 else 2
        for day, gd in gy[gy.week > last - 9].groupby("gameday"):
            done = [(r.home_team, r.away_team, r.result) for r in gy[gy.gameday < day].itertuples()]
            left = [(r.home_team, r.away_team) for r in gy[gy.gameday >= day].itertuples()]
            got = collections.defaultdict(list)
            for _ in range(DRAWS):
                s = seeds(done + [(h, a, RND.choice((1, -1))) for h, a in left], per)
                for t in DIV:
                    got[t].append(s.get(t, 99))
            for r in gd.itertuples():
                for t in (r.home_team, r.away_team):
                    v = got[t]
                    tiers = {0 if x <= bye else 1 if x <= 4 else 2 for x in v}
                    share = sum(x < 99 for x in v) / len(v)
                    k = ("out" if share < 0.02 else "alive" if share < 1 else "locked" if len(set(v)) == 1
                         else "seed_only" if len(tiers) == 1 else "place_open")
                    out[y, r.week, t] = (k, last - r.week)
        print(y, "races read", file=sys.stderr)
    return out


def regulars(race, inj, players):
    sn = by_year("snap_counts")
    sn = sn[sn.game_type == "REG"]
    sn = sn.assign(pct=sn[["offense_pct", "defense_pct"]].max(axis=1))
    sn = sn[~sn.position.isin(["K", "P", "LS"])]
    gsis = players.drop_duplicates("pfr_id").set_index("pfr_id").gsis_id
    rows = []
    for (y, t), d in sn.groupby(["season", "team"]):
        weeks, pos = sorted(d.week.unique()), d.groupby("pfr_player_id").position.first()
        p = d.pivot_table(index="pfr_player_id", columns="week", values="pct", aggfunc="max")
        for w in weeks[5:]:
            r = race.get((y, w, t))
            if r is None:
                continue
            prev = p[[x for x in weeks if x < w][-5:]]
            use = prev.mean(axis=1)
            for i in use.index[(use >= 0.6) & (prev.notna().sum(axis=1) >= 3) & (prev.iloc[:, -1].fillna(0) >= 0.25)]:
                now = p.loc[i].get(w)
                now = 0.0 if pd.isna(now) else now
                if inj.get((y, w, t, gsis.get(i))) not in ("Out", "Doubtful"):
                    rows.append((y, w, t, *r, pos[i], now < 0.5 * use[i], now == 0))
    return pd.DataFrame(rows, columns="season week team race left pos short sat".split())


def young(race, inj, players, g):
    P = players.drop_duplicates("gsis_id").set_index("gsis_id")
    sides = [g[["season", "week", f"{s}_team", f"{s}_qb_id"]].set_axis(["season", "week", "team", "qb"], axis=1)
             for s in ("home", "away")]
    q = pd.concat(sides).sort_values(["season", "week"])
    q["starts"] = q.groupby("qb").cumcount()
    q = q[q.season >= 2015]
    starts = {}
    for r in q.itertuples():
        starts.setdefault(r.qb, []).append((r.season, r.week))
    count = lambda i, y, w: sum(x < (y, w) for x in starts.get(i, []))
    dc = by_year("depth_charts", range(2015, 2025))
    dc = dc[(dc.position == "QB") & (dc.game_type == "REG")]
    chart = dc.groupby(["season", "week", "team"]).gsis_id.agg(set).to_dict()
    year = lambda i, y: y - P.rookie_season.get(i, np.nan)
    rows = []
    for (y, t), d in q.groupby(["season", "team"]):
        d = d.reset_index(drop=True)
        for a, b in zip(d.itertuples(), d[1:].itertuples()):
            k = race.get((y, b.week, t))
            fit = lambda i: inj.get((y, b.week, t, i)) not in ("Out", "Doubtful")
            if k is None or k[0] != "out" or not year(a.qb, y) >= 3 or not fit(a.qb):
                continue
            men = [i for i in chart.get((y, b.week, t), ()) if i != a.qb and year(i, y) <= 2 and fit(i)
                   and count(i, y, b.week) < 16]
            if men:
                rows.append((y, t, min(P.draft_round.get(i, 9) if P.draft_round.get(i, 9) == P.draft_round.get(i, 9)
                                       else 9 for i in men), b.qb in men))
    return pd.DataFrame(rows, columns="season team round starts".split())


def main():
    g = table("games.csv", "https://raw.githubusercontent.com/nflverse/nfldata/master/data/games.csv")
    g = g[g.game_type == "REG"].copy()
    for c in ("home_team", "away_team"):
        g[c] = g[c].replace(FIX)
    players = table("players.csv", REL + "players/players.csv")
    inj = by_year("injuries")
    inj = {(r.season, r.week, r.team, r.gsis_id): r.report_status for r in inj.itertuples()}
    race = races(g[g.season.isin(YEARS)])
    o = regulars(race, inj, players)
    o["era"] = np.where(o.season >= 2020, "2020_on", "to_2019")

    def read(x):
        club = x.groupby(["season", "team"]).short.mean()
        qb = x[x.pos == "QB"]
        r = lambda v: round(float(v), 3)
        return dict(clubs=len(club), short=r(club.mean()), none=r((club < 0.15).mean()), most=r((club >= 0.6).mean()),
                    sat=r(x.sat.mean()), qb_short=r(qb.short.mean()), qb_sat=r(qb.sat.mean()),
                    short_by_era={k: r(v.groupby(["season", "team"]).short.mean().mean()) for k, v in x.groupby("era")})

    y = young(race, inj, players, g)
    band = pd.cut(y["round"], [0, 2, 5, 9], labels=["round_1_2", "round_3_5", "later"])
    out = {
        "about": "NFL regulars held back late in the season by what the team still played for, and beaten teams' "
                 "young quarterbacks (scripts/rest_starters.py says how each is read). Development checks only.",
        "years": "2015-2025",
        "last_week": {k: read(x) for k, x in o[o.left == 0].groupby("race")},
        "week_before": {k: read(x) for k, x in o[o.left == 1].groupby("race")},
        "young_qb": {**{k: round(float(v.starts.mean()), 3) for k, v in y.groupby(band, observed=True)},
                     "club_weeks": {k: len(v) for k, v in y.groupby(band, observed=True)},
                     "club_seasons": round(float(y.groupby(["season", "team"]).starts.max().mean()), 3),
                     "years": "2015-2024"},
    }
    with open(OUT, "w") as f:
        json.dump(out, f, indent=1)
        f.write("\n")


main()
