"""Builds `position_moves.json`: how often a returning college player changes
position group from one fall to the next, where he goes, how often he goes
back, and who moves (2026-12-30).

    python3 -I scripts/position_moves.py DIR OUT.json

DIR holds ESPN files from the sportsdataverse-data releases
(https://github.com/sportsdataverse/sportsdataverse-data/releases):
  cfb_rosters_YEAR.parquet 2020-2026 (rosters, FBS and FCS),
  box_YEAR.parquet 2022-2026 (the player box scores).
Needs pandas, numpy and pyarrow.

The groups are QB, RB, WR, TE, OL, DL, LB and DB: ESPN lists most linemen and
backs that way, so tackle to guard or corner to safety can't be seen. A man
counts when he is on the same school's roster both falls; kickers, punters
and snappers are left out. `by_place` ranks an FBS group by games with a line
in the box score, so a man with fewer men ahead than start there is 1. The
file gives each man one weight for all his seasons (his latest), so weights
at the time of a move can't be read.
"""
import json
import sys

import pandas as pd

GROUP = {'QB': 'QB', 'RB': 'RB', 'FB': 'RB', 'WR': 'WR', 'TE': 'TE', 'OL': 'OL', 'OT': 'OL', 'G': 'OL', 'C': 'OL',
         'DL': 'DL', 'DE': 'DL', 'DT': 'DL', 'NT': 'DL', 'EDGE': 'DL', 'LB': 'LB', 'DB': 'DB', 'S': 'DB', 'CB': 'DB'}
STARTERS = {'WR': 3, 'RB': 1, 'TE': 1, 'DL': 4, 'LB': 3, 'DB': 5}


def pct(x, n=1):
    return round(100 * float(x), n)


def main():
    folder, out = sys.argv[1], sys.argv[2]
    r = pd.concat([pd.read_parquet(f'{folder}/cfb_rosters_{y}.parquet') for y in range(2020, 2027)], ignore_index=True)
    r['season'] = r.season.astype(int)
    r['g'] = r.position_abbreviation.map(GROUP)
    r = r[r.g.notna()].drop_duplicates(['season', 'athlete_id'])
    box = pd.concat([pd.read_parquet(f'{folder}/box_{y}.parquet') for y in range(2022, 2027)], ignore_index=True)
    box = box[~box.category.astype(str).str.contains('kick|punt', case=False)]
    games = box.groupby(['season', 'athlete_id']).game_id.nunique().rename('games').reset_index()
    games['season'] = games.season.astype(int)
    games['athlete_id'] = games.athlete_id.astype(r.athlete_id.dtype)
    r = r.merge(games, on=['season', 'athlete_id'], how='left')
    r['games'] = r.games.fillna(0)
    later = r[['season', 'athlete_id', 'team_id', 'g']]
    m = r.merge(later.assign(season=later.season - 1), on=['season', 'athlete_id'], suffixes=('', '2'))
    s = m[m.team_id == m.team_id2].copy()
    s['moved'] = s.g != s.g2
    a_year = {}
    for (y, d), x in s.groupby(['season', 'division']):
        a_year.setdefault(d, {})[str(y + 1)] = {'men': len(x), 'moved': pct(x.moved.mean(), 2)}
    s = s[s.season >= 2021]
    c = s[s.moved]
    after = later.assign(season=later.season - 2).rename(columns={'g': 'g3', 'team_id': 'team_id3'})
    u = c.merge(after, on=['season', 'athlete_id'])
    u = u[u.team_id3 == u.team_id]
    front = u.g.isin(['LB', 'DL']) & u.g2.isin(['LB', 'DL'])
    f = s[(s.season >= 2024) & (s.division == 'fbs') & s.g.isin(list(STARTERS))].copy()
    f['ahead'] = f.groupby(['season', 'team_id', 'g']).games.rank(ascending=False, method='min') - 1
    place = pd.cut(f.ahead / f.g.map(STARTERS), [-1, .99, 1.99, 2.99, 99], labels=['1', '2', '3', '4 and lower'])
    pairs = (c.g + ' to ' + c.g2).value_counts(normalize=True)
    by = f.groupby(place, observed=True).moved.agg(['mean', 'size'])
    res = {
        'source': 'ESPN rosters 2020-2026 and player box scores 2022-2026 (sportsdataverse-data releases)',
        'moved_in_100_returning': a_year,
        'gone_back_the_next_fall_in_100_moves': {
            'all': pct((u.g3 == u.g).mean()), 'without_LB_and_DL_swaps': pct((u[~front].g3 == u[~front].g).mean()),
            'moves': len(u)},
        'by_place_in_line_fbs': {k: {'men': int(v['size']), 'moved': pct(v['mean'])} for k, v in by.iterrows()},
        'moves_in_100': {k: pct(v, 2) for k, v in pairs.items()},
        'moves': len(c),
    }
    with open(out, 'w') as fh:
        json.dump(res, fh, indent=1)
        fh.write('\n')


main()
