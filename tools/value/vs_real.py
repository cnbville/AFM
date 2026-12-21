"""The engine's value tables against real football (value model lane VM2, docs/value-vs-real.md).

Reads the value tables (crates/afm-engine/data/value/: men.csv, inputs.csv and
spreads.csv, the starters' spread from `fit_check worth-spread`) and the real
files (data/real-world/value_real.json from scripts/value_real.py and
ab_real.json and forty_weight.json), and prints four tables in markdown, all at the NFL:

1. Jobs: each job's worth to anyone (points a game above the man past the 53)
   as a share of the quarterback's, against the real market, the draft and
   PFF's WAR.
2. Skills: one step (the gap between an average starter and a good one) in
   each part of a position's game, real against the engine's ratings that
   drive it. The engine's step for a rating is its slope times the spread of
   that rating among the starters; a part's step adds its ratings' steps, the
   top of the range, since a good starter in the engine tends to be good in
   all of them at once.
3. Body: what an inch, 10 pounds or 0.1 s of forty is worth, real against
   the engine.
4. Weight like for like: the engine's weight row keeps a man's ratings, the
   real one his draft slot, so the engine's heavier twin is given the forty
   real heavier men at his position run at the same slot (forty_weight.json),
   at his own forty's worth.

Usage: python3 tools/value/vs_real.py [repo root]
"""
import csv
import json
import os
import sys

