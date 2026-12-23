"""What real clubs draft for: places on the 53 and how often they open.

Reads nflverse-data releases: `weekly_rosters` (roster_weekly_YEAR.csv,
2013-2025) and `draft_picks` (draft_picks.csv), and writes
data/real-world/draft_demand.json:

- places: men a club carries per position on opening day (active or inactive),
  2017-2025;
- leave: the share of them on no club's opening-day list a year later (active,
  inactive, reserve, PUP or suspended), and openings_share, places x leave;
- leave_by_age: that share by age less the position's typical retirement age
  (the engine's `career::retire_age`), 2013-2024;
- draft_share: each group's share of all 6,644 picks of 2000-2025. The groups
  (OL, front seven, DB) come from every pick; inside a group the split is
  `draft_positions_2000_2025.csv`'s, which left out 340 picks listed only as
  "DB", "OL" or "DL" and so reads backs in the secondary low;
- draft_year_sd: how much a group's picks swing from year to year against
  what chance alone would give (the square root of its mean).

A man's position is his depth chart's; an end is an edge unless Next Gen Stats
lists him inside or he weighs 285 lb, an outside linebacker is an edge when
Next Gen Stats says so or, unlisted, from 246 lb; an unlisted "DB" is a corner
under 198 lb.

Usage: python3 -I draft_demand.py DOWNLOADS_DIR [out.json]
Development checks only, never in-game tuning.
"""
import collections
import csv
import json
import os
import statistics
import sys

POS = 'QB RB WR TE OT IOL EDGE DT LB CB S'.split()
RETIRE = dict(QB=35, RB=28, WR=30, EDGE=30, LB=30, CB=30, S=30, TE=31, DT=31, OT=32, IOL=32)
YEARS = range(2013, 2026)
GROUPS = {'QB': ['QB'], 'RB': ['RB'], 'WR': ['WR'], 'TE': ['TE'], 'OL': ['OT', 'IOL'],
          'front seven': ['EDGE', 'DT', 'LB'], 'DB': ['CB', 'S']}
CATS = {'QB': ['QB'], 'RB': ['RB'], 'WR': ['WR'], 'TE': ['TE'], 'OL': ['OL'], 'front seven': ['DL', 'LB'],
        'DB': ['DB', 'FS']}


def position(row, ngs):
    d = row['depth_chart_position']
    try:
        w = float(row['weight'] or 0)
    except ValueError:
        w = 0
    if d in ('QB', 'WR', 'TE', 'CB'):
        return d
    if d in ('RB', 'FB', 'HB'):
        return 'RB'
    if d in ('T', 'OT'):
        return 'OT'
    if d in ('G', 'C', 'OG', 'OL'):
        return 'OT' if d == 'OL' and ngs == 'T' else 'IOL'
    if d in ('DT', 'NT'):
        return 'DT'
    if d in ('DE', 'DL'):
        return 'DT' if ngs == 'INTERIOR_LINE' or (not ngs and w >= 285) else 'EDGE'
    if d in ('OLB', 'LB'):
        if ngs in ('MLB', 'OLB'):
            return 'LB'
        return 'EDGE' if ngs == 'EDGE' or w >= 246 else 'LB'
    if d in ('ILB', 'MLB'):
        return 'LB'
    if d in ('FS', 'SS', 'S', 'SAF'):
        return 'S'
    if d == 'DB':
        return 'CB' if ngs in ('CB', 'SLOT_CB') or (not ngs and w < 198) else 'S'
    return None


def main():
    src = sys.argv[1]
    here = os.path.dirname(os.path.abspath(__file__))
    out = sys.argv[2] if len(sys.argv) > 2 else os.path.join(here, '..', 'draft_demand.json')
    rows = {y: {} for y in YEARS}
    ngs = collections.defaultdict(collections.Counter)
    for y in YEARS:
        with open(os.path.join(src, f'roster_weekly_{y}.csv'), newline='') as f:
            for r in csv.DictReader(f):
                who = r['gsis_id'] or r['full_name']
                if r['ngs_position']:
                    ngs[who][r['ngs_position']] += 1
                if r['week'] == '1' and r['status'] in ('ACT', 'INA', 'RES', 'PUP', 'SUS'):
                    rows[y][who] = r
    men = {y: {k: (position(r, ngs[k].most_common(1)[0][0] if ngs[k] else ''), r) for k, r in rows[y].items()}
           for y in YEARS}
    places, gone, seen = collections.Counter(), collections.Counter(), collections.Counter()
    by_age = collections.defaultdict(lambda: [0, 0])
    for y in YEARS:
        for k, (p, r) in men[y].items():
            if p is None or r['status'] not in ('ACT', 'INA'):
                continue
            left = y < YEARS[-1] and k not in men[y + 1]
            if y >= 2017:
                places[p] += 1
                if y < YEARS[-1]:
                    seen[p] += 1
                    gone[p] += left
            if y < YEARS[-1] and r['birth_date'][:4].isdigit():
                x = min(max(y - int(r['birth_date'][:4]) - RETIRE[p], -8), 4)
                by_age[x][0] += left
                by_age[x][1] += 1
    clubs = 32 * (YEARS[-1] - 2016)
    openings = {p: places[p] * gone[p] / seen[p] for p in POS}
    total = sum(openings.values())
    with open(os.path.join(src, 'draft_picks.csv'), newline='') as f:
        picks = [r for r in csv.DictReader(f) if 2000 <= int(r['season']) <= 2025]
    with open(os.path.join(here, '..', 'draft_positions_2000_2025.csv'), newline='') as f:
        listed = next(r for r in csv.DictReader(f) if r['band'] == 'all')
    share, swing = {}, {}
    for g, ps in GROUPS.items():
        n = [sum(r['season'] == str(y) and r['category'] in CATS[g] for r in picks) for y in range(2000, 2026)]
        inside = sum(float(listed[f'pct_{p}']) for p in ps)
        for p in ps:
            share[p] = round(100 * sum(n) / len(picks) * float(listed[f'pct_{p}']) / inside, 1)
        mean, sd = statistics.mean(n), statistics.stdev(n)
        swing[g] = {'mean': round(mean, 1), 'sd': round(sd, 1), 'of_chance': round(sd / mean ** 0.5, 2)}
    data = {
        'source': 'nflverse-data releases weekly_rosters 2013-2025 and draft_picks 2000-2025; '
                  'scripts/draft_demand.py',
        'places': {p: round(places[p] / clubs, 2) for p in POS},
        'leave': {p: round(gone[p] / seen[p], 3) for p in POS},
        'openings_share': {p: round(100 * openings[p] / total, 1) for p in POS},
        'leave_by_age': {str(x): {'leave': round(v[0] / v[1], 3), 'men': v[1]} for x, v in sorted(by_age.items())},
        'draft_share': share,
        'draft_year_sd': swing,
    }
    with open(out, 'w') as f:
        json.dump(data, f, indent=1)
        f.write('\n')
    print(json.dumps(data))


if __name__ == '__main__':
    main()
