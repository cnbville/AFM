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
| Points | 22.1 | 0.49 | 0.86 | 22.5 | 21.8 to 23.0 | like real, -2% |
| Points, spread of a team's games | 10.4 | 0.24 | 0.42 | 9.9 | 9.3 to 10.3 | like real, +5% |
| Games decided by 8 or less | 46.2% | 1.6% | 2.9% | 53.5% | 46.7% to 57.6% | like real, -14% |
| Plays | 60.4 | 0.33 | 0.58 | 61.7 | 60.3 to 62.5 | like real, -2% |
| Drives | 10.1 | 0.08 | 0.14 | 10.8 | 10.5 to 11.1 | **off**, -6% |
| Points per drive | 2.19 | 0.053 | 0.093 | 2.09 | 1.97 to 2.20 | like real, +5% |
| Pass attempts | 32.6 | 0.57 | 1.01 | 33.1 | 31.9 to 34.3 | like real, -1% |
| Completed | 64.6% | 0.4% | 0.6% | 64.9% | 64.4% to 65.5% | like real, -0% |
| Yards a pass | 6.81 | 0.073 | 0.128 | 7.09 | 7.05 to 7.16 | **off**, -4% |
| Net pass yards | 206 | 5.2 | 9.1 | 219 | 210 to 228 | like real, -6% |
| Yards after a catch | 5.23 | 0.057 | 0.101 | 5.19 | 5.11 to 5.30 | like real, +1% |
| Air yards a pass | 7.47 | 0.129 | 0.228 | 7.76 | 7.68 to 7.79 | **off**, -4% |
| Passes of 20 air yards and more | 10.9% | 0.3% | 0.5% | 11.5% | 11.4% to 11.8% | **off**, -5% |
| Interceptions | 0.81 | 0.021 | 0.036 | 0.76 | 0.70 to 0.81 | like real, +8% |
| Sacks | 2.35 | 0.174 | 0.308 | 2.41 | 2.29 to 2.59 | like real, -2% |
| Sack rate | 6.4% | 0.5% | 0.9% | 6.5% | 6.0% to 6.8% | like real, -1% |
| Scrambles | 1.81 | 0.119 | 0.210 | 1.84 | 1.67 to 2.00 | like real, -2% |
| Carries | 25.4 | 0.33 | 0.58 | 26.1 | 25.9 to 26.5 | **off**, -3% |
| Rush yards | 115 | 3.1 | 5.5 | 118 | 114 to 122 | like real, -3% |
| Yards a carry | 4.50 | 0.074 | 0.131 | 4.51 | 4.36 to 4.62 | like real, -0% |
| Runs for 0 or less | 19.3% | 0.5% | 0.8% | 18.2% | 17.7% to 18.9% | like real, +6% |
| Runs of 1 to 3 | 39.2% | 0.4% | 0.6% | 37.1% | 36.1% to 37.7% | **off**, +6% |
| Runs of 4 to 6 | 21.5% | 0.3% | 0.5% | 23.9% | 23.5% to 24.2% | **off**, -10% |
| Runs of 7 to 9 | 9.9% | 0.3% | 0.5% | 10.3% | 9.7% to 10.9% | like real, -4% |
| Runs of 10 to 19 | 8.2% | 0.2% | 0.3% | 8.2% | 7.8% to 8.5% | like real, -0% |
| Runs of 20 to 39 | 1.3% | 0.0% | 0.1% | 1.8% | 1.6% to 2.0% | **off**, -26% |
| Runs of 40 and more | 0.5% | 0.0% | 0.0% | 0.5% | 0.3% to 0.6% | like real, +6% |
| Pass TD | 1.41 | 0.051 | 0.090 | 1.46 | 1.38 to 1.54 | like real, -3% |
| Rush TD | 0.82 | 0.023 | 0.041 | 0.91 | 0.86 to 0.94 | **off**, -10% |
| Fumbles lost | 0.40 | 0.016 | 0.028 | 0.45 | 0.40 to 0.49 | like real, -11% |
| Penalties | 5.81 | 0.122 | 0.215 | 6.00 | 5.59 to 6.43 | like real, -3% |
| Penalty yards | 44 | 1.0 | 1.7 | 49 | 46 to 52 | **off**, -10% |
| Third downs converted | 40.4% | 0.7% | 1.2% | 39.8% | 39.1% to 40.6% | like real, +1% |
| Fourth down tries | 1.65 | 0.037 | 0.065 | 1.46 | 1.35 to 1.62 | like real, +13% |
| Fourth downs converted | 51.5% | 0.8% | 1.3% | 53.6% | 50.8% to 56.8% | like real, -4% |
| Punts | 3.61 | 0.092 | 0.163 | 3.87 | 3.55 to 4.16 | like real, -7% |
| FG attempts | 1.99 | 0.025 | 0.045 | 1.97 | 1.89 to 2.05 | like real, +1% |
| Drives start, yards to goal | 69.1 | 0.08 | 0.15 | 70.7 | 69.4 to 71.5 | **off**, -2% |
| Red zone trips | 3.16 | 0.055 | 0.098 | 3.28 | 3.20 to 3.40 | like real, -4% |
| Red zone TD rate | 57.1% | 0.8% | 1.4% | 56.2% | 54.2% to 57.8% | like real, +1% |

