# The engine's baseline

What the match engine plays like today beside real football, and how sure each number is. Read this before sizing an engine lane: a number that sits inside "one league ±" on one test league says nothing.

Measured 2026-12-30 at all four levels, with everybody playing the field that is left near the goal (`docs/match-engine.md`, "The short field"), over main 128f256. The baselines before it are in this file's history.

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
| Points | 22.6 | 0.43 | 0.76 | 22.5 | 21.8 to 23.0 | like real, +1% |
| Points, spread of a team's games | 10.6 | 0.23 | 0.40 | 9.9 | 9.3 to 10.3 | **off**, +8% |
| Games decided by 8 or less | 45.7% | 1.5% | 2.6% | 53.5% | 46.7% to 57.6% | like real, -15% |
| Plays | 60.4 | 0.27 | 0.48 | 61.7 | 60.3 to 62.5 | like real, -2% |
| Drives | 10.3 | 0.07 | 0.12 | 10.8 | 10.5 to 11.1 | **off**, -5% |
| Points per drive | 2.21 | 0.047 | 0.083 | 2.09 | 1.97 to 2.20 | like real, +6% |
| Pass attempts | 32.4 | 0.52 | 0.93 | 33.1 | 31.9 to 34.3 | like real, -2% |
| Completed | 65.2% | 0.4% | 0.8% | 64.9% | 64.4% to 65.5% | like real, +1% |
| Yards a pass | 6.87 | 0.055 | 0.097 | 7.09 | 7.05 to 7.16 | **off**, -3% |
| Net pass yards | 207 | 4.8 | 8.6 | 219 | 210 to 228 | like real, -5% |
| Yards after a catch | 5.15 | 0.052 | 0.093 | 5.19 | 5.11 to 5.30 | like real, -1% |
| Air yards a pass | 7.52 | 0.126 | 0.223 | 7.76 | 7.68 to 7.79 | **off**, -3% |
| Passes of 20 air yards and more | 11.0% | 0.3% | 0.5% | 11.5% | 11.4% to 11.8% | **off**, -5% |
| Interceptions | 0.81 | 0.020 | 0.035 | 0.76 | 0.70 to 0.81 | like real, +7% |
| Sacks | 2.36 | 0.175 | 0.309 | 2.41 | 2.29 to 2.59 | like real, -2% |
| Sack rate | 6.5% | 0.5% | 0.9% | 6.5% | 6.0% to 6.8% | like real, +0% |
| Scrambles | 1.81 | 0.126 | 0.223 | 1.84 | 1.67 to 2.00 | like real, -1% |
| Carries | 25.7 | 0.34 | 0.61 | 26.1 | 25.9 to 26.5 | like real, -2% |
| Rush yards | 118 | 3.1 | 5.5 | 118 | 114 to 122 | like real, -0% |
| Yards a carry | 4.59 | 0.068 | 0.120 | 4.51 | 4.36 to 4.62 | like real, +2% |
| Runs for 0 or less | 22.1% | 0.4% | 0.8% | 18.2% | 17.7% to 18.9% | **off**, +21% |
| Runs of 1 to 3 | 36.1% | 0.3% | 0.4% | 37.1% | 36.1% to 37.7% | like real, -3% |
| Runs of 4 to 6 | 21.4% | 0.2% | 0.4% | 23.9% | 23.5% to 24.2% | **off**, -10% |
| Runs of 7 to 9 | 9.4% | 0.2% | 0.4% | 10.3% | 9.7% to 10.9% | **off**, -9% |
| Runs of 10 to 19 | 8.8% | 0.2% | 0.4% | 8.2% | 7.8% to 8.5% | **off**, +7% |
| Runs of 20 to 39 | 1.7% | 0.1% | 0.1% | 1.8% | 1.6% to 2.0% | like real, -6% |
| Runs of 40 and more | 0.6% | 0.0% | 0.1% | 0.5% | 0.3% to 0.6% | like real, +19% |
| Pass TD | 1.44 | 0.036 | 0.064 | 1.46 | 1.38 to 1.54 | like real, -1% |
| Rush TD | 0.87 | 0.030 | 0.053 | 0.91 | 0.86 to 0.94 | like real, -5% |
| Fumbles lost | 0.38 | 0.014 | 0.024 | 0.45 | 0.40 to 0.49 | **off**, -15% |
| Penalties | 5.75 | 0.121 | 0.214 | 6.00 | 5.59 to 6.43 | like real, -4% |
| Penalty yards | 44 | 1.0 | 1.7 | 49 | 46 to 52 | **off**, -11% |
| Third downs converted | 39.4% | 0.7% | 1.2% | 39.8% | 39.1% to 40.6% | like real, -1% |
| Fourth down tries | 1.67 | 0.042 | 0.075 | 1.46 | 1.35 to 1.62 | **off**, +14% |
| Fourth downs converted | 50.1% | 0.7% | 1.3% | 53.6% | 50.8% to 56.8% | like real, -7% |
| Punts | 3.72 | 0.081 | 0.143 | 3.87 | 3.55 to 4.16 | like real, -4% |
| FG attempts | 1.95 | 0.030 | 0.053 | 1.97 | 1.89 to 2.05 | like real, -1% |
| Drives start, yards to goal | 69.2 | 0.10 | 0.17 | 70.7 | 69.4 to 71.5 | **off**, -2% |
| Red zone trips | 3.16 | 0.046 | 0.082 | 3.28 | 3.20 to 3.40 | like real, -4% |
| Red zone TD rate | 58.2% | 0.8% | 1.4% | 56.2% | 54.2% to 57.8% | like real, +4% |

