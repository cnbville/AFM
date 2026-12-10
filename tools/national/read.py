"""How far kids go and who finds the raw kids: a world's rows from `national_check`
(crates/afm-tools/src/bin/national_check.rs, .github/workflows/national-check.yml) set
against real (data/real-world/national_reach.json, data/real-world/scripts/national_reach.py).
The world measure of national recruiting's NR15 and the developer's loop's DL6
(docs/design/national-recruiting.md, NR15; docs/design/developer-loop.md, DL6).

Usage: python3 -I tools/national/read.py ROWS_DIR [REAL_JSON] [COLLEGES_CSV]
ROWS_DIR holds programs_<year>.csv, signees.csv, alumni.csv and class_<year>.csv, gzipped or not.

Read alike on both sides:
- signees: FBS scholarship signees (the world's first program FBS, not a walk-on place; real:
  every rated signee the rosters place), out of state when his high school's state is not the
  campus's, miles from his high school's town (real: his hometown) to the campus;
- tiers: the world's own prestige ranks the season before he signed, and real's tiers (classes
  2021-2025 by strength) put on the world's programs by name; groups by the 2026 conferences
  (colleges.csv) on both sides;
- draft picks: drafts 2014 on, by the services' stars at signing; the low-rated (2 stars or less,
  unrated) by where they signed first and where they were drafted from.
World only: the raw kids (a true ceiling at the median FBS signee's or better on 2 stars or
fewer), who offered them first and when, and each staff's eye against the ceiling it signed.
"""
import json
import math
import os
import sys

import numpy as np
import pandas as pd

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.normpath(os.path.join(HERE, "..", ".."))
ROWS = sys.argv[1]
REAL = json.load(open(sys.argv[2] if len(sys.argv) > 2 else os.path.join(ROOT, "data/real-world/national_reach.json")))
COLS = pd.read_csv(sys.argv[3] if len(sys.argv) > 3 else os.path.join(ROOT, "data/real-world/colleges.csv"))
POWER = {"SEC", "Big Ten", "ACC", "Big 12"}
GROUPS = ["qb", "rb", "rec", "ol", "dl", "lb", "db", "sp"]
TIERS = ["top 10", "11-25", "26-65", "66+"]
LISTS = {"offers": str, "early": str, "contacts": str, "path": str, "prestige_years": str, "name": str,
         "home": str, "hs_state": str, "state": str, "conference": str, "city": str, "pos": str}


def rd(name):
    for f in (name, name + ".gz"):
        p = os.path.join(ROWS, f)
        if os.path.exists(p):
            return pd.read_csv(p, dtype=LISTS, keep_default_na=False, na_values=["NaN", "nan"])
    return None


def years_of(prefix):
    out = []
    for f in os.listdir(ROWS):
        if f.startswith(prefix + "_"):
            try:
                out.append(int(f.split("_")[1].split(".")[0]))
            except ValueError:
                pass
    return sorted(out)


def miles(lat1, lon1, lat2, lon2):
    p1, p2 = np.radians(lat1), np.radians(lat2)
    dl = np.radians(lon2 - lon1)
    h = np.sin((p2 - p1) / 2) ** 2 + np.cos(p1) * np.cos(p2) * np.sin(dl / 2) ** 2
    return 3959.0 * 2 * np.arcsin(np.minimum(1.0, np.sqrt(h)))


def pct(x):
    return "-" if x is None or (isinstance(x, float) and math.isnan(x)) else f"{100 * x:.0f}%"


def num(x, d=0):
    return "-" if x is None or (isinstance(x, float) and math.isnan(x)) else f"{x:.{d}f}"


def table(head, rows):
    w = [max(len(str(h)), *(len(str(r[i])) for r in rows)) if rows else len(str(h)) for i, h in enumerate(head)]
    print("  " + "  ".join(str(h).ljust(w[i]) for i, h in enumerate(head)))
    for r in rows:
        print("  " + "  ".join(str(c).ljust(w[i]) for i, c in enumerate(r)))
    print()


# ---- Programs ------------------------------------------------------------------------------------
prog_years = years_of("programs")
progs = {y: rd(f"programs_{y}.csv") for y in prog_years}
last = progs[prog_years[-1]]
P = last.set_index("id")
conf26 = {r.name: r.conference for r in COLS.itertuples()}
STATE = dict(zip(last.id, last.state))
LAT = dict(zip(last.id, last.lat))
LON = dict(zip(last.id, last.lon))