What is off, in order of what it does to a game:
- **A pass gains 0.25 yards too little** (6.81, real 7.09). Completions are at real (64.6%, real 64.9%). What is left is throws of 15 to 19 yards, caught 48% of the time (real 58%): outs and corners are caught too far from the sideline.
- **Points are at real** (22.1, real 22.5), and 57% of a team's trips inside the 20 end in a touchdown (real 57%, 62% until 2026-12-30).
- **Sacks (2.35, real 2.41) and scrambles (1.82, real 1.84) are at real** since the rush gets there when a real one does.
- **Runs gain what real ones do** (4.50, real 4.51) and end for nothing about as often (19.3%, real 18.2%; 22.1% until 2026-12-31). Still too many of 1 to 3 yards, too few of 4 to 6 (21.6%, real 23.9%) and of 20 to 39.
- **Games are less close than real**: 46 in 100 end within 8 points, real 53.

## FBS

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 26.0 | 0.53 | 0.93 | 27.0 |  | **off**, -3% |
| Points, spread of a team's games | 16.4 | 0.81 | 1.42 |  |  |  |
| Games decided by 8 or less | 24.6% | 2.1% | 3.8% |  |  |  |
| Plays | 66.3 | 0.64 | 1.14 | 66.1 | 65.9 to 66.4 | like real, +0% |
| Drives | 11.3 | 0.16 | 0.29 |  |  |  |
| Points per drive | 2.30 | 0.059 | 0.105 |  |  |  |
| Pass attempts | 30.8 | 0.47 | 0.82 | 31.0 |  | like real, -1% |
| Completed | 60.1% | 0.6% | 1.0% | 60.6% |  | **off**, -1% |
| Yards a pass | 7.01 | 0.050 | 0.089 | 7.29 |  | **off**, -4% |
| Net pass yards | 202 | 4.1 | 7.3 |  |  |  |
| Yards after a catch | 6.26 | 0.074 | 0.131 |  |  |  |
| Air yards a pass | 7.93 | 0.162 | 0.287 |  |  |  |
| Passes of 20 air yards and more | 11.8% | 0.5% | 0.9% |  |  |  |
| Interceptions | 0.82 | 0.029 | 0.052 | 0.80 |  | like real, +1% |
| Sacks | 2.04 | 0.115 | 0.204 | 2.00 |  | like real, +2% |
| Sack rate | 6.0% | 0.4% | 0.7% |  |  |  |
| Scrambles | 1.15 | 0.037 | 0.065 |  |  |  |
| Carries | 33.4 | 0.37 | 0.65 | 33.5 |  | like real, -0% |
| Rush yards | 169 | 3.6 | 6.3 | 172 |  | like real, -2% |
| Yards a carry | 5.06 | 0.079 | 0.139 | 5.12 |  | like real, -1% |
| Runs for 0 or less | 18.0% | 0.4% | 0.7% |  |  |  |
| Runs of 1 to 3 | 36.2% | 0.3% | 0.5% |  |  |  |
| Runs of 4 to 6 | 20.9% | 0.2% | 0.4% |  |  |  |
| Runs of 7 to 9 | 10.3% | 0.2% | 0.3% |  |  |  |
| Runs of 10 to 19 | 11.5% | 0.3% | 0.6% |  |  |  |
| Runs of 20 to 39 | 2.4% | 0.1% | 0.1% |  |  |  |
| Runs of 40 and more | 0.6% | 0.0% | 0.1% |  |  |  |
| Pass TD | 1.57 | 0.039 | 0.069 | 1.57 |  | like real, +1% |
| Rush TD | 1.47 | 0.051 | 0.089 | 1.58 |  | **off**, -7% |
| Fumbles lost | 0.47 | 0.015 | 0.027 |  |  |  |
| Penalties | 6.41 | 0.073 | 0.128 |  |  |  |
| Penalty yards | 53 | 0.6 | 1.1 |  |  |  |
| Third downs converted | 38.8% | 0.6% | 1.1% | 39.7% |  | **off**, -2% |
| Fourth down tries | 2.08 | 0.037 | 0.066 |  |  |  |
| Fourth downs converted | 50.9% | 0.8% | 1.4% |  |  |  |
| Punts | 4.28 | 0.153 | 0.270 |  |  |  |
| FG attempts | 1.51 | 0.028 | 0.049 |  |  |  |
| Drives start, yards to goal | 70.6 | 0.11 | 0.19 |  |  |  |
| Red zone trips | 3.63 | 0.063 | 0.111 |  |  |  |
| Red zone TD rate | 64.0% | 0.8% | 1.4% |  |  |  |

