import pandas as pd,numpy as np,sys
f=sys.argv[1]; lo,hi=int(sys.argv[2]),int(sys.argv[3])
d=pd.read_csv(f); d['yr']=d.year-d.entry+1; d['age']=d.year-d.born
for pos in ['QB','OT']:
    x=d[(d.pos==pos)&d.year.between(lo,hi)].copy()
    if pos=='QB' : jobs=1
    else: jobs=2
    # usual starter: top `jobs` snaps per team
    st=x[x.start_ovr>0].copy(); st['rk']=st.groupby(['year','team']).snaps.rank(ascending=False,method='first')
    s=st[(st.rk<=jobs)&(st.team>=0)&(st.snaps>300)]
    print('==',pos,'starters overall median',s.start_ovr.median(),'sd',round(s.start_ovr.std(),2),'age',s.age.mean().round(1))
    x['gap']=x.start_ovr-s.start_ovr.median()
    x['pk']=pd.cut(x.pick.where(x.pick>0,999),[0,10,32,64,105,300,1000],labels=['1-10','11-32','33-64','65-105','106+','ud'])
    spot=x.groupby('year').snaps.sum()/32/jobs
    x['share']=100*x.snaps/x.year.map(spot)
    y=x[x.yr.between(1,10)&(x.start_ovr>0)]
    print(y.pivot_table(index='pk',columns='yr',values='gap',observed=True).round(1).to_string())
    print('share of spot (men with a season)'); print(y.pivot_table(index='pk',columns='yr',values='share',observed=True).round(0).to_string())
    print('men a class', (y[y.yr==1].groupby('pk',observed=True).id.nunique()/y[y.yr==1].entry.nunique()).round(1).to_dict())
    a=x[x.start_ovr>0].groupby('age').agg(n=('id','size'),ovr=('start_ovr','mean'),sn=('snaps','sum')); a['sn']=(100*a.sn/a.sn.sum()).round(1); print(a.round(1).T.to_string())
    # within man change of overall by age
    b=x[x.start_ovr>0][['id','year','start_ovr','age','snaps']]; c=b.copy(); c['year']-=1
    m=b.merge(c,on=['id','year'],suffixes=('','2')); m['d']=m.start_ovr2-m.start_ovr
    print('yearly change, all:',m.groupby('age').d.mean().round(2).to_dict()); r=m[m.snaps>500]; print('regulars:',r.groupby('age').d.mean().round(2).to_dict())
    if pos=='QB':
        q=x[x.dropbacks>=60].copy(); t=q.groupby('year')[['epa','dropbacks']].sum(); q['y']=q.epa/q.dropbacks-q.year.map(t.epa/t.dropbacks)
        w=q.dropbacks; X=np.c_[np.ones(len(q)),q.start_ovr]; W=np.sqrt(w)
        b=np.linalg.lstsq(X*W.values[:,None],q.y*W,rcond=None)[0]; print('EPA/dropback a point of overall',b[1].round(4))
        g=q[q.dropbacks>=300]; print('starters EPA sd',g.y.std().round(3)); 
        q['pk2']=q.pk
        z=q[q.yr.between(1,8)].groupby(['pk','yr'],observed=True).apply(lambda g:(g.y*g.dropbacks).sum()/g.dropbacks.sum()).unstack().round(3); print(z.to_string())
