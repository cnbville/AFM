# The engine's baseline

What the match engine plays like today beside real football, and how sure each number is. Read this before sizing an engine lane: a number that sits inside "one league ±" on one test league says nothing.

Measured 2026-12-29 with a rush that gets there when a real one does (`docs/match-engine.md`, "The rush gets there when a real one does"), over main a255554; FBS and FCS again on 2026-12-30 with college offenses at college pace ("College offenses play at college pace" there), over main 98d38b6, which leaves the NFL's and high school's games as they were. The baselines before it are in this file's history.

**Read differently since:** until this measure `match_check` counted plays a flag had wiped out in some sums (yards after a catch, air yards, passes of 20 air yards and more, touchdowns, scrambles, the runs by length) and left them out of what it divided by. Those rows read up to a tenth too high before: NFL air yards 8.71, now 7.87, with next to no change on the field.

## How it was measured

- 12 test leagues a level, 1,000 games each (`match_check <level> 1000 <seed>`, seeds 1 to 12). The test league is `crates/afm-tools/src/league.rs`: 32 teams on a world's depth charts, with men from the class sim.
- At the NFL each league has 8 national classes of its own, so no two leagues share a man. At the other levels all 12 draw from the same 4 classes, which moves little there (below).
- **Sure to ±**: the 95% range of the mean. **One league ±**: how far a single league sits from the mean (one standard deviation).
- Real NFL: nflverse, regular seasons 2021-25, counted as `match_check` counts the engine (`data/real-world/scripts/nfl_baseline.py`). "Real seasons" is the lowest and the highest of the five. A row reads "like real" when the engine lies inside those five seasons, give or take what it is sure to.
- Real college: `college_game_targets.json` (one number, no seasons), 2022-24; plays from `college_clock.json`, by season since the clock last changed in 2023 (FCS 2025-26). The FCS's other counts a game (carries, throws, yards, sacks) read about 4% low, as some of its 2022-24 logs miss plays; its rates are fine. Real high school: 11-man games on MaxPreps (`hs_games.json`). With one number and no seasons to compare, a row is "off" as soon as the gap is past luck, so read the last column's size.

## Every NFL league used to share its luck

The NFL test league drew all its men from the same two national classes on every seed. Two classes hold a handful of starting passers, tackles and corners, so what those few were like moved every league, and more seeds did not help. Twelve pairs of classes, two seeds each, 1,000 games a run (one standard deviation):

| NFL, a team game | From one pair of classes to another | From one seed to another on one pair |
|---|---|---|
| Yards a pass | 0.18 | 0.07 |
| Net pass yards | 9.5 | 5.8 |
| Yards after a catch | 0.22 | 0.07 |
| Sacks | 0.39 | 0.19 |
| Interceptions | 0.044 | 0.032 |
| Points | 0.76 | 0.66 |
| Rush yards | 5.5 | 3.4 |

- Now 32 classes (`league_men.rs`, `classes`): what all leagues still share is a quarter of the first column.
- **College and high school did not have the fault.** One class sends them thousands of men. Eight single classes at FBS moved a pass by 0.05 yards and sacks by 0.08; at high school eight moved nothing past luck. They draw from 4 classes now all the same.
- So PR 1708's reading (about 12 passing yards of luck) was right, and neither of the two lanes before it had the true numbers. Interceptions were read as 0.80 and 0.93: they were 0.88. Yards a pass were read as 6.4: they were 6.56.
- NFL numbers from the test league written between 2026-12-22 and 2026-12-28 carry that luck. A lane's own before and after on the same seeds still holds, since both sides had the same men.

