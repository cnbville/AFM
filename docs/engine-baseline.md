# The engine's baseline

What the match engine plays like today beside real football, and how sure each number is. Read this before sizing an engine lane: a number that sits inside "one league ±" on one test league says nothing.

Measured 2026-12-30 at all four levels, with a defense that plays the pass first when a pass is near sure and college coaches who pass on third and long as real ones do (`docs/match-engine.md`, "College third downs"), over main 08b0823. The baselines before it are in this file's history.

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
| Points | 23.3 | 0.39 | 0.68 | 22.5 | 21.8 to 23.0 | like real, +4% |
| Points, spread of a team's games | 10.7 | 0.23 | 0.40 | 9.9 | 9.3 to 10.3 | **off**, +9% |
| Games decided by 8 or less | 45.9% | 1.4% | 2.4% | 53.5% | 46.7% to 57.6% | like real, -14% |
| Plays | 60.6 | 0.26 | 0.46 | 61.7 | 60.3 to 62.5 | like real, -2% |
| Drives | 10.4 | 0.06 | 0.11 | 10.8 | 10.5 to 11.1 | **off**, -4% |
| Points per drive | 2.25 | 0.039 | 0.070 | 2.09 | 1.97 to 2.20 | **off**, +8% |
| Pass attempts | 32.2 | 0.49 | 0.86 | 33.1 | 31.9 to 34.3 | like real, -3% |
| Completed | 64.7% | 0.5% | 0.9% | 64.9% | 64.4% to 65.5% | like real, -0% |
| Yards a pass | 6.90 | 0.063 | 0.111 | 7.09 | 7.05 to 7.16 | **off**, -3% |
| Net pass yards | 206 | 3.9 | 6.9 | 219 | 210 to 228 | like real, -6% |
| Yards after a catch | 5.22 | 0.063 | 0.112 | 5.19 | 5.11 to 5.30 | like real, +1% |
| Air yards a pass | 7.61 | 0.123 | 0.218 | 7.76 | 7.68 to 7.79 | like real, -2% |
| Passes of 20 air yards and more | 11.0% | 0.4% | 0.6% | 11.5% | 11.4% to 11.8% | **off**, -5% |
| Interceptions | 0.82 | 0.019 | 0.033 | 0.76 | 0.70 to 0.81 | like real, +8% |
| Sacks | 2.35 | 0.127 | 0.224 | 2.41 | 2.29 to 2.59 | like real, -2% |
| Sack rate | 6.4% | 0.3% | 0.6% | 6.5% | 6.0% to 6.8% | like real, -0% |
| Scrambles | 1.98 | 0.178 | 0.314 | 1.84 | 1.67 to 2.00 | like real, +8% |
| Carries | 26.0 | 0.38 | 0.67 | 26.1 | 25.9 to 26.5 | like real, -0% |
| Rush yards | 121 | 3.5 | 6.2 | 118 | 114 to 122 | like real, +3% |
| Yards a carry | 4.66 | 0.074 | 0.131 | 4.51 | 4.36 to 4.62 | like real, +3% |
| Runs for 0 or less | 21.9% | 0.5% | 0.9% | 18.2% | 17.7% to 18.9% | **off**, +20% |
| Runs of 1 to 3 | 36.1% | 0.3% | 0.5% | 37.1% | 36.1% to 37.7% | like real, -3% |
| Runs of 4 to 6 | 21.3% | 0.3% | 0.5% | 23.9% | 23.5% to 24.2% | **off**, -11% |
| Runs of 7 to 9 | 9.6% | 0.3% | 0.5% | 10.3% | 9.7% to 10.9% | like real, -8% |
| Runs of 10 to 19 | 8.9% | 0.2% | 0.4% | 8.2% | 7.8% to 8.5% | **off**, +9% |
| Runs of 20 to 39 | 1.7% | 0.1% | 0.1% | 1.8% | 1.6% to 2.0% | like real, -8% |
| Runs of 40 and more | 0.5% | 0.0% | 0.1% | 0.5% | 0.3% to 0.6% | like real, +15% |
| Pass TD | 1.51 | 0.036 | 0.064 | 1.46 | 1.38 to 1.54 | like real, +3% |
| Rush TD | 0.92 | 0.024 | 0.042 | 0.91 | 0.86 to 0.94 | like real, +0% |
| Fumbles lost | 0.38 | 0.014 | 0.026 | 0.45 | 0.40 to 0.49 | **off**, -15% |
| Penalties | 5.78 | 0.102 | 0.180 | 6.00 | 5.59 to 6.43 | like real, -4% |
| Penalty yards | 44 | 0.8 | 1.4 | 49 | 46 to 52 | **off**, -10% |
| Third downs converted | 39.6% | 0.5% | 0.9% | 39.8% | 39.1% to 40.6% | like real, -1% |
| Fourth down tries | 1.64 | 0.039 | 0.068 | 1.46 | 1.35 to 1.62 | like real, +12% |
| Fourth downs converted | 50.5% | 0.5% | 1.0% | 53.6% | 50.8% to 56.8% | like real, -6% |
| Punts | 3.79 | 0.069 | 0.122 | 3.87 | 3.55 to 4.16 | like real, -2% |
| FG attempts | 1.88 | 0.029 | 0.052 | 1.97 | 1.89 to 2.05 | like real, -4% |
| Drives start, yards to goal | 69.2 | 0.08 | 0.14 | 70.7 | 69.4 to 71.5 | **off**, -2% |
| Red zone trips | 3.17 | 0.045 | 0.080 | 3.28 | 3.20 to 3.40 | like real, -4% |
| Red zone TD rate | 61.8% | 0.8% | 1.4% | 56.2% | 54.2% to 57.8% | **off**, +10% |

