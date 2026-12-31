# The engine's baseline

What the match engine plays like today beside real football, and how sure each number is. Read this before sizing an engine lane: a number that sits inside "one league ±" on one test league says nothing.

Measured 2026-12-30 at all four levels, with a passer whose Pocket Presence pays his team (`docs/match-engine.md`, "Pocket Presence pays"), over main fd9ef43. No average moved away from real with it. The baselines before it are in this file's history.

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
| Points | 23.3 | 0.43 | 0.77 | 22.5 | 21.8 to 23.0 | like real, +4% |
| Points, spread of a team's games | 10.7 | 0.23 | 0.40 | 9.9 | 9.3 to 10.3 | **off**, +8% |
| Games decided by 8 or less | 46.0% | 1.6% | 2.8% | 53.5% | 46.7% to 57.6% | like real, -14% |
| Plays | 60.7 | 0.30 | 0.54 | 61.7 | 60.3 to 62.5 | like real, -2% |
| Drives | 10.4 | 0.07 | 0.13 | 10.8 | 10.5 to 11.1 | **off**, -4% |
| Points per drive | 2.25 | 0.045 | 0.080 | 2.09 | 1.97 to 2.20 | **off**, +8% |
| Pass attempts | 32.6 | 0.52 | 0.93 | 33.1 | 31.9 to 34.3 | like real, -2% |
| Completed | 64.9% | 0.4% | 0.7% | 64.9% | 64.4% to 65.5% | like real, +0% |
| Yards a pass | 6.88 | 0.058 | 0.102 | 7.09 | 7.05 to 7.16 | **off**, -3% |
| Net pass yards | 209 | 5.0 | 8.8 | 219 | 210 to 228 | like real, -4% |
| Yards after a catch | 5.15 | 0.062 | 0.110 | 5.19 | 5.11 to 5.30 | like real, -1% |
| Air yards a pass | 7.62 | 0.123 | 0.217 | 7.76 | 7.68 to 7.79 | like real, -2% |
| Passes of 20 air yards and more | 10.9% | 0.3% | 0.5% | 11.5% | 11.4% to 11.8% | **off**, -6% |
| Interceptions | 0.82 | 0.021 | 0.037 | 0.76 | 0.70 to 0.81 | like real, +8% |
| Sacks | 2.31 | 0.181 | 0.320 | 2.41 | 2.29 to 2.59 | like real, -4% |
| Sack rate | 6.3% | 0.5% | 0.9% | 6.5% | 6.0% to 6.8% | like real, -3% |
| Scrambles | 1.81 | 0.118 | 0.209 | 1.84 | 1.67 to 2.00 | like real, -2% |
| Carries | 25.8 | 0.31 | 0.55 | 26.1 | 25.9 to 26.5 | like real, -1% |
| Rush yards | 120 | 3.0 | 5.4 | 118 | 114 to 122 | like real, +2% |
| Yards a carry | 4.64 | 0.072 | 0.128 | 4.51 | 4.36 to 4.62 | like real, +3% |
| Runs for 0 or less | 21.9% | 0.4% | 0.8% | 18.2% | 17.7% to 18.9% | **off**, +20% |
| Runs of 1 to 3 | 35.9% | 0.3% | 0.5% | 37.1% | 36.1% to 37.7% | **off**, -3% |
| Runs of 4 to 6 | 21.2% | 0.2% | 0.4% | 23.9% | 23.5% to 24.2% | **off**, -11% |
| Runs of 7 to 9 | 9.6% | 0.3% | 0.5% | 10.3% | 9.7% to 10.9% | like real, -7% |
| Runs of 10 to 19 | 9.0% | 0.2% | 0.4% | 8.2% | 7.8% to 8.5% | **off**, +10% |
| Runs of 20 to 39 | 1.7% | 0.1% | 0.1% | 1.8% | 1.6% to 2.0% | like real, -6% |
| Runs of 40 and more | 0.6% | 0.0% | 0.0% | 0.5% | 0.3% to 0.6% | like real, +21% |
| Pass TD | 1.51 | 0.041 | 0.073 | 1.46 | 1.38 to 1.54 | like real, +4% |
| Rush TD | 0.93 | 0.030 | 0.053 | 0.91 | 0.86 to 0.94 | like real, +2% |
| Fumbles lost | 0.38 | 0.014 | 0.024 | 0.45 | 0.40 to 0.49 | **off**, -14% |
| Penalties | 5.80 | 0.137 | 0.243 | 6.00 | 5.59 to 6.43 | like real, -3% |
| Penalty yards | 44 | 1.1 | 2.0 | 49 | 46 to 52 | **off**, -10% |
| Third downs converted | 39.7% | 0.5% | 0.9% | 39.8% | 39.1% to 40.6% | like real, -0% |
| Fourth down tries | 1.66 | 0.028 | 0.050 | 1.46 | 1.35 to 1.62 | **off**, +14% |
| Fourth downs converted | 50.6% | 0.6% | 1.1% | 53.6% | 50.8% to 56.8% | like real, -6% |
| Punts | 3.76 | 0.083 | 0.148 | 3.87 | 3.55 to 4.16 | like real, -3% |
| FG attempts | 1.88 | 0.029 | 0.051 | 1.97 | 1.89 to 2.05 | like real, -4% |
| Drives start, yards to goal | 69.1 | 0.10 | 0.17 | 70.7 | 69.4 to 71.5 | **off**, -2% |
| Red zone trips | 3.18 | 0.051 | 0.089 | 3.28 | 3.20 to 3.40 | like real, -3% |
| Red zone TD rate | 62.0% | 0.6% | 1.0% | 56.2% | 54.2% to 57.8% | **off**, +10% |