What is off, in order of what it does to a game:
- **A pass gains 0.22 yards too little** (6.87, real 7.09). Completions are at real (65.2%, real 64.9%). What is left is throws of 15 to 19 yards, caught 48% of the time (real 58%): outs and corners are caught too far from the sideline.
- **Points are at real** (22.6, real 22.5), and 58% of a team's trips inside the 20 end in a touchdown (real 57%, 62% until 2026-12-30).
- **Sacks (2.36, real 2.41) and scrambles (1.81, real 1.84) are at real** since the rush gets there when a real one does.
- **Runs gain 0.08 yards too much** (4.59, real 4.51) **and are wrong in shape**: too many for nothing and too many of 10 yards and more, too few of 4 to 9.
- **Games are less close than real**: 45 in 100 end within 8 points, real 53.

## FBS

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 26.9 | 0.58 | 1.02 | 27.0 |  | like real, -0% |
| Points, spread of a team's games | 16.7 | 0.86 | 1.53 |  |  |  |
| Games decided by 8 or less | 23.9% | 2.1% | 3.8% |  |  |  |
| Plays | 66.6 | 0.66 | 1.16 | 66.1 | 65.9 to 66.4 | like real, +1% |
| Drives | 11.6 | 0.15 | 0.26 |  |  |  |
| Points per drive | 2.32 | 0.059 | 0.104 |  |  |  |
| Pass attempts | 30.7 | 0.46 | 0.81 | 31.0 |  | like real, -1% |
| Completed | 59.2% | 0.6% | 1.0% | 60.6% |  | **off**, -2% |
| Yards a pass | 7.15 | 0.049 | 0.086 | 7.29 |  | **off**, -2% |
| Net pass yards | 204 | 3.6 | 6.4 |  |  |  |
| Yards after a catch | 6.01 | 0.074 | 0.130 |  |  |  |
| Air yards a pass | 8.46 | 0.181 | 0.320 |  |  |  |
| Passes of 20 air yards and more | 12.4% | 0.6% | 1.0% |  |  |  |
| Interceptions | 0.86 | 0.035 | 0.062 | 0.80 |  | **off**, +7% |
| Sacks | 2.16 | 0.111 | 0.196 | 2.00 |  | **off**, +8% |
| Sack rate | 6.3% | 0.4% | 0.6% |  |  |  |
| Scrambles | 1.28 | 0.038 | 0.068 |  |  |  |
| Carries | 33.8 | 0.38 | 0.67 | 33.5 |  | like real, +1% |
| Rush yards | 174 | 3.7 | 6.5 | 172 |  | like real, +1% |
| Yards a carry | 5.13 | 0.086 | 0.151 | 5.12 |  | like real, +0% |
| Runs for 0 or less | 20.4% | 0.4% | 0.7% |  |  |  |
| Runs of 1 to 3 | 34.5% | 0.3% | 0.5% |  |  |  |
| Runs of 4 to 6 | 19.8% | 0.1% | 0.2% |  |  |  |
| Runs of 7 to 9 | 10.2% | 0.2% | 0.4% |  |  |  |
| Runs of 10 to 19 | 11.6% | 0.3% | 0.5% |  |  |  |
| Runs of 20 to 39 | 2.9% | 0.1% | 0.2% |  |  |  |
| Runs of 40 and more | 0.7% | 0.0% | 0.1% |  |  |  |
| Pass TD | 1.61 | 0.039 | 0.069 | 1.57 |  | **off**, +3% |
| Rush TD | 1.53 | 0.053 | 0.093 | 1.58 |  | like real, -3% |
| Fumbles lost | 0.45 | 0.016 | 0.028 |  |  |  |
| Penalties | 6.46 | 0.077 | 0.137 |  |  |  |
| Penalty yards | 54 | 0.6 | 1.1 |  |  |  |
| Third downs converted | 37.5% | 0.6% | 1.1% | 39.7% |  | **off**, -5% |
| Fourth down tries | 2.13 | 0.040 | 0.072 |  |  |  |
| Fourth downs converted | 50.2% | 0.6% | 1.0% |  |  |  |
| Punts | 4.44 | 0.130 | 0.229 |  |  |  |
| FG attempts | 1.49 | 0.027 | 0.049 |  |  |  |
| Drives start, yards to goal | 70.6 | 0.11 | 0.19 |  |  |  |
| Red zone trips | 3.64 | 0.067 | 0.119 |  |  |  |
| Red zone TD rate | 64.5% | 0.9% | 1.6% |  |  |  |

