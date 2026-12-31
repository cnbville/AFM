# The engine's baseline

What the match engine plays like today beside real football, and how sure each number is. Read this before sizing an engine lane: a number that sits inside "one league ±" on one test league says nothing.

Measured 2026-12-31 at all four levels, with tackles that take their time, a line that holds its ground and college staffs that throw behind the line (`docs/match-engine.md`, "First downs gain what real ones do"), over the red zone work of 2026-12-30 ("The short field"). The baselines before it are in this file's history.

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
| Points | 22.1 | 0.46 | 0.81 | 22.5 | 21.8 to 23.0 | like real, -2% |
| Points, spread of a team's games | 10.4 | 0.26 | 0.46 | 9.9 | 9.3 to 10.3 | like real, +5% |
| Games decided by 8 or less | 46.4% | 2.1% | 3.6% | 53.5% | 46.7% to 57.6% | like real, -13% |
| Plays | 60.2 | 0.30 | 0.53 | 61.7 | 60.3 to 62.5 | like real, -2% |
| Drives | 10.1 | 0.07 | 0.12 | 10.8 | 10.5 to 11.1 | **off**, -7% |
| Points per drive | 2.19 | 0.050 | 0.089 | 2.09 | 1.97 to 2.20 | like real, +5% |
| Pass attempts | 32.2 | 0.51 | 0.90 | 33.1 | 31.9 to 34.3 | like real, -3% |
| Completed | 65.0% | 0.4% | 0.8% | 64.9% | 64.4% to 65.5% | like real, +0% |
| Yards a pass | 6.83 | 0.058 | 0.103 | 7.09 | 7.05 to 7.16 | **off**, -4% |
| Net pass yards | 204 | 4.8 | 8.4 | 219 | 210 to 228 | **off**, -7% |
| Yards after a catch | 5.20 | 0.056 | 0.100 | 5.19 | 5.11 to 5.30 | like real, +0% |
| Air yards a pass | 7.43 | 0.136 | 0.241 | 7.76 | 7.68 to 7.79 | **off**, -4% |
| Passes of 20 air yards and more | 10.9% | 0.3% | 0.5% | 11.5% | 11.4% to 11.8% | **off**, -5% |
| Interceptions | 0.81 | 0.011 | 0.019 | 0.76 | 0.70 to 0.81 | like real, +7% |
| Sacks | 2.35 | 0.170 | 0.300 | 2.41 | 2.29 to 2.59 | like real, -2% |
| Sack rate | 6.5% | 0.5% | 0.9% | 6.5% | 6.0% to 6.8% | like real, +1% |
| Scrambles | 1.79 | 0.120 | 0.212 | 1.84 | 1.67 to 2.00 | like real, -2% |
| Carries | 25.7 | 0.31 | 0.54 | 26.1 | 25.9 to 26.5 | like real, -2% |
| Rush yards | 115 | 3.2 | 5.7 | 118 | 114 to 122 | like real, -2% |
| Yards a carry | 4.49 | 0.080 | 0.141 | 4.51 | 4.36 to 4.62 | like real, -1% |
| Runs for 0 or less | 19.3% | 0.5% | 0.8% | 18.2% | 17.7% to 18.9% | like real, +6% |
| Runs of 1 to 3 | 39.2% | 0.3% | 0.6% | 37.1% | 36.1% to 37.7% | **off**, +6% |
| Runs of 4 to 6 | 21.6% | 0.3% | 0.6% | 23.9% | 23.5% to 24.2% | **off**, -10% |
| Runs of 7 to 9 | 10.0% | 0.3% | 0.4% | 10.3% | 9.7% to 10.9% | like real, -4% |
| Runs of 10 to 19 | 8.2% | 0.2% | 0.3% | 8.2% | 7.8% to 8.5% | like real, -0% |
| Runs of 20 to 39 | 1.3% | 0.0% | 0.1% | 1.8% | 1.6% to 2.0% | **off**, -26% |
| Runs of 40 and more | 0.5% | 0.0% | 0.1% | 0.5% | 0.3% to 0.6% | like real, +3% |
| Pass TD | 1.40 | 0.038 | 0.068 | 1.46 | 1.38 to 1.54 | like real, -4% |
| Rush TD | 0.85 | 0.032 | 0.057 | 0.91 | 0.86 to 0.94 | like real, -7% |
| Fumbles lost | 0.40 | 0.011 | 0.020 | 0.45 | 0.40 to 0.49 | like real, -11% |
| Penalties | 5.75 | 0.120 | 0.212 | 6.00 | 5.59 to 6.43 | like real, -4% |
| Penalty yards | 44 | 0.9 | 1.6 | 49 | 46 to 52 | **off**, -11% |
| Third downs converted | 40.3% | 0.6% | 1.1% | 39.8% | 39.1% to 40.6% | like real, +1% |
| Fourth down tries | 1.66 | 0.031 | 0.054 | 1.46 | 1.35 to 1.62 | **off**, +14% |
| Fourth downs converted | 52.0% | 0.7% | 1.2% | 53.6% | 50.8% to 56.8% | like real, -3% |
| Punts | 3.63 | 0.088 | 0.156 | 3.87 | 3.55 to 4.16 | like real, -6% |
| FG attempts | 1.94 | 0.032 | 0.057 | 1.97 | 1.89 to 2.05 | like real, -1% |
| Drives start, yards to goal | 69.1 | 0.07 | 0.12 | 70.7 | 69.4 to 71.5 | **off**, -2% |
| Red zone trips | 3.14 | 0.055 | 0.098 | 3.28 | 3.20 to 3.40 | **off**, -4% |
| Red zone TD rate | 58.1% | 0.7% | 1.2% | 56.2% | 54.2% to 57.8% | like real, +3% |