- Plays, carries, yards a carry, completions and interceptions are at real or within 2% of it. Third downs are converted 38.8% of the time (real 39.7%; 37.5% until 2026-12-31), and nearly as few of them are third and 10 as in real life (9.3%, real 8.7%; 10.4% before). **Teams score 1.0 points too few** (26.0, real 27.0): a pass gains 0.28 yards too little.
- **Red zone trips end in a touchdown a little too often**: 64.0%, real 61.1% (cfbfastR 2022-24; 67.1% until 2026-12-30), with 1.51 field goals tried a team game against 1.58.
- Screens off a play fake gain about 10 yards at FBS (`screens` in `crates/afm-tools-tests`, seeds 21 to 23), where real NFL screens gain 5 to 7: the test fails on the old league too.

## High school

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 21.5 | 0.41 | 0.72 | 25.2 |  | **off**, -15% |
| Points, spread of a team's games | 13.6 | 0.40 | 0.71 |  |  |  |
| Games decided by 8 or less | 27.9% | 0.9% | 1.6% | 22.0% |  | **off**, +27% |
| Plays | 50.1 | 0.35 | 0.62 | 45.8 |  | **off**, +9% |
| Drives | 8.9 | 0.06 | 0.10 |  |  |  |
| Points per drive | 2.41 | 0.040 | 0.071 |  |  |  |
| Pass attempts | 18.5 | 0.47 | 0.82 | 16.6 |  | **off**, +11% |
| Completed | 56.2% | 0.4% | 0.7% | 56.3% |  | like real, -0% |
| Yards a pass | 6.94 | 0.056 | 0.099 | 7.85 |  | **off**, -12% |
| Net pass yards | 118 | 3.5 | 6.2 |  |  |  |
| Yards after a catch | 7.58 | 0.083 | 0.147 |  |  |  |
| Air yards a pass | 7.25 | 0.124 | 0.219 |  |  |  |
| Passes of 20 air yards and more | 9.8% | 0.3% | 0.5% |  |  |  |
| Interceptions | 0.49 | 0.015 | 0.027 | 0.65 |  | **off**, -24% |
| Sacks | 1.56 | 0.056 | 0.100 | 1.59 | 1.28 to 1.93 | like real, -2% |
| Sack rate | 7.5% | 0.3% | 0.6% | 7.9% | 6.5% to 9.4% | like real, -6% |
| Scrambles | 0.93 | 0.051 | 0.090 |  |  |  |
| Carries | 30.0 | 0.26 | 0.46 |  |  |  |
| Rush yards | 184 | 3.1 | 5.5 |  |  |  |
| Yards a carry | 6.11 | 0.077 | 0.135 |  |  |  |
| Runs for 0 or less | 16.9% | 0.2% | 0.4% |  |  |  |
| Runs of 1 to 3 | 34.4% | 0.4% | 0.7% |  |  |  |
| Runs of 4 to 6 | 19.3% | 0.2% | 0.3% |  |  |  |
| Runs of 7 to 9 | 9.1% | 0.2% | 0.3% |  |  |  |
| Runs of 10 to 19 | 14.8% | 0.2% | 0.4% |  |  |  |
| Runs of 20 to 39 | 4.2% | 0.1% | 0.1% |  |  |  |
| Runs of 40 and more | 1.1% | 0.1% | 0.1% |  |  |  |
| Pass TD | 1.06 | 0.033 | 0.059 |  |  |  |
| Rush TD | 1.67 | 0.045 | 0.079 |  |  |  |
| Fumbles lost | 0.29 | 0.016 | 0.028 |  |  |  |
| Penalties | 5.40 | 0.034 | 0.060 |  |  |  |
| Penalty yards | 45 | 0.3 | 0.6 |  |  |  |
| Third downs converted | 37.5% | 0.4% | 0.7% |  |  |  |
| Fourth down tries | 1.97 | 0.027 | 0.048 |  |  |  |
| Fourth downs converted | 47.6% | 0.4% | 0.7% |  |  |  |
| Punts | 3.02 | 0.056 | 0.099 | 1.98 |  | **off**, +53% |
| FG attempts | 1.02 | 0.015 | 0.026 |  |  |  |
| Drives start, yards to goal | 66.0 | 0.21 | 0.38 |  |  |  |
| Red zone trips | 3.12 | 0.053 | 0.093 |  |  |  |
| Red zone TD rate | 64.7% | 0.5% | 0.8% |  |  |  |

