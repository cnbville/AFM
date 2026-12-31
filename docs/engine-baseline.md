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
| Points | 22.3 | 0.45 | 0.79 | 22.5 | 21.8 to 23.0 | like real, -1% |
| Points, spread of a team's games | 10.5 | 0.26 | 0.47 | 9.9 | 9.3 to 10.3 | like real, +6% |
| Games decided by 8 or less | 46.5% | 1.4% | 2.4% | 53.5% | 46.7% to 57.6% | like real, -13% |
| Plays | 60.3 | 0.31 | 0.55 | 61.7 | 60.3 to 62.5 | like real, -2% |
| Drives | 10.1 | 0.07 | 0.13 | 10.8 | 10.5 to 11.1 | **off**, -6% |
| Points per drive | 2.21 | 0.050 | 0.088 | 2.09 | 1.97 to 2.20 | like real, +6% |
| Pass attempts | 32.5 | 0.55 | 0.98 | 33.1 | 31.9 to 34.3 | like real, -2% |
| Completed | 65.0% | 0.4% | 0.8% | 64.9% | 64.4% to 65.5% | like real, +0% |
| Yards a pass | 6.84 | 0.062 | 0.110 | 7.09 | 7.05 to 7.16 | **off**, -4% |
| Net pass yards | 206 | 5.2 | 9.2 | 219 | 210 to 228 | like real, -6% |
| Yards after a catch | 5.20 | 0.046 | 0.082 | 5.19 | 5.11 to 5.30 | like real, +0% |
| Air yards a pass | 7.46 | 0.128 | 0.225 | 7.76 | 7.68 to 7.79 | **off**, -4% |
| Passes of 20 air yards and more | 10.9% | 0.3% | 0.5% | 11.5% | 11.4% to 11.8% | **off**, -5% |
| Interceptions | 0.82 | 0.020 | 0.036 | 0.76 | 0.70 to 0.81 | like real, +8% |
| Sacks | 2.41 | 0.186 | 0.328 | 2.41 | 2.29 to 2.59 | like real, +0% |
| Sack rate | 6.6% | 0.5% | 0.9% | 6.5% | 6.0% to 6.8% | like real, +2% |
| Scrambles | 1.82 | 0.119 | 0.210 | 1.84 | 1.67 to 2.00 | like real, -1% |
| Carries | 25.4 | 0.33 | 0.58 | 26.1 | 25.9 to 26.5 | **off**, -3% |
| Rush yards | 114 | 3.2 | 5.6 | 118 | 114 to 122 | like real, -3% |
| Yards a carry | 4.49 | 0.077 | 0.135 | 4.51 | 4.36 to 4.62 | like real, -0% |
| Runs for 0 or less | 19.2% | 0.5% | 0.8% | 18.2% | 17.7% to 18.9% | like real, +5% |
| Runs of 1 to 3 | 39.2% | 0.4% | 0.6% | 37.1% | 36.1% to 37.7% | **off**, +6% |
| Runs of 4 to 6 | 21.6% | 0.3% | 0.6% | 23.9% | 23.5% to 24.2% | **off**, -9% |
| Runs of 7 to 9 | 10.0% | 0.3% | 0.5% | 10.3% | 9.7% to 10.9% | like real, -4% |
| Runs of 10 to 19 | 8.2% | 0.2% | 0.4% | 8.2% | 7.8% to 8.5% | like real, -1% |
| Runs of 20 to 39 | 1.4% | 0.1% | 0.1% | 1.8% | 1.6% to 2.0% | **off**, -25% |
| Runs of 40 and more | 0.5% | 0.0% | 0.0% | 0.5% | 0.3% to 0.6% | like real, +3% |
| Pass TD | 1.41 | 0.038 | 0.067 | 1.46 | 1.38 to 1.54 | like real, -3% |
| Rush TD | 0.85 | 0.026 | 0.046 | 0.91 | 0.86 to 0.94 | like real, -7% |
| Fumbles lost | 0.41 | 0.012 | 0.022 | 0.45 | 0.40 to 0.49 | like real, -8% |
| Penalties | 5.81 | 0.119 | 0.211 | 6.00 | 5.59 to 6.43 | like real, -3% |
| Penalty yards | 44 | 0.9 | 1.6 | 49 | 46 to 52 | **off**, -10% |
| Third downs converted | 40.5% | 0.6% | 1.0% | 39.8% | 39.1% to 40.6% | like real, +2% |
| Fourth down tries | 1.64 | 0.033 | 0.058 | 1.46 | 1.35 to 1.62 | like real, +13% |
| Fourth downs converted | 52.1% | 0.7% | 1.3% | 53.6% | 50.8% to 56.8% | like real, -3% |
| Punts | 3.60 | 0.090 | 0.159 | 3.87 | 3.55 to 4.16 | like real, -7% |
| FG attempts | 1.95 | 0.024 | 0.043 | 1.97 | 1.89 to 2.05 | like real, -1% |
| Drives start, yards to goal | 69.0 | 0.11 | 0.20 | 70.7 | 69.4 to 71.5 | **off**, -2% |
| Red zone trips | 3.16 | 0.057 | 0.101 | 3.28 | 3.20 to 3.40 | like real, -4% |
| Red zone TD rate | 58.1% | 0.6% | 1.1% | 56.2% | 54.2% to 57.8% | like real, +3% |

