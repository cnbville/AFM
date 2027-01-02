#!/usr/bin/env python3
"""What real NFL clubs paid for a man, how they built the offer, and where a
club's pick falls. Writes `trade_offers.json`, and sets `offer_check`'s rows
(what the game's clubs would pay) beside it.

  python3 -I trade_offers.py make <folder>
  python3 -I trade_offers.py read <offer_check csv> ...

The folder holds nflverse's open files: `trades.csv` (release tag `trades`),
`draft_picks.csv` (`draft_picks`), `historical_contracts.csv.gz` (`contracts`,
OverTheCap's records), `games.csv` (nfldata), `player_stats_season.csv` and
`stats_player_reg_2024.csv` to `_2026.csv` (`player_stats`, `stats_player`).

A price is in points of the classic draft chart (3,000 the first pick, 590 the
32nd, 20 a sixth): the picks a club gave for one man less the late ones that
came back with him, a pick at its own number where the order was set and at the
middle of its round where it wasn't, a draft further off as a round later. Only
trades of one man for picks count. His rank is his next deal's among his
position's deals in force (or, with none in two years, his own deal's) over the
league's starting places: 0.5 is the 16th quarterback or the 48th receiver.
"""
import collections
import csv
import datetime as dt
import gzip
import json
import math
import os
import statistics as st
import sys

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(HERE, "trade_offers.json")
CHART = [(1, 3000), (2, 2600), (3, 2200), (4, 1800), (5, 1700), (8, 1400), (10, 1300), (16, 1000), (20, 850), (24, 740),
         (32, 590), (40, 500), (48, 420), (64, 270), (80, 190), (96, 116), (112, 76), (128, 42), (160, 27), (192, 14),
         (224, 2), (260, 1), (400, .5)]
DRAFT = {2002: "04-20", 2003: "04-26", 2004: "04-24", 2005: "04-23", 2006: "04-29", 2007: "04-28", 2008: "04-26",
         2009: "04-25", 2010: "04-22", 2011: "04-28", 2012: "04-26", 2013: "04-25", 2014: "05-08", 2015: "04-30",
         2016: "04-28", 2017: "04-27", 2018: "04-26", 2019: "04-25", 2020: "04-23", 2021: "04-29", 2022: "04-28",
         2023: "04-27", 2024: "04-25", 2025: "04-24", 2026: "04-23"}
GROUP = {"QB": "QB", "RB": "RB", "FB": "RB", "WR": "WR", "TE": "TE", "LT": "OT", "RT": "OT", "T": "OT", "LG": "IOL",
         "RG": "IOL", "G": "IOL", "C": "IOL", "ED": "EDGE", "IDL": "DT", "LB": "LB", "CB": "CB", "S": "S"}
START = {"QB": 1, "RB": 1, "WR": 3, "TE": 1, "OT": 2, "IOL": 3, "EDGE": 2, "DT": 2, "LB": 2, "CB": 3, "S": 2}
RANKS = [(0, .1), (.1, .2), (.2, .35), (.35, .5), (.5, .75), (.75, 1), (1, 1.5)]
SIZES = [(0, 45), (45, 100), (100, 200), (200, 400), (400, 800), (800, 99999)]
NICK = {"ARI": "Cardinals", "ATL": "Falcons", "BAL": "Ravens", "BUF": "Bills", "CAR": "Panthers", "CHI": "Bears", "CIN": "Bengals",
        "CLE": "Browns", "DAL": "Cowboys", "DEN": "Broncos", "DET": "Lions", "GB": "Packers", "HOU": "Texans", "IND": "Colts",
        "JAX": "Jaguars", "KC": "Chiefs", "LA": "Rams", "LAC": "Chargers", "LV": "Raiders", "MIA": "Dolphins", "MIN": "Vikings",
        "NE": "Patriots", "NO": "Saints", "NYG": "Giants", "NYJ": "Jets", "PHI": "Eagles", "PIT": "Steelers", "SEA": "Seahawks",
        "SF": "49ers", "TB": "Buccaneers", "TEN": "Titans", "WAS": "Commanders"}
SAME = {"STL": "LA", "SL": "LA", "LAR": "LA", "SD": "LAC", "OAK": "LV", "LVR": "LV", "ARZ": "ARI", "BLT": "BAL", "CLV": "CLE",
        "HST": "HOU", "GNB": "GB", "KAN": "KC", "NWE": "NE", "NOR": "NO", "SFO": "SF", "TAM": "TB", "JAC": "JAX"}
