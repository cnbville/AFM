"""Scratch: who plays as the third safety, corner, tackle, tight end."""
import importlib.util, pathlib, sys
import pandas as pd
H = pathlib.Path(__file__).resolve().parent
s = importlib.util.spec_from_file_location("misses", H / "misses.py"); mi = importlib.util.module_from_spec(s); s.loader.exec_module(mi)
show = mi.show
out = {}
for a in sys.argv[3:]:
    name, d = a.split("=", 1)
    try: c, p, f, m = mi.load(name, d)
    except Exception as e: print(name, "no", e); continue
    c["und"] = c["pick"] == 0
    g = {"s": "std", "b": "before", "n": "fixed"}[name[0]]
    c["arm"] = p["arm"] = g
    out.setdefault("c", []).append(c); out.setdefault("p", []).append(p)
c, p = (pd.concat(out[k], ignore_index=True) for k in "cp")
print(c.columns.tolist()); print(p.columns.tolist())
P = ["S", "CB", "DT", "TE", "OT", "WR", "LB", "EDGE", "RB", "IOL"]
w = c.groupby("arm").world.nunique()
def per(x, col="pos"): return x
for g in w.index:
    x = c[(c.arm == g) & c.pos.isin(P)]
    show(f"{g}: starters a season", x[x.share >= .5].pivot_table(index="pos", columns="year", values="id", aggfunc="size").reindex(P) / w[g])
    show(f"{g}: men on the field a club", x.pivot_table(index="pos", columns="year", values="share", aggfunc="sum").reindex(P) / 32 / w[g], 2)
    show(f"{g}: undrafted in 100 starters", 100 * x[x.share >= .5].pivot_table(index="pos", columns="year", values="und").reindex(P))
    q = p[(p.arm == g) & p.on & p.pos.isin(P)].copy()
    show(f"{g}: overall by place at his club, 1 September", q[q.club_rank <= 5].pivot_table(index="year", columns=["pos", "club_rank"], values="overall")[["S", "CB", "DT", "TE"]])
    q = q[q.year.between(2031, 2037)]; q["und"] = q["pick"] == 0
    # his place by snaps
    q["snap_rank"] = q.groupby(["world", "year", "team", "pos"]).share.rank(ascending=False, method="first")
    z = q[q.snap_rank <= 5]
    for what, col in (("share", "share"), ("undrafted", "und"), ("overall", "overall"), ("place by overall", "club_rank")):
        show(f"{g}: {what} by place in snaps", z.pivot_table(index="pos", columns="snap_rank", values=col).reindex(P), 2)
    q["k"] = (q.year - q.entry + 1) if "entry" in q else 0
    r = q[(q.share >= .5) & q.und & (q.get("k", 0) == 1)]
    show(f"{g}: undrafted rookie starters by place by overall", pd.crosstab(r.pos, r.club_rank))
    show(f"{g}: ... by place in snaps", pd.crosstab(r.pos, r.snap_rank))
