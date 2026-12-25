"""What a draft pick of each round turns into, how much a club's backups
play, and how clubs find their kickers.

Reads nflverse-data releases: `draft_picks` (draft_picks.csv), `snap_counts`
(snap_counts_YEAR.csv) and `weekly_rosters` (roster_weekly_YEAR.csv,
2013-2025), and writes data/real-world/late_picks.json:

- rounds: by round of the classes of 2013-2024, kickers, punters and long
  snappers left out, the share who start by their second season (half their
  side's snaps over the season) and who are active for six games or more as
  rookies; `undrafted` the same for the men on a weekly roster in their first
  year with no draft number;
- backups: the share of his side's snaps, and of 64 for the special teams
  ones, a club's men behind its starters play over a season, best first;
- specialists: of the clubs' week 1 kickers, punters and long snappers a
  season (2014-2025), who stayed and how the new ones came;
- picks_by_part: picks a draft at each position group in rounds 1-3, 4 and
  5-7, 2000-2025.

Usage: python3 -I late_picks.py DOWNLOADS_DIR [out.json]
Development checks only, never in-game tuning.
"""
import collections
import csv
import json
import sys

YEARS = range(2013, 2026)
GROUP = {'QB': 'QB', 'RB': 'RB', 'FB': 'RB', 'HB': 'RB', 'WR': 'WR', 'TE': 'TE', 'T': 'OL', 'G': 'OL', 'C': 'OL',
         'OL': 'OL', 'OT': 'OL', 'OG': 'OL', 'DE': 'DL', 'DT': 'DL', 'NT': 'DL', 'DL': 'DL', 'EDGE': 'DL', 'LB': 'LB',
         'OLB': 'LB', 'ILB': 'LB', 'MLB': 'LB', 'CB': 'DB', 'DB': 'DB', 'S': 'DB', 'FS': 'DB', 'SS': 'DB', 'SAF': 'DB',
         'K': 'K', 'P': 'P', 'LS': 'LS'}
SPOT = {'QB': 'QB', 'RB': 'RB', 'FB': 'RB', 'HB': 'RB', 'WR': 'WR', 'TE': 'TE', 'T': 'OT', 'OT': 'OT', 'G': 'IOL',
        'C': 'IOL', 'OG': 'IOL', 'OL': 'IOL', 'DE': 'EDGE', 'OLB': 'EDGE', 'DT': 'DT', 'NT': 'DT', 'DL': 'DT',
        'LB': 'LB', 'ILB': 'LB', 'MLB': 'LB', 'CB': 'CB', 'DB': 'CB', 'S': 'S', 'FS': 'S', 'SS': 'S'}
# Starters and places on the 53, the engine's `league::depth_slots`.
SLOTS = {'QB': (1, 3), 'RB': (1, 4), 'WR': (3, 6), 'TE': (1, 3), 'OT': (2, 4), 'IOL': (3, 5), 'EDGE': (2, 5),
         'DT': (2, 5), 'LB': (2, 5), 'CB': (2, 6), 'S': (2, 4)}
SPECIAL = ('K', 'P', 'LS')


def rows(path):
    with open(path) as f:
        yield from csv.DictReader(f)