def group_of(name):
    if name == "Notre Dame":
        return "Notre Dame"
    c = conf26.get(name)
    return c if c in POWER else "Group of 5"


LEVEL = {}
for r in last.itertuples():
    if r.division == "FBS":
        LEVEL[r.id] = "Power 4" if group_of(r.name) in POWER or r.name == "Notre Dame" else "Group of 5"
    else:
        LEVEL[r.id] = "FCS" if r.division == "FCS" else "lower"


def level_of(pid):
    return LEVEL.get(pid, "other")


prest = {}  # (program id, year) -> prestige at that season's end
for df in progs.values():
    for r in df.itertuples():
        for kv in str(r.prestige_years).split(";"):
            if ":" in kv:
                y, v = kv.split(":")
                prest[(r.id, int(y))] = float(v)
fbs_ids = list(P.index[P.division == "FBS"])
# Each class read at its own year's divisions (a program can move up): the program rows of that
# year, else the nearest year's.
DIV = {y: dict(zip(df.id, df.division)) for y, df in progs.items()}


def div_in(year):
    return DIV[min(DIV, key=lambda y: (abs(y - year), -y))]


def fbs_in(year):
    return [j for j, d in div_in(year).items() if d == "FBS"]
NOW = dict(zip(last.id, last.prestige))
_tiers = {}


def tiers_for(year):
    """FBS programs by prestige at the end of `year`'s season: top 10, 11-25, 26-65, 66+."""
    if year not in _tiers:
        ranked = sorted(fbs_in(year + 1), key=lambda j: (-prest.get((j, year), NOW[j]), j))
        _tiers[year] = {j: TIERS[0] if i < 10 else TIERS[1] if i < 25 else TIERS[2] if i < 65 else TIERS[3]
                        for i, j in enumerate(ranked)}
    return _tiers[year]


real_tier = {n: t for t, ns in REAL["tier_programs"].items() for n in ns}

# ---- Signees: FBS scholarship signees by class ------------------------------------------------------
sg = rd("signees.csv")
class_years = years_of("class")
cl = {y: rd(f"class_{y}.csv") for y in class_years}
extra = []
for y, df in cl.items():
    if y in set(sg["class"]):
        continue
    d = df[df.signed >= 0].copy()
    d["first"] = d.signed
    extra.append(d)
if extra:
    sg = pd.concat([sg] + extra, ignore_index=True, sort=False)
sg = sg[sg["first"].isin(P.index)].copy()
sg["division"] = [div_in(int(c)).get(j) for c, j in zip(sg["class"], sg["first"])]
sch = sg[(sg.division == "FBS") & (sg.walk_on == 0)].copy()
sch["name"] = sch["first"].map(P["name"])
sch["state"] = sch["first"].map(P.state)
sch["out"] = (sch.hs_state != sch.state).astype(int)
sch["out_home"] = (sch.home != sch.state).astype(int)
sch["miles"] = miles(sch.lat.to_numpy(float), sch.lon.to_numpy(float),
                     sch["first"].map(P.lat).to_numpy(float), sch["first"].map(P.lon).to_numpy(float))
sch["tier"] = [tiers_for(int(c) - 1).get(j) for c, j in zip(sch["class"], sch["first"])]
sch["real_tier"] = sch.name.map(real_tier)
sch["grp"] = sch.name.map(group_of)
sch["band"] = sch.stars.map(lambda s: str(int(s)) if s >= 3 else "2 or less")
# A class's players who left the world (the draft, out of football) are alumni, not people, so the
# older classes in signees.csv are only the men still in it: read the classes still whole.
# The classes signed in the last two years before the read and the ones signed after it are whole.
whole = [int(c) for c in sorted(set(sch["class"])) if c >= min(class_years) - 1]
part = [int(c) for c in sorted(set(sch["class"])) if c not in whole]
sch = sch[sch["class"].isin(whole)]


def stats(d):
    if len(d) == 0:
        return None
    m = d.miles.to_numpy()
    by = d.groupby("name").out.agg(["mean", "size"])
    by = by[by["size"] >= 20]
    ins = 1 - by["mean"]
    return dict(n=int(len(d)), out_of_state=float(d.out.mean()), median_miles=float(np.median(m)),
                within_250=float((m < 250).mean()), from_250_to_500=float(((m >= 250) & (m < 500)).mean()),
                from_500_to_1000=float(((m >= 500) & (m < 1000)).mean()), over_1000=float((m >= 1000).mean()),
                programs=int(len(by)), in_state_median=float(ins.median()) if len(ins) else None,
                in_state_p10=float(ins.quantile(0.1)) if len(ins) else None,
                in_state_p90=float(ins.quantile(0.9)) if len(ins) else None)


