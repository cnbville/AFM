import sys, pandas as pd
n, f = sys.argv[1].split("=")
m = pd.read_csv(f"{f}/careers.csv")
print("COLS", list(m.columns))
q = m[(m.pos == "QB") & (m["round"] > 0)].drop_duplicates("id")
q = q[q.entry >= 2026]
t = q.assign(b=pd.cut(q["round"], [0, 1, 3, 7], labels=["1", "2-3", "4-7"])).groupby(["entry", "b"], observed=False).size().unstack()
print("QBR", n, t.mean().round(2).to_dict()); print(t.to_string())