What is off, in order of what it does to a game:
- **A pass gains 0.26 yards too little** (6.83, real 7.09). Completions are at real (65.0%, real 64.9%). What is left is throws of 15 to 19 yards, caught 48% of the time (real 58%): outs and corners are caught too far from the sideline.
- **Points are at real** (22.1, real 22.5), and 58% of a team's trips inside the 20 end in a touchdown (real 57%, 62% until 2026-12-30).
- **Sacks (2.35, real 2.41) and scrambles (1.79, real 1.84) are at real** since the rush gets there when a real one does.
- **Runs gain what real ones do** (4.49, real 4.51) and end for nothing about as often (19.3%, real 18.2%; 22.1% until 2026-12-31). Still too many of 1 to 3 yards, too few of 4 to 6 (21.6%, real 23.9%) and of 20 to 39.
- **Games are less close than real**: 46 in 100 end within 8 points, real 53.

## FBS

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 25.8 | 0.53 | 0.94 | 27.0 |  | **off**, -4% |
| Points, spread of a team's games | 16.3 | 0.78 | 1.39 |  |  |  |
| Games decided by 8 or less | 24.7% | 1.6% | 2.8% |  |  |  |
| Plays | 65.8 | 0.61 | 1.08 | 66.1 | 65.9 to 66.4 | like real, -0% |
| Drives | 11.2 | 0.15 | 0.26 |  |  |  |
| Points per drive | 2.31 | 0.057 | 0.101 |  |  |  |
| Pass attempts | 29.9 | 0.37 | 0.66 | 31.0 |  | **off**, -4% |
| Completed | 61.1% | 0.6% | 1.1% | 60.6% |  | like real, +1% |
| Yards a pass | 7.06 | 0.062 | 0.110 | 7.29 |  | **off**, -3% |
| Net pass yards | 198 | 3.3 | 5.9 |  |  |  |
| Yards after a catch | 6.32 | 0.083 | 0.147 |  |  |  |
| Air yards a pass | 7.65 | 0.182 | 0.321 |  |  |  |
| Passes of 20 air yards and more | 11.3% | 0.5% | 0.9% |  |  |  |
| Interceptions | 0.79 | 0.029 | 0.051 | 0.80 |  | like real, -2% |
| Sacks | 1.90 | 0.094 | 0.166 | 2.00 |  | **off**, -5% |
| Sack rate | 5.8% | 0.3% | 0.5% |  |  |  |
| Scrambles | 1.10 | 0.035 | 0.062 |  |  |  |
| Carries | 34.0 | 0.36 | 0.64 | 33.5 |  | **off**, +1% |
| Rush yards | 171 | 3.8 | 6.6 | 172 |  | like real, -1% |
| Yards a carry | 5.03 | 0.084 | 0.149 | 5.12 |  | **off**, -2% |
| Runs for 0 or less | 18.0% | 0.4% | 0.7% |  |  |  |
| Runs of 1 to 3 | 36.3% | 0.3% | 0.6% |  |  |  |
| Runs of 4 to 6 | 21.0% | 0.2% | 0.4% |  |  |  |
| Runs of 7 to 9 | 10.3% | 0.2% | 0.3% |  |  |  |
| Runs of 10 to 19 | 11.4% | 0.3% | 0.5% |  |  |  |
| Runs of 20 to 39 | 2.4% | 0.1% | 0.1% |  |  |  |
| Runs of 40 and more | 0.6% | 0.0% | 0.1% |  |  |  |
| Pass TD | 1.55 | 0.038 | 0.066 | 1.57 |  | like real, -1% |
| Rush TD | 1.49 | 0.053 | 0.093 | 1.58 |  | **off**, -6% |
| Fumbles lost | 0.45 | 0.013 | 0.023 |  |  |  |
| Penalties | 6.30 | 0.082 | 0.145 |  |  |  |
| Penalty yards | 52 | 0.8 | 1.3 |  |  |  |
| Third downs converted | 38.8% | 0.7% | 1.2% | 39.7% |  | **off**, -2% |
| Fourth down tries | 2.14 | 0.037 | 0.066 |  |  |  |
| Fourth downs converted | 51.9% | 0.5% | 0.9% |  |  |  |
| Punts | 4.26 | 0.137 | 0.243 |  |  |  |
| FG attempts | 1.46 | 0.029 | 0.051 |  |  |  |
| Drives start, yards to goal | 70.7 | 0.12 | 0.21 |  |  |  |
| Red zone trips | 3.57 | 0.068 | 0.120 |  |  |  |
| Red zone TD rate | 65.0% | 0.8% | 1.5% |  |  |  |