def reach_rows(pairs):
    rows = []
    for label, w, r in pairs:
        for side, s in (("world", w), ("real", r)):
            if s is None:
                rows.append([label, side, "-", "-", "-", "-", "-", "-", "-", "-"])
                continue
            rows.append([label, side, s["n"], pct(s["out_of_state"]), num(s["median_miles"]), pct(s["within_250"]),
                         pct(s["from_250_to_500"]), pct(s["from_500_to_1000"]), pct(s["over_1000"]),
                         f'{pct(s["in_state_median"])} ({pct(s["in_state_p10"])}-{pct(s["in_state_p90"])})'])
    return rows


HEAD = ["", "", "signees", "out of state", "median miles", "<250", "250-500", "500-1000", "1000+",
        "a program's in-state share: median (p10-p90)"]
classes = sorted(set(sch["class"]))
print(f"Rows: {ROWS}")
print(f"World FBS scholarship signees, classes {classes[0]}-{classes[-1]} ({len(sch)}, {len(sch) / len(classes):.0f} a class); "
      f"real {REAL['classes']} ({REAL['all_fbs']['n']}, matched to a roster hometown {min(REAL['match_rate'].values()):.0%}-"
      f"{max(REAL['match_rate'].values()):.0%} a class)")
print(f"  classes left out because their players who left are no longer people (alumni): {part or 'none'}")
mix = sch.band.value_counts(normalize=True)
rn = {b: REAL["by_stars"][b]["n"] for b in ["5", "4", "3", "2 or less"]}
print("  stars of the FBS signees, world / real: " + ", ".join(
    f"{b}: {pct(mix.get(b, 0.0))} / {pct(rn[b] / REAL['all_fbs']['n'])}" for b in ["5", "4", "3", "2 or less"]))
print(f"  out of state by his family's home instead of his high school: {pct(sch.out_home.mean())} "
      f"(by his high school {pct(sch.out.mean())}); first went to junior college: {pct(sch.juco.mean())}\n")

print("1. How far FBS signees go: all FBS")
table(HEAD, reach_rows([("all FBS", stats(sch), REAL["all_fbs"])]))

print("2. By tier: the world's own prestige ranks the season before (world), real's tiers by class strength (real)")
table(HEAD, reach_rows([(t, stats(sch[sch.tier == t]), REAL["by_tier"][t]) for t in TIERS]))

print("3. The same programs: real's tiers put on the world's programs by name")
table(HEAD, reach_rows([(t, stats(sch[sch.real_tier == t]), REAL["by_tier"][t]) for t in TIERS]))

print("4. By group (2026 conferences)")
table(HEAD, reach_rows([(g, stats(sch[sch.grp == g]), REAL["by_group"][g])
                        for g in ["SEC", "Big Ten", "ACC", "Big 12", "Notre Dame", "Group of 5"]]))

print("5. By stars at signing (2 or less: 2 stars, 1 star and unrated)")
table(HEAD, reach_rows([(b, stats(sch[sch.band == b]), REAL["by_stars"][b]) for b in ["5", "4", "3", "2 or less"]]))

print("6. Each class (world)")
rows = []
for c in classes:
    s = stats(sch[sch["class"] == c])
    t10 = sch[(sch["class"] == c) & (sch.tier == "top 10")]
    rows.append([c, s["n"], pct(s["out_of_state"]), num(s["median_miles"]), pct(t10.out.mean()), num(t10.miles.median())])
table(["class", "signees", "out of state", "median miles", "top 10 out of state", "top 10 median miles"], rows)

# Program by program, the same programs.
print("7. Program by program: in-state share of FBS signees, world against real (programs with 20+ signees on both sides)")
wp = sch.groupby("name").agg(n=("out", "size"), ins=("out", lambda x: 1 - x.mean()), mi=("miles", "median"))
wp = wp[wp.n >= 20]
both = [(n, r["in_state"], float(wp.loc[n].ins), r["median_miles"], float(wp.loc[n].mi), r.get("tier"))
        for n, r in REAL["programs"].items() if n in wp.index]