- Points, plays, throws, carries and yards a carry are at real or within 2% of it. **Third downs are converted 37.5% of the time** (real 39.7%; 36.4% until 2026-12-30): most of what is left is that third downs are too long, since first downs gain 4 to 6 yards too seldom. Completions are a point and a half short.
- **Red zone trips end in a touchdown a little too often**: 64.5%, real 61.1% (cfbfastR 2022-24; 67.1% until 2026-12-30), with 1.49 field goals tried a team game against 1.58. Throws from the 6 to the 20 are caught 5 to 7 in 100 too often.
- Screens off a play fake gain about 10 yards at FBS (`screens` in `crates/afm-tools-tests`, seeds 21 to 23), where real NFL screens gain 5 to 7: the test fails on the old league too.

## High school

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 22.9 | 0.42 | 0.74 | 25.2 |  | **off**, -9% |
| Points, spread of a team's games | 13.9 | 0.40 | 0.70 |  |  |  |
| Games decided by 8 or less | 27.3% | 1.4% | 2.5% | 22.0% |  | **off**, +24% |
| Plays | 50.6 | 0.33 | 0.59 | 45.8 |  | **off**, +10% |
| Drives | 9.0 | 0.05 | 0.09 |  |  |  |
| Points per drive | 2.53 | 0.039 | 0.070 |  |  |  |
| Pass attempts | 18.5 | 0.43 | 0.76 | 16.6 |  | **off**, +11% |
| Completed | 56.3% | 0.5% | 0.9% | 56.3% |  | like real, -0% |
| Yards a pass | 7.05 | 0.055 | 0.098 | 7.85 |  | **off**, -10% |
| Net pass yards | 120 | 3.4 | 6.0 |  |  |  |
| Yards after a catch | 7.66 | 0.088 | 0.156 |  |  |  |
| Air yards a pass | 7.26 | 0.140 | 0.248 |  |  |  |
| Passes of 20 air yards and more | 9.7% | 0.4% | 0.6% |  |  |  |
| Interceptions | 0.50 | 0.014 | 0.026 | 0.65 |  | **off**, -23% |
| Sacks | 1.56 | 0.051 | 0.089 | 1.59 | 1.28 to 1.93 | like real, -2% |
| Sack rate | 7.4% | 0.3% | 0.5% | 7.9% | 6.5% to 9.4% | like real, -6% |
| Scrambles | 0.95 | 0.051 | 0.091 |  |  |  |
| Carries | 30.5 | 0.26 | 0.46 |  |  |  |
| Rush yards | 194 | 3.3 | 5.8 |  |  |  |
| Yards a carry | 6.37 | 0.077 | 0.136 |  |  |  |
| Runs for 0 or less | 18.2% | 0.3% | 0.6% |  |  |  |
| Runs of 1 to 3 | 32.0% | 0.4% | 0.6% |  |  |  |
| Runs of 4 to 6 | 18.8% | 0.2% | 0.3% |  |  |  |
| Runs of 7 to 9 | 9.7% | 0.2% | 0.3% |  |  |  |
| Runs of 10 to 19 | 15.1% | 0.2% | 0.4% |  |  |  |
| Runs of 20 to 39 | 4.9% | 0.1% | 0.2% |  |  |  |
| Runs of 40 and more | 1.3% | 0.1% | 0.1% |  |  |  |
| Pass TD | 1.10 | 0.030 | 0.053 |  |  |  |
| Rush TD | 1.82 | 0.045 | 0.080 |  |  |  |
| Fumbles lost | 0.29 | 0.011 | 0.019 |  |  |  |
| Penalties | 5.43 | 0.043 | 0.076 |  |  |  |
| Penalty yards | 45 | 0.4 | 0.7 |  |  |  |
| Third downs converted | 37.6% | 0.4% | 0.6% |  |  |  |
| Fourth down tries | 1.98 | 0.029 | 0.052 |  |  |  |
| Fourth downs converted | 47.9% | 0.5% | 0.9% |  |  |  |
| Punts | 2.97 | 0.046 | 0.081 | 1.98 |  | **off**, +50% |
| FG attempts | 1.00 | 0.020 | 0.035 |  |  |  |
| Drives start, yards to goal | 66.0 | 0.20 | 0.35 |  |  |  |
| Red zone trips | 3.23 | 0.043 | 0.076 |  |  |  |
| Red zone TD rate | 66.0% | 0.5% | 0.9% |  |  |  |