What is off, in order of what it does to a game:
- **A pass gains 0.25 yards too little** (6.84, real 7.09). Completions are at real (65.0%, real 64.9%). What is left is throws of 15 to 19 yards, caught 48% of the time (real 58%): outs and corners are caught too far from the sideline.
- **Points are at real** (22.3, real 22.5), and 58% of a team's trips inside the 20 end in a touchdown (real 57%, 62% until 2026-12-30).
- **Sacks (2.41, real 2.41) and scrambles (1.82, real 1.84) are at real** since the rush gets there when a real one does.
- **Runs gain what real ones do** (4.49, real 4.51) and end for nothing about as often (19.2%, real 18.2%; 22.1% until 2026-12-31). Still too many of 1 to 3 yards, too few of 4 to 6 (21.6%, real 23.9%) and of 20 to 39.
- **Games are less close than real**: 46 in 100 end within 8 points, real 53.

## FBS

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 26.2 | 0.52 | 0.91 | 27.0 |  | **off**, -3% |
| Points, spread of a team's games | 16.3 | 0.78 | 1.38 |  |  |  |
| Games decided by 8 or less | 24.6% | 2.0% | 3.6% |  |  |  |
| Plays | 66.3 | 0.63 | 1.11 | 66.1 | 65.9 to 66.4 | like real, +0% |
| Drives | 11.3 | 0.16 | 0.28 |  |  |  |
| Points per drive | 2.32 | 0.061 | 0.107 |  |  |  |
| Pass attempts | 30.8 | 0.48 | 0.85 | 31.0 |  | like real, -1% |
| Completed | 60.3% | 0.6% | 1.0% | 60.6% |  | like real, -0% |
| Yards a pass | 7.06 | 0.053 | 0.094 | 7.29 |  | **off**, -3% |
| Net pass yards | 204 | 4.3 | 7.7 |  |  |  |
| Yards after a catch | 6.26 | 0.085 | 0.150 |  |  |  |
| Air yards a pass | 7.87 | 0.169 | 0.299 |  |  |  |
| Passes of 20 air yards and more | 11.5% | 0.5% | 1.0% |  |  |  |
| Interceptions | 0.83 | 0.032 | 0.057 | 0.80 |  | like real, +3% |
| Sacks | 2.05 | 0.112 | 0.198 | 2.00 |  | like real, +2% |
| Sack rate | 6.0% | 0.4% | 0.6% |  |  |  |
| Scrambles | 1.16 | 0.039 | 0.069 |  |  |  |
| Carries | 33.4 | 0.34 | 0.60 | 33.5 |  | like real, -0% |
| Rush yards | 169 | 3.7 | 6.6 | 172 |  | like real, -2% |
| Yards a carry | 5.04 | 0.085 | 0.150 | 5.12 |  | like real, -2% |
| Runs for 0 or less | 17.9% | 0.4% | 0.7% |  |  |  |
| Runs of 1 to 3 | 36.4% | 0.4% | 0.6% |  |  |  |
| Runs of 4 to 6 | 20.9% | 0.2% | 0.4% |  |  |  |
| Runs of 7 to 9 | 10.3% | 0.2% | 0.3% |  |  |  |
| Runs of 10 to 19 | 11.5% | 0.3% | 0.5% |  |  |  |
| Runs of 20 to 39 | 2.4% | 0.1% | 0.2% |  |  |  |
| Runs of 40 and more | 0.6% | 0.0% | 0.1% |  |  |  |
| Pass TD | 1.58 | 0.040 | 0.071 | 1.57 |  | like real, +1% |
| Rush TD | 1.50 | 0.048 | 0.085 | 1.58 |  | **off**, -5% |
| Fumbles lost | 0.46 | 0.014 | 0.025 |  |  |  |
| Penalties | 6.40 | 0.082 | 0.145 |  |  |  |
| Penalty yards | 53 | 0.7 | 1.3 |  |  |  |
| Third downs converted | 39.0% | 0.7% | 1.2% | 39.7% |  | **off**, -2% |
| Fourth down tries | 2.08 | 0.036 | 0.064 |  |  |  |
| Fourth downs converted | 51.4% | 0.7% | 1.3% |  |  |  |
| Punts | 4.27 | 0.147 | 0.259 |  |  |  |
| FG attempts | 1.49 | 0.031 | 0.054 |  |  |  |
| Drives start, yards to goal | 70.6 | 0.11 | 0.20 |  |  |  |
| Red zone trips | 3.64 | 0.062 | 0.110 |  |  |  |
| Red zone TD rate | 64.8% | 0.9% | 1.6% |  |  |  |