if both:
    rv = np.array([b[1] for b in both])
    wv = np.array([b[2] for b in both])
    print(f"  {len(both)} programs; correlation {np.corrcoef(rv, wv)[0, 1]:.2f}; world minus real on average "
          f"{100 * (wv - rv).mean():+.0f} points, mean gap {100 * np.abs(wv - rv).mean():.0f} points")
    st = {r.name: r.state for r in COLS.itertuples()}
    for label, order in (("most local against real", sorted(both, key=lambda b: b[1] - b[2])[:12]),
                         ("least local against real", sorted(both, key=lambda b: b[2] - b[1])[:12])):
        print(f"  {label}:")
        table(["program", "state", "real tier", "real in state", "world in state", "real median miles", "world median miles"],
              [[b[0], st.get(b[0], "?"), b[5], pct(b[1]), pct(b[2]), num(b[3]), num(b[4])] for b in order])
    # State by state: the share of a state's FBS programs' signees from that state.
    by_state = sch.groupby("state").agg(n=("out", "size"), ins=("out", lambda x: 1 - x.mean()))
    rs = {}
    for n, r in REAL["programs"].items():
        k = st.get(n)
        a = rs.setdefault(k, [0, 0.0])
        a[0] += r["n"]
        a[1] += r["n"] * r["in_state"]
    rows = []
    for k, r in by_state[by_state.n >= 40].sort_values("ins", ascending=False).iterrows():
        rv = rs.get(k)
        rows.append([k, int(r.n), pct(r.ins), rv[0] if rv else "-", pct(rv[1] / rv[0]) if rv else "-"])
    print("  in-state share by the campus's state (FBS signees; states with 40+ world signees):")
    table(["state", "world signees", "world in state", "real signees", "real in state"], rows)
    rows = [(k, r.ins, rs[k][1] / rs[k][0]) for k, r in by_state[by_state.n >= 40].iterrows() if k in rs]
    if rows:
        print(f"  {len(rows)} states; correlation {np.corrcoef([r[1] for r in rows], [r[2] for r in rows])[0, 1]:.2f}\n")

# ---- Draft picks by stars ----------------------------------------------------------------------------
al = rd("alumni.csv")
if al is not None and len(al):
    dr = al[(al.pick >= 0) & (al.year >= 2014)].copy()
    dr["first"] = dr.path.map(lambda s: int(s.split(";")[0]) if s else -1)
    dr["lastc"] = dr.path.map(lambda s: int(s.split(";")[-1]) if s else -1)
    dr["lvl"] = dr["first"].map(level_of)
    dr["draft_lvl"] = dr["lastc"].map(level_of)
    dr["moved"] = (dr["first"] != dr["lastc"]).astype(int)
    dr["fstate"] = dr["first"].map(lambda j: STATE.get(j, "?"))
    dr["out"] = (dr.hs_state != dr.fstate).astype(int)
    dr["miles"] = miles(dr.lat.to_numpy(float), dr.lon.to_numpy(float),
                        dr["first"].map(lambda j: LAT.get(j, np.nan)).to_numpy(float),
                        dr["first"].map(lambda j: LON.get(j, np.nan)).to_numpy(float))
    dr["band"] = dr.stars.map(lambda s: {5: "5", 4: "4", 3: "3", 2: "2"}.get(int(s), "unrated"))
    yrs = sorted(set(dr.year))
    print(f"8. Draft picks by stars at signing: world drafts {yrs[0]}-{yrs[-1]} ({len(dr)} picks, {len(dr) / len(yrs):.0f} a year); "
          f"real drafts {REAL['draft']['drafts']} ({REAL['draft']['picks']} picks; {pct(REAL['draft']['matched_recruit'])} matched to a listed recruit)")
    rb = REAL["draft"]["by_band"]
    real_unrated = {k: rb["listed, no stars"]["picks"] + rb["not listed"]["picks"] for k in ["picks"]}
    rows = []
    for b in ["5", "4", "3", "2", "unrated"]:
        x = dr[dr.band == b]
        if b == "unrated":
            rs = (rb["listed, no stars"]["picks"] + rb["not listed"]["picks"]) / REAL["draft"]["picks"]
            rfr = ((rb["listed, no stars"]["first_round"] * rb["listed, no stars"]["picks"]
                    + rb["not listed"]["first_round"] * rb["not listed"]["picks"])
                   / (rb["listed, no stars"]["picks"] + rb["not listed"]["picks"]))
        else:
            rs, rfr = rb[b]["share"], rb[b]["first_round"]
        rows.append([b, len(x), pct(len(x) / len(dr)), pct(rs), pct((x.pick <= 32).mean() if len(x) else None), pct(rfr)])
    table(["stars", "world picks", "world share", "real share", "world first round", "real first round"], rows)

    low = dr[dr.band.isin(["2", "unrated"])]
    high = dr[dr.band.isin(["5", "4"])]
    print("9. Where the drafted low-rated kids (2 stars or less) signed first and were drafted from")
    rows = []
    for label, x, r in (("2 stars or less", low, REAL["draft"]["low"]), ("4 and 5 stars", high, REAL["draft"]["high"])):
        rows.append([label, "world", len(x), pct((x.lvl == "Power 4").mean()), pct((x.lvl == "Group of 5").mean()),
                     pct((x.lvl == "FCS").mean()), pct((~x.lvl.isin(["Power 4", "Group of 5", "FCS"])).mean()),
                     pct((x.draft_lvl == "Power 4").mean()), pct((x.draft_lvl == "Group of 5").mean()),
                     pct((x.draft_lvl == "FCS").mean()), pct(x.moved.mean()), pct(x.out.mean()), num(x.miles.median())])
        rows.append([label, "real", r["picks"], pct(r["signed_power4"]), pct(r["signed_group_of_5"]), pct(r["signed_fcs"]),
                     pct(r["signed_other"]), pct(r["drafted_from_power4"]), pct(r["drafted_from_group_of_5"]),
                     pct(r["drafted_from_fcs"]), pct(r["moved_school"]), pct(r["out_of_state"]), num(r["median_miles"])])
    table(["", "", "picks", "signed P4", "signed G5", "signed FCS", "signed lower", "drafted from P4", "from G5",
           "from FCS", "moved school", "out of state", "median miles"], rows)
    print("  real's signing columns read only the low-rated picks listed at a school "
          f"({REAL['draft']['low']['with_signing']} of {REAL['draft']['low']['picks']}); the rest were never listed.\n")