- Measured again 2026-12-31, with high school coaches who throw as often as real ones (`docs/match-engine.md`, "High school teams run the ball").
- **Sacks are at real.** The 1.08 this table held until then read a defense nobody typed in as no sacks (`hs_sacks.json`). Under "Real seasons" the two sack rows hold the read's own 95% range, since it is one season of few games.
- **Teams score 2.3 points too few, and it is the winners' part**: losers score 13.2 (MaxPreps 13.4), winners 32.5 (39.4) on 0.62 points a play (0.86). There are still a tenth too many plays, half again as many punts, and picks on 2.7% of passes (3.9%). `match_check hs` sets winners, losers and margins beside MaxPreps one by one, and a world's own schools with `AFM_AB_WORLD`.

## FCS

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 27.1 | 0.54 | 0.96 | 26.3 |  | **off**, +3% |
| Points, spread of a team's games | 13.1 | 0.32 | 0.56 |  |  |  |
| Games decided by 8 or less | 36.0% | 1.5% | 2.7% |  |  |  |
| Plays | 67.6 | 0.61 | 1.08 | 65.7 | 65.6 to 65.8 | **off**, +3% |
| Drives | 11.5 | 0.11 | 0.20 |  |  |  |
| Points per drive | 2.36 | 0.052 | 0.091 |  |  |  |
| Pass attempts | 31.0 | 0.52 | 0.91 | 29.2 |  | **off**, +6% |
| Completed | 58.4% | 0.7% | 1.2% | 59.4% |  | **off**, -2% |
| Yards a pass | 7.05 | 0.092 | 0.162 | 7.04 |  | like real, +0% |
| Net pass yards | 205 | 6.0 | 10.6 |  |  |  |
| Yards after a catch | 6.18 | 0.078 | 0.138 |  |  |  |
| Air yards a pass | 8.53 | 0.202 | 0.357 |  |  |  |
| Passes of 20 air yards and more | 12.8% | 0.6% | 1.1% |  |  |  |
| Interceptions | 0.91 | 0.023 | 0.041 | 0.83 |  | **off**, +10% |
| Sacks | 2.07 | 0.117 | 0.208 | 1.82 |  | **off**, +14% |
| Sack rate | 6.1% | 0.4% | 0.7% |  |  |  |
| Scrambles | 1.21 | 0.032 | 0.057 |  |  |  |
| Carries | 34.5 | 0.39 | 0.69 | 32.1 |  | **off**, +7% |
| Rush yards | 189 | 3.1 | 5.5 | 164 |  | **off**, +16% |
| Yards a carry | 5.50 | 0.071 | 0.125 | 5.10 |  | **off**, +8% |
| Runs for 0 or less | 19.0% | 0.3% | 0.5% |  |  |  |
| Runs of 1 to 3 | 33.9% | 0.2% | 0.4% |  |  |  |
| Runs of 4 to 6 | 19.9% | 0.1% | 0.2% |  |  |  |
| Runs of 7 to 9 | 10.5% | 0.1% | 0.2% |  |  |  |
| Runs of 10 to 19 | 12.6% | 0.2% | 0.4% |  |  |  |
| Runs of 20 to 39 | 3.3% | 0.1% | 0.1% |  |  |  |
| Runs of 40 and more | 0.9% | 0.0% | 0.1% |  |  |  |
| Pass TD | 1.56 | 0.056 | 0.098 | 1.58 |  | like real, -2% |
| Rush TD | 1.67 | 0.043 | 0.076 | 1.53 |  | **off**, +9% |
| Fumbles lost | 0.43 | 0.009 | 0.016 |  |  |  |
| Penalties | 6.71 | 0.091 | 0.160 |  |  |  |
| Penalty yards | 56 | 0.8 | 1.3 |  |  |  |
| Third downs converted | 39.0% | 0.6% | 1.1% | 39.6% |  | like real, -1% |
| Fourth down tries | 2.13 | 0.026 | 0.046 |  |  |  |
| Fourth downs converted | 51.0% | 0.4% | 0.8% |  |  |  |
| Punts | 4.18 | 0.107 | 0.190 |  |  |  |
| FG attempts | 1.55 | 0.028 | 0.050 |  |  |  |
| Drives start, yards to goal | 70.5 | 0.07 | 0.13 |  |  |  |
| Red zone trips | 3.81 | 0.054 | 0.096 |  |  |  |
| Red zone TD rate | 63.2% | 0.7% | 1.2% |  |  |  |