- Plays, carries, yards a carry, completions and interceptions are at real or within 2% of it. Third downs are converted 39.0% of the time (real 39.7%; 37.5% until 2026-12-31), and as many of them are third and 10 as in real life (9.0%, real 8.7%; 10.4% before). **Teams score 0.8 points too few** (26.2, real 27.0): a pass gains 0.23 yards too little.
- **Red zone trips end in a touchdown a little too often**: 65.0%, real 61.1% (cfbfastR 2022-24; 67.1% until 2026-12-30), with 1.46 field goals tried a team game against 1.58. Throws from the 6 to the 20 are caught 5 to 7 in 100 too often.
- Screens off a play fake gain about 10 yards at FBS (`screens` in `crates/afm-tools-tests`, seeds 21 to 23), where real NFL screens gain 5 to 7: the test fails on the old league too.

## High school

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 21.6 | 0.46 | 0.81 | 25.2 |  | **off**, -14% |
| Points, spread of a team's games | 13.7 | 0.43 | 0.75 |  |  |  |
| Games decided by 8 or less | 27.9% | 1.9% | 3.4% | 22.0% |  | **off**, +27% |
| Plays | 50.0 | 0.34 | 0.60 | 45.8 |  | **off**, +9% |
| Drives | 8.9 | 0.06 | 0.10 |  |  |  |
| Points per drive | 2.42 | 0.045 | 0.079 |  |  |  |
| Pass attempts | 18.4 | 0.45 | 0.80 | 16.6 |  | **off**, +11% |
| Completed | 56.3% | 0.5% | 0.8% | 56.3% |  | like real, -0% |
| Yards a pass | 6.97 | 0.045 | 0.079 | 7.85 |  | **off**, -11% |
| Net pass yards | 118 | 3.4 | 6.1 |  |  |  |
| Yards after a catch | 7.56 | 0.083 | 0.146 |  |  |  |
| Air yards a pass | 7.23 | 0.149 | 0.263 |  |  |  |
| Passes of 20 air yards and more | 9.7% | 0.3% | 0.6% |  |  |  |
| Interceptions | 0.49 | 0.013 | 0.024 | 0.65 |  | **off**, -24% |
| Sacks | 1.60 | 0.056 | 0.099 | 1.59 | 1.28 to 1.93 | like real, +0% |
| Sack rate | 7.6% | 0.3% | 0.6% | 7.9% | 6.5% to 9.4% | like real, -3% |
| Scrambles | 0.94 | 0.054 | 0.096 |  |  |  |
| Carries | 30.0 | 0.28 | 0.49 |  |  |  |
| Rush yards | 184 | 3.3 | 5.9 |  |  |  |
| Yards a carry | 6.12 | 0.085 | 0.150 |  |  |  |
| Runs for 0 or less | 16.9% | 0.3% | 0.5% |  |  |  |
| Runs of 1 to 3 | 34.3% | 0.3% | 0.6% |  |  |  |
| Runs of 4 to 6 | 19.5% | 0.1% | 0.2% |  |  |  |
| Runs of 7 to 9 | 9.1% | 0.1% | 0.2% |  |  |  |
| Runs of 10 to 19 | 14.8% | 0.3% | 0.5% |  |  |  |
| Runs of 20 to 39 | 4.2% | 0.1% | 0.2% |  |  |  |
| Runs of 40 and more | 1.2% | 0.1% | 0.1% |  |  |  |
| Pass TD | 1.06 | 0.028 | 0.049 |  |  |  |
| Rush TD | 1.69 | 0.050 | 0.089 |  |  |  |
| Fumbles lost | 0.30 | 0.012 | 0.021 |  |  |  |
| Penalties | 5.38 | 0.052 | 0.092 |  |  |  |
| Penalty yards | 45 | 0.5 | 0.8 |  |  |  |
| Third downs converted | 37.5% | 0.5% | 0.9% |  |  |  |
| Fourth down tries | 1.96 | 0.030 | 0.053 |  |  |  |
| Fourth downs converted | 48.2% | 0.2% | 0.4% |  |  |  |
| Punts | 3.03 | 0.059 | 0.103 | 1.98 |  | **off**, +53% |
| FG attempts | 1.00 | 0.015 | 0.027 |  |  |  |
| Drives start, yards to goal | 66.0 | 0.22 | 0.39 |  |  |  |
| Red zone trips | 3.12 | 0.050 | 0.088 |  |  |  |
| Red zone TD rate | 65.0% | 0.6% | 1.1% |  |  |  |

