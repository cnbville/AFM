# The engine's baseline

What the match engine plays like today beside real football, and how sure each number is. Read this before sizing an engine lane: a number that sits inside "one league ±" on one test league says nothing.

Measured 2026-12-31 at all four levels, with men running in the open field as real ones do and screens that gain what real ones do (`docs/match-engine.md`, "Nobody runs a forty with the ball" and "Screens from the throw to the tackle"), over main df4901d. The baselines before it are in this file's history.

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
| Points | 22.1 | 0.43 | 0.76 | 22.5 | 21.8 to 23.0 | like real, -2% |
| Points, spread of a team's games | 10.4 | 0.21 | 0.36 | 9.9 | 9.3 to 10.3 | like real, +5% |
| Games decided by 8 or less | 47.3% | 1.7% | 3.0% | 53.5% | 46.7% to 57.6% | like real, -12% |
| Plays | 60.2 | 0.27 | 0.47 | 61.7 | 60.3 to 62.5 | like real, -2% |
| Drives | 10.2 | 0.07 | 0.12 | 10.8 | 10.5 to 11.1 | **off**, -6% |
| Points per drive | 2.17 | 0.046 | 0.082 | 2.09 | 1.97 to 2.20 | like real, +4% |
| Pass attempts | 32.6 | 0.47 | 0.83 | 33.1 | 31.9 to 34.3 | like real, -2% |
| Completed | 65.0% | 0.4% | 0.7% | 64.9% | 64.4% to 65.5% | like real, +0% |
| Yards a pass | 6.85 | 0.061 | 0.107 | 7.09 | 7.05 to 7.16 | **off**, -3% |
| Net pass yards | 208 | 4.6 | 8.2 | 219 | 210 to 228 | like real, -5% |
| Yards after a catch | 5.18 | 0.054 | 0.096 | 5.19 | 5.11 to 5.30 | like real, -0% |
| Air yards a pass | 7.58 | 0.129 | 0.229 | 7.76 | 7.68 to 7.79 | like real, -2% |
| Passes of 20 air yards and more | 11.2% | 0.3% | 0.5% | 11.5% | 11.4% to 11.8% | like real, -2% |
| Interceptions | 0.82 | 0.019 | 0.033 | 0.76 | 0.70 to 0.81 | like real, +8% |
| Sacks | 2.27 | 0.175 | 0.309 | 2.41 | 2.29 to 2.59 | like real, -6% |
| Sack rate | 6.2% | 0.5% | 0.8% | 6.5% | 6.0% to 6.8% | like real, -4% |
| Scrambles | 1.81 | 0.126 | 0.222 | 1.84 | 1.67 to 2.00 | like real, -2% |
| Carries | 25.3 | 0.30 | 0.53 | 26.1 | 25.9 to 26.5 | **off**, -3% |
| Rush yards | 113 | 2.9 | 5.1 | 118 | 114 to 122 | like real, -5% |
| Yards a carry | 4.44 | 0.069 | 0.123 | 4.51 | 4.36 to 4.62 | like real, -2% |
| Runs for 0 or less | 20.8% | 0.4% | 0.7% | 18.2% | 17.7% to 18.9% | **off**, +14% |
| Runs of 1 to 3 | 38.9% | 0.3% | 0.6% | 37.1% | 36.1% to 37.7% | **off**, +5% |
| Runs of 4 to 6 | 22.2% | 0.3% | 0.5% | 23.9% | 23.5% to 24.2% | **off**, -7% |
| Runs of 7 to 9 | 8.5% | 0.3% | 0.5% | 10.3% | 9.7% to 10.9% | **off**, -17% |
| Runs of 10 to 19 | 7.6% | 0.2% | 0.3% | 8.2% | 7.8% to 8.5% | **off**, -8% |
| Runs of 20 to 39 | 1.4% | 0.0% | 0.1% | 1.8% | 1.6% to 2.0% | **off**, -22% |
| Runs of 40 and more | 0.6% | 0.0% | 0.1% | 0.5% | 0.3% to 0.6% | like real, +19% |
| Pass TD | 1.41 | 0.040 | 0.071 | 1.46 | 1.38 to 1.54 | like real, -3% |
| Rush TD | 0.78 | 0.025 | 0.044 | 0.91 | 0.86 to 0.94 | **off**, -14% |
| Fumbles lost | 0.36 | 0.013 | 0.023 | 0.45 | 0.40 to 0.49 | **off**, -20% |
| Penalties | 5.66 | 0.115 | 0.203 | 6.00 | 5.59 to 6.43 | like real, -6% |
| Penalty yards | 44 | 0.9 | 1.6 | 49 | 46 to 52 | **off**, -12% |
| Third downs converted | 39.4% | 0.6% | 1.0% | 39.8% | 39.1% to 40.6% | like real, -1% |
| Fourth down tries | 1.66 | 0.030 | 0.054 | 1.46 | 1.35 to 1.62 | **off**, +14% |
| Fourth downs converted | 50.7% | 0.7% | 1.3% | 53.6% | 50.8% to 56.8% | like real, -5% |
| Punts | 3.77 | 0.079 | 0.140 | 3.87 | 3.55 to 4.16 | like real, -3% |
| FG attempts | 2.00 | 0.018 | 0.032 | 1.97 | 1.89 to 2.05 | like real, +1% |
| Drives start, yards to goal | 69.4 | 0.11 | 0.19 | 70.7 | 69.4 to 71.5 | like real, -2% |
| Red zone trips | 3.07 | 0.043 | 0.076 | 3.28 | 3.20 to 3.40 | **off**, -6% |
| Red zone TD rate | 56.6% | 0.9% | 1.5% | 56.2% | 54.2% to 57.8% | like real, +1% |