What is off, in order of what it does to a game:
- **A pass gains 0.21 yards too little** (6.88, real 7.09). Completions are at real (64.9%, real 64.9%). What is left is throws of 15 to 19 yards, caught 48% of the time (real 58%): outs and corners are caught too far from the sideline.
- **Points are 0.8 a team over real** (23.3, real 22.5; 0.4 of it new, since drives that ended in a sack go on), and 62% of a team's trips inside the 20 end in a touchdown (real 56%). Slants into the end zone are what is known of it.
- **Sacks (2.31, real 2.41) and scrambles (1.81, real 1.84) are at real** since the rush gets there when a real one does.
- **Runs gain 0.13 yards too much** (4.64, real 4.51) **and are wrong in shape**: too many for nothing and too many of 10 yards and more, too few of 4 to 9.
- **Games are less close than real**: 45 in 100 end within 8 points, real 53.

## FBS

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 27.5 | 0.62 | 1.09 | 27.0 |  | like real, +2% |
| Points, spread of a team's games | 16.9 | 0.90 | 1.58 |  |  |  |
| Games decided by 8 or less | 23.6% | 1.9% | 3.4% |  |  |  |
| Plays | 66.9 | 0.65 | 1.15 | 66.1 | 65.9 to 66.4 | like real, +1% |
| Drives | 11.7 | 0.15 | 0.26 |  |  |  |
| Points per drive | 2.36 | 0.062 | 0.109 |  |  |  |
| Pass attempts | 31.0 | 0.48 | 0.84 | 31.0 |  | like real, -0% |
| Completed | 59.0% | 0.6% | 1.0% | 60.6% |  | **off**, -3% |
| Yards a pass | 7.13 | 0.058 | 0.102 | 7.29 |  | **off**, -2% |
| Net pass yards | 206 | 4.2 | 7.4 |  |  |  |
| Yards after a catch | 5.97 | 0.085 | 0.150 |  |  |  |
| Air yards a pass | 8.52 | 0.183 | 0.324 |  |  |  |
| Passes of 20 air yards and more | 12.3% | 0.6% | 1.1% |  |  |  |
| Interceptions | 0.88 | 0.035 | 0.061 | 0.80 |  | **off**, +9% |
| Sacks | 2.11 | 0.112 | 0.198 | 2.00 |  | **off**, +6% |
| Sack rate | 6.2% | 0.4% | 0.6% |  |  |  |
| Scrambles | 1.27 | 0.036 | 0.064 |  |  |  |
| Carries | 33.8 | 0.38 | 0.66 | 33.5 |  | like real, +1% |
| Rush yards | 176 | 3.9 | 6.9 | 172 |  | **off**, +2% |
| Yards a carry | 5.20 | 0.091 | 0.162 | 5.12 |  | like real, +1% |
| Runs for 0 or less | 20.4% | 0.4% | 0.7% |  |  |  |
| Runs of 1 to 3 | 34.3% | 0.3% | 0.5% |  |  |  |
| Runs of 4 to 6 | 19.5% | 0.1% | 0.3% |  |  |  |
| Runs of 7 to 9 | 10.3% | 0.1% | 0.3% |  |  |  |
| Runs of 10 to 19 | 11.9% | 0.3% | 0.5% |  |  |  |
| Runs of 20 to 39 | 2.9% | 0.1% | 0.1% |  |  |  |
| Runs of 40 and more | 0.8% | 0.1% | 0.1% |  |  |  |
| Pass TD | 1.69 | 0.045 | 0.079 | 1.57 |  | **off**, +8% |
| Rush TD | 1.58 | 0.055 | 0.098 | 1.58 |  | like real, -0% |
| Fumbles lost | 0.45 | 0.016 | 0.027 |  |  |  |
| Penalties | 6.48 | 0.076 | 0.135 |  |  |  |
| Penalty yards | 54 | 0.6 | 1.1 |  |  |  |
| Third downs converted | 38.1% | 0.6% | 1.1% | 39.7% |  | **off**, -4% |
| Fourth down tries | 2.13 | 0.038 | 0.067 |  |  |  |
| Fourth downs converted | 50.3% | 0.8% | 1.5% |  |  |  |
| Punts | 4.43 | 0.141 | 0.249 |  |  |  |
| FG attempts | 1.42 | 0.032 | 0.056 |  |  |  |
| Drives start, yards to goal | 70.6 | 0.13 | 0.22 |  |  |  |
| Red zone trips | 3.68 | 0.072 | 0.128 |  |  |  |
| Red zone TD rate | 67.1% | 0.8% | 1.4% |  |  |  |