- Measured again 2026-12-31, with high school coaches who throw as often as real ones and first downs that gain what real ones do (`docs/match-engine.md`, "High school teams run the ball", "First downs gain what real ones do").
- **Sacks are at real.** The 1.08 this table held until then read a defense nobody typed in as no sacks (`hs_sacks.json`). Under "Real seasons" the two sack rows hold the read's own 95% range, since it is one season of few games.
- **Teams score 3.7 points too few, mostly the winners' part**: losers score 12.0 (MaxPreps 13.4), winners 31.3 (39.4) on 0.60 points a play (0.86). A pass gains 0.9 yards too little, a carry with sacks in 0.7. There are still a tenth too many plays, half again as many punts, and picks on 2.7% of passes (3.9%). `match_check hs` sets winners, losers and margins beside MaxPreps one by one, and a world's own schools with `AFM_AB_WORLD`.

## FCS

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 26.2 | 0.59 | 1.05 | 26.3 |  | like real, -0% |
| Points, spread of a team's games | 12.9 | 0.33 | 0.58 |  |  |  |
| Games decided by 8 or less | 35.9% | 1.5% | 2.6% |  |  |  |
| Plays | 67.1 | 0.56 | 0.99 | 65.7 | 65.6 to 65.8 | **off**, +2% |
| Drives | 11.2 | 0.12 | 0.21 |  |  |  |
| Points per drive | 2.34 | 0.061 | 0.107 |  |  |  |
| Pass attempts | 31.4 | 0.50 | 0.89 | 29.2 |  | **off**, +7% |
| Completed | 59.4% | 0.6% | 1.1% | 59.4% |  | like real, +0% |
| Yards a pass | 6.95 | 0.092 | 0.163 | 7.04 |  | like real, -1% |
| Net pass yards | 205 | 5.5 | 9.7 |  |  |  |
| Yards after a catch | 6.47 | 0.085 | 0.151 |  |  |  |
| Air yards a pass | 7.95 | 0.200 | 0.353 |  |  |  |
| Passes of 20 air yards and more | 12.1% | 0.6% | 1.0% |  |  |  |
| Interceptions | 0.89 | 0.028 | 0.049 | 0.83 |  | **off**, +7% |
| Sacks | 1.93 | 0.097 | 0.172 | 1.82 |  | **off**, +6% |
| Sack rate | 5.6% | 0.3% | 0.6% |  |  |  |
| Scrambles | 1.08 | 0.039 | 0.069 |  |  |  |
| Carries | 33.8 | 0.41 | 0.73 | 32.1 |  | **off**, +5% |
| Rush yards | 182 | 3.4 | 6.0 | 164 |  | **off**, +11% |
| Yards a carry | 5.38 | 0.068 | 0.121 | 5.10 |  | **off**, +6% |
| Runs for 0 or less | 17.2% | 0.3% | 0.6% |  |  |  |
| Runs of 1 to 3 | 35.4% | 0.3% | 0.5% |  |  |  |
| Runs of 4 to 6 | 20.7% | 0.2% | 0.3% |  |  |  |
| Runs of 7 to 9 | 10.4% | 0.2% | 0.3% |  |  |  |
| Runs of 10 to 19 | 12.6% | 0.2% | 0.4% |  |  |  |
| Runs of 20 to 39 | 2.9% | 0.1% | 0.1% |  |  |  |
| Runs of 40 and more | 0.8% | 0.1% | 0.1% |  |  |  |
| Pass TD | 1.54 | 0.060 | 0.106 | 1.58 |  | like real, -3% |
| Rush TD | 1.56 | 0.044 | 0.078 | 1.53 |  | like real, +2% |
| Fumbles lost | 0.45 | 0.010 | 0.019 |  |  |  |
| Penalties | 6.63 | 0.075 | 0.133 |  |  |  |
| Penalty yards | 55 | 0.6 | 1.1 |  |  |  |
| Third downs converted | 39.9% | 0.6% | 1.1% | 39.6% |  | like real, +1% |
| Fourth down tries | 2.07 | 0.030 | 0.053 |  |  |  |
| Fourth downs converted | 52.1% | 0.5% | 0.9% |  |  |  |
| Punts | 4.05 | 0.113 | 0.200 |  |  |  |
| FG attempts | 1.58 | 0.026 | 0.046 |  |  |  |
| Drives start, yards to goal | 70.6 | 0.10 | 0.18 |  |  |  |
| Red zone trips | 3.74 | 0.063 | 0.112 |  |  |  |
| Red zone TD rate | 62.3% | 0.8% | 1.5% |  |  |  |

