import base64, gzip, sys
import pandas as pd
e = pd.read_csv(sys.argv[1] + "/entry.csv", skipinitialspace=True)
m = pd.read_csv(sys.argv[2], usecols=["id", "level", "drafted", "pick"])
m = m[(m.level == "NFL")].drop_duplicates("id", keep="last").set_index("id")
d = pd.read_csv(sys.argv[1] + "/draft.csv", usecols=["year", "id", "grade"])
inn = set(zip(d.year, d.id))
e["went"] = [int((y, i) in inn) for y, i in zip(e.year, e.id)]
e["drafted"] = e.id.map(m.drafted).fillna(0).astype(int)
e["pick"] = e.id.map(m["pick"]).fillna(0).astype(int)
b = base64.b64encode(gzip.compress(e.to_csv(index=False).encode(), 9)).decode()
print("ENTRYROWS", len(e))
for k in range(0, len(b), 4000):
    print("E64:" + b[k:k + 4000])