- Measured again 2026-12-31, with high school coaches who throw as often as real ones and first downs that gain what real ones do (`docs/match-engine.md`, "High school teams run the ball", "First downs gain what real ones do").
- **Sacks are at real.** The 1.08 this table held until then read a defense nobody typed in as no sacks (`hs_sacks.json`). Under "Real seasons" the two sack rows hold the read's own 95% range, since it is one season of few games.
- **Teams score 3.6 points too few, mostly the winners' part**: losers score 12.0 (MaxPreps 13.4), winners 31.3 (39.4) on 0.60 points a play (0.86). A pass gains 0.9 yards too little, a carry with sacks in 0.7. There are still a tenth too many plays, half again as many punts, and picks on 2.7% of passes (3.9%). `match_check hs` sets winners, losers and margins beside MaxPreps one by one, and a world's own schools with `AFM_AB_WORLD`.

## FCS

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 26.6 | 0.60 | 1.05 | 26.3 |  | like real, +1% |
| Points, spread of a team's games | 13.0 | 0.33 | 0.59 |  |  |  |
| Games decided by 8 or less | 36.4% | 1.4% | 2.5% |  |  |  |
| Plays | 67.1 | 0.58 | 1.03 | 65.7 | 65.6 to 65.8 | **off**, +2% |
| Drives | 11.2 | 0.10 | 0.18 |  |  |  |
| Points per drive | 2.38 | 0.063 | 0.111 |  |  |  |
| Pass attempts | 31.3 | 0.52 | 0.93 | 29.2 |  | **off**, +7% |
| Completed | 59.9% | 0.6% | 1.1% | 59.4% |  | like real, +1% |
| Yards a pass | 7.01 | 0.091 | 0.161 | 7.04 |  | like real, -1% |
| Net pass yards | 206 | 5.6 | 9.9 |  |  |  |
| Yards after a catch | 6.49 | 0.090 | 0.159 |  |  |  |
| Air yards a pass | 7.84 | 0.200 | 0.353 |  |  |  |
| Passes of 20 air yards and more | 11.7% | 0.6% | 1.0% |  |  |  |
| Interceptions | 0.88 | 0.028 | 0.049 | 0.83 |  | **off**, +7% |
| Sacks | 1.96 | 0.101 | 0.178 | 1.82 |  | **off**, +7% |
| Sack rate | 5.7% | 0.3% | 0.6% |  |  |  |
| Scrambles | 1.09 | 0.038 | 0.066 |  |  |  |
| Carries | 33.8 | 0.39 | 0.70 | 32.1 |  | **off**, +5% |
| Rush yards | 182 | 3.1 | 5.4 | 164 |  | **off**, +11% |
| Yards a carry | 5.39 | 0.064 | 0.113 | 5.10 |  | **off**, +6% |
| Runs for 0 or less | 17.1% | 0.3% | 0.6% |  |  |  |
| Runs of 1 to 3 | 35.4% | 0.3% | 0.5% |  |  |  |
| Runs of 4 to 6 | 20.7% | 0.2% | 0.3% |  |  |  |
| Runs of 7 to 9 | 10.5% | 0.1% | 0.3% |  |  |  |
| Runs of 10 to 19 | 12.5% | 0.2% | 0.3% |  |  |  |
| Runs of 20 to 39 | 2.9% | 0.1% | 0.1% |  |  |  |
| Runs of 40 and more | 0.8% | 0.0% | 0.1% |  |  |  |
| Pass TD | 1.55 | 0.062 | 0.110 | 1.58 |  | like real, -2% |
| Rush TD | 1.62 | 0.044 | 0.078 | 1.53 |  | **off**, +6% |
| Fumbles lost | 0.44 | 0.012 | 0.021 |  |  |  |
| Penalties | 6.62 | 0.072 | 0.127 |  |  |  |
| Penalty yards | 55 | 0.6 | 1.1 |  |  |  |
| Third downs converted | 40.2% | 0.6% | 1.0% | 39.6% |  | **off**, +2% |
| Fourth down tries | 2.08 | 0.019 | 0.034 |  |  |  |
| Fourth downs converted | 52.1% | 0.6% | 1.0% |  |  |  |
| Punts | 4.04 | 0.114 | 0.202 |  |  |  |
| FG attempts | 1.49 | 0.036 | 0.063 |  |  |  |
| Drives start, yards to goal | 70.6 | 0.10 | 0.18 |  |  |  |
| Red zone trips | 3.77 | 0.058 | 0.102 |  |  |  |
| Red zone TD rate | 63.9% | 0.8% | 1.5% |  |  |  |