## NFL

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 23.4 | 0.45 | 0.79 | 22.5 | 21.8 to 23.0 | like real, +4% |
| Points, spread of a team's games | 10.9 | 0.26 | 0.46 | 9.9 | 9.3 to 10.3 | **off**, +10% |
| Games decided by 8 or less | 45.4% | 2.0% | 3.6% | 53.5% | 46.7% to 57.6% | like real, -15% |
| Plays | 60.6 | 0.36 | 0.64 | 61.7 | 60.3 to 62.5 | like real, -2% |
| Drives | 10.4 | 0.08 | 0.15 | 10.8 | 10.5 to 11.1 | like real, -3% |
| Points per drive | 2.24 | 0.054 | 0.095 | 2.09 | 1.97 to 2.20 | like real, +7% |
| Pass attempts | 32.3 | 0.54 | 0.95 | 33.1 | 31.9 to 34.3 | like real, -3% |
| Completed | 64.6% | 0.5% | 0.9% | 64.9% | 64.4% to 65.5% | like real, -0% |
| Yards a pass | 6.88 | 0.085 | 0.151 | 7.09 | 7.05 to 7.16 | **off**, -3% |
| Net pass yards | 206 | 4.6 | 8.2 | 219 | 210 to 228 | like real, -6% |
| Yards after a catch | 5.18 | 0.072 | 0.127 | 5.19 | 5.11 to 5.30 | like real, -0% |
| Air yards a pass | 7.62 | 0.113 | 0.199 | 7.76 | 7.68 to 7.79 | like real, -2% |
| Passes of 20 air yards and more | 10.9% | 0.3% | 0.5% | 11.5% | 11.4% to 11.8% | **off**, -6% |
| Interceptions | 0.80 | 0.033 | 0.058 | 0.76 | 0.70 to 0.81 | like real, +6% |
| Sacks | 2.35 | 0.141 | 0.249 | 2.41 | 2.29 to 2.59 | like real, -3% |
| Sack rate | 6.4% | 0.4% | 0.7% | 6.5% | 6.0% to 6.8% | like real, -0% |
| Scrambles | 1.94 | 0.149 | 0.264 | 1.84 | 1.67 to 2.00 | like real, +5% |
| Carries | 26.0 | 0.32 | 0.57 | 26.1 | 25.9 to 26.5 | like real, -1% |
| Rush yards | 122 | 3.1 | 5.4 | 118 | 114 to 122 | like real, +3% |
| Yards a carry | 4.68 | 0.069 | 0.122 | 4.51 | 4.36 to 4.62 | like real, +4% |
| Runs for 0 or less | 22.3% | 0.6% | 1.0% | 18.2% | 17.7% to 18.9% | **off**, +22% |
| Runs of 1 to 3 | 36.3% | 0.3% | 0.4% | 37.1% | 36.1% to 37.7% | like real, -2% |
| Runs of 4 to 6 | 20.4% | 0.3% | 0.5% | 23.9% | 23.5% to 24.2% | **off**, -14% |
| Runs of 7 to 9 | 9.2% | 0.2% | 0.4% | 10.3% | 9.7% to 10.9% | **off**, -11% |
| Runs of 10 to 19 | 9.3% | 0.2% | 0.4% | 8.2% | 7.8% to 8.5% | **off**, +13% |
| Runs of 20 to 39 | 1.8% | 0.1% | 0.2% | 1.8% | 1.6% to 2.0% | like real, +3% |
| Runs of 40 and more | 0.6% | 0.0% | 0.1% | 0.5% | 0.3% to 0.6% | like real, +19% |
| Pass TD | 1.49 | 0.046 | 0.081 | 1.46 | 1.38 to 1.54 | like real, +2% |
| Rush TD | 0.95 | 0.032 | 0.057 | 0.91 | 0.86 to 0.94 | like real, +4% |
| Fumbles lost | 0.38 | 0.011 | 0.019 | 0.45 | 0.40 to 0.49 | **off**, -15% |
| Penalties | 5.83 | 0.117 | 0.207 | 6.00 | 5.59 to 6.43 | like real, -3% |
| Penalty yards | 45 | 1.0 | 1.8 | 49 | 46 to 52 | **off**, -10% |
| Third downs converted | 39.1% | 0.6% | 1.1% | 39.8% | 39.1% to 40.6% | like real, -2% |
| Fourth down tries | 1.62 | 0.035 | 0.063 | 1.46 | 1.35 to 1.62 | like real, +11% |
| Fourth downs converted | 49.9% | 0.8% | 1.3% | 53.6% | 50.8% to 56.8% | **off**, -7% |
| Punts | 3.81 | 0.106 | 0.187 | 3.87 | 3.55 to 4.16 | like real, -1% |
| FG attempts | 1.91 | 0.035 | 0.063 | 1.97 | 1.89 to 2.05 | like real, -3% |
| Drives start, yards to goal | 69.1 | 0.06 | 0.10 | 70.7 | 69.4 to 71.5 | **off**, -2% |
| Red zone trips | 3.17 | 0.049 | 0.086 | 3.28 | 3.20 to 3.40 | like real, -4% |
| Red zone TD rate | 62.0% | 0.7% | 1.3% | 56.2% | 54.2% to 57.8% | **off**, +10% |