What is off, in order of what it does to a game:
- **A pass gains 0.24 yards too little** (6.85, real 7.09). Completions are at real (65.0%, real 64.9%) and so are yards after the catch (5.18, real 5.19). What is left is throws of 15 to 19 yards, caught 48% of the time (real 58%): outs and corners are caught too far from the sideline.
- **Points are at real** (22.1, real 22.5), and so are the trips inside the 20 that end in a touchdown (57%, real 56%). There are a few too few of those trips (3.1, real 3.3) and drives (10.2, real 10.8).
- **Sacks (2.27, real 2.41) and scrambles (1.81, real 1.84) are at real** since the rush gets there when a real one does.
- **Runs gain what real ones do** (4.44, real 4.51) **but are wrong in shape**: too many of 3 yards and less (60 in 100, real 55), too few of 4 to 9 (31, real 34) and of 20 to 39 (1.4, real 1.8).
- **Fumbles lost are a fifth short** (0.36, real 0.45; 0.38 until 2026-12-31).
- **Games are less close than real**: 47 in 100 end within 8 points, real 53.

## FBS

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 26.2 | 0.57 | 1.01 | 27.0 |  | **off**, -3% |
| Points, spread of a team's games | 16.4 | 0.80 | 1.41 |  |  |  |
| Games decided by 8 or less | 24.8% | 1.7% | 3.0% |  |  |  |
| Plays | 66.2 | 0.62 | 1.10 | 66.1 | 65.9 to 66.4 | like real, +0% |
| Drives | 11.5 | 0.17 | 0.29 |  |  |  |
| Points per drive | 2.27 | 0.053 | 0.093 |  |  |  |
| Pass attempts | 30.7 | 0.47 | 0.83 | 31.0 |  | like real, -1% |
| Completed | 58.9% | 0.6% | 1.0% | 60.6% |  | **off**, -3% |
| Yards a pass | 7.01 | 0.043 | 0.076 | 7.29 |  | **off**, -4% |
| Net pass yards | 201 | 3.7 | 6.6 |  |  |  |
| Yards after a catch | 5.87 | 0.060 | 0.107 |  |  |  |
| Air yards a pass | 8.57 | 0.178 | 0.315 |  |  |  |
| Passes of 20 air yards and more | 12.7% | 0.6% | 1.0% |  |  |  |
| Interceptions | 0.87 | 0.035 | 0.061 | 0.80 |  | **off**, +8% |
| Sacks | 2.11 | 0.112 | 0.198 | 2.00 |  | like real, +6% |
| Sack rate | 6.2% | 0.4% | 0.6% |  |  |  |
| Scrambles | 1.25 | 0.037 | 0.065 |  |  |  |
| Carries | 33.5 | 0.34 | 0.60 | 33.5 |  | like real, -0% |
| Rush yards | 173 | 3.3 | 5.9 | 172 |  | like real, +1% |
| Yards a carry | 5.17 | 0.077 | 0.136 | 5.12 |  | like real, +1% |
| Runs for 0 or less | 19.2% | 0.3% | 0.5% |  |  |  |
| Runs of 1 to 3 | 37.0% | 0.3% | 0.6% |  |  |  |
| Runs of 4 to 6 | 20.0% | 0.1% | 0.2% |  |  |  |
| Runs of 7 to 9 | 9.2% | 0.2% | 0.3% |  |  |  |
| Runs of 10 to 19 | 10.7% | 0.2% | 0.4% |  |  |  |
| Runs of 20 to 39 | 2.8% | 0.1% | 0.1% |  |  |  |
| Runs of 40 and more | 1.0% | 0.1% | 0.1% |  |  |  |
| Pass TD | 1.52 | 0.038 | 0.066 | 1.57 |  | **off**, -3% |
| Rush TD | 1.48 | 0.053 | 0.094 | 1.58 |  | **off**, -6% |
| Fumbles lost | 0.41 | 0.016 | 0.028 |  |  |  |
| Penalties | 6.31 | 0.060 | 0.106 |  |  |  |
| Penalty yards | 53 | 0.5 | 0.9 |  |  |  |
| Third downs converted | 37.4% | 0.6% | 1.0% | 39.7% |  | **off**, -6% |
| Fourth down tries | 2.15 | 0.036 | 0.064 |  |  |  |
| Fourth downs converted | 49.7% | 0.5% | 0.9% |  |  |  |
| Punts | 4.48 | 0.135 | 0.238 |  |  |  |
| FG attempts | 1.55 | 0.026 | 0.046 |  |  |  |
| Drives start, yards to goal | 70.7 | 0.13 | 0.23 |  |  |  |
| Red zone trips | 3.56 | 0.058 | 0.102 |  |  |  |
| Red zone TD rate | 62.4% | 0.9% | 1.6% |  |  |  |