- Plays, carries, yards a carry, completions and interceptions are at real or within 2% of it. Third downs are converted 38.8% of the time (real 39.7%; 37.5% until 2026-12-31), and as many of them are third and 10 as in real life (8.8%, real 8.7%; 10.4% before). **Teams score 1.2 points too few** (25.8, real 27.0): a pass gains 0.23 yards too little.
- **Red zone trips end in a touchdown a little too often**: 65.0%, real 61.1% (cfbfastR 2022-24; 67.1% until 2026-12-30), with 1.46 field goals tried a team game against 1.58. Throws from the 6 to the 20 are caught 5 to 7 in 100 too often.
- Screens off a play fake gain about 10 yards at FBS (`screens` in `crates/afm-tools-tests`, seeds 21 to 23), where real NFL screens gain 5 to 7: the test fails on the old league too.

## High school

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 22.6 | 0.41 | 0.72 | 25.2 |  | **off**, -10% |
| Points, spread of a team's games | 14.0 | 0.32 | 0.57 |  |  |  |
| Games decided by 8 or less | 26.4% | 1.5% | 2.6% | 22.0% |  | **off**, +20% |
| Plays | 51.3 | 0.34 | 0.60 | 45.8 |  | **off**, +12% |
| Drives | 9.3 | 0.06 | 0.10 |  |  |  |
| Points per drive | 2.44 | 0.040 | 0.070 |  |  |  |
| Pass attempts | 21.9 | 0.46 | 0.81 | 16.6 |  | **off**, +32% |
| Completed | 56.5% | 0.5% | 0.8% | 56.3% |  | like real, +0% |
| Yards a pass | 7.04 | 0.045 | 0.079 | 7.85 |  | **off**, -10% |
| Net pass yards | 141 | 3.9 | 6.9 |  |  |  |
| Yards after a catch | 7.65 | 0.069 | 0.122 |  |  |  |
| Air yards a pass | 7.20 | 0.157 | 0.277 |  |  |  |
| Passes of 20 air yards and more | 9.6% | 0.3% | 0.6% |  |  |  |
| Interceptions | 0.58 | 0.016 | 0.029 | 0.65 |  | **off**, -9% |
| Sacks | 1.86 | 0.069 | 0.123 | 1.08 |  | **off**, +73% |
| Sack rate | 7.5% | 0.3% | 0.6% |  |  |  |
| Scrambles | 1.13 | 0.059 | 0.104 |  |  |  |
| Carries | 27.6 | 0.27 | 0.47 |  |  |  |
| Rush yards | 170 | 2.9 | 5.2 |  |  |  |
| Yards a carry | 6.15 | 0.071 | 0.125 |  |  |  |
| Runs for 0 or less | 16.8% | 0.3% | 0.5% |  |  |  |
| Runs of 1 to 3 | 34.0% | 0.4% | 0.6% |  |  |  |
| Runs of 4 to 6 | 19.4% | 0.1% | 0.2% |  |  |  |
| Runs of 7 to 9 | 9.5% | 0.2% | 0.3% |  |  |  |
| Runs of 10 to 19 | 15.0% | 0.3% | 0.5% |  |  |  |
| Runs of 20 to 39 | 4.2% | 0.1% | 0.1% |  |  |  |
| Runs of 40 and more | 1.2% | 0.1% | 0.1% |  |  |  |
| Pass TD | 1.29 | 0.038 | 0.067 |  |  |  |
| Rush TD | 1.60 | 0.039 | 0.068 |  |  |  |
| Fumbles lost | 0.30 | 0.014 | 0.025 |  |  |  |
| Penalties | 5.67 | 0.062 | 0.109 |  |  |  |
| Penalty yards | 47 | 0.5 | 0.9 |  |  |  |
| Third downs converted | 37.6% | 0.3% | 0.6% |  |  |  |
| Fourth down tries | 1.94 | 0.023 | 0.040 |  |  |  |
| Fourth downs converted | 47.3% | 0.4% | 0.8% |  |  |  |
| Punts | 3.12 | 0.056 | 0.100 | 1.98 |  | **off**, +58% |
| FG attempts | 1.02 | 0.021 | 0.038 |  |  |  |
| Drives start, yards to goal | 65.8 | 0.20 | 0.36 |  |  |  |
| Red zone trips | 3.22 | 0.046 | 0.081 |  |  |  |
| Red zone TD rate | 65.5% | 0.6% | 1.0% |  |  |  |

