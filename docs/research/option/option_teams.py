"""Every FBS team's pass share and run numbers by season, the option teams first: option_teams.py 2024 2025 2026.

Reads /tmp/pbp/<season>.parquet, downloaded from sportsdataverse-data's release
cfbfastR_cfb_pbp (play_by_play_<season>.parquet). Needs pandas and pyarrow.
Results in docs/design/option-offense.md, section 2."""
import pyarrow.parquet as q, pandas as pd, sys
C=['game_id','pos_team','def_pos_team','rush','pass','down','distance','yards_to_goal','yards_gained','EPA','play_type','rusher_player_name','passer_player_name','drive_id','new_drive_pts','pos_team_score','home_team','away_team','home_team_division','away_team_division','fumble_vec','drive_time_minutes_elapsed','drive_time_seconds_elapsed','punt','pos_score_diff_start','period','home_team_pregame_elo','away_team_pregame_elo','completion','pass_attempt','sack','int','drive_result','drive_yards']
A=['Army','Navy','Air Force']
for y in sys.argv[1:]:
    d=q.read_table(f'/tmp/pbp/{y}.parquet',columns=C).to_pandas()
    fbs=(d.home_team_division=='fbs')&(d.away_team_division=='fbs')
    d=d[fbs]
    s=d[(d.rush==1)|(d['pass']==1)].copy()
    g=s.groupby('pos_team'); n=g.game_id.nunique()
    t=pd.DataFrame({'g':n,'pass%':100*g['pass'].mean(),'plays':g.size()/n})
    r=s[s.rush==1]; p=s[s['pass']==1]
    t['ry']=r.groupby('pos_team').yards_gained.sum()/n
    t['ypc']=r.groupby('pos_team').yards_gained.mean()
    t['ypdb']=p.groupby('pos_team').yards_gained.mean()
    t['ypcmp']=p[p.completion==1].groupby('pos_team').yards_gained.mean()
    t['10+r']=100*(r.yards_gained>=10).groupby(r.pos_team).mean()
    t['20+r']=100*(r.yards_gained>=20).groupby(r.pos_team).mean()
    t['loss']=100*(r.yards_gained<0).groupby(r.pos_team).mean()
    # QB carries: main passer(s)
    pc=p.groupby(['pos_team','passer_player_name']).size().reset_index(name='k'); qb=set(map(tuple,pc[pc.k>=20][['pos_team','passer_player_name']].values))
    r2=r[r.rusher_player_name.notna()]
    isq=pd.Series([(a,b) in qb for a,b in zip(r2.pos_team,r2.rusher_player_name)],index=r2.index)
    t['qb%']=100*isq.groupby(r2.pos_team).mean()
    rc=r2.groupby(['pos_team','rusher_player_name']).size().reset_index(name='k'); rc=rc[rc.k>=15]
    t['rushers15+']=rc.groupby('pos_team').size()
    f=d[(d.down==4)]; go=(f.rush==1)|(f['pass']==1)
    fs=f[(f.distance<=3)]; gs=(fs.rush==1)|(fs['pass']==1)
    t['4go%']=100*go.groupby(f.pos_team).mean(); t['4&1-3go%']=100*gs.groupby(fs.pos_team).mean()
    dr=s.groupby(['pos_team','drive_id']).agg(k=('rush','size')).reset_index()
    t['drives']=dr.groupby('pos_team').size()/n; t['pl/dr']=dr.groupby('pos_team').k.mean()
    e=d.drop_duplicates('drive_id'); sec=e.drive_time_minutes_elapsed*60+e.drive_time_seconds_elapsed
    t['TOP']=sec.groupby(e.pos_team).sum()/n/60
    t['epa/pl']=g.EPA.mean()
    t['pts/dr']=e.groupby('pos_team').new_drive_pts.mean()
    t=t[t.g>=6]
    print('=====',y,'FBS teams',len(t),'pass%% sd %.1f'%t['pass%'].std())
    pd.set_option('display.width',250); pd.set_option('display.max_columns',40)
    o=t.sort_values('pass%')
    print(o.head(9).round(1).to_string()); print(o.tail(5)[['pass%','plays','ry']].round(1).to_string()); 
    print('mean',t.mean().round(1).to_dict())
    fz=s[(s.pos_team.isin(A))]
    print('first/second down neutral pass%',(100*fz[(fz.down<=2)&(fz.pos_score_diff_start.abs()<=8)].groupby('pos_team')['pass'].mean()).round(0).to_dict(),'3rd&7+',(100*fz[(fz.down==3)&(fz.distance>=7)].groupby('pos_team')['pass'].mean()).round(0).to_dict(),'down 9+',(100*fz[fz.pos_score_diff_start<=-9].groupby('pos_team')['pass'].mean()).round(0).to_dict(),'down9+ 4q',(100*fz[(fz.pos_score_diff_start<=-9)&(fz.period==4)].groupby('pos_team')['pass'].mean()).round(0).to_dict())