- Plays, throws and carries are at real, **points 0.8 short** (26.2, real 27.0). A carry gains what real ones do (5.17, real 5.12). **A pass gains 0.3 too little** (7.01, real 7.29); by depth, yards after the catch are at real or above it, and throws of 31 yards and more are completed far too seldom (1 catch in 200, real 1 in 40). **Third downs are converted 37.4% of the time** (real 39.7%): most of what is left is that third downs are too long, since first downs gain 4 to 6 yards too seldom. Completions are a point and a half short.
- **Red zone trips end in a touchdown about as often as real ones**: 62.4%, real 61.1% (cfbfastR 2022-24; 67.1% until 2026-12-30), with 1.55 field goals tried a team game against 1.58. 
- Screens gain what real ones do since 2026-12-31 (`docs/match-engine.md`, "Screens from the throw to the tackle"), except a college tight end's, about a yard long; the test `screens` passes again.

## High school

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 23.0 | 0.53 | 0.94 | 25.2 |  | **off**, -9% |
| Points, spread of a team's games | 13.9 | 0.44 | 0.78 |  |  |  |
| Games decided by 8 or less | 27.3% | 1.4% | 2.5% | 22.0% |  | **off**, +24% |
| Plays | 50.1 | 0.37 | 0.65 | 45.8 |  | **off**, +9% |
| Drives | 9.0 | 0.06 | 0.11 |  |  |  |
| Points per drive | 2.55 | 0.050 | 0.089 |  |  |  |
| Pass attempts | 18.4 | 0.47 | 0.83 | 16.6 |  | **off**, +11% |
| Completed | 56.5% | 0.4% | 0.7% | 56.3% |  | like real, +0% |
| Yards a pass | 6.77 | 0.044 | 0.078 | 7.85 |  | **off**, -14% |
| Net pass yards | 115 | 3.6 | 6.4 |  |  |  |
| Yards after a catch | 7.10 | 0.078 | 0.138 |  |  |  |
| Air yards a pass | 7.32 | 0.143 | 0.252 |  |  |  |
| Passes of 20 air yards and more | 9.7% | 0.3% | 0.6% |  |  |  |
| Interceptions | 0.51 | 0.019 | 0.033 | 0.65 |  | **off**, -21% |
| Sacks | 1.49 | 0.044 | 0.078 | 1.59 | 1.28 to 1.93 | like real, -6% |
| Sack rate | 7.1% | 0.3% | 0.5% | 7.9% | 6.5% to 9.4% | like real, -9% |
| Scrambles | 0.92 | 0.050 | 0.089 |  |  |  |
| Carries | 30.2 | 0.28 | 0.50 |  |  |  |
| Rush yards | 203 | 3.5 | 6.2 |  |  |  |
| Yards a carry | 6.71 | 0.083 | 0.147 |  |  |  |
| Runs for 0 or less | 17.2% | 0.3% | 0.6% |  |  |  |
| Runs of 1 to 3 | 34.3% | 0.3% | 0.6% |  |  |  |
| Runs of 4 to 6 | 18.2% | 0.2% | 0.3% |  |  |  |
| Runs of 7 to 9 | 8.8% | 0.1% | 0.2% |  |  |  |
| Runs of 10 to 19 | 14.3% | 0.2% | 0.4% |  |  |  |
| Runs of 20 to 39 | 5.1% | 0.1% | 0.1% |  |  |  |
| Runs of 40 and more | 2.0% | 0.1% | 0.2% |  |  |  |
| Pass TD | 0.98 | 0.034 | 0.060 |  |  |  |
| Rush TD | 1.95 | 0.054 | 0.095 |  |  |  |
| Fumbles lost | 0.26 | 0.011 | 0.020 |  |  |  |
| Penalties | 5.32 | 0.045 | 0.079 |  |  |  |
| Penalty yards | 44 | 0.4 | 0.7 |  |  |  |
| Third downs converted | 37.3% | 0.4% | 0.7% |  |  |  |
| Fourth down tries | 1.97 | 0.041 | 0.072 |  |  |  |
| Fourth downs converted | 48.0% | 0.6% | 1.1% |  |  |  |
| Punts | 2.98 | 0.063 | 0.112 | 1.98 |  | **off**, +51% |
| FG attempts | 1.01 | 0.025 | 0.044 |  |  |  |
| Drives start, yards to goal | 66.2 | 0.23 | 0.40 |  |  |  |
| Red zone trips | 3.17 | 0.051 | 0.090 |  |  |  |
| Red zone TD rate | 65.4% | 0.7% | 1.3% |  |  |  |

