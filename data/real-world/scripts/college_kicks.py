"""FBS punts, place kicks and kickoff returns, 2022-2025, for the engine's
college kicking game (kicking lane, 2026-12-24).

Input: cfbfastR play by play, play_by_play_YEAR.parquet, in the folder given
  (https://github.com/sportsdataverse/sportsdataverse-data/releases/tag/cfbfastR_cfb_pbp).
Usage: python3 -I college_kicks.py <folder> [out.json]

Kept: kicks by an FBS team in a game between two FBS teams. A punt is
returned when the text says so ("returns for", no gain included). One with
no word on what became of it lay dead in the field, as "downed" ones did.
Extra points aren't plays in this source (the scoring play's text carries
them), so they are read from the touchdown's text.
"""
import json
import re
import sys

import pandas as pd

COLS = ["play_type", "play_text", "yards_to_goal", "yds_punted", "yds_punt_return", "yds_fg",
        "yds_kickoff", "yds_kickoff_return", "offense_play", "home", "home_team_division",
        "away_team_division", "game_id", "period", "season"]


def dist(xs, cuts):
    s = pd.Series(xs, dtype=float)
    out = {"n": int(len(s)), "mean": round(s.mean(), 2)}
    for q in (0.1, 0.25, 0.5, 0.75, 0.9, 0.95, 0.99):
        out[f"q{int(q * 100)}"] = round(s.quantile(q), 1)
    for c in cuts:
        out[f"{c}+"] = round((s >= c).mean(), 4)
    return out