# ---- The raw kids of each class that just signed (world only) ---------------------------------------
print("10. The raw kids (world only): a true ceiling at the median FBS scholarship signee's or better on 2 stars or less, not a specialist")
rows = []
first_rows = []
eye_rows = []
first_eye = []
for y, df in cl.items():
    df = df.copy()
    fbs_y = fbs_in(y)
    fbs_sig = df[df.signed.isin(fbs_y) & (df.walk_on == 0)]
    mid = float(fbs_sig.potential.median())
    df["raw"] = (df.stars <= 2) & (~df.pos.isin(["K", "P", "LS"])) & (df.potential >= mid)
    raw = df[df.raw]
    lv = raw.signed.map(lambda j: level_of(j) if j >= 0 else "none")
    tiers = tiers_for(y - 1)
    blue = df[df.stars >= 4]

    def first_of(text):
        e = [x.split("@") for x in text.split(";") if "@" in x]
        if e:
            j, d = min(e, key=lambda x: int(x[1]))
            return int(j), int(d)
        return None

    fo = raw.early.map(first_of)
    fo = fo[fo.notna()]
    bo = blue.early.map(first_of)
    bo = bo[bo.notna()]
    fc = raw.contacts.map(first_of)
    fc = fc[fc.notna()]
    bc = blue.contacts.map(first_of)
    bc = bc[bc.notna()]
    raw_out = raw[raw.signed.isin(fbs_y)]
    rs = raw_out.signed.map(STATE)
    rows.append([y, len(raw), f"{mid:.1f}", pct((lv == "Power 4").mean()), pct((lv == "Group of 5").mean()),
                 pct((lv == "FCS").mean()), pct((lv == "lower").mean()), pct((lv == "none").mean()),
                 pct((raw_out.hs_state != rs).mean() if len(raw_out) else None),
                 pct((raw.offers.map(lambda s: len([x for x in s.split(";") if x and int(x) in set(fbs_y)])) > 0).mean()),
                 num(np.median([len([x for x in s.split(";") if x]) for s in raw.offers]) if len(raw) else None, 1)])
    for what, f, b in (("first early offer", fo, bo), ("first contact", fc, bc)):
        if not len(f):
            first_rows.append([y, what, 0, "-", "-", "-", "-", "-", "-"])
            continue
        ft = [tiers.get(j, level_of(j)) for j, _ in f]
        fin = [STATE.get(j) == st for (j, _), st in zip(f, raw.loc[f.index].hs_state)]
        first_rows.append([y, what, len(f), pct(np.mean([t == "top 10" for t in ft])),
                           pct(np.mean([t in ("11-25", "26-65") for t in ft])), pct(np.mean([t == "66+" for t in ft])),
                           pct(np.mean([t in ("FCS", "lower", "other") for t in ft])), pct(np.mean(fin)),
                           num(np.median([d for _, d in f]) - np.median([d for _, d in b]) if len(b) else None)])
    # The staff's eye at his group against the ceiling over what the services saw.
    s = df[df.signed.isin(fbs_y) & (df.walk_on == 0)].copy()
    pr = progs.get(y)
    if pr is not None and len(s) > 50:
        e = {(r["id"], k): r["eye_" + g] for r in pr.to_dict("records") for k, g in enumerate(GROUPS)}
        s["eye"] = [float(e[(j, int(g))]) for j, g in zip(s.signed, s.group)]
        pj = s.projection.fillna(s.projection.mean())
        fit = np.polyfit(pj, s.potential, 1)
        s["over"] = s.potential - np.polyval(fit, pj)
        s["gem"] = (s.stars <= 2) & (s.potential >= mid)
        q = s.eye.quantile([1 / 3, 2 / 3]).to_numpy()
        for name, x in (("low eye", s[s.eye <= q[0]]), ("middle", s[(s.eye > q[0]) & (s.eye <= q[1])]), ("sharp eye", s[s.eye > q[1]])):
            eye_rows.append([y, name, len(x), num(x.eye.mean(), 1), num(x.over.mean(), 2), pct(x.gem.mean()),
                             num(x.potential.mean(), 1), num(x.stars.mean(), 2)])
        ok = s.eye.notna() & s.over.notna()
        eye_rows.append([y, "corr(eye, over)", int(ok.sum()), "", f"{np.corrcoef(s.eye[ok], s.over[ok])[0, 1]:+.3f}", "", "", ""])
        # The same with the program's standing taken out (a strong name signs better film, and film
        # reads ceiling past the projection): both residualized on its prestige the season before.
        s["pre"] = [prest.get((j, y - 1), NOW.get(j, np.nan)) for j in s.signed]
        ok = ok & s.pre.notna()
        x = s[ok]
        re = x.eye - np.polyval(np.polyfit(x.pre, x.eye, 1), x.pre)
        ro = x.over - np.polyval(np.polyfit(x.pre, x.over, 1), x.pre)
        eye_rows.append([y, "same, prestige out", int(ok.sum()), "", f"{np.corrcoef(re, ro)[0, 1]:+.3f}", "", "", ""])
        # Who reached the raw kids first: the first contact's eye at his group against the other
        # programs that contacted him.
        eyes_y = e
        firsts, n2 = 0, 0
        for r in raw.itertuples():
            c = [x.split("@") for x in r.contacts.split(";") if "@" in x]
            c = [(int(j), int(d)) for j, d in c if (int(j), int(r.group)) in eyes_y]
            if len(c) < 2:
                continue
            c.sort(key=lambda t: t[1])
            ev = [eyes_y[(j, int(r.group))] for j, _ in c]
            if any(math.isnan(v) for v in ev):
                continue
            n2 += 1
            firsts += ev[0] > np.median(ev[1:])
        first_eye.append([y, n2, pct(firsts / n2 if n2 else None)])
table(["class", "raw kids", "median FBS signee's ceiling", "signed P4", "G5", "FCS", "lower", "nowhere", "out of state (FBS)",
       "any FBS offer", "offers (median)"], rows)
print("11. Who found the raw kids first (world): the first early offer's and the first dated contact's program, and how much later than the blue chips' (4 and 5 stars) first")
table(["class", "", "raw kids with one", "top 10", "11-65", "66+", "below FBS", "in his state", "days after the blue chips' (median)"], first_rows)
print("12. The staff's eye against the ceiling it signed (world, FBS scholarship signees): 'over' is his true ceiling over what "
      "the services' projection predicts; a gem is 2 stars or less with a ceiling at the median signee's or better")
table(["class", "eye third", "signees", "eye", "over (points)", "gems", "ceiling", "stars"], eye_rows)
print("13. Does the sharper eye reach the raw kids first? (world: raw kids with 2+ dated contacts, the first contact's eye at his group above the median of the later ones'; 50% is chance)")
table(["class", "raw kids", "first contact's eye above the rest"], first_eye)