- **Teams score 2.6 points too few** (22.6, real 25.2): a pass gains 0.8 yards too little. It is another kind of game too: a third more passes, 1.7 times the sacks and almost twice the punts, and more plays. Completions and interceptions are at real. All of it was known before (`GAPS.md`, the high school entries) and is only sized again here. `match_check hs` sets winners, losers and margins beside MaxPreps one by one, and a world's own schools with `AFM_AB_WORLD`.

## FCS

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 26.3 | 0.63 | 1.11 | 26.3 |  | like real, +0% |
| Points, spread of a team's games | 12.8 | 0.30 | 0.53 |  |  |  |
| Games decided by 8 or less | 37.6% | 1.9% | 3.3% |  |  |  |
| Plays | 66.7 | 0.58 | 1.02 | 65.7 | 65.6 to 65.8 | **off**, +2% |
| Drives | 11.1 | 0.11 | 0.20 |  |  |  |
| Points per drive | 2.36 | 0.066 | 0.117 |  |  |  |
| Pass attempts | 30.5 | 0.46 | 0.82 | 29.2 |  | **off**, +4% |
| Completed | 60.5% | 0.7% | 1.2% | 59.4% |  | **off**, +2% |
| Yards a pass | 7.02 | 0.102 | 0.179 | 7.04 |  | like real, -0% |
| Net pass yards | 202 | 5.3 | 9.4 |  |  |  |
| Yards after a catch | 6.61 | 0.083 | 0.147 |  |  |  |
| Air yards a pass | 7.60 | 0.204 | 0.361 |  |  |  |
| Passes of 20 air yards and more | 11.4% | 0.6% | 1.1% |  |  |  |
| Interceptions | 0.85 | 0.029 | 0.051 | 0.83 |  | like real, +2% |
| Sacks | 1.83 | 0.102 | 0.181 | 1.82 |  | like real, +0% |
| Sack rate | 5.5% | 0.3% | 0.6% |  |  |  |
| Scrambles | 1.03 | 0.032 | 0.057 |  |  |  |
| Carries | 34.4 | 0.39 | 0.68 | 32.1 |  | **off**, +7% |
| Rush yards | 184 | 3.2 | 5.7 | 164 |  | **off**, +13% |
| Yards a carry | 5.36 | 0.073 | 0.129 | 5.10 |  | **off**, +5% |
| Runs for 0 or less | 17.2% | 0.3% | 0.6% |  |  |  |
| Runs of 1 to 3 | 35.5% | 0.3% | 0.5% |  |  |  |
| Runs of 4 to 6 | 20.8% | 0.1% | 0.2% |  |  |  |
| Runs of 7 to 9 | 10.5% | 0.2% | 0.3% |  |  |  |
| Runs of 10 to 19 | 12.5% | 0.2% | 0.4% |  |  |  |
| Runs of 20 to 39 | 2.8% | 0.1% | 0.1% |  |  |  |
| Runs of 40 and more | 0.8% | 0.0% | 0.1% |  |  |  |
| Pass TD | 1.54 | 0.055 | 0.097 | 1.58 |  | like real, -3% |
| Rush TD | 1.60 | 0.051 | 0.090 | 1.53 |  | **off**, +4% |
| Fumbles lost | 0.43 | 0.012 | 0.021 |  |  |  |
| Penalties | 6.53 | 0.078 | 0.139 |  |  |  |
| Penalty yards | 54 | 0.7 | 1.2 |  |  |  |
| Third downs converted | 40.0% | 0.7% | 1.2% | 39.6% |  | like real, +1% |
| Fourth down tries | 2.13 | 0.023 | 0.040 |  |  |  |
| Fourth downs converted | 52.6% | 0.6% | 1.0% |  |  |  |
| Punts | 4.05 | 0.117 | 0.206 |  |  |  |
| FG attempts | 1.50 | 0.038 | 0.067 |  |  |  |
| Drives start, yards to goal | 70.6 | 0.09 | 0.16 |  |  |  |
| Red zone trips | 3.73 | 0.071 | 0.126 |  |  |  |
| Red zone TD rate | 63.6% | 0.8% | 1.3% |  |  |  |

