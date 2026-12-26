import sys
import pandas as pd, numpy as np
O=["QB","RB","WR","TE","OT","IOL","EDGE","DT","LB","CB","S"]
for f in sys.argv[1:]:
    d=pd.read_csv(f); d["age"]=d.age-1; d["sn"]=d.snaps_off+d.snaps_def; d["quick"]=(d.Speed+d.Acceleration+d.Agility+d.Elusiveness)/4
    ys=sorted(d.year.unique()); L=d[d.year>=ys[-6]]
    print("\n##",f,len(d))
    # bodies built to last against the rest, backs and everyone
    for name,p in (("RB",d[d.pos=="RB"]),("all",d)):
        best=p[p.age<=26].groupby("id").quick.max()
        for a in (28,30,32):
            x=p[p.age==a].set_index("id"); lost=(best.reindex(x.index)-x.quick)
            for lab,m in (("lasting >=1.3",x.longevity>=1.3),("usual",x.longevity.abs()<0.5),("early <=-1",x.longevity<=-1)):
                q=lost[m].dropna()
                if len(q)>=5: print(f"  {name} {a} {lab}: n {len(q)} lost {q.mean():.1f}; snaps {x[m].sn.mean():.0f}")
    # who plays at 30+: by longevity
    r=L[(L.pos=="RB")&(L.sn>=200)]
    print("  RB 200+ snaps by age, a season:",(r.groupby("age").size()/6).round(1).to_dict())
    print("  RB carries share by age:",(r.groupby("age").rush.sum()/r.rush.sum()*100).round(1).to_dict())
    lead=L[L.pos=="RB"].sort_values("rush").groupby(["year","club"]).tail(1)
    print("  lead backs by age a season:",(lead.groupby("age").size()/6).round(1).to_dict())
    print("  overall of 200+ snap men by age:")
    for p in O:
        x=L[(L.pos==p)&(L.sn>=200)]; g=x.groupby(x.age.clip(21,36)); print("   ",p,{int(k):(float(round(v.overall.mean(),1)),float(round(v.Speed.mean(),1)),round(len(v)/6,1)) for k,v in g})
    # snap share 30+ by year
    for p in O:
        x=d[d.pos==p]; s=x.groupby("year")[["sn","age"]].apply(lambda t:t[t.age>=30].sn.sum()/t.sn.sum()*100); print("    30+ snap share by year",p,s.round(0).astype(int).tolist())
    last=L.groupby("id").age.max()
    g=d.groupby("id").agg(last=("age","max"),y=("year","max"),pos=("pos","last"),sn=("sn","max")); g=g[(g.y<ys[-1])&(g.sn>=400)]
    print("  age in the last season of men who once had 400 snaps:",g.groupby("pos")["last"].mean().round(1).reindex(O).to_dict())