def main(folder, out):
    active = collections.defaultdict(collections.Counter)
    week1 = collections.defaultdict(dict)
    men = {}
    for y in YEARS:
        for r in rows(f'{folder}/roster_weekly_{y}.csv'):
            who = r['gsis_id']
            pos = GROUP.get(r['depth_chart_position']) or GROUP.get(r['position'])
            if r['game_type'] != 'REG' or not who or not pos:
                continue
            men[who] = (pos, r['entry_year'], r['draft_number'], r['pfr_id'])
            active[y][who] += r['status'] == 'ACT'
            if r['week'] == '1' and r['status'] == 'ACT':
                week1[y][who] = (r['team'], pos)
    share = collections.Counter()
    season = collections.defaultdict(lambda: [0.0, 0.0])
    games = collections.defaultdict(set)
    for y in YEARS:
        for r in rows(f'{folder}/snap_counts_{y}.csv'):
            if r['game_type'] != 'REG':
                continue
            side = max(float(r['offense_pct'] or 0), float(r['defense_pct'] or 0))
            share[y, r['pfr_player_id']] += side
            games[y, r['team']].add(r['game_id'])
            spot = SPOT.get(r['position'].split('/')[0])
            if spot:
                e = season[y, r['team'], spot, r['pfr_player_id']]
                e[0] += side
                e[1] += float(r['st_snaps'] or 0) / 64

    def starts(y, pfr):
        return share[y, pfr] / (17 if y >= 2021 else 16) >= 0.5

    def fate(y, who, pfr):
        return starts(y, pfr) or starts(y + 1, pfr), active[y][who] >= 6

    picks = [r for r in rows(f'{folder}/draft_picks.csv') if int(r['season']) >= 2000]
    drafted = {r['gsis_id'] for r in picks}
    found = collections.defaultdict(list)
    for r in picks:
        y, pos = int(r['season']), GROUP.get(r['position'])
        if 2013 <= y <= 2024 and pos and pos not in SPECIAL:
            found[int(r['round'])].append(fate(y, r['gsis_id'], r['pfr_player_id']))
    for who, (pos, entry, number, pfr) in men.items():
        if pos not in SPECIAL and not number and who not in drafted and entry and 2013 <= int(entry) <= 2024:
            found['undrafted'].append(fate(int(entry), who, pfr))
    mean = lambda v, k: round(sum(x[k] for x in v) / len(v), 3)
    rounds = {str(k): {'men': len(v), 'starts_by_year_2': mean(v, 0), 'active_as_rookie': mean(v, 1)}
              for k, v in sorted(found.items(), key=lambda x: str(x[0]))}

    clubs = collections.defaultdict(list)
    for (y, team, spot, _), (side, st) in season.items():
        n = len(games[y, team])
        clubs[y, team, spot].append((side / n, st / n))
    backups = {}
    for spot, (first, last) in SLOTS.items():
        ranked = [sorted(v, key=lambda x: -x[0] - x[1]) for (_, _, s), v in clubs.items() if s == spot]
        backups[spot] = [round(sum(sum(r[k]) for r in ranked if len(r) > k) / len(ranked), 2) for k in range(first, last)]

    came = {p: collections.Counter() for p in SPECIAL}
    for y in range(2014, 2026):
        before = {(who, team) for who, (team, _) in week1[y - 1].items()}
        for who, (team, pos) in week1[y].items():
            if pos in SPECIAL:
                _, entry, number, _ = men[who]
                rookie = 'drafted_rookie' if number else 'undrafted_rookie'
                came[pos]['stayed' if (who, team) in before else rookie if entry == str(y) else 'veteran'] += 1
    parts = {}
    for name, lo, hi in (('1-3', 1, 3), ('4', 4, 4), ('5-7', 5, 7)):
        c = collections.Counter(GROUP.get(r['position']) for r in picks if lo <= int(r['round']) <= hi)
        parts[name] = {k: round(v / 26, 2) for k, v in sorted(c.items(), key=lambda x: str(x[0])) if k}
    data = {'source': 'nflverse-data releases draft_picks, snap_counts and weekly_rosters; scripts/late_picks.py',
            'rounds': rounds, 'backups': backups,
            'specialists': {p: {k: round(v / 12, 2) for k, v in c.items()} for p, c in came.items()},
            'picks_by_part': parts}
    with open(out, 'w') as f:
        json.dump(data, f, indent=1)
        f.write('\n')


if __name__ == '__main__':
    main(sys.argv[1], sys.argv[2] if len(sys.argv) > 2 else 'data/real-world/late_picks.json')