- Points (26.3, real 26.3), third downs (40.0%, real 39.6%), sacks and yards a pass are at real. **A carry gains 0.26 yards too much** (5.36, real 5.10) and teams reach the red zone too often (3.7 trips, real 3.4). 63.6% of those trips end in a touchdown (real 60.8%). The real throws, carries, sacks and interceptions a game are about 4% low (above).

## How to use it in an engine lane

- **Before and after:** play the same leagues on both builds and let `diff` read them league by league. Both builds play the same men, so a change shows long before the two means part:
  - `python3 -I tools/engine-baseline/baseline.py play <old match_check> nfl before.json`
  - `python3 -I tools/engine-baseline/baseline.py play <new match_check> nfl after.json`
  - `python3 -I tools/engine-baseline/baseline.py diff before.json after.json`
- **Against real:** use the mean of these 12 leagues, never one seed.
- **A new baseline** after engine lanes that move numbers: `play <match_check> nfl tools/engine-baseline/nfl.json 12 1000 8` (the other levels without the 8), then `table`, and put the tables here. The runs behind these tables are in `tools/engine-baseline/`.
- The classes are grown once and kept in the temp folder (`afm-test-league/`, `AFM_LEAGUE_STORE` another folder, `off` keeps none), in a folder named after the code that grows men: a change of player growth never reads old men. 32 classes take about six minutes on 4 cores the first time and seconds after.
