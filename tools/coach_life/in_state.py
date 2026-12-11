import csv,sys
from collections import Counter
def read(d, first):
    k=Counter(); vol=Counter(); coord=Counter()
    for r in csv.DictReader(open(d+'/moves.csv')):
        s=int(r['season'])
        if s<first: continue
        cross = r['from_state'] and r['to_state'] and r['from_state']!=r['to_state']
        same_st = r['from_state'] and r['from_state']==r['to_state']
        if r['ended']=="left for another job" and r['gap']=="0" and r['moved']=="1" and r['to_level']!="Other" and r['from_level']!="Other":
            if r['from_state'] and r['to_state']:
                vol['same' if same_st else 'other']+=1
                if r['to_level'] in ('FBS',) and r['to_role'] in ('OC','DC'): coord['same' if same_st else 'other']+=1
        if r['to_level']=="FBS" and r['to_role']=="HC" and (r['moved']=="1" or r['from_role']!="HC"):
            if r['from_level']=="Other": continue
            if r['moved']=="0": kind='same school'
            elif cross: kind='other state'
            elif same_st: kind='in-state other school'
            else: kind='unknown'
            k[kind]+=1
            if r['moved']=="1" and r['from_role']=="HC" and r['from_level']!="NFL": k['from HC']+=1
    return k,vol,coord
for first in (2016,2005):
    print("from",first)
    for d in sys.argv[1:]:
        k,vol,coord=read(d,first)
        t=k['same school']+k['other state']+k['in-state other school']+k['unknown']
        print(f"  {d}: FBS HC hires {t}: in-state other {k['in-state other school']} ({100*k['in-state other school']/t:.1f}%), same school {k['same school']} ({100*k['same school']/t:.1f}%), other state {k['other state']} ({100*k['other state']/t:.1f}%), unknown {k['unknown']}, sitting HC {100*k['from HC']/t:.0f}%; voluntary moves in-state {vol['same']}/{vol['same']+vol['other']} = {100*vol['same']/(vol['same']+vol['other']):.1f}%; FBS coord in-state {coord['same']}/{coord['same']+coord['other']}")