ROOT = sys.argv[1] if len(sys.argv) > 1 else os.path.normpath(
    os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
VALUE = os.path.join(ROOT, "crates/afm-engine/data/value")
REAL = os.path.join(ROOT, "data/real-world")
LEVEL = "NFL"


def table(name):
    with open(os.path.join(VALUE, name)) as f:
        return list(csv.DictReader(line for line in f if not line.startswith("#")))


men = [m for m in table("men.csv") if m["level"] == LEVEL]
inputs = [i for i in table("inputs.csv") if i["level"] == LEVEL]
spread = {(s["position"], s["input"]): float(s["sd"]) for s in table("spreads.csv") if s["level"] == LEVEL}
real = json.load(open(os.path.join(REAL, "value_real.json")))
ab = json.load(open(os.path.join(REAL, "ab_real.json")))["slopes"]
cb_speed = json.load(open(os.path.join(REAL, "cb_speed.json")))
YARD = real["points"]["yard"]
TOLERANCE = 0.2

GROUP = {"QB1": "QB", "RB1": "RB", "X": "WR", "Z": "WR", "SLOT": "WR", "TE1": "TE", "LT": "OT", "RT": "OT",
         "LG": "IOL", "C": "IOL", "RG": "IOL", "EDGE1": "EDGE", "EDGE2": "EDGE", "DT1": "DT", "DT2": "DT",
         "SAM": "LB", "MIKE": "LB", "WILL": "LB", "CB1": "CB", "CB2": "CB", "NCB": "CB", "FS": "S", "SS": "S"}


def f2(x):
    return "" if x is None else f"{x:.2f}"


# ---------------------------------------------------------------- 1. jobs
qb = next(float(m["worth"]) for m in men if m["role"] == "QB1")
war = real["war_2020_top32"]
print(f"## Jobs ({LEVEL}): worth to anyone as a share of the quarterback's\n")
print("| Job | Engine, points a game | Engine share | Market | First round | Johnson chart | PFF WAR (top 32) | Verdict |")
print("| --- | --- | --- | --- | --- | --- | --- | --- |")
for m in men:
    g = GROUP.get(m["role"])
    if g is None:
        continue
    share = float(m["worth"]) / qb
    reads = [real["market"][g]["of_qb"], real["draft"]["first_round"][g], real["draft"]["johnson"][g]]
    # PFF's summary gives centers only among the interior line; its number stands for guards too.
    w = war.get("C" if g == "IOL" else g)
    w = w / war["QB"] if isinstance(w, (int, float)) else None
    if w is not None:
        reads.append(w)
    # A fifth either side of the reads for their own uncertainty (proposed, not confirmed).
    lo, hi = min(reads) * (1 - TOLERANCE), max(reads) * (1 + TOLERANCE)
    if m["role"] == "SAM":
        verdict = "not compared: a third linebacker, where the reads count two"
    else:
        verdict = "inside" if lo <= share <= hi else ("below every read" if share < lo else "above every read")
    print(f"| {m['role']} | {float(m['worth']):.2f} | {share:.2f} | {real['market'][g]['of_qb']:.2f} | "
          f"{real['draft']['first_round'][g]:.2f} | {real['draft']['johnson'][g]:.2f} | {f2(w)} | {verdict} |")
print(f"\nReal starting quarterback against the fill-ins who played: {real['qb_fill_in']['points_a_game']:.2f} points "
      f"a game; the engine's QB1 over his backup: "
      f"{next(float(m['worth_above_backup']) for m in men if m['role'] == 'QB1'):.2f}.\n")

# ---------------------------------------------------------------- 2. skills
PARTS = {
    "QB1": [("from a clean pocket", "QB", "from_a_clean_pocket",
             ["ShortAccuracy", "MediumAccuracy", "DeepAccuracy", "ArmStrength", "Decisions", "Anticipation",
              "FootballIq", "EyeManipulation", "Touch", "QuickRelease", "Footwork"]),
            ("under pressure", "QB", "under_pressure", ["PocketPresence", "Composure", "ThrowOnMove"]),
            ("scrambles and designed runs", "QB", ("scrambles", "designed_runs"),
             ["Speed", "Acceleration", "Agility", "Elusiveness", "BallCarrierVision"])],
    "RB1": [("running", "RB", "running", ["Speed", "Acceleration", "Agility", "Elusiveness", "BallCarrierVision",
                                           "Balance", "LegDrive", "LowerBody"]),
            ("catching", "RB", "catching", ["Catching", "RouteRunning", "ContestedCatch", "Release"])],
    "SLOT": [("catching", "WR", "catching", ["RouteRunning", "Catching", "ContestedCatch", "Release", "Speed",
                                              "Acceleration", "Agility", "BallTracking", "BodyControl", "Jumping",
                                              "Concentration"])],
    "X": [("catching", "WR", "catching", ["RouteRunning", "Catching", "ContestedCatch", "Release", "Speed",
                                           "Acceleration", "Agility", "BallTracking", "BodyControl", "Jumping",
                                           "Concentration"])],
    "TE1": [("catching", "TE", "catching", ["RouteRunning", "Catching", "ContestedCatch", "Release", "Speed",
                                             "Acceleration", "Agility", "BallTracking", "BodyControl", "Jumping",
                                             "Concentration"])],
}
COVER = ["ManCoverage", "ZoneCoverage", "Speed", "Acceleration", "Agility", "PlayRecognition", "Anticipation",
         "Recovery", "Press"]
HANDS = ["Catching", "BallTracking", "Jumping"]
for role, g in (("CB1", "CB"), ("NCB", "CB"), ("FS", "S"), ("SS", "S"), ("MIKE", "LB"), ("WILL", "LB")):
    PARTS[role] = [("coverage yards", g, "coverage_yards", COVER),
                   ("interceptions and breakups", g, ("interceptions", "breakups"), HANDS),
                   ("missed tackles", g, "missed_tackles", ["Tackling"])]
PARTS["MIKE"].append(("pressures", "LB", "pressures", ["Blitzing"]))
RUSH = ["FinesseRush", "PowerRush", "HandUse", "Flexibility", "Acceleration", "Speed"]
for role, g in (("EDGE1", "EDGE"), ("DT1", "DT")):
    PARTS[role] = [("pressures", g, "pressures", RUSH), ("missed tackles", g, "missed_tackles", ["Tackling"])]

steps = {}
for i in inputs:
    sd = spread.get((i["position"], i["input"]))
    if sd is not None:
        steps[(i["role"], i["input"])] = float(i["slope"]) * sd

print(f"## Skills ({LEVEL}): one step, points a game\n")
print("| Job | Part of his game | Real | Engine | Engine / real | The engine's ratings (step each) |")
print("| --- | --- | --- | --- | --- | --- |")
for role, parts in PARTS.items():
    for label, g, key, ratings in parts:
        keys = key if isinstance(key, tuple) else (key,)
        rv = sum(real["steps"][g][k]["points_a_game"] for k in keys)
        each = [(a, steps.get((role, a))) for a in ratings if steps.get((role, a)) is not None]
        ev = sum(v for _, v in each)
        detail = ", ".join(f"{a} {v:+.3f}" for a, v in sorted(each, key=lambda t: -abs(t[1]))[:6])
        print(f"| {role} | {label} | {rv:.2f} | {ev:.2f} | {ev / rv:.1f} | {detail} |")
print()

# ---------------------------------------------------------------- 3. body
vol = real["volume"]
pts = real["points"]
st = real["steps"]


def slope(role, inp):
    return next(float(i["slope"]) for i in inputs if i["role"] == role and i["input"] == inp)


def held(key):
    return ab[key]["held"]["b"]


# The engine's forty: 5.56 - 0.0124 x (0.75 Speed + 0.25 Acceleration) + weight (game/roster.rs, forty), so
# 0.1 s faster is 8.06 points of both.
FORTY = 0.1 / 0.0124
scr_gain = -held("qb_forty__scramble_rate") * vol["dropbacks_a_team_game"] * (pts["scramble"] - pts["pressured_dropback"])
scr_yds = -held("qb_forty__yds_per_scramble") * 1.6 * YARD
sacks = held("qb_forty__sack_rate") * vol["dropbacks_a_team_game"] * st["QB"]["sacks_under_pressure"]["worth_each"]
rb_carries = st["RB"]["running"]["per_game"]
def real_sum(terms):
    """A real number made of held slopes times their weights a game: its value and its 95% half-band, the
    slopes' bands added in quadrature."""
    v = sum(c * held(k) for k, c in terms)
    half = sum((c * (ab[k]["held"]["hi"] - ab[k]["held"]["lo"]) / 2) ** 2 for k, c in terms) ** 0.5
    return v, half


# The weight rows: the real side as held slopes times how often each comes up a game and its worth.
WEIGHT_ROWS = [
    ("A back 10 lb heavier", "RB1",
     [("rb_wt__yaco_per_att", rb_carries * YARD), ("rb_wt__ybc_per_att", rb_carries * YARD)],
     f"after contact {held('rb_wt__yaco_per_att'):+.3f}, before contact {held('rb_wt__ybc_per_att'):+.3f} yards a carry"),
    ("A slot receiver 10 lb heavier", "SLOT", [("wr_wt__yac_per_rec", 3.8 * pts["yard_after_catch"])],
     f"yards after the catch {held('wr_wt__yac_per_rec'):+.3f} a catch, inside the luck"),
    ("A corner 10 lb heavier", "CB1",
     [("cb_wt__yds_per_tgt", -st["CB"]["coverage_yards"]["per_game"] * YARD),
      ("cb_wt__mtkl_pct", -st["CB"]["missed_tackles"]["per_game"] * st["CB"]["missed_tackles"]["worth_each"])],
     f"yards a target {held('cb_wt__yds_per_tgt'):+.3f} (inside the luck), missed tackles {held('cb_wt__mtkl_pct'):+.4f} a try"),
    ("A Mike 10 lb heavier", "MIKE",
     [("lb_wt__yds_per_tgt", -st["LB"]["coverage_yards"]["per_game"] * YARD),
      ("lb_wt__mtkl_pct", -st["LB"]["missed_tackles"]["per_game"] * st["LB"]["missed_tackles"]["worth_each"])],
     f"run stops {held('lb_wt__rstop_per_snap'):+.4f} a snap not counted in points"),
    ("A defensive tackle 10 lb heavier", "DT1",
     [("dt_wt__prss_per_snap", st["DT"]["pressures"]["per_game"] * pts["pressure"])],
     "pressures only; what weight buys against the run has no free charting"),
    ("An edge 10 lb heavier", "EDGE1",
     [("edge_wt__prss_per_snap", st["EDGE"]["pressures"]["per_game"] * pts["pressure"])],
     f"pressures only; run stops {held('edge_wt__rstop_per_snap'):+.4f} a snap not counted"),
]

cb_db = cb_speed["slopes_per_0.1s_slower"]["yds_per_db"]["held"]
cb_tgt = cb_speed["slopes_per_0.1s_slower"]["tgt_per_db"]["held"]
cb_dbs = cb_speed["means"]["corner_dropbacks_a_team_game_per_man"]

rows = [
    ("A quarterback 0.1 s faster", FORTY * (slope("QB1", "Speed") + slope("QB1", "Acceleration")),
     scr_gain + scr_yds + sacks,
     f"scrambles {scr_gain + scr_yds:+.2f}, sacks {sacks:+.2f}; designed runs not split by speed"),
    ("A back 0.1 s faster", FORTY * (slope("RB1", "Speed") + slope("RB1", "Acceleration")),
     -held("rb_forty__ryoe_per_att") * rb_carries * YARD,
     f"{-held('rb_forty__ryoe_per_att'):.3f} yards a carry over expected; "
     f"{-held('rb_forty__ryoe_per_att') * rb_carries * pts['yard_designed_run']:.2f} at a designed run's yard"),
    # Yards a dropback he is on the field, so the throws a faster corner
    # takes away count (cb_speed.json, from scripts/cb_speed_real.py).
    ("A corner 0.1 s faster", FORTY * (slope("CB1", "Speed") + slope("CB1", "Acceleration")),
     cb_db["b"] * cb_dbs * YARD
     + held("cb_forty__mtkl_pct") * st["CB"]["missed_tackles"]["per_game"] * st["CB"]["missed_tackles"]["worth_each"],
     f"yards a dropback he is on the field {-cb_db['b']:+.3f} (95% {-cb_db['hi']:+.3f} to {-cb_db['lo']:+.3f}), "
     f"so at most {cb_db['hi'] * cb_dbs * YARD:+.2f} a game counting the throws he takes away; "
     f"targets a dropback {-cb_tgt['b']:+.4f}"),
] + [(what, 10 * slope(role, "Weight"), real_sum(terms)[0], note) for what, role, terms, note in WEIGHT_ROWS] + [
    ("A quarterback an inch taller", slope("QB1", "Height"),
     held("qb_ht__mid_cmp_pct") * vol["middle_throws_a_team_game"] * pts["breakup"],
     f"middle-of-the-field completions {held('qb_ht__mid_cmp_pct'):+.4f}, batted balls {held('qb_ht__batted_per_att'):+.5f} a throw"),
    ("A slot receiver's arms an inch longer", slope("SLOT", "Arm"),
     held("wr_arm__deep_catch_rate") * vol["deep_share_of_targets"] * st["WR"]["catching"]["per_game"] * pts["breakup"],
     f"deep catch rate {held('wr_arm__deep_catch_rate'):+.4f}; all catches {held('wr_arm__catch_rate'):+.4f}, "
     "since longer arms are thrown deeper"),
    ("An X receiver's arms an inch longer", slope("X", "Arm"),
     held("wr_arm__deep_catch_rate") * vol["deep_share_of_targets"] * st["WR"]["catching"]["per_game"] * pts["breakup"],
     "the same"),
    ("A corner's arms an inch longer", slope("CB1", "Arm"),
     held("cb_arm__pbu_per_tgt") * st["CB"]["breakups"]["per_game"] * pts["breakup"],
     f"breakups {held('cb_arm__pbu_per_tgt'):+.4f} a target"),
]
print(f"## Body ({LEVEL}): points a game\n")
print("| What | Engine | Real | Real, what moves |")
print("| --- | --- | --- | --- |")
for what, e, rv, note in rows:
    print(f"| {what} | {e:+.2f} | {rv:+.2f} | {note} |")

# ---------------------------------------------------------------- 4. weight like for like
# The weight row moves his weight and keeps his ratings, so his forty slows by the engine's 0.033 s every
# 10 lb (body.rs, forty_weight). The real side holds the draft slot, and a real heavier man at the same slot
# runs the forty data/real-world/forty_weight.json measures at his position. Like for like, the engine's row
# gets the difference back at his own forty's worth: 0.1 s is 8.06 points of Speed and Acceleration, read on
# the same table.
fw = json.load(open(os.path.join(REAL, "forty_weight.json")))["groups"]


def noise(role, inp):
    return next(float(i["noise"]) for i in inputs if i["role"] == role and i["input"] == inp)


def engine_forty_10lb(w):
    """The engine's forty for 10 lb more around w at the same ratings (body.rs, forty_weight)."""
    def f(x):
        return 0.0033 * (max(x, 175.0) - 220.0)
    return f(w + 5.0) - f(w - 5.0)


print(f"\n## Weight like for like ({LEVEL}): points a game for 10 lb\n")
print("The engine's row keeps his ratings; real heavier men at the same draft slot keep some of their speed. "
      "Like for like gives the engine's heavier twin the forty real heavier men at his position run at the "
      "same slot. Bands: the engine's two noises, the real slopes' 95%.\n")
print("| What | Engine, ratings held | His forty for 10 lb, engine / real at the same slot | Engine, like for like | "
      "Real | Verdict |")
print("| --- | --- | --- | --- | --- | --- |")
for what, role, terms, _ in WEIGHT_ROWS:
    w = next(float(i["starter"]) for i in inputs if i["role"] == role and i["input"] == "Weight")
    e_forty = engine_forty_10lb(w)
    r_forty = fw[GROUP[role]]["held"]["b"]
    forty_worth = FORTY * (slope(role, "Speed") + slope(role, "Acceleration"))
    held_row = 10 * slope(role, "Weight")
    like = held_row + (e_forty - r_forty) / 0.1 * forty_worth
    e_half = 2 * ((10 * noise(role, "Weight")) ** 2 + ((e_forty - r_forty) / 0.1 * FORTY) ** 2
                  * (noise(role, "Speed") ** 2 + noise(role, "Acceleration") ** 2)) ** 0.5
    rv, r_half = real_sum(terms)
    if like + e_half < rv - r_half:
        verdict = "costs more than real"
    elif like - e_half > rv + r_half:
        verdict = "costs less than real"
    else:
        verdict = "inside"
    print(f"| {what} | {held_row:+.2f} | {e_forty:.3f} s / {r_forty:.3f} s | {like:+.2f} ±{e_half:.2f} | "
          f"{rv:+.2f} ±{r_half:.2f} | {verdict} |")
