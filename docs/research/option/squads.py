"""Real squads by position, the option teams against everyone else: squads.py <folder for the downloads>.

Reads cfbfastR-data's college rosters (cfb_rosters_<season>.csv, ESPN's), 2009 to
2025, downloading each once. A squad is scaled to the typical 119.7 men; a team
season counts with 80 or more men whose position is known. Results in
docs/design/option-offense.md, "OP2 built"; the shares are in
crates/afm-engine/src/world/option_staff.rs, `squad_share`."""
import collections, csv, os, sys, urllib.request

SEASONS = range(2009, 2026)
URL = 'https://raw.githubusercontent.com/sportsdataverse/cfbfastR-data/main/rosters/csv/cfb_rosters_{}.csv'
ACADEMIES = {'Army', 'Navy', 'Air Force'}
# The other schools that ran it, by the seasons they did.
OTHERS = {
    'Georgia Tech': range(2008, 2019),
    'New Mexico': range(2012, 2019),
    'Georgia Southern': range(2010, 2022),
    'Kennesaw State': range(2015, 2024),
    'The Citadel': range(2010, 2023),
    'Wofford': range(2004, 2018),
    'Rice': range(2024, 2026),
}
GROUPS = {
    'QB': 'QB', 'RB': 'RB', 'FB': 'RB', 'SB': 'RB', 'HB': 'RB', 'TB': 'RB', 'AB': 'RB', 'WR': 'WR', 'TE': 'TE',
    'OL': 'OL', 'OT': 'OL', 'OG': 'OL', 'G': 'OL', 'C': 'OL', 'T': 'OL', 'DL': 'DL', 'DE': 'DL', 'DT': 'DL',
    'NT': 'DL', 'EDGE': 'DL', 'LB': 'LB', 'ILB': 'LB', 'OLB': 'LB', 'DB': 'DB', 'CB': 'DB', 'S': 'DB', 'SAF': 'DB',
    'PK': 'K', 'K': 'K', 'P': 'P', 'LS': 'LS',
}
SHOWN = ['QB', 'RB', 'WR', 'TE', 'OL', 'DL', 'LB', 'DB']
SQUAD = 119.7


def rosters(folder, season):
    path = os.path.join(folder, f'cfb_rosters_{season}.csv')
    if not os.path.exists(path):
        urllib.request.urlretrieve(URL.format(season), path)
    with open(path, newline='', encoding='utf-8') as f:
        return list(csv.DictReader(f))


def optioned(team, season):
    return team in OTHERS and season in OTHERS[team]


def table(name, data, keep):
    """The kept team seasons' men at each position and their pounds, on average."""
    men, pounds, teams = collections.Counter(), collections.defaultdict(list), 0
    for season, rows in data.items():
        by_team = collections.defaultdict(collections.Counter)
        for r in rows:
            if not keep(r['team'], season):
                continue
            group = GROUPS.get((r.get('position') or '').upper())
            by_team[r['team']][group] += 1
            weight = r.get('weight') or ''
            if group and weight.replace('.', '', 1).isdigit() and 140 < float(weight) < 400:
                pounds[group].append(float(weight))
        for counts in by_team.values():
            known = sum(n for g, n in counts.items() if g)
            if known >= 80 and known > 0.9 * sum(counts.values()):
                teams += 1
                for g in SHOWN:
                    men[g] += SQUAD * counts[g] / known
    row = '  '.join(f'{g} {men[g] / max(1, teams):4.1f}' for g in SHOWN)
    ol = pounds['OL']
    print(f'{name:<22} {teams:>5} team seasons  {row}  linemen {sum(ol) / max(1, len(ol)):.0f} lb')


def main():
    folder = sys.argv[1]
    os.makedirs(folder, exist_ok=True)
    data = {season: rosters(folder, season) for season in SEASONS}
    table('everyone else', data, lambda t, y: t not in ACADEMIES and not optioned(t, y))
    table('the academies', data, lambda t, y: t in ACADEMIES)
    table('other option teams', data, optioned)
    for team in sorted(ACADEMIES):
        table(team, data, lambda t, y: t == team)
    for team in OTHERS:
        table(team, data, lambda t, y: t == team and optioned(t, y))


main()