- Points, plays, throws, carries and yards a carry are at real or within 2% of it. **Third downs are converted 38.0% of the time** (real 39.7%; 36.4% until 2026-12-30): most of what is left is that third downs are too long, since first downs gain 4 to 6 yards too seldom. Completions are a point and a half short.
- **Red zone trips end in a touchdown too often**: 67%, real about 61% (cfbfastR 2024-25), with 1.42 field goals tried a team game against 1.58. That is the half point a game over real, and more; at the FCS 66% against about 60%.
- Screens off a play fake gain about 10 yards at FBS (`screens` in `crates/afm-tools-tests`, seeds 21 to 23), where real NFL screens gain 5 to 7: the test fails on the old league too.

## High school

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 23.4 | 0.45 | 0.80 | 25.2 |  | **off**, -7% |
| Points, spread of a team's games | 14.1 | 0.47 | 0.84 |  |  |  |
| Games decided by 8 or less | 27.6% | 1.7% | 2.9% | 22.0% |  | **off**, +25% |
| Plays | 50.6 | 0.32 | 0.56 | 45.8 |  | **off**, +10% |
| Drives | 9.1 | 0.06 | 0.11 |  |  |  |
| Points per drive | 2.57 | 0.046 | 0.082 |  |  |  |
| Pass attempts | 18.6 | 0.45 | 0.79 | 16.6 |  | **off**, +12% |
| Completed | 56.5% | 0.5% | 0.9% | 56.3% |  | like real, +0% |
| Yards a pass | 7.06 | 0.060 | 0.106 | 7.85 |  | **off**, -10% |
| Net pass yards | 121 | 3.9 | 7.0 |  |  |  |
| Yards after a catch | 7.58 | 0.098 | 0.174 |  |  |  |
| Air yards a pass | 7.29 | 0.147 | 0.260 |  |  |  |
| Passes of 20 air yards and more | 9.3% | 0.3% | 0.6% |  |  |  |
| Interceptions | 0.50 | 0.016 | 0.028 | 0.65 |  | **off**, -23% |
| Sacks | 1.51 | 0.057 | 0.101 | 1.59 | 1.28 to 1.93 | like real, -5% |
| Sack rate | 7.2% | 0.3% | 0.6% | 7.9% | 6.5% to 9.4% | like real, -9% |
| Scrambles | 0.93 | 0.048 | 0.085 |  |  |  |
| Carries | 30.5 | 0.27 | 0.47 |  |  |  |
| Rush yards | 195 | 3.2 | 5.7 |  |  |  |
| Yards a carry | 6.41 | 0.074 | 0.130 |  |  |  |
| Runs for 0 or less | 18.3% | 0.3% | 0.6% |  |  |  |
| Runs of 1 to 3 | 31.8% | 0.3% | 0.5% |  |  |  |
| Runs of 4 to 6 | 18.6% | 0.2% | 0.3% |  |  |  |
| Runs of 7 to 9 | 9.6% | 0.2% | 0.3% |  |  |  |
| Runs of 10 to 19 | 15.5% | 0.3% | 0.5% |  |  |  |
| Runs of 20 to 39 | 4.9% | 0.1% | 0.2% |  |  |  |
| Runs of 40 and more | 1.3% | 0.1% | 0.1% |  |  |  |
| Pass TD | 1.13 | 0.033 | 0.058 |  |  |  |
| Rush TD | 1.89 | 0.043 | 0.075 |  |  |  |
| Fumbles lost | 0.28 | 0.013 | 0.023 |  |  |  |
| Penalties | 5.44 | 0.065 | 0.114 |  |  |  |
| Penalty yards | 45 | 0.5 | 0.9 |  |  |  |
| Third downs converted | 37.9% | 0.4% | 0.8% |  |  |  |
| Fourth down tries | 1.96 | 0.033 | 0.059 |  |  |  |
| Fourth downs converted | 47.7% | 0.5% | 0.8% |  |  |  |
| Punts | 3.00 | 0.060 | 0.105 | 1.98 |  | **off**, +52% |
| FG attempts | 0.95 | 0.024 | 0.043 |  |  |  |
| Drives start, yards to goal | 66.0 | 0.20 | 0.35 |  |  |  |
| Red zone trips | 3.25 | 0.050 | 0.088 |  |  |  |
| Red zone TD rate | 68.5% | 0.7% | 1.3% |  |  |  |