What is off, in order of what it does to a game:
- **A pass gains 0.19 yards too little** (6.90, real 7.09). Completions are at real (64.6%, real 64.9%). What is left is throws of 15 to 19 yards, caught 48% of the time (real 58%): outs and corners are caught too far from the sideline.
- **Points are 0.8 a team over real** (23.3, real 22.5; 0.4 of it new, since drives that ended in a sack go on), and 62% of a team's trips inside the 20 end in a touchdown (real 56%). Slants into the end zone are what is known of it.
- **Sacks (2.35, real 2.41) and scrambles (1.98, real 1.84) are at real** since the rush gets there when a real one does.
- **Runs gain 0.15 yards too much** (4.66, real 4.51) **and are wrong in shape**: too many for nothing and too many of 10 yards and more, too few of 4 to 9.
- **Games are less close than real**: 45 in 100 end within 8 points, real 53.

## FBS

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 27.5 | 0.61 | 1.07 | 27.0 |  | like real, +2% |
| Points, spread of a team's games | 16.9 | 0.83 | 1.47 |  |  |  |
| Games decided by 8 or less | 23.8% | 2.0% | 3.5% |  |  |  |
| Plays | 66.8 | 0.61 | 1.08 | 66.1 | 65.9 to 66.4 | like real, +1% |
| Drives | 11.7 | 0.14 | 0.25 |  |  |  |
| Points per drive | 2.36 | 0.060 | 0.106 |  |  |  |
| Pass attempts | 30.8 | 0.45 | 0.79 | 31.0 |  | like real, -1% |
| Completed | 59.0% | 0.6% | 1.0% | 60.6% |  | **off**, -3% |
| Yards a pass | 7.16 | 0.065 | 0.114 | 7.29 |  | **off**, -2% |
| Net pass yards | 206 | 4.6 | 8.1 |  |  |  |
| Yards after a catch | 6.05 | 0.090 | 0.158 |  |  |  |
| Air yards a pass | 8.49 | 0.175 | 0.309 |  |  |  |
| Passes of 20 air yards and more | 12.2% | 0.6% | 1.0% |  |  |  |
| Interceptions | 0.85 | 0.030 | 0.053 | 0.80 |  | **off**, +6% |
| Sacks | 2.18 | 0.129 | 0.227 | 2.00 |  | **off**, +9% |
| Sack rate | 6.4% | 0.4% | 0.7% |  |  |  |
| Scrambles | 1.29 | 0.040 | 0.071 |  |  |  |
| Carries | 33.8 | 0.37 | 0.65 | 33.5 |  | like real, +1% |
| Rush yards | 176 | 3.5 | 6.2 | 172 |  | **off**, +2% |
| Yards a carry | 5.20 | 0.079 | 0.140 | 5.12 |  | **off**, +2% |
| Runs for 0 or less | 20.3% | 0.4% | 0.6% |  |  |  |
| Runs of 1 to 3 | 34.3% | 0.3% | 0.6% |  |  |  |
| Runs of 4 to 6 | 19.5% | 0.2% | 0.3% |  |  |  |
| Runs of 7 to 9 | 10.2% | 0.2% | 0.3% |  |  |  |
| Runs of 10 to 19 | 12.0% | 0.3% | 0.5% |  |  |  |
| Runs of 20 to 39 | 2.9% | 0.1% | 0.1% |  |  |  |
| Runs of 40 and more | 0.7% | 0.0% | 0.1% |  |  |  |
| Pass TD | 1.68 | 0.042 | 0.074 | 1.57 |  | **off**, +7% |
| Rush TD | 1.58 | 0.057 | 0.102 | 1.58 |  | like real, +0% |
| Fumbles lost | 0.45 | 0.017 | 0.031 |  |  |  |
| Penalties | 6.51 | 0.060 | 0.107 |  |  |  |
| Penalty yards | 54 | 0.5 | 0.9 |  |  |  |
| Third downs converted | 38.0% | 0.6% | 1.1% | 39.7% |  | **off**, -4% |
| Fourth down tries | 2.10 | 0.046 | 0.081 |  |  |  |
| Fourth downs converted | 50.2% | 0.6% | 1.1% |  |  |  |
| Punts | 4.45 | 0.141 | 0.250 |  |  |  |
| FG attempts | 1.42 | 0.026 | 0.047 |  |  |  |
| Drives start, yards to goal | 70.6 | 0.12 | 0.21 |  |  |  |
| Red zone trips | 3.67 | 0.075 | 0.132 |  |  |  |
| Red zone TD rate | 67.3% | 0.8% | 1.5% |  |  |  |