- Measured again 2026-12-31, with high school coaches who throw as often as real ones and first downs that gain what real ones do (`docs/match-engine.md`, "High school teams run the ball", "First downs gain what real ones do").
- **Sacks are at real.** The 1.08 this table held until then read a defense nobody typed in as no sacks (`hs_sacks.json`). Under "Real seasons" the two sack rows hold the read's own 95% range, since it is one season of few games.
- **Teams score 2.1 points too few, and it is the winners' part**: losers score 12.9 (MaxPreps 13.4), winners 31.0 (39.4; one league). There are still a tenth too many plays, half again as many punts, and picks on 2.7% of passes (3.9%). `match_check hs` sets winners, losers and margins beside MaxPreps one by one, and a world's own schools with `AFM_AB_WORLD`.

## FCS

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 26.2 | 0.60 | 1.06 | 26.3 |  | like real, -0% |
| Points, spread of a team's games | 12.9 | 0.32 | 0.56 |  |  |  |
| Games decided by 8 or less | 35.9% | 1.3% | 2.3% |  |  |  |
| Plays | 67.0 | 0.58 | 1.03 | 65.7 | 65.6 to 65.8 | **off**, +2% |
| Drives | 11.4 | 0.13 | 0.22 |  |  |  |
| Points per drive | 2.29 | 0.063 | 0.111 |  |  |  |
| Pass attempts | 31.1 | 0.48 | 0.85 | 29.2 |  | **off**, +6% |
| Completed | 58.0% | 0.7% | 1.3% | 59.4% |  | **off**, -2% |
| Yards a pass | 6.85 | 0.104 | 0.184 | 7.04 |  | **off**, -3% |
| Net pass yards | 199 | 5.9 | 10.5 |  |  |  |
| Yards after a catch | 5.90 | 0.072 | 0.126 |  |  |  |
| Air yards a pass | 8.67 | 0.202 | 0.357 |  |  |  |
| Passes of 20 air yards and more | 13.2% | 0.7% | 1.2% |  |  |  |
| Interceptions | 0.94 | 0.030 | 0.053 | 0.83 |  | **off**, +14% |
| Sacks | 2.03 | 0.118 | 0.208 | 1.82 |  | **off**, +11% |
| Sack rate | 5.9% | 0.4% | 0.7% |  |  |  |
| Scrambles | 1.17 | 0.040 | 0.071 |  |  |  |
| Carries | 33.9 | 0.40 | 0.70 | 32.1 |  | **off**, +6% |
| Rush yards | 187 | 3.6 | 6.4 | 164 |  | **off**, +14% |
| Yards a carry | 5.51 | 0.070 | 0.123 | 5.10 |  | **off**, +8% |
| Runs for 0 or less | 18.1% | 0.2% | 0.4% |  |  |  |
| Runs of 1 to 3 | 36.5% | 0.3% | 0.5% |  |  |  |
| Runs of 4 to 6 | 19.9% | 0.1% | 0.3% |  |  |  |
| Runs of 7 to 9 | 9.6% | 0.1% | 0.2% |  |  |  |
| Runs of 10 to 19 | 11.4% | 0.2% | 0.3% |  |  |  |
| Runs of 20 to 39 | 3.3% | 0.1% | 0.1% |  |  |  |
| Runs of 40 and more | 1.2% | 0.1% | 0.1% |  |  |  |
| Pass TD | 1.43 | 0.054 | 0.095 | 1.58 |  | **off**, -10% |
| Rush TD | 1.60 | 0.048 | 0.085 | 1.53 |  | **off**, +4% |
| Fumbles lost | 0.39 | 0.012 | 0.021 |  |  |  |
| Penalties | 6.55 | 0.075 | 0.133 |  |  |  |
| Penalty yards | 54 | 0.7 | 1.2 |  |  |  |
| Third downs converted | 38.4% | 0.6% | 1.1% | 39.6% |  | **off**, -3% |
| Fourth down tries | 2.12 | 0.030 | 0.053 |  |  |  |
| Fourth downs converted | 50.8% | 0.5% | 0.9% |  |  |  |
| Punts | 4.30 | 0.136 | 0.241 |  |  |  |
| FG attempts | 1.60 | 0.035 | 0.062 |  |  |  |
| Drives start, yards to goal | 70.6 | 0.07 | 0.13 |  |  |  |
| Red zone trips | 3.66 | 0.068 | 0.121 |  |  |  |
| Red zone TD rate | 60.7% | 0.7% | 1.2% |  |  |  |