What is off, in order of what it does to a game:
- **A pass gains 0.21 yards too little** (6.88, real 7.09). Completions are at real (64.6%, real 64.9%). What is left is throws of 15 to 19 yards, caught 48% of the time (real 58%): outs and corners are caught too far from the sideline.
- **Points are 0.9 a team over real** (23.4, real 22.5; 0.4 of it new, since drives that ended in a sack go on), and 62% of a team's trips inside the 20 end in a touchdown (real 56%). Slants into the end zone are what is known of it.
- **Sacks (2.35, real 2.41) and scrambles (1.94, real 1.84) are at real** since the rush gets there when a real one does.
- **Runs gain 0.17 yards too much** (4.68, real 4.51) **and are wrong in shape**: too many for nothing and too many of 10 yards and more, too few of 4 to 9.
- **Games are less close than real**: 45 in 100 end within 8 points, real 53.

## FBS

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 26.6 | 0.55 | 0.97 | 27.0 |  | like real, -1% |
| Points, spread of a team's games | 16.8 | 0.78 | 1.38 |  |  |  |
| Games decided by 8 or less | 23.1% | 1.5% | 2.6% |  |  |  |
| Plays | 66.2 | 0.60 | 1.06 | 66.1 | 65.9 to 66.4 | like real, +0% |
| Drives | 11.7 | 0.16 | 0.28 |  |  |  |
| Points per drive | 2.28 | 0.059 | 0.104 |  |  |  |
| Pass attempts | 29.0 | 0.40 | 0.71 | 31.0 |  | **off**, -6% |
| Completed | 59.1% | 0.6% | 1.0% | 60.6% |  | **off**, -3% |
| Yards a pass | 7.11 | 0.046 | 0.081 | 7.29 |  | **off**, -2% |
| Net pass yards | 192 | 3.5 | 6.1 |  |  |  |
| Yards after a catch | 5.96 | 0.070 | 0.123 |  |  |  |
| Air yards a pass | 8.49 | 0.186 | 0.328 |  |  |  |
| Passes of 20 air yards and more | 12.2% | 0.6% | 1.0% |  |  |  |
| Interceptions | 0.80 | 0.034 | 0.061 | 0.80 |  | like real, -0% |
| Sacks | 2.07 | 0.118 | 0.209 | 2.00 |  | like real, +3% |
| Sack rate | 6.4% | 0.4% | 0.7% |  |  |  |
| Scrambles | 1.20 | 0.035 | 0.061 |  |  |  |
| Carries | 35.1 | 0.37 | 0.66 | 33.5 |  | **off**, +5% |
| Rush yards | 180 | 3.9 | 6.9 | 172 |  | **off**, +5% |
| Yards a carry | 5.13 | 0.084 | 0.149 | 5.12 |  | like real, +0% |
| Runs for 0 or less | 20.8% | 0.4% | 0.7% |  |  |  |
| Runs of 1 to 3 | 35.0% | 0.3% | 0.6% |  |  |  |
| Runs of 4 to 6 | 19.2% | 0.2% | 0.3% |  |  |  |
| Runs of 7 to 9 | 9.6% | 0.2% | 0.3% |  |  |  |
| Runs of 10 to 19 | 11.6% | 0.3% | 0.5% |  |  |  |
| Runs of 20 to 39 | 3.0% | 0.1% | 0.1% |  |  |  |
| Runs of 40 and more | 0.8% | 0.0% | 0.1% |  |  |  |
| Pass TD | 1.56 | 0.040 | 0.071 | 1.57 |  | like real, -1% |
| Rush TD | 1.57 | 0.056 | 0.099 | 1.58 |  | like real, -1% |
| Fumbles lost | 0.44 | 0.017 | 0.029 |  |  |  |
| Penalties | 6.37 | 0.073 | 0.129 |  |  |  |
| Penalty yards | 53 | 0.6 | 1.0 |  |  |  |
| Third downs converted | 36.4% | 0.6% | 1.0% | 40.3% |  | **off**, -10% |
| Fourth down tries | 2.17 | 0.044 | 0.077 |  |  |  |
| Fourth downs converted | 48.9% | 0.9% | 1.7% |  |  |  |
| Punts | 4.59 | 0.140 | 0.247 |  |  |  |
| FG attempts | 1.44 | 0.032 | 0.057 |  |  |  |
| Drives start, yards to goal | 70.6 | 0.12 | 0.22 |  |  |  |
| Red zone trips | 3.57 | 0.063 | 0.111 |  |  |  |
| Red zone TD rate | 66.5% | 0.9% | 1.5% |  |  |  |