- Third downs (39.0%, real 39.6%) and yards a pass are at real, completions a point short. **Teams score 0.8 points too many**: they gain 0.4 yards a carry too many and reach the red zone too often (3.8 trips, real 3.4). 63.2% of those trips end in a touchdown (real 60.8%). The real throws, carries, sacks and interceptions a game are about 4% low (above).

## How to use it in an engine lane

- **Before and after:** play the same leagues on both builds and let `diff` read them league by league. Both builds play the same men, so a change shows long before the two means part:
  - `python3 -I tools/engine-baseline/baseline.py play <old match_check> nfl before.json`
  - `python3 -I tools/engine-baseline/baseline.py play <new match_check> nfl after.json`
  - `python3 -I tools/engine-baseline/baseline.py diff before.json after.json`
- **Against real:** use the mean of these 12 leagues, never one seed.
- **A new baseline** after engine lanes that move numbers: `play <match_check> nfl tools/engine-baseline/nfl.json 12 1000 8` (the other levels without the 8), then `table`, and put the tables here. The runs behind these tables are in `tools/engine-baseline/`.
- The classes are grown once and kept in the temp folder (`afm-test-league/`, `AFM_LEAGUE_STORE` another folder, `off` keeps none), in a folder named after the code that grows men: a change of player growth never reads old men. 32 classes take about six minutes on 4 cores the first time and seconds after.