def main(folder, out):
    ds = []
    for y in (2022, 2023, 2024, 2025):
        d = pd.read_parquet(f"{folder}/cfb_{y}.parquet", columns=COLS)
        ds.append(d[(d.home_team_division == "fbs") & (d.away_team_division == "fbs")])
    d = pd.concat(ds)
    t = d.play_text.fillna("").astype(str)
    ty = d.play_type.fillna("").astype(str)
    res = {"source": "cfbfastR play by play 2022-2025, games between FBS teams", "games": int(d.game_id.nunique())}

    p = d[ty.str.contains("Punt") & ~t.str.contains("pass complete|rush for| run for", case=False)].copy()
    p["text"] = p.play_text.fillna("").str.lower()
    p["blocked"] = p.play_type.str.contains("Blocked") | p.text.str.contains("blocked")
    p["gross"] = pd.to_numeric(p.yds_punted, errors="coerce")
    p["ret"] = p.text.str.extract(r"returns? for (?:a )?(loss of )?(no gain|\d+)").apply(
        lambda r: None if pd.isna(r[1]) else (0 if r[1] == "no gain" else (-1 if isinstance(r[0], str) else 1) * int(r[1])), axis=1)
    k = p[~p.blocked & p.gross.notna() & ~p.text.str.contains("no play|penalty")].copy()

    def kind(r):
        if "touchback" in r.text:
            return "touchback"
        if "fair catch" in r.text:
            return "fair_catch"
        if "out-of-bounds" in r.text or "out of bounds" in r.text:
            return "out_of_bounds"
        if "muff" in r.text or "fumble" in r.text:
            return "muff"
        if r.ret is not None and r.ret == r.ret:
            return "returned"
        return "downed"

    k["kind"] = k.apply(kind, axis=1)
    k["land"] = k.yards_to_goal - k.gross

    def punts(x):
        r = x[x.kind == "returned"].ret
        o = {"n": int(len(x)), "gross": round(x.gross.mean(), 2)}
        o.update({a: round((x.kind == a).mean(), 4) for a in
                  ("returned", "fair_catch", "downed", "out_of_bounds", "touchback", "muff")})
        o["net"] = round((x.gross - x.ret.fillna(0) - 20 * (x.kind == "touchback")).mean(), 2)
        o["return_yards"] = dist(r, (10, 20, 40))
        o["return_td_per_100_punts"] = round(100 * x.text.str.contains("for a td|touchdown").mean(), 3)
        return o

    res["punts"] = {"all": punts(k), "blocked_share": round(p.blocked.mean(), 4)}
    res["punts"]["by_season"] = {str(int(y)): punts(x) for y, x in k.groupby("season")}
    res["punts"]["by_line"] = {n: punts(k[(k.yards_to_goal >= a) & (k.yards_to_goal < b)]) for n, a, b in
                               (("own_1_19", 81, 100), ("own_20_38", 62, 81), ("own_39_50", 50, 62), ("their_side", 25, 50))}
    res["punts"]["by_landing"] = {n: punts(k[(k.land >= a) & (k.land < b)]) for n, a, b in
                                  (("0-9", -20, 10), ("10-19", 10, 20), ("20-29", 20, 30), ("30-39", 30, 40), ("40+", 40, 99))}
    res["punts"]["gross_dist"] = dist(k[k.yards_to_goal >= 70].gross, (40, 50, 60))

    f = d[ty.str.contains("Field Goal")].copy()
    f["dist"] = pd.to_numeric(f.play_text.str.extract(r"(\d+)\s*(?:yd|yard)s?", flags=re.I)[0], errors="coerce")
    f = f[f.dist.between(17, 70)]
    f["made"] = f.play_type.eq("Field Goal Good")
    f["blk"] = f.play_type.str.contains("Blocked") | f.play_text.str.contains("block", case=False)
    f["blk"] &= ~f.made
    res["field_goals"] = {"all": {"n": int(len(f)), "made": round(f.made.mean(), 4), "blocked": round(f.blk.mean(), 4)}}
    for a, b in ((17, 25), (25, 30), (30, 35), (35, 40), (40, 45), (45, 50), (50, 70)):
        x = f[(f.dist >= a) & (f.dist < b)]
        res["field_goals"][f"{a}-{b - 1}"] = {"n": int(len(x)), "made": round(x.made.mean(), 4), "blocked": round(x.blk.mean(), 4)}
    res["field_goals"]["by_season_blocked"] = {str(int(y)): [int(len(x)), round(x.blk.mean(), 4)] for y, x in f.groupby("season")}

    td = t[ty.str.contains("Touchdown") & t.str.contains(r"KICK|PAT", regex=True, case=False)]
    good = td.str.contains(r"\([^)]*KICK\)", regex=True, case=False)
    miss = td.str.contains(r"PAT (?:MISSED|failed)|KICK FAILED|PAT BLOCKED|KICK BLOCKED|missed", regex=True, case=False)
    blk = td.str.contains(r"PAT BLOCKED|KICK BLOCKED|pat blocked", regex=True, case=False)
    n = int((good | miss | blk).sum())
    res["extra_points"] = {"n": n, "made": round(float((good & ~miss & ~blk).sum()) / n, 4),
                           "blocked": round(float(blk.sum()) / n, 4)}

    q = d[ty.str.contains("Kickoff")].copy()
    q["text"] = q.play_text.fillna("").str.lower()
    q["ret"] = q.text.str.extract(r"returns? for (?:a )?(loss of )?(no gain|\d+)").apply(
        lambda r: None if pd.isna(r[1]) else (0 if r[1] == "no gain" else (-1 if isinstance(r[0], str) else 1) * int(r[1])), axis=1)
    q = q[~q.text.str.contains("penalty|no play|on-side|onside|fumble")]
    r = q[q.ret.notna()]
    kd = lambda r, q: {**dist(r.ret, (20, 30, 40, 50)), "td_per_100_returns": round(100 * r.play_type.str.contains("Touchdown").mean(), 3),
                       "returned": round(len(r) / len(q), 4)}
    res["kickoffs"] = {"all": kd(r, q), **{str(int(y)): kd(x, q[q.season == y]) for y, x in r.groupby("season")}}
    json.dump(res, open(out, "w"), indent=1)
    print(json.dumps(res, indent=1))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else "college_kicks.json")
