"""Does a defense do better against its second option team of a season, and what halves do to option offenses.

Reads /tmp/pbp/<season>.parquet, downloaded from sportsdataverse-data's release
cfbfastR_cfb_pbp (play_by_play_<season>.parquet). Needs pandas and pyarrow.
Results in docs/design/option-offense.md, section 2."""
import pyarrow.parquet as q, pandas as pd, numpy as np
C=['game_id','pos_team','def_pos_team','rush','pass','EPA','home_team_division','away_team_division','start_date','half']
A={'Army','Navy','Air Force'}; R=[];H=[]
for y in [2014,2019,2022,2023,2024,2025,2026]:
    d=q.read_table(f'/tmp/pbp/{y}.parquet',columns=C).to_pandas()
    s=d[((d.rush==1)|(d['pass']==1))&(d.home_team_division=='fbs')&(d.away_team_division=='fbs')]
    pr=s.groupby('pos_team')['pass'].mean(); nn=s.groupby('pos_team').game_id.nunique(); opt=set(pr[(pr<.255)&(nn>=6)].index)|A
    h=s.assign(o=s.pos_team.isin(opt)).groupby(['o','half']).EPA.mean().unstack(); H.append(h)
    gm=s.groupby(['game_id','pos_team','def_pos_team']).agg(e=('EPA','mean'),d=('start_date','first')).reset_index()
    de=gm[~gm.pos_team.isin(opt)].groupby('def_pos_team').e.mean(); oe=gm.groupby('pos_team').e.mean()
    o=gm[gm.pos_team.isin(opt)&~gm.def_pos_team.isin(opt)].sort_values('d'); seen={}
    for r in o.itertuples():
        R.append((seen.get(r.def_pos_team,0)>0, r.e-oe[r.pos_team]-de.get(r.def_pos_team,np.nan))); seen[r.def_pos_team]=1
b=pd.DataFrame(R,columns=['seen','adj']);print(b.groupby('seen').adj.agg(['mean','sem','count']).round(3)); print(sum(H)/len(H))