- Measured again 2026-12-31, with high school coaches who throw as often as real ones (`docs/match-engine.md`, "High school teams run the ball").
- **Sacks are at real.** The 1.08 this table held until then read a defense nobody typed in as no sacks (`hs_sacks.json`). Under "Real seasons" the two sack rows hold the read's own 95% range, since it is one season of few games.
- **Teams score 1.8 points too few, and it is the winners' part**: losers score 13.6 (MaxPreps 13.4), winners 33.2 (39.4) on 0.64 points a play (0.86). There are still a tenth too many plays, half again as many punts, and picks on 2.6% of passes (3.9%). `match_check hs` sets winners, losers and margins beside MaxPreps one by one, and a world's own schools with `AFM_AB_WORLD`.

## FCS

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 28.0 | 0.65 | 1.15 | 26.3 |  | **off**, +7% |
| Points, spread of a team's games | 13.3 | 0.32 | 0.56 |  |  |  |
| Games decided by 8 or less | 35.2% | 1.5% | 2.7% |  |  |  |
| Plays | 67.8 | 0.61 | 1.09 | 65.7 | 65.6 to 65.8 | **off**, +3% |
| Drives | 11.6 | 0.12 | 0.22 |  |  |  |
| Points per drive | 2.41 | 0.066 | 0.116 |  |  |  |
| Pass attempts | 31.4 | 0.50 | 0.89 | 29.2 |  | **off**, +7% |
| Completed | 58.3% | 0.7% | 1.2% | 59.4% |  | **off**, -2% |
| Yards a pass | 7.03 | 0.106 | 0.187 | 7.04 |  | like real, -0% |
| Net pass yards | 207 | 6.0 | 10.6 |  |  |  |
| Yards after a catch | 6.13 | 0.079 | 0.140 |  |  |  |
| Air yards a pass | 8.55 | 0.197 | 0.348 |  |  |  |
| Passes of 20 air yards and more | 12.6% | 0.6% | 1.1% |  |  |  |
| Interceptions | 0.92 | 0.029 | 0.051 | 0.83 |  | **off**, +11% |
| Sacks | 2.01 | 0.114 | 0.202 | 1.82 |  | **off**, +10% |
| Sack rate | 5.8% | 0.4% | 0.6% |  |  |  |
| Scrambles | 1.19 | 0.040 | 0.071 |  |  |  |
| Carries | 34.4 | 0.41 | 0.73 | 32.1 |  | **off**, +7% |
| Rush yards | 191 | 3.7 | 6.5 | 164 |  | **off**, +17% |
| Yards a carry | 5.56 | 0.081 | 0.143 | 5.10 |  | **off**, +9% |
| Runs for 0 or less | 19.0% | 0.3% | 0.4% |  |  |  |
| Runs of 1 to 3 | 33.7% | 0.3% | 0.5% |  |  |  |
| Runs of 4 to 6 | 19.6% | 0.1% | 0.2% |  |  |  |
| Runs of 7 to 9 | 10.5% | 0.1% | 0.2% |  |  |  |
| Runs of 10 to 19 | 12.8% | 0.3% | 0.5% |  |  |  |
| Runs of 20 to 39 | 3.4% | 0.1% | 0.2% |  |  |  |
| Runs of 40 and more | 0.9% | 0.1% | 0.1% |  |  |  |
| Pass TD | 1.65 | 0.059 | 0.104 | 1.58 |  | **off**, +4% |
| Rush TD | 1.72 | 0.049 | 0.087 | 1.53 |  | **off**, +12% |
| Fumbles lost | 0.42 | 0.010 | 0.018 |  |  |  |
| Penalties | 6.74 | 0.067 | 0.118 |  |  |  |
| Penalty yards | 56 | 0.7 | 1.2 |  |  |  |
| Third downs converted | 39.1% | 0.7% | 1.2% | 39.6% |  | like real, -1% |
| Fourth down tries | 2.13 | 0.031 | 0.055 |  |  |  |
| Fourth downs converted | 51.7% | 0.5% | 1.0% |  |  |  |
| Punts | 4.22 | 0.129 | 0.228 |  |  |  |
| FG attempts | 1.47 | 0.024 | 0.042 |  |  |  |
| Drives start, yards to goal | 70.5 | 0.10 | 0.17 |  |  |  |
| Red zone trips | 3.83 | 0.068 | 0.120 |  |  |  |
| Red zone TD rate | 66.2% | 0.7% | 1.2% |  |  |  |

- Third downs (39.3%, real 39.6%) and yards a pass are at real, completions a point short. **Teams score 1.7 points too many**: they gain 0.4 yards a carry too many and finish red zone trips too often. The real throws, carries, sacks and interceptions a game are about 4% low (above).

## How to use it in an engine lane

- **Before and after:** play the same leagues on both builds and let `diff` read them league by league. Both builds play the same men, so a change shows long before the two means part:
  - `python3 -I tools/engine-baseline/baseline.py play <old match_check> nfl before.json`
  - `python3 -I tools/engine-baseline/baseline.py play <new match_check> nfl after.json`
  - `python3 -I tools/engine-baseline/baseline.py diff before.json after.json`
- **Against real:** use the mean of these 12 leagues, never one seed.
- **A new baseline** after engine lanes that move numbers: `play <match_check> nfl tools/engine-baseline/nfl.json 12 1000 8` (the other levels without the 8), then `table`, and put the tables here. The runs behind these tables are in `tools/engine-baseline/`.
- The classes are grown once and kept in the temp folder (`afm-test-league/`, `AFM_LEAGUE_STORE` another folder, `off` keeps none), in a folder named after the code that grows men: a change of player growth never reads old men. 32 classes take about six minutes on 4 cores the first time and seconds after.