# A position counts as dear when its five best paid cost a club 9% of the cap.
DEAR = .09


def classic(p):
    p = max(1, p)
    for (a, va), (b, vb) in zip(CHART, CHART[1:]):
        if p <= b:
            return va + (vb - va) * (p - a) / (b - a)
    return .5


def blank(x):
    return x in ("", "NA", None)


def team(t):
    return SAME.get(t, t)


def signed_with(club, t):
    """Whether a deal's club, as OverTheCap writes it, is this one."""
    t = team(t)
    return NICK.get(t) == club or t in [team(x) for x in club.split("/")]


def quart(v, *ps):
    v = sorted(v)
    return [round(v[min(len(v) - 1, int(p * len(v)))]) for p in ps]


class Real:
    """The files, and what the other parts read from them."""

    def __init__(self, folder):
        self.f = lambda n: os.path.join(folder, n)
        self.trades = collections.OrderedDict()
        for r in csv.DictReader(open(self.f("trades.csv"))):
            self.trades.setdefault(r["trade_id"], []).append(r)
        self.drafted = {}
        for r in csv.DictReader(open(self.f("draft_picks.csv"))):
            self.drafted.setdefault(r["pfr_player_id"], int(r["season"]))
        self.deals, self.ladder_ = collections.defaultdict(list), {}
        for r in csv.DictReader(gzip.open(self.f("historical_contracts.csv.gz"), "rt")):
            try:
                y, n, p = int(r["year_signed"]), int(float(r["years"])), float(r["apy_cap_pct"] or 0)
            except ValueError:
                continue
            if y:
                first = not blank(r.get("draft_year")) and str(y) == str(r["draft_year"]).split(".")[0]
                self.deals[r["player"]].append((y, n, p, GROUP.get(r["position"]), first, r["team"]))

    def ladder(self, g, y):
        """The veterans' deals in force at a position, best paid first."""
        if (g, y) not in self.ladder_:
            v = []
            for ds in self.deals.values():
                live = [d for d in ds if d[3] == g and d[0] <= y < d[0] + max(d[1], 1)]
                if live and not max(live, key=lambda d: d[:3])[4]:
                    v.append(max(live, key=lambda d: d[:3])[2])
            self.ladder_[g, y] = sorted(v, reverse=True)
        return self.ladder_[g, y]

    def points(self, r, day):
        """A pick's points on the day it was traded."""
        nxt = day.year if day <= dt.date.fromisoformat(f"{day.year}-{DRAFT[day.year]}") + dt.timedelta(days=2) else day.year + 1
        ahead = max(0, int(float(r["pick_season"])) - nxt)
        num = None if blank(r["pick_number"]) else float(r["pick_number"])
        rnd = int(float(r["pick_round"])) if not blank(r["pick_round"]) else 7 if num is None else int((num - 1) // 32) + 1
        mid = (rnd - .5) * 32
        slot = mid if num is None or ahead > 0 or day.month >= 7 else num
        return classic(slot + 32 * ahead), ahead

    def one_man(self, since=2011):
        """Each trade of one man for picks: what came for him and what went back with him."""
        for rows in self.trades.values():
            men = [r for r in rows if blank(r["pick_season"]) and r["pfr_name"]]
            picks = [r for r in rows if not blank(r["pick_season"])]
            day = dt.date.fromisoformat(rows[0]["trade_date"])
            if len(men) != 1 or len(picks) + 1 != len(rows) or day.year < since:
                continue
            m = men[0]
            if {r["gave"] for r in rows} | {r["received"] for r in rows} != {m["gave"], m["received"]}:
                continue
            came = [self.points(r, day) for r in picks if r["gave"] == m["received"]]
            back = [self.points(r, day) for r in picks if r["gave"] == m["gave"]]
            net = sum(p for p, _ in came) - sum(p for p, _ in back)
            if came and net > 0:
                yield m, day, net, came, back


def prices(real):
    """What a man brought by his rank at his position."""
    got = collections.defaultdict(list)
    for m, day, net, _, _ in real.one_man():
        name, year = m["pfr_name"], real.drafted.get(m["pfr_id"], 0)
        # The deal he was on, and the next he signed (one signed that year with
        # the club that bought him is the next).
        now = later = None
        for d in sorted((d for d in real.deals.get(name, []) if d[0] >= year), key=lambda d: d[0]):
            new = d[0] == day.year and signed_with(d[5], m["received"]) and not signed_with(d[5], m["gave"])
            if d[0] <= day.year and not new:
                now = d
            elif later is None and d[0] >= day.year:
                later = d
        d = later if later and later[0] - day.year <= 2 else now
        if not d or not d[3]:
            continue
        y = min(max(d[0], day.year), 2026)
        lad = real.ladder(d[3], y)
        s = (sum(x > d[2] for x in lad) + 1) / (32 * START[d[3]])
        dear = sum(real.ladder(d[3], min(day.year, 2026))[:5]) / 5 >= DEAR
        kind = "QB" if d[3] == "QB" else "dear" if dear else "cheap"
        for lo, hi in RANKS:
            if lo < s <= hi:
                got[kind, lo].append(net)
    out = {}
    for kind in ("dear", "cheap", "QB"):
        out[kind] = [{"rank": [lo, hi], "trades": len(got[kind, lo]), "quarter_middle_three_quarters_tenth_best": quart(got[kind, lo], .25, .5, .75, .9)}
                     for lo, hi in RANKS if got[kind, lo]]
    return out


def forms(real):
    """How many picks an offer holds and which, by its price."""
    rows = [(net, sorted((p for p, _ in came), reverse=True), back, [a for _, a in came]) for _, _, net, came, back in real.one_man()]
    out = []
    for lo, hi in SIZES:
        v = [r for r in rows if lo <= r[0] < hi]
        n, picks = len(v), sum(len(r[1]) for r in v)
        share = sorted(r[1][0] / sum(r[1]) for r in v)
        out.append({
            "points": [lo, hi], "trades": n,
            "one_two_three_four_picks": [round(sum(min(4, len(r[1])) == k for r in v) / n, 2) for k in (1, 2, 3, 4)],
            "a_late_pick_back": round(sum(bool(r[2]) for r in v) / n, 2),
            "picks_in_the_next_draft": round(sum(a == 0 for r in v for a in r[3]) / picks, 2),
            "picks_two_drafts_further_on": round(sum(a >= 2 for r in v for a in r[3]) / picks, 2),
            "best_picks_share_middle_and_tenth": [round(st.median(share), 2), round(share[n // 10], 2)]})
    return {"trades": len(rows), "by_price": out}


def passers(real):
    """Quarterbacks by their place among the league's passers over their last three seasons, and what they brought."""
    seen = collections.defaultdict(dict)

    def add(r, y):
        f = lambda k: 0. if blank(r.get(k)) else float(r[k])
        drops = f("attempts") + (f("sacks") or f("sacks_suffered"))
        if drops >= 20:
            a = seen[r["player_display_name"]].get(y, (0, 0))
            seen[r["player_display_name"]][y] = (a[0] + f("passing_epa") + f("rushing_epa"), a[1] + drops + .6 * f("carries"))

    for r in csv.DictReader(open(real.f("player_stats_season.csv"))):
        if r["season_type"] == "REG" and int(r["season"]) <= 2023:
            add(r, int(r["season"]))
    for y in (2024, 2025, 2026):
        for r in csv.DictReader(open(real.f(f"stats_player_reg_{y}.csv"))):
            add(r, y)

    def form(n, y):
        e = d = 0
        for k, w in enumerate((1, .55, .3)):
            x = seen[n].get(y - k)
            if x:
                e, d = e + w * x[0], d + w * x[1]
        return None if d < 60 else (e - .12 * 220) / (d + 220)

    order, out = {}, []
    for rows in real.trades.values():
        day = dt.date.fromisoformat(rows[0]["trade_date"])
        y = day.year - 1
        for m in rows:
            n = m["pfr_name"]
            if day.year < 2002 or not blank(m["pick_season"]) or n not in seen:
                continue
            if not any(d[3] == "QB" for d in real.deals.get(n, [])):
                continue
            if y not in order:
                v = [(form(x, y), x) for x in list(seen) if form(x, y) is not None and (seen[x].get(y) or seen[x].get(y - 1))]
                order[y] = [x for _, x in sorted(v, reverse=True)]
            if n not in order[y] or order[y].index(n) >= 40:
                continue
            came = [r for r in rows if r["gave"] == m["received"]]
            back = [r for r in rows if r["gave"] == m["gave"] and r is not m]
            pts = lambda v: sum(real.points(r, day)[0] for r in v if not blank(r["pick_season"]))
            men = lambda v: [r["pfr_name"] for r in v if blank(r["pick_season"]) and r["pfr_name"]]
            out.append({"year": day.year, "name": n, "place": order[y].index(n) + 1, "points": round(pts(came) - pts(back)),
                        "men_for_him": men(came), "men_with_him": men(back)})
    out.sort(key=lambda r: (r["place"], -r["points"]))
    alone = [r for r in out if not r["men_for_him"] and not r["men_with_him"] and r["points"] > 0]
    by = []
    for lo, hi in ((1, 10), (11, 20), (21, 30), (31, 40)):
        v = [r["points"] for r in alone if lo <= r["place"] <= hi]
        by.append({"places": [lo, hi], "trades": len(v), "quarter_middle_three_quarters": quart(v, .25, .5, .75), "mean": round(st.mean(v))})
    return {"by_place": by, "trades": out}


def falls(real):
    """Where a club's first-round pick falls, from what is known of the club before."""
    won, lines, games, left = (collections.defaultdict(dict) for _ in range(4))
    for g in csv.DictReader(open(real.f("games.csv"))):
        if blank(g["home_score"]):
            continue
        y, h, a = int(g["season"]), team(g["home_team"]), team(g["away_team"])
        m = int(g["home_score"]) - int(g["away_score"])
        if g["game_type"] == "REG":
            for t, s in ((h, m), (a, -m)):
                w, n = won[y].get(t, (0, 0))
                won[y][t] = (w + (1 if s > 0 else .5 if s == 0 else 0), n + 1)
            games[y].setdefault("g", []).append((int(g["week"]), h, a, m))
            if not blank(g["spread_line"]):
                f = float(g["spread_line"]) - (2.2 if g["location"] == "Home" else 0)
                lines[y].setdefault(h, []).append((int(g["week"]), a, f))
                lines[y].setdefault(a, []).append((int(g["week"]), h, -f))
        else:
            r = {"WC": 1, "DIV": 2, "CON": 3, "SB": 4}[g["game_type"]]
            w, l = (h, a) if m > 0 else (a, h)
            left[y][l] = r
            if r == 4:
                left[y][w] = 5
    years = [y for y in sorted(won) if 2002 <= y <= 2025 and len(left[y]) >= 12]
    slot = {}
    for y in years:
        order = sorted(won[y], key=lambda t: (left[y].get(t, 0), won[y][t][0] / won[y][t][1], t))
        slot[y] = {t: k + 1 for k, t in enumerate(order)}

    def corr(p):
        x, z = [a for a, _ in p], [b for _, b in p]
        mx, mz = st.mean(x), st.mean(z)
        return sum((a - mx) * (b - mz) for a, b in p) / math.sqrt(sum((a - mx) ** 2 for a in x) * sum((b - mz) ** 2 for b in z))

    def market(y):
        """Each club's strength as September's lines have it."""
        r = {t: 0. for t in won[y]}
        for _ in range(60):
            n = {}
            for t in r:
                v = [f + r[o] for w, o, f in lines[y].get(t, []) if w <= 4]
                n[t] = sum(v) / (len(v) + .15) if v else 0
            m = st.mean(n.values())
            r = {t: n[t] - m for t in r}
        return r

    reads = {y: market(y) for y in years}
    later = [round(corr([(reads[y][t], slot[y + k][t]) for y in years if y + k in slot for t in slot[y + k] if t in reads[y]]), 2)
             for k in range(4)]
    p = sorted((reads[y][t], slot[y][t]) for y in years for t in slot[y])
    fifths = []
    for k in range(5):
        v = sorted(b for _, b in p[k * len(p) // 5:(k + 1) * len(p) // 5])
        fifths.append({"mean": round(st.mean(v), 1), "middle_half": [v[len(v) // 4], v[3 * len(v) // 4]]})
    so_far = {}
    for week in (2, 4, 6, 8, 10, 12, 14, 16):
        q = []
        for y in years:
            w = collections.defaultdict(lambda: [0, 0])
            for k, h, a, m in games[y]["g"]:
                if k <= week:
                    for t, s in ((h, m), (a, -m)):
                        w[t][0] += 1 if s > 0 else .5 if s == 0 else 0
                        w[t][1] += 1
            q += [(w[t][0] / max(1, w[t][1]), slot[y][t]) for t in slot[y]]
        so_far[str(week)] = round(corr(q), 2)
    return {"seasons": [years[0], years[-1]],
            "septembers_lines_against_the_slot_that_season_and_the_next_three": [abs(x) for x in later],
            "slot_by_fifth_of_septembers_lines_worst_first": fifths,
            "record_after_a_week_against_the_slot": {k: abs(v) for k, v in so_far.items()}}


def make(folder):
    real = Real(folder)
    out = {
        "what": "What real NFL clubs paid for one man in picks (classic chart points), how they built the offer and where a club's first falls. Made by scripts/trade_offers.py; its head says how each is counted.",
        "sources": "nflverse trades, draft_picks, contracts (OverTheCap), player stats; nfldata games.csv",
        "price_by_rank_2011_2026": prices(real), "offers_2011_2026": forms(real),
        "quarterbacks_2002_2026": passers(real), "where_a_first_falls": falls(real)}
    with open(OUT, "w") as f:
        json.dump(out, f, indent=1)
        f.write("\n")
    print(json.dumps({k: v for k, v in out.items() if k != "quarterbacks_2002_2026"}, indent=1)[:6000])
    print(json.dumps(out["quarterbacks_2002_2026"]["by_place"]))


def read(files):
    """The game's clubs beside the real ones, from `offer_check`'s rows."""
    real = json.load(open(OUT))
    for name in files:
        rows = []
        for r in csv.DictReader(open(name)):
            if r["pos"] in START:
                words = ("pos", "club", "mode", "pay", "kind", "picks", "given", "buyer")
                r = {k: v if k in words else float(v) for k, v in r.items()}
                r["s"] = r["rank"] / (32 * START[r["pos"]])
                r["each"] = [float(x) for x in (r["given"] or "").split("/") if x]
                rows.append(r)
        top = {}
        for p in START:
            v = sorted((r["going"] for r in rows if r["pos"] == p), reverse=True)[:5]
            top[p] = sum(v) / max(1, len(v))
        print(f"== {name}: {len(rows)} men; what a veteran goes for in picks when his club puts him up and somebody pays what it asks, beside what real ones brought (quarter, middle, three quarters, best tenth)")
        for kind in ("dear", "cheap", "QB"):
            for b in real["price_by_rank_2011_2026"][kind]:
                lo, hi = b["rank"]
                men = [r for r in rows if lo < r["s"] <= hi and r["kind"] not in ("Rookie", "Undrafted")
                       and ("QB" if r["pos"] == "QB" else "dear" if top[r["pos"]] >= DEAR else "cheap") == kind]
                v = [r["sale"] for r in men if r["each"]]
                if v:
                    print(f"  {kind:<5} rank {lo:.2f}-{hi:<4} {len(v):>3} of {len(men):>3} men {quart(v, .25, .5, .75, .9)}  real {b['trades']:>3} trades {b['quarter_middle_three_quarters_tenth_best']}")
        for b in real["offers_2011_2026"]["by_price"]:
            lo, hi = b["points"]
            v = [r for r in rows if r["each"] and lo <= r["sale"] < hi]
            if v:
                share = sorted(max(r["each"]) / sum(r["each"]) for r in v)
                n = [round(sum(min(4, len(r["each"])) == k for r in v) / len(v), 2) for k in (1, 2, 3, 4)]
                back = round(sum(r["late"] > 0 for r in v) / len(v), 2)
                best = [round(st.median(share), 2), round(share[len(share) // 10], 2)]
                print(f"  offers of {lo}-{hi} points: {len(v)}, picks 1/2/3/4+ {n}, a late one back {back}, the best pick's share {best}"
                      f"  real {b['trades']}: {b['one_two_three_four_picks']}, {b['a_late_pick_back']}, {b['best_picks_share_middle_and_tenth']}")


if __name__ == "__main__":
    if sys.argv[1:2] == ["make"] and len(sys.argv) == 3:
        make(sys.argv[2])
    elif sys.argv[1:2] == ["read"] and len(sys.argv) > 2:
        read(sys.argv[2:])
    else:
        sys.exit(__doc__)
