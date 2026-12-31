"""Real NFL runs from player tracking: where the line stands, where a back is
first hit, how far he goes after it, and how tosses and jet sweeps reach the
edge.

python3 -I run_tracking.py <tracking folder> <out.json>
<tracking folder> holds plays.csv, players.csv, player_play.csv and
tracking_week_N.csv for the weeks to read (the NFL's Big Data Bowl 2025, 2022,
positions ten times a second). None of PFF's columns are read.
"""
import glob
import json
import sys

import polars as pl

TRACK, OUT = sys.argv[1].rstrip("/") + "/", sys.argv[2]
K = ["gameId", "playId"]
C = pl.col
text = lambda f: pl.read_csv(TRACK + f, infer_schema_length=0)

plays = text("plays.csv").filter(
    (C("isDropback") == "FALSE") & (C("playNullifiedByPenalty") == "N") & (C("qbKneel") != "1") & (C("qbSneak") != "TRUE")
)
men = text("players.csv").select("nflId", "position")
runs = (
    text("player_play.csv").filter(C("hadRushAttempt") == "1")
    .select(*K, C("nflId").alias("carrier")).join(men.rename({"nflId": "carrier", "position": "his"}), on="carrier")
    .join(plays.select(*K, C("yardsGained").cast(pl.Float64).alias("yards")), on=K)
)
weeks = sorted(glob.glob(TRACK + "tracking_week_*.csv"))
t = pl.concat([
    pl.scan_csv(w, infer_schema_length=0)
    .filter(C("frameType") != "BEFORE_SNAP")
    .select(*K, "nflId", "frameId", "frameType", "club", "playDirection", "x", "y", "event")
    .join(runs.lazy().select(K), on=K, how="semi").collect(engine="streaming")
    for w in weeks
]).with_columns(C("x", "y").cast(pl.Float64), C("frameId").cast(pl.Int64))
left = C("playDirection") == "left"
t = t.with_columns(x=pl.when(left).then(120 - C("x")).otherwise(C("x")), y=pl.when(left).then(53.33 - C("y")).otherwise(C("y")))
snap = t.filter((C("frameType") == "SNAP") & (C("club") == "football")).select(*K, C("frameId").alias("f0"), C("x").alias("los"), C("y").alias("by")).unique(K)
ball = t.filter(C("club") == "football").select(*K, "frameId", C("x").alias("bx"), C("y").alias("bball"))
t = t.filter(C("club") != "football").join(snap, on=K).with_columns(
    t=(C("frameId") - C("f0")) / 10, dx=C("x") - C("los"), dy=(C("y") - C("by")).abs()
)
his = t.join(runs, left_on=K + ["nflId"], right_on=K + ["carrier"]).sort(*K, "frameId").with_columns(
    vx=(C("dx").shift(-1).over(K) - C("dx").shift(1).over(K)) / 0.2
)
backs = runs.filter(C("his") == "RB").join(snap.select(K), on=K)
r2 = lambda v: None if v is None else round(float(v), 2)
out = {
    "source": f"NFL Big Data Bowl 2025 player tracking, 2022 weeks 1-{len(weeks)} (run_tracking.py)",
    "what": "designed runs by backs, no sneaks or kneels. Depths are yards past the line of scrimmage, minus behind it; times are seconds after the snap",
    "runs": backs.height,
}

# The line: how deep each group stands by the second (men in the box at the snap).
GROUPS = {"inside blockers": ["C", "G"], "tackles": ["T"], "interior defenders": ["DT", "NT"], "edges": ["DE", "OLB"], "linebackers": ["ILB", "MLB", "LB"], "safeties in the box": ["SS", "FS", "DB"]}
box = t.join(backs.select(K), on=K, how="semi").join(men, on="nflId")
start = box.filter((C("t") == 0) & (C("dy") < 7) & (C("dx").abs() < 8)).select(*K, "nflId")
box = box.join(start, on=K + ["nflId"])
at = lambda q, s: q.filter((C("t") - s).abs() < 0.04)["dx"]
out["depth_by_second"] = {
    g: {str(s): {"mean": r2(at(q, s).mean()), "sd": r2(at(q, s).std()), "past_1.5_behind": round(float((at(q, s) < -1.5).mean()), 3)} for s in (0, 0.5, 1.0, 1.5, 2.0, 2.5)}
    for g, pos in GROUPS.items() for q in [box.filter(C("position").is_in(pos))]
}
deep = box.filter(C("position").is_in(sum(list(GROUPS.values())[2:], [])))
out["deepest_defender"] = {
    str(s): [r2(d.quantile(f)) for f in (0.1, 0.25, 0.5, 0.75, 0.9)]
    for s in (1.0, 1.5, 2.0, 2.5) for d in [deep.filter((C("t") - s).abs() < 0.04).group_by(K).agg(C("dx").min())["dx"]]
}