- Plays, points, sacks, interceptions and yards a carry are at real. Plays were 63.1 and points 25.3 until 2026-12-30, when college offenses had the NFL's huddle (`docs/match-engine.md`, "College offenses play at college pace"); a drive scores as before, there are more of them. **Third downs are the largest gap left** (36%, real 40%). Completions are a point and a half short and a pass 0.2 yards.
- Screens off a play fake gain about 10 yards at FBS (`screens` in `crates/afm-tools-tests`, seeds 21 to 23), where real NFL screens gain 5 to 7: the test fails on the old league too.

## High school

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 24.3 | 0.44 | 0.78 | 25.2 |  | **off**, -4% |
| Points, spread of a team's games | 14.6 | 0.50 | 0.89 |  |  |  |
| Games decided by 8 or less | 24.7% | 1.3% | 2.2% | 22.0% |  | **off**, +12% |
| Plays | 51.6 | 0.33 | 0.58 | 45.8 |  | **off**, +13% |
| Drives | 9.6 | 0.06 | 0.10 |  |  |  |
| Points per drive | 2.54 | 0.043 | 0.076 |  |  |  |
| Pass attempts | 22.0 | 0.51 | 0.91 | 16.6 |  | **off**, +33% |
| Completed | 56.9% | 0.5% | 0.8% | 56.3% |  | **off**, +1% |
| Yards a pass | 7.21 | 0.063 | 0.112 | 7.85 |  | **off**, -8% |
| Net pass yards | 146 | 4.2 | 7.5 |  |  |  |
| Yards after a catch | 7.75 | 0.090 | 0.160 |  |  |  |
| Air yards a pass | 7.31 | 0.141 | 0.249 |  |  |  |
| Passes of 20 air yards and more | 9.4% | 0.3% | 0.6% |  |  |  |
| Interceptions | 0.60 | 0.023 | 0.041 | 0.65 |  | **off**, -7% |
| Sacks | 1.84 | 0.081 | 0.143 | 1.08 |  | **off**, +71% |
| Sack rate | 7.4% | 0.4% | 0.7% |  |  |  |
| Scrambles | 1.10 | 0.063 | 0.110 |  |  |  |
| Carries | 27.8 | 0.29 | 0.51 |  |  |  |
| Rush yards | 177 | 3.1 | 5.5 |  |  |  |
| Yards a carry | 6.37 | 0.072 | 0.127 |  |  |  |
| Runs for 0 or less | 18.4% | 0.3% | 0.5% |  |  |  |
| Runs of 1 to 3 | 32.5% | 0.3% | 0.6% |  |  |  |
| Runs of 4 to 6 | 18.5% | 0.2% | 0.3% |  |  |  |
| Runs of 7 to 9 | 9.4% | 0.1% | 0.3% |  |  |  |
| Runs of 10 to 19 | 15.0% | 0.3% | 0.4% |  |  |  |
| Runs of 20 to 39 | 4.9% | 0.1% | 0.1% |  |  |  |
| Runs of 40 and more | 1.3% | 0.1% | 0.1% |  |  |  |
| Pass TD | 1.35 | 0.039 | 0.069 |  |  |  |
| Rush TD | 1.76 | 0.043 | 0.077 |  |  |  |
| Fumbles lost | 0.30 | 0.013 | 0.022 |  |  |  |
| Penalties | 5.70 | 0.050 | 0.088 |  |  |  |
| Penalty yards | 47 | 0.5 | 0.9 |  |  |  |
| Third downs converted | 36.6% | 0.3% | 0.5% |  |  |  |
| Fourth down tries | 1.92 | 0.036 | 0.064 |  |  |  |
| Fourth downs converted | 46.1% | 0.6% | 1.1% |  |  |  |
| Punts | 3.20 | 0.046 | 0.082 | 1.98 |  | **off**, +62% |
| FG attempts | 0.98 | 0.023 | 0.040 |  |  |  |
| Drives start, yards to goal | 65.7 | 0.22 | 0.39 |  |  |  |
| Red zone trips | 3.32 | 0.037 | 0.066 |  |  |  |
| Red zone TD rate | 68.0% | 0.6% | 1.0% |  |  |  |

- Points are near real, on another kind of game: a third more passes, 1.7 times the sacks and almost twice the punts, and more plays. Completions and interceptions are at real. All of it was known before (`GAPS.md`, the high school entries) and is only sized again here. `match_check hs` sets winners, losers and margins beside MaxPreps one by one, and a world's own schools with `AFM_AB_WORLD`.