- Points, plays, throws, carries and yards a carry are at real or within 2% of it. **Third downs are converted 38.0% of the time** (real 39.7%; 36.4% until 2026-12-30): most of what is left is that third downs are too long, since first downs gain 4 to 6 yards too seldom. Completions are a point and a half short.
- **Red zone trips end in a touchdown too often**: 67%, real about 61% (cfbfastR 2024-25), with 1.42 field goals tried a team game against 1.58. That is the half point a game over real, and more; at the FCS 66% against about 60%.
- Screens off a play fake gain about 10 yards at FBS (`screens` in `crates/afm-tools-tests`, seeds 21 to 23), where real NFL screens gain 5 to 7: the test fails on the old league too.

## High school

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 24.6 | 0.40 | 0.70 | 25.2 |  | **off**, -3% |
| Points, spread of a team's games | 14.4 | 0.43 | 0.76 |  |  |  |
| Games decided by 8 or less | 25.6% | 1.6% | 2.8% | 22.0% |  | **off**, +16% |
| Plays | 51.8 | 0.32 | 0.57 | 45.8 |  | **off**, +13% |
| Drives | 9.4 | 0.07 | 0.13 |  |  |  |
| Points per drive | 2.60 | 0.029 | 0.052 |  |  |  |
| Pass attempts | 22.0 | 0.47 | 0.83 | 16.6 |  | **off**, +32% |
| Completed | 56.9% | 0.4% | 0.8% | 56.3% |  | **off**, +1% |
| Yards a pass | 7.19 | 0.048 | 0.085 | 7.85 |  | **off**, -8% |
| Net pass yards | 145 | 3.7 | 6.6 |  |  |  |
| Yards after a catch | 7.73 | 0.093 | 0.164 |  |  |  |
| Air yards a pass | 7.32 | 0.155 | 0.275 |  |  |  |
| Passes of 20 air yards and more | 9.3% | 0.4% | 0.7% |  |  |  |
| Interceptions | 0.59 | 0.014 | 0.025 | 0.65 |  | **off**, -9% |
| Sacks | 1.84 | 0.079 | 0.140 | 1.08 |  | **off**, +71% |
| Sack rate | 7.4% | 0.4% | 0.7% |  |  |  |
| Scrambles | 1.10 | 0.061 | 0.108 |  |  |  |
| Carries | 28.0 | 0.31 | 0.54 |  |  |  |
| Rush yards | 181 | 3.4 | 6.0 |  |  |  |
| Yards a carry | 6.46 | 0.080 | 0.141 |  |  |  |
| Runs for 0 or less | 17.9% | 0.3% | 0.5% |  |  |  |
| Runs of 1 to 3 | 31.7% | 0.3% | 0.6% |  |  |  |
| Runs of 4 to 6 | 18.8% | 0.2% | 0.3% |  |  |  |
| Runs of 7 to 9 | 10.0% | 0.2% | 0.3% |  |  |  |
| Runs of 10 to 19 | 15.6% | 0.2% | 0.4% |  |  |  |
| Runs of 20 to 39 | 4.8% | 0.1% | 0.2% |  |  |  |
| Runs of 40 and more | 1.4% | 0.1% | 0.1% |  |  |  |
| Pass TD | 1.36 | 0.029 | 0.052 |  |  |  |
| Rush TD | 1.81 | 0.043 | 0.075 |  |  |  |
| Fumbles lost | 0.30 | 0.015 | 0.027 |  |  |  |
| Penalties | 5.75 | 0.058 | 0.102 |  |  |  |
| Penalty yards | 48 | 0.4 | 0.8 |  |  |  |
| Third downs converted | 37.9% | 0.3% | 0.5% |  |  |  |
| Fourth down tries | 1.94 | 0.031 | 0.055 |  |  |  |
| Fourth downs converted | 48.1% | 0.6% | 1.1% |  |  |  |
| Punts | 3.08 | 0.032 | 0.056 | 1.98 |  | **off**, +56% |
| FG attempts | 0.96 | 0.022 | 0.039 |  |  |  |
| Drives start, yards to goal | 65.8 | 0.20 | 0.35 |  |  |  |
| Red zone trips | 3.36 | 0.047 | 0.084 |  |  |  |
| Red zone TD rate | 68.8% | 0.5% | 0.9% |  |  |  |