- **Points are at real** (26.2, real 26.3). Third downs are near it (38.4%, real 39.6%), a pass gains 0.2 yards too little and completions are 1.4 points short, while **a carry gains 0.4 yards too much** (5.51, real 5.10) and teams reach the red zone too often (3.7 trips, real 3.4). 60.7% of those trips end in a touchdown (real 60.8%). The real throws, carries, sacks and interceptions a game are about 4% low (above).

## How to use it in an engine lane

- **Before and after:** play the same leagues on both builds and let `diff` read them league by league. Both builds play the same men, so a change shows long before the two means part:
  - `python3 -I tools/engine-baseline/baseline.py play <old match_check> nfl before.json`
  - `python3 -I tools/engine-baseline/baseline.py play <new match_check> nfl after.json`
  - `python3 -I tools/engine-baseline/baseline.py diff before.json after.json`
- **Against real:** use the mean of these 12 leagues, never one seed.
- **A new baseline** after engine lanes that move numbers: `play <match_check> nfl tools/engine-baseline/nfl.json 12 1000 8` (the other levels without the 8), then `table`, and put the tables here. The runs behind these tables are in `tools/engine-baseline/`.
- The classes are grown once and kept in the temp folder (`afm-test-league/`, `AFM_LEAGUE_STORE` another folder, `off` keeps none), in a folder named after the code that grows men: a change of player growth never reads old men. 32 classes take about six minutes on 4 cores the first time and seconds after.
