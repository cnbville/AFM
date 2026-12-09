"""The real NFL clock timeouts (GAPS.md, "The clock barely runs between some
in-bounds snaps"): how often a side calls a timeout after a play that leaves
the clock running, by the time left in the half, from nflverse
play-by-play, regular seasons 2021-2025. Writes nfl_timeout_habit.csv.

A play that leaves the clock running: a run, a scramble, a sack or a catch
that ends in bounds with no score, flag or turnover, followed by the same
offense's next snap in the same quarter. A timeout row between the two is
the defense's or the offense's by `timeout_team`. Only a side with a
timeout left counts.

- The defense in the fourth quarter, behind or tied: by how far it trails
  (0 tied, 1 by 1-8, 2 by 9-16, 3 by 17 or more) and the offense's next down
  (1 a first down, 2 any later down).
- The defense in the second quarter, any score: by the offense's next down
  (1, 2, 3 for third or fourth) and whether the play was a run (1) or not
  (0), the defense's read of an offense playing the half out.
- The offense in the hurry-up, behind or tied in the fourth quarter and at
  any score in the second (one playing the half out calls none): only a
  timeout that stops the clock, called within 15 s of game clock of the
  play's snap (a timeout taken late on the play clock to set up a play
  saves no time).

Time, the seconds left in the half: 0 7:00-5:00, 1 5:00-4:00, 2 4:00-3:00,
3 3:00-2:30, 4 2:30-2:00, 5 2:00-1:40, 6 1:40-1:00, 7 1:00-0:25, 8 0:25-0
(each bin's upper bound counted in it). A cell with fewer than 20 plays
reads its row pooled over the down, then the play, then the margin, then the
bin before it; `n` is the plays the rate was read from.

    python3 scripts/nfl_timeouts.py <folder with pbp_2021.parquet or pbp_2021.csv.gz ...>
"""
import os
import sys

import numpy as np
import pandas as pd

d = sys.argv[1]
cols = ['game_id', 'season_type', 'qtr', 'game_seconds_remaining', 'half_seconds_remaining', 'play_type',
        'qb_kneel', 'qb_spike', 'out_of_bounds', 'touchdown', 'penalty', 'timeout', 'timeout_team',
        'fumble_lost', 'interception', 'safety', 'incomplete_pass', 'two_point_attempt', 'score_differential',
        'posteam', 'down', 'posteam_timeouts_remaining', 'defteam_timeouts_remaining', 'sack']
frames = []
for y in [2021, 2022, 2023, 2024, 2025]:
    pq = f'{d}/pbp_{y}.parquet'
    f = pd.read_parquet(pq, columns=cols) if os.path.exists(pq) else pd.read_csv(
        f'{d}/pbp_{y}.csv.gz', usecols=cols, low_memory=False)
    frames.append(f[f.season_type == 'REG'])
p = pd.concat(frames).reset_index(drop=True)

snaps = {'run', 'pass', 'punt', 'field_goal', 'qb_kneel', 'qb_spike'}
g, pt, gs, q, pos = (p[c].values for c in ['game_id', 'play_type', 'game_seconds_remaining', 'qtr', 'posteam'])
flag = lambda c: (p[c].fillna(0).values == 1)
kneel, spike, oob, td, pen, to = flag('qb_kneel'), flag('qb_spike'), flag('out_of_bounds'), flag('touchdown'), \
    flag('penalty'), flag('timeout')
lost, pick, safety, inc, two, sack = flag('fumble_lost'), flag('interception'), flag('safety'), \
    flag('incomplete_pass'), flag('two_point_attempt'), flag('sack')
team = p.timeout_team.values
rows = []
n = len(p)
for i in range(n):
    if pt[i] not in ('run', 'pass') or kneel[i] or spike[i] or oob[i] or td[i] or pen[i] or lost[i] or pick[i] \
            or safety[i] or inc[i] or two[i]:
        continue
    j, off, de = i + 1, False, False
    while j < n and g[j] == g[i]:
        if pt[j] in snaps:
            break
        if to[j]:
            if team[j] == pos[i]:
                off = True
            else:
                de = True
        j += 1
    if j >= n or g[j] != g[i] or q[j] != q[i] or pos[j] != pos[i]:
        continue
    rows.append((q[i], p.half_seconds_remaining.iat[i], p.score_differential.iat[i], p.posteam_timeouts_remaining.iat[i],
                 p.defteam_timeouts_remaining.iat[i], off and gs[i] - gs[j] <= 15, de,
                 pt[i] == 'run' and not sack[i], p.down.iat[j]))
r = pd.DataFrame(rows, columns=['q', 'hs', 'sd', 'oto', 'dto', 'off', 'de', 'run', 'down'])
edges = [420, 300, 240, 180, 150, 120, 100, 60, 25, 0]
r = r[(r.hs <= 420) & (r.q.isin([2, 4]))].copy()
r['time'] = np.searchsorted(-np.array(edges[1:]), -r.hs.values, side='right').clip(0, 8)
r['next'] = r.down.clip(1, 3).astype(int)


def rate(s, col, keys):
    """The rate for each key, pooled down `keys` (most specific first) when thin."""
    for k in keys:
        t = s
        for c, v in k:
            t = t[t[c] == v]
        if len(t) >= 20:
            return t[col].mean(), len(t)
    return None


out = []
# The defense in the fourth quarter, behind or tied.
d4 = r[(r.q == 4) & (r.sd >= 0) & (r.dto > 0)].copy()
d4['margin'] = np.select([d4.sd == 0, d4.sd <= 8, d4.sd <= 16], [0, 1, 2], 3)
d4['dn'] = (d4.next >= 2).astype(int) + 1
for m in range(4):
    for dn in (1, 2):
        last = None
        for t in range(9):
            got = rate(d4, 'de', [[('margin', m), ('dn', dn), ('time', t)], [('margin', m), ('time', t)]])
            got = got or last
            last = got
            if got:
                out.append(('def', 4, m, dn, -1, t, got[0], got[1]))
# The defense in the second quarter.
d2 = r[(r.q == 2) & (r.dto > 0)].copy()
for dn in (1, 2, 3):
    for rn in (0, 1):
        last = None
        for t in range(9):
            got = rate(d2, 'de', [[('next', dn), ('run', rn), ('time', t)], [('next', dn), ('time', t)], [('time', t)]])
            got = got or last
            last = got
            if got:
                out.append(('def', 2, -1, dn, rn, t, got[0], got[1]))
# The offense in the hurry-up: the fourth quarter behind or tied, and the
# second at any score (an offense playing the half out calls none).
for qq, o in [(2, r[(r.q == 2) & (r.oto > 0)]), (4, r[(r.q == 4) & (r.sd <= 0) & (r.oto > 0)])]:
    last = None
    for t in range(9):
        got = rate(o, 'off', [[('time', t)]]) or last
        last = got
        out.append(('off', qq, -1, -1, -1, t, got[0], got[1]))
with open('nfl_timeout_habit.csv', 'w') as f:
    f.write('side,quarter,margin,down,run,time,rate,n\n')
    for row in out:
        f.write(','.join(str(x) for x in row[:6]) + f',{row[6]:.4f},{row[7]}\n')
print('plays', len(r), 'rows', len(out))