- Points (26.6, real 26.3), third downs (40.2%, real 39.6%), sacks and yards a pass are at real. **A carry gains 0.29 yards too much** (5.39, real 5.10) and teams reach the red zone too often (3.7 trips, real 3.4). 63.6% of those trips end in a touchdown (real 60.8%). The real throws, carries, sacks and interceptions a game are about 4% low (above).

## How to use it in an engine lane

- **Before and after:** play the same leagues on both builds and let `diff` read them league by league. Both builds play the same men, so a change shows long before the two means part:
  - `python3 -I tools/engine-baseline/baseline.py play <old match_check> nfl before.json`
  - `python3 -I tools/engine-baseline/baseline.py play <new match_check> nfl after.json`
  - `python3 -I tools/engine-baseline/baseline.py diff before.json after.json`
- **Against real:** use the mean of these 12 leagues, never one seed.
- **A new baseline** after engine lanes that move numbers: `play <match_check> nfl tools/engine-baseline/nfl.json 12 1000 8` (the other levels without the 8), then `table`, and put the tables here. The runs behind these tables are in `tools/engine-baseline/`.
- The classes are grown once and kept in the temp folder (`afm-test-league/`, `AFM_LEAGUE_STORE` another folder, `off` keeps none), in a folder named after the code that grows men: a change of player growth never reads old men. 32 classes take about six minutes on 4 cores the first time and seconds after.