- Points are near real, on another kind of game: a third more passes, 1.7 times the sacks and almost twice the punts, and more plays. Completions and interceptions are at real. All of it was known before (`GAPS.md`, the high school entries) and is only sized again here. `match_check hs` sets winners, losers and margins beside MaxPreps one by one, and a world's own schools with `AFM_AB_WORLD`.

## FCS

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 27.8 | 0.62 | 1.09 | 26.3 |  | **off**, +6% |
| Points, spread of a team's games | 13.3 | 0.27 | 0.48 |  |  |  |
| Games decided by 8 or less | 35.1% | 1.7% | 2.9% |  |  |  |
| Plays | 67.7 | 0.63 | 1.11 | 65.7 | 65.6 to 65.8 | **off**, +3% |
| Drives | 11.6 | 0.10 | 0.18 |  |  |  |
| Points per drive | 2.40 | 0.058 | 0.103 |  |  |  |
| Pass attempts | 31.3 | 0.51 | 0.91 | 29.2 |  | **off**, +7% |
| Completed | 58.3% | 0.7% | 1.2% | 59.4% |  | **off**, -2% |
| Yards a pass | 7.04 | 0.099 | 0.174 | 7.04 |  | like real, -0% |
| Net pass yards | 206 | 5.8 | 10.3 |  |  |  |
| Yards after a catch | 6.18 | 0.087 | 0.155 |  |  |  |
| Air yards a pass | 8.51 | 0.197 | 0.348 |  |  |  |
| Passes of 20 air yards and more | 12.5% | 0.6% | 1.1% |  |  |  |
| Interceptions | 0.93 | 0.027 | 0.049 | 0.83 |  | **off**, +12% |
| Sacks | 2.07 | 0.113 | 0.200 | 1.82 |  | **off**, +13% |
| Sack rate | 6.0% | 0.4% | 0.7% |  |  |  |
| Scrambles | 1.24 | 0.038 | 0.067 |  |  |  |
| Carries | 34.4 | 0.42 | 0.75 | 32.1 |  | **off**, +7% |
| Rush yards | 190 | 3.3 | 5.9 | 164 |  | **off**, +16% |
| Yards a carry | 5.53 | 0.071 | 0.126 | 5.10 |  | **off**, +9% |
| Runs for 0 or less | 19.0% | 0.3% | 0.5% |  |  |  |
| Runs of 1 to 3 | 33.8% | 0.2% | 0.4% |  |  |  |
| Runs of 4 to 6 | 19.6% | 0.2% | 0.3% |  |  |  |
| Runs of 7 to 9 | 10.6% | 0.1% | 0.3% |  |  |  |
| Runs of 10 to 19 | 12.8% | 0.2% | 0.4% |  |  |  |
| Runs of 20 to 39 | 3.3% | 0.1% | 0.2% |  |  |  |
| Runs of 40 and more | 0.9% | 0.1% | 0.1% |  |  |  |
| Pass TD | 1.63 | 0.061 | 0.108 | 1.58 |  | like real, +3% |
| Rush TD | 1.71 | 0.043 | 0.077 | 1.53 |  | **off**, +12% |
| Fumbles lost | 0.43 | 0.009 | 0.016 |  |  |  |
| Penalties | 6.70 | 0.083 | 0.146 |  |  |  |
| Penalty yards | 56 | 0.7 | 1.3 |  |  |  |
| Third downs converted | 39.3% | 0.6% | 1.1% | 39.6% |  | like real, -1% |
| Fourth down tries | 2.13 | 0.030 | 0.052 |  |  |  |
| Fourth downs converted | 51.4% | 0.5% | 0.9% |  |  |  |
| Punts | 4.21 | 0.114 | 0.202 |  |  |  |
| FG attempts | 1.46 | 0.024 | 0.043 |  |  |  |
| Drives start, yards to goal | 70.4 | 0.09 | 0.15 |  |  |  |
| Red zone trips | 3.82 | 0.061 | 0.108 |  |  |  |
| Red zone TD rate | 65.9% | 0.7% | 1.2% |  |  |  |

- Third downs (39.3%, real 39.6%) and yards a pass are at real, completions a point short. **Teams score 1.5 points too many**: they gain 0.4 yards a carry too many and finish red zone trips too often. The real throws, carries, sacks and interceptions a game are about 4% low (above).

## How to use it in an engine lane

- **Before and after:** play the same leagues on both builds and let `diff` read them league by league. Both builds play the same men, so a change shows long before the two means part:
  - `python3 -I tools/engine-baseline/baseline.py play <old match_check> nfl before.json`
  - `python3 -I tools/engine-baseline/baseline.py play <new match_check> nfl after.json`
  - `python3 -I tools/engine-baseline/baseline.py diff before.json after.json`
- **Against real:** use the mean of these 12 leagues, never one seed.
- **A new baseline** after engine lanes that move numbers: `play <match_check> nfl tools/engine-baseline/nfl.json 12 1000 8` (the other levels without the 8), then `table`, and put the tables here. The runs behind these tables are in `tools/engine-baseline/`.
- The classes are grown once and kept in the temp folder (`afm-test-league/`, `AFM_LEAGUE_STORE` another folder, `off` keeps none), in a folder named after the code that grows men: a change of player growth never reads old men. 32 classes take about six minutes on 4 cores the first time and seconds after.
