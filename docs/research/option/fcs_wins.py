"""FCS option teams by pass share, and the academies' FBS records.

Reads /tmp/pbp/<season>.parquet, downloaded from sportsdataverse-data's release
cfbfastR_cfb_pbp (play_by_play_<season>.parquet). Needs pandas and pyarrow.
Results in docs/design/option-offense.md, section 2."""
import pyarrow.parquet as q, pandas as pd
C=['game_id','pos_team','def_pos_team','rush','pass','yards_gained','EPA','home_team','away_team','home_team_division','away_team_division','start_date','pos_score_diff_start','half','drive_id','fumble_vec','spread','pos_team_score','def_pos_team_score','game_play_number']
A=['Army','Navy','Air Force']; out=[]; W={}
gb=[]
for y in [2014,2019,2022,2023,2024,2025,2026]:
    d=q.read_table(f'/tmp/pbp/{y}.parquet',columns=C).to_pandas()
    s=d[(d.rush==1)|(d['pass']==1)]
    f=s[(s.home_team_division=='fcs')&(s.away_team_division=='fcs')]
    g=f.groupby('pos_team'); n=g.game_id.nunique(); p=(100*g['pass'].mean())[n>=6]
    print(y,'FCS teams',len(p),'sd %.1f'%p.std(),'under30:',p[p<30].round(0).sort_values().to_dict(),'over 62',(p>62).sum())
    ff=s[(s.home_team_division=='fbs')&(s.away_team_division=='fbs')]
    pr=100*ff.groupby('pos_team')['pass'].mean(); nn=ff.groupby('pos_team').game_id.nunique(); opt=set(pr[(pr<25.5)&(nn>=6)].index)|(set(A)); 
    # FBS wins
    last=ff.sort_values(['game_id','game_play_number']).groupby('game_id').tail(1)
    fin=d.sort_values(['game_id','game_play_number']).groupby('game_id').tail(1)
    for a in A:
        m=fin[((fin.home_team==a)|(fin.away_team==a))&(fin.home_team_division=='fbs')&(fin.away_team_division=='fbs')]
        for _,r in m.iterrows():
            me=r.pos_team_score if r.pos_team==a else r.def_pos_team_score; op=r.def_pos_team_score if r.pos_team==a else r.pos_team_score
            W.setdefault(a,[]).append((me>op))
    # seen before
    o=ff[ff.pos_team.isin(opt)&~ff.def_pos_team.isin(opt)]
    seen={}
    for gid,x in sorted(o.groupby('game_id'),key=lambda z:z[1].start_date.iloc[0]):
        de=x.def_pos_team.iloc[0]; k=seen.get(de,0); seen[de]=k+1
        gb.append((k>0,x.EPA.mean(),x[x.rush==1].yards_gained.mean(),x[x.half==1].EPA.mean(),x[x.half==2].EPA.mean(),len(x)))
print({a:(round(100*sum(w)/len(w)),len(w)) for a,w in W.items()})
b=pd.DataFrame(gb,columns=['seen','epa','ypc','h1','h2','n']); print(b.groupby('seen').agg(['mean','sem']).round(3).to_string()); print(len(b))