# First contact, and what he gains after it (the book's gain less the depth he is hit at).
b = his.filter(C("his") == "RB")
hit = b.filter(C("event") == "first_contact").group_by(K, maintain_order=True).first().select(*K, C("t").alias("th"), C("dx").alias("hit"), C("vx").alias("pace"), "yards").with_columns(after=C("yards") - C("hit"))
end = b.filter(C("event").is_in(["tackle", "out_of_bounds", "touchdown", "fumble"])).group_by(K, maintain_order=True).first().select(*K, C("t").alias("te"))
hit = hit.join(end, on=K, how="left")
out["first_contact"] = {
    f"{lo} to {hi}": {
        "share": round(q.height / hit.height, 3), "pace": r2(q["pace"].mean()), "up": r2((q["te"] - q["th"]).mean()),
        "after": [r2(q["after"].quantile(f)) for f in (0.1, 0.25, 0.5, 0.75, 0.9)], "after_mean": r2(q["after"].mean()),
        "stops_at_0": round(float((q["yards"] == 0).mean()), 3), "loses": round(float((q["yards"] < 0).mean()), 3),
    }
    for lo, hi in ((-9, -3), (-3, -2), (-2, -1), (-1, 0), (0, 1), (1, 3), (3, 6), (6, 99)) for q in [hit.filter((C("hit") >= lo) & (C("hit") < hi))]
}

# The edge: tosses (the ball in the air at 6 to 10 yards a second) and jet
# sweeps (a receiver on the move at the snap).
got = his.join(ball, on=K + ["frameId"]).with_columns(off=((C("x") - C("bx")) ** 2 + (C("y") - C("bball")) ** 2).sqrt())
has = got.filter((C("t") > 0) & (C("off") < 0.9)).group_by(K).agg(C("t").min().alias("has"))
air = ball.sort(*K, "frameId").with_columns(v=((C("bx").diff() ** 2 + C("bball").diff() ** 2).sqrt() * 10)).join(snap, on=K).join(has, on=K).with_columns(t=(C("frameId") - C("f0")) / 10).filter((C("t") <= C("has")) & (C("t") >= C("has") - 0.4)).group_by(K).agg(C("v").mean().alias("air"))
pace = his.sort(*K, "frameId").with_columns(s=((C("x").shift(-1).over(K) - C("x").shift(1).over(K)) ** 2 + (C("y").shift(-1).over(K) - C("y").shift(1).over(K)) ** 2).sqrt() * 5)
first = pace.filter(C("t").is_between(0.05, 0.15)).select(*K, C("s").alias("s0"))
mesh = pace.join(has, on=K).filter((C("t") - C("has")).abs() < 0.04).select(*K, "his", "yards", "has", C("dx").alias("deep"), C("dy").alias("wide"), C("s").alias("speed"))
line = pace.join(has, on=K).filter((C("dx") >= 0) & (C("t") > C("has"))).group_by(K, maintain_order=True).first().select(*K, C("t").alias("line_t"), C("dy").alias("line_wide"), C("s").alias("line_speed"))
w = mesh.join(air, on=K).join(first, on=K, how="left").join(line, on=K, how="left")
KINDS = {
    "tosses": w.filter((C("his") == "RB") & (C("wide") > 1.5) & (C("air") >= 6) & (C("air") < 10)),
    "jet sweeps": w.filter(C("his").is_in(["WR", "TE"]) & (C("s0") > 2)),
    "other backs' runs": w.filter((C("his") == "RB") & ~((C("wide") > 1.5) & (C("air") >= 6))),
}
out["reaching_the_edge"] = {
    k: {"runs": q.height, "yards": r2(q["yards"].mean()), "has_it": r2(q["has"].mean()), "deep": r2(q["deep"].mean()), "wide": r2(q["wide"].mean()), "speed": r2(q["speed"].mean()), "at_the_line": r2(q["line_t"].mean()), "line_wide": r2(q["line_wide"].mean()), "line_speed": r2(q["line_speed"].mean())}
    for k, q in KINDS.items()
}
json.dump(out, open(OUT, "w"), indent=1)