## FCS

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 26.9 | 0.61 | 1.08 | 26.3 |  | **off**, +2% |
| Points, spread of a team's games | 13.2 | 0.34 | 0.60 |  |  |  |
| Games decided by 8 or less | 34.8% | 1.4% | 2.4% |  |  |  |
| Plays | 67.0 | 0.58 | 1.03 | 65.7 | 65.6 to 65.8 | **off**, +2% |
| Drives | 11.6 | 0.12 | 0.21 |  |  |  |
| Points per drive | 2.32 | 0.063 | 0.110 |  |  |  |
| Pass attempts | 29.4 | 0.49 | 0.87 | 29.2 |  | like real, +1% |
| Completed | 58.2% | 0.7% | 1.2% | 59.4% |  | **off**, -2% |
| Yards a pass | 7.02 | 0.102 | 0.180 | 7.04 |  | like real, -0% |
| Net pass yards | 193 | 5.7 | 10.0 |  |  |  |
| Yards after a catch | 6.14 | 0.094 | 0.165 |  |  |  |
| Air yards a pass | 8.52 | 0.203 | 0.358 |  |  |  |
| Passes of 20 air yards and more | 12.5% | 0.6% | 1.1% |  |  |  |
| Interceptions | 0.85 | 0.024 | 0.042 | 0.83 |  | like real, +2% |
| Sacks | 1.94 | 0.109 | 0.192 | 1.82 |  | **off**, +6% |
| Sack rate | 6.0% | 0.4% | 0.7% |  |  |  |
| Scrambles | 1.17 | 0.051 | 0.090 |  |  |  |
| Carries | 35.7 | 0.44 | 0.77 | 32.1 |  | **off**, +11% |
| Rush yards | 196 | 3.4 | 6.0 | 164 |  | **off**, +20% |
| Yards a carry | 5.51 | 0.075 | 0.133 | 5.10 |  | **off**, +8% |
| Runs for 0 or less | 19.5% | 0.3% | 0.5% |  |  |  |
| Runs of 1 to 3 | 34.4% | 0.3% | 0.5% |  |  |  |
| Runs of 4 to 6 | 19.2% | 0.1% | 0.2% |  |  |  |
| Runs of 7 to 9 | 9.9% | 0.2% | 0.3% |  |  |  |
| Runs of 10 to 19 | 12.5% | 0.2% | 0.4% |  |  |  |
| Runs of 20 to 39 | 3.5% | 0.1% | 0.2% |  |  |  |
| Runs of 40 and more | 0.9% | 0.1% | 0.1% |  |  |  |
| Pass TD | 1.51 | 0.054 | 0.095 | 1.58 |  | **off**, -5% |
| Rush TD | 1.70 | 0.048 | 0.084 | 1.53 |  | **off**, +11% |
| Fumbles lost | 0.42 | 0.012 | 0.022 |  |  |  |
| Penalties | 6.62 | 0.078 | 0.138 |  |  |  |
| Penalty yards | 55 | 0.7 | 1.3 |  |  |  |
| Third downs converted | 37.6% | 0.6% | 1.1% | 40.6% |  | **off**, -7% |
| Fourth down tries | 2.16 | 0.020 | 0.036 |  |  |  |
| Fourth downs converted | 50.3% | 0.6% | 1.0% |  |  |  |
| Punts | 4.37 | 0.129 | 0.229 |  |  |  |
| FG attempts | 1.49 | 0.027 | 0.048 |  |  |  |
| Drives start, yards to goal | 70.6 | 0.09 | 0.15 |  |  |  |
| Red zone trips | 3.69 | 0.063 | 0.111 |  |  |  |
| Red zone TD rate | 65.1% | 0.7% | 1.2% |  |  |  |

- Points, yards a pass, plays and interceptions are at real (a play more than real), completions a point short. Teams gain 0.4 yards a carry too many, and convert 38% of third downs (real 41%).

## How to use it in an engine lane

- **Before and after:** play the same leagues on both builds and let `diff` read them league by league. Both builds play the same men, so a change shows long before the two means part:
  - `python3 -I tools/engine-baseline/baseline.py play <old match_check> nfl before.json`
  - `python3 -I tools/engine-baseline/baseline.py play <new match_check> nfl after.json`
  - `python3 -I tools/engine-baseline/baseline.py diff before.json after.json`
- **Against real:** use the mean of these 12 leagues, never one seed.
- **A new baseline** after engine lanes that move numbers: `play <match_check> nfl tools/engine-baseline/nfl.json 12 1000 8` (the other levels without the 8), then `table`, and put the tables here. The runs behind these tables are in `tools/engine-baseline/`.
- The classes are grown once and kept in the temp folder (`afm-test-league/`, `AFM_LEAGUE_STORE` another folder, `off` keeps none), in a folder named after the code that grows men: a change of player growth never reads old men. 32 classes take about six minutes on 4 cores the first time and seconds after.