- Points (26.2, real 26.3), third downs (39.9%, real 39.6%), sacks and yards a pass are at real. **A carry gains 0.29 yards too much** (5.38, real 5.10) and teams reach the red zone too often (3.7 trips, real 3.4). 62.3% of those trips end in a touchdown (real 60.8%). The real throws, carries, sacks and interceptions a game are about 4% low (above).

## How to use it in an engine lane

- **Before and after:** play the same leagues on both builds and let `diff` read them league by league. Both builds play the same men, so a change shows long before the two means part:
  - `python3 -I tools/engine-baseline/baseline.py play <old match_check> nfl before.json`
  - `python3 -I tools/engine-baseline/baseline.py play <new match_check> nfl after.json`
  - `python3 -I tools/engine-baseline/baseline.py diff before.json after.json`
- **Against real:** use the mean of these 12 leagues, never one seed.
- **A new baseline** after engine lanes that move numbers: `play <match_check> nfl tools/engine-baseline/nfl.json 12 1000 8` (the other levels without the 8), then `table`, and put the tables here. The runs behind these tables are in `tools/engine-baseline/`.
- The classes are grown once and kept in the temp folder (`afm-test-league/`, `AFM_LEAGUE_STORE` another folder, `off` keeps none), in a folder named after the code that grows men: a change of player growth never reads old men. 32 classes take about six minutes on 4 cores the first time and seconds after.
