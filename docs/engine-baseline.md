# The engine's baseline

What the match engine plays like today beside real football, and how sure each number is. Read this before sizing an engine lane: a number that sits inside "one league ±" on one test league says nothing.

Measured 2026-12-31 at all four levels, with men running in the open field as real ones do and screens that gain what real ones do (`docs/match-engine.md`, "Nobody runs a forty with the ball" and "Screens from the throw to the tackle"), over main 1a691dd with "First downs gain what real ones do". The baselines before it are in this file's history.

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
| Points | 22.3 | 0.20 | 0.35 | 22.5 | 21.8 to 23.0 | like real, -1% |
| Points, spread of a team's games | 10.5 | 0.27 | 0.47 | 9.9 | 9.3 to 10.3 | like real, +6% |
| Games decided by 8 or less | 46.8% | 1.7% | 3.1% | 53.5% | 46.7% to 57.6% | like real, -13% |
| Plays | 60.2 | 0.36 | 0.64 | 61.7 | 60.3 to 62.5 | like real, -2% |
| Drives | 10.2 | 0.08 | 0.14 | 10.8 | 10.5 to 11.1 | **off**, -6% |
| Points per drive | 2.19 | 0.015 | 0.026 | 2.09 | 1.97 to 2.20 | like real, +5% |
| Pass attempts | 32.6 | 0.60 | 1.06 | 33.1 | 31.9 to 34.3 | like real, -2% |
| Completed | 64.9% | 0.4% | 0.7% | 64.9% | 64.4% to 65.5% | like real, -0% |
| Yards a pass | 6.90 | 0.065 | 0.115 | 7.09 | 7.05 to 7.16 | **off**, -3% |
| Net pass yards | 208 | 5.2 | 9.2 | 219 | 210 to 228 | like real, -5% |
| Yards after a catch | 5.15 | 0.053 | 0.095 | 5.19 | 5.11 to 5.30 | like real, -1% |
| Air yards a pass | 7.73 | 0.162 | 0.287 | 7.76 | 7.68 to 7.79 | like real, -0% |
| Passes of 20 air yards and more | 11.8% | 0.3% | 0.6% | 11.5% | 11.4% to 11.8% | like real, +2% |
| Interceptions | 0.82 | 0.025 | 0.044 | 0.76 | 0.70 to 0.81 | like real, +9% |
| Sacks | 2.46 | 0.063 | 0.112 | 2.41 | 2.29 to 2.59 | like real, +2% |
| Sack rate | 6.7% | 0.1% | 0.2% | 6.5% | 6.0% to 6.8% | like real, +3% |
| Scrambles | 1.79 | 0.106 | 0.187 | 1.84 | 1.67 to 2.00 | like real, -2% |
| Carries | 25.1 | 0.33 | 0.58 | 26.1 | 25.9 to 26.5 | **off**, -4% |
| Rush yards | 114 | 3.4 | 5.9 | 118 | 114 to 122 | like real, -3% |
| Yards a carry | 4.53 | 0.086 | 0.152 | 4.51 | 4.36 to 4.62 | like real, +0% |
| Runs for 0 or less | 18.9% | 0.6% | 1.0% | 18.2% | 17.7% to 18.9% | like real, +4% |
| Runs of 1 to 3 | 42.1% | 0.3% | 0.6% | 37.1% | 36.1% to 37.7% | **off**, +13% |
| Runs of 4 to 6 | 20.1% | 0.4% | 0.6% | 23.9% | 23.5% to 24.2% | **off**, -16% |
| Runs of 7 to 9 | 9.0% | 0.3% | 0.5% | 10.3% | 9.7% to 10.9% | **off**, -13% |
| Runs of 10 to 19 | 8.0% | 0.2% | 0.4% | 8.2% | 7.8% to 8.5% | like real, -3% |
| Runs of 20 to 39 | 1.4% | 0.1% | 0.1% | 1.8% | 1.6% to 2.0% | **off**, -20% |
| Runs of 40 and more | 0.6% | 0.0% | 0.1% | 0.5% | 0.3% to 0.6% | **off**, +29% |
| Pass TD | 1.42 | 0.043 | 0.077 | 1.46 | 1.38 to 1.54 | like real, -3% |
| Rush TD | 0.82 | 0.023 | 0.041 | 0.91 | 0.86 to 0.94 | **off**, -10% |
| Fumbles lost | 0.37 | 0.010 | 0.018 | 0.45 | 0.40 to 0.49 | **off**, -16% |
| Penalties | 5.64 | 0.107 | 0.189 | 6.00 | 5.59 to 6.43 | like real, -6% |
| Penalty yards | 44 | 0.9 | 1.6 | 49 | 46 to 52 | **off**, -12% |
| Third downs converted | 39.8% | 0.3% | 0.5% | 39.8% | 39.1% to 40.6% | like real, -0% |
| Fourth down tries | 1.65 | 0.032 | 0.056 | 1.46 | 1.35 to 1.62 | like real, +13% |
| Fourth downs converted | 51.0% | 0.4% | 0.8% | 53.6% | 50.8% to 56.8% | like real, -5% |
| Punts | 3.68 | 0.053 | 0.094 | 3.87 | 3.55 to 4.16 | like real, -5% |
| FG attempts | 1.99 | 0.031 | 0.056 | 1.97 | 1.89 to 2.05 | like real, +1% |
| Drives start, yards to goal | 69.3 | 0.09 | 0.15 | 70.7 | 69.4 to 71.5 | **off**, -2% |
| Red zone trips | 3.13 | 0.032 | 0.057 | 3.28 | 3.20 to 3.40 | **off**, -5% |
| Red zone TD rate | 56.8% | 0.4% | 0.7% | 56.2% | 54.2% to 57.8% | like real, +1% |

What is off, in order of what it does to a game:
- **A pass gains 0.19 yards too little** (6.90, real 7.09). Completions are at real (64.9%, real 64.9%) and so are yards after the catch (5.15, real 5.19). What is left is throws of 15 to 19 yards, caught 48% of the time (real 58%): outs and corners are caught too far from the sideline.
- **Points are at real** (22.3, real 22.5), and so are the trips inside the 20 that end in a touchdown (57%, real 56%). There are a few too few of those trips (3.1, real 3.3) and drives (10.2, real 10.8).
- **Sacks (2.46, real 2.41) and scrambles (1.79, real 1.84) are at real** since the rush gets there when a real one does.
- **Runs gain what real ones do** (4.53, real 4.51) **but are wrong in shape**: too many of 1 to 3 yards (42 in 100, real 37), too few of 4 to 9 (29, real 34) and of 20 to 39 (1.4, real 1.8).
- **Fumbles lost are a fifth short** (0.37, real 0.45).
- **Games are less close than real**: 47 in 100 end within 8 points, real 53.

## FBS

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 26.2 | 0.60 | 1.05 | 27.0 |  | **off**, -3% |
| Points, spread of a team's games | 16.5 | 0.78 | 1.38 |  |  |  |
| Games decided by 8 or less | 24.1% | 1.5% | 2.7% |  |  |  |
| Plays | 66.2 | 0.61 | 1.09 | 66.1 | 65.9 to 66.4 | like real, +0% |
| Drives | 11.4 | 0.14 | 0.24 |  |  |  |
| Points per drive | 2.30 | 0.059 | 0.104 |  |  |  |
| Pass attempts | 30.9 | 0.40 | 0.70 | 31.0 |  | like real, -1% |
| Completed | 59.6% | 0.6% | 1.0% | 60.6% |  | **off**, -2% |
| Yards a pass | 6.95 | 0.059 | 0.104 | 7.29 |  | **off**, -5% |
| Net pass yards | 201 | 3.2 | 5.6 |  |  |  |
| Yards after a catch | 6.06 | 0.096 | 0.169 |  |  |  |
| Air yards a pass | 8.17 | 0.207 | 0.365 |  |  |  |
| Passes of 20 air yards and more | 12.4% | 0.6% | 1.0% |  |  |  |
| Interceptions | 0.83 | 0.026 | 0.046 | 0.80 |  | **off**, +4% |
| Sacks | 2.01 | 0.107 | 0.189 | 2.00 |  | like real, +1% |
| Sack rate | 5.9% | 0.3% | 0.6% |  |  |  |
| Scrambles | 1.18 | 0.037 | 0.066 |  |  |  |
| Carries | 33.3 | 0.37 | 0.66 | 33.5 |  | like real, -1% |
| Rush yards | 175 | 3.6 | 6.4 | 172 |  | like real, +2% |
| Yards a carry | 5.27 | 0.083 | 0.146 | 5.12 |  | **off**, +3% |
| Runs for 0 or less | 18.0% | 0.3% | 0.5% |  |  |  |
| Runs of 1 to 3 | 38.3% | 0.4% | 0.6% |  |  |  |
| Runs of 4 to 6 | 19.8% | 0.2% | 0.3% |  |  |  |
| Runs of 7 to 9 | 9.2% | 0.2% | 0.3% |  |  |  |
| Runs of 10 to 19 | 10.9% | 0.3% | 0.5% |  |  |  |
| Runs of 20 to 39 | 2.8% | 0.1% | 0.1% |  |  |  |
| Runs of 40 and more | 1.1% | 0.1% | 0.1% |  |  |  |
| Pass TD | 1.50 | 0.036 | 0.064 | 1.57 |  | **off**, -4% |
| Rush TD | 1.52 | 0.060 | 0.106 | 1.58 |  | **off**, -4% |
| Fumbles lost | 0.41 | 0.017 | 0.031 |  |  |  |
| Penalties | 6.30 | 0.079 | 0.140 |  |  |  |
| Penalty yards | 52 | 0.6 | 1.1 |  |  |  |
| Third downs converted | 37.9% | 0.6% | 1.1% | 39.7% |  | **off**, -5% |
| Fourth down tries | 2.15 | 0.036 | 0.064 |  |  |  |
| Fourth downs converted | 49.8% | 0.7% | 1.3% |  |  |  |
| Punts | 4.40 | 0.123 | 0.217 |  |  |  |
| FG attempts | 1.53 | 0.038 | 0.068 |  |  |  |
| Drives start, yards to goal | 70.9 | 0.10 | 0.17 |  |  |  |
| Red zone trips | 3.55 | 0.060 | 0.105 |  |  |  |
| Red zone TD rate | 62.9% | 0.9% | 1.6% |  |  |  |

- Plays, throws and carries are at real, **points 0.8 short** (26.2, real 27.0). A carry gains 0.15 more than real ones (5.27, real 5.12). **A pass gains 0.3 too little** (6.95, real 7.29); by depth, yards after the catch are at real or above it, and throws of 31 yards and more are completed far too seldom (1 catch in 200, real 1 in 40). **Third downs are converted 37.9% of the time** (real 39.7%): most of what is left is that third downs are too long, since first downs gain 4 to 6 yards too seldom. Completions are a point short.
- **Red zone trips end in a touchdown about as often as real ones**: 62.9%, real 61.1% (cfbfastR 2022-24; 67.1% until 2026-12-30), with 1.53 field goals tried a team game against 1.58. 
- Screens gain what real ones do since 2026-12-31 (`docs/match-engine.md`, "Screens from the throw to the tackle"), except a college tight end's, about a yard long; the test `screens` passes again.

## High school

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 23.3 | 0.44 | 0.78 | 25.2 |  | **off**, -8% |
| Points, spread of a team's games | 14.2 | 0.41 | 0.73 |  |  |  |
| Games decided by 8 or less | 26.3% | 1.3% | 2.4% | 22.0% |  | **off**, +19% |
| Plays | 50.0 | 0.32 | 0.56 | 45.8 |  | **off**, +9% |
| Drives | 9.1 | 0.04 | 0.08 |  |  |  |
| Points per drive | 2.57 | 0.043 | 0.076 |  |  |  |
| Pass attempts | 18.3 | 0.44 | 0.78 | 16.6 |  | **off**, +10% |
| Completed | 56.0% | 0.4% | 0.8% | 56.3% |  | like real, -1% |
| Yards a pass | 6.70 | 0.057 | 0.101 | 7.85 |  | **off**, -15% |
| Net pass yards | 112 | 3.4 | 6.1 |  |  |  |
| Yards after a catch | 7.10 | 0.082 | 0.145 |  |  |  |
| Air yards a pass | 7.33 | 0.122 | 0.215 |  |  |  |
| Passes of 20 air yards and more | 9.8% | 0.3% | 0.5% |  |  |  |
| Interceptions | 0.50 | 0.020 | 0.035 | 0.65 |  | **off**, -22% |
| Sacks | 1.54 | 0.053 | 0.094 | 1.59 | 1.28 to 1.93 | like real, -3% |
| Sack rate | 7.4% | 0.3% | 0.6% | 7.9% | 6.5% to 9.4% | like real, -6% |
| Scrambles | 0.91 | 0.045 | 0.079 |  |  |  |
| Carries | 30.2 | 0.25 | 0.44 |  |  |  |
| Rush yards | 208 | 3.4 | 5.9 |  |  |  |
| Yards a carry | 6.87 | 0.075 | 0.133 |  |  |  |
| Runs for 0 or less | 16.4% | 0.2% | 0.4% |  |  |  |
| Runs of 1 to 3 | 34.9% | 0.4% | 0.7% |  |  |  |
| Runs of 4 to 6 | 18.1% | 0.1% | 0.3% |  |  |  |
| Runs of 7 to 9 | 8.6% | 0.1% | 0.2% |  |  |  |
| Runs of 10 to 19 | 14.5% | 0.3% | 0.5% |  |  |  |
| Runs of 20 to 39 | 5.3% | 0.1% | 0.2% |  |  |  |
| Runs of 40 and more | 2.2% | 0.1% | 0.1% |  |  |  |
| Pass TD | 0.95 | 0.032 | 0.056 |  |  |  |
| Rush TD | 2.02 | 0.047 | 0.084 |  |  |  |
| Fumbles lost | 0.27 | 0.015 | 0.026 |  |  |  |
| Penalties | 5.28 | 0.041 | 0.073 |  |  |  |
| Penalty yards | 43 | 0.4 | 0.7 |  |  |  |
| Third downs converted | 37.3% | 0.4% | 0.7% |  |  |  |
| Fourth down tries | 1.96 | 0.030 | 0.053 |  |  |  |
| Fourth downs converted | 47.5% | 0.4% | 0.7% |  |  |  |
| Punts | 2.97 | 0.049 | 0.087 | 1.98 |  | **off**, +50% |
| FG attempts | 0.99 | 0.021 | 0.038 |  |  |  |
| Drives start, yards to goal | 66.2 | 0.21 | 0.37 |  |  |  |
| Red zone trips | 3.19 | 0.050 | 0.088 |  |  |  |
| Red zone TD rate | 65.5% | 0.6% | 1.0% |  |  |  |

- Measured again 2026-12-31, with high school coaches who throw as often as real ones and first downs that gain what real ones do (`docs/match-engine.md`, "High school teams run the ball", "First downs gain what real ones do").
- **Sacks are at real.** The 1.08 this table held until then read a defense nobody typed in as no sacks (`hs_sacks.json`). Under "Real seasons" the two sack rows hold the read's own 95% range, since it is one season of few games.
- **Teams score 1.9 points too few, and it is the winners' part**: losers score 12.9 (MaxPreps 13.4), winners 31.0 (39.4; one league). There are still a tenth too many plays, half again as many punts, and picks on 2.7% of passes (3.9%). `match_check hs` sets winners, losers and margins beside MaxPreps one by one, and a world's own schools with `AFM_AB_WORLD`.

## FCS

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 26.5 | 0.57 | 1.01 | 26.3 |  | like real, +1% |
| Points, spread of a team's games | 13.0 | 0.28 | 0.49 |  |  |  |
| Games decided by 8 or less | 35.2% | 1.5% | 2.7% |  |  |  |
| Plays | 66.9 | 0.56 | 0.99 | 65.7 | 65.6 to 65.8 | **off**, +2% |
| Drives | 11.4 | 0.11 | 0.20 |  |  |  |
| Points per drive | 2.32 | 0.050 | 0.088 |  |  |  |
| Pass attempts | 31.1 | 0.45 | 0.79 | 29.2 |  | **off**, +7% |
| Completed | 58.7% | 0.6% | 1.0% | 59.4% |  | **off**, -1% |
| Yards a pass | 6.79 | 0.081 | 0.144 | 7.04 |  | **off**, -4% |
| Net pass yards | 198 | 4.8 | 8.4 |  |  |  |
| Yards after a catch | 6.18 | 0.047 | 0.083 |  |  |  |
| Air yards a pass | 8.20 | 0.209 | 0.370 |  |  |  |
| Passes of 20 air yards and more | 12.7% | 0.6% | 1.1% |  |  |  |
| Interceptions | 0.92 | 0.028 | 0.049 | 0.83 |  | **off**, +11% |
| Sacks | 2.01 | 0.085 | 0.150 | 1.82 |  | **off**, +10% |
| Sack rate | 5.9% | 0.3% | 0.5% |  |  |  |
| Scrambles | 1.07 | 0.053 | 0.094 |  |  |  |
| Carries | 33.7 | 0.42 | 0.74 | 32.1 |  | **off**, +5% |
| Rush yards | 191 | 3.5 | 6.2 | 164 |  | **off**, +17% |
| Yards a carry | 5.66 | 0.058 | 0.102 | 5.10 |  | **off**, +11% |
| Runs for 0 or less | 16.9% | 0.3% | 0.5% |  |  |  |
| Runs of 1 to 3 | 37.3% | 0.3% | 0.5% |  |  |  |
| Runs of 4 to 6 | 19.8% | 0.2% | 0.3% |  |  |  |
| Runs of 7 to 9 | 9.5% | 0.1% | 0.2% |  |  |  |
| Runs of 10 to 19 | 11.9% | 0.2% | 0.4% |  |  |  |
| Runs of 20 to 39 | 3.3% | 0.1% | 0.1% |  |  |  |
| Runs of 40 and more | 1.3% | 0.0% | 0.1% |  |  |  |
| Pass TD | 1.44 | 0.045 | 0.079 | 1.58 |  | **off**, -9% |
| Rush TD | 1.64 | 0.048 | 0.084 | 1.53 |  | **off**, +7% |
| Fumbles lost | 0.40 | 0.012 | 0.022 |  |  |  |
| Penalties | 6.55 | 0.071 | 0.126 |  |  |  |
| Penalty yards | 54 | 0.6 | 1.0 |  |  |  |
| Third downs converted | 38.4% | 0.5% | 0.8% | 39.6% |  | **off**, -3% |
| Fourth down tries | 2.14 | 0.027 | 0.049 |  |  |  |
| Fourth downs converted | 50.9% | 0.7% | 1.3% |  |  |  |
| Punts | 4.22 | 0.083 | 0.146 |  |  |  |
| FG attempts | 1.58 | 0.030 | 0.053 |  |  |  |
| Drives start, yards to goal | 70.6 | 0.11 | 0.19 |  |  |  |
| Red zone trips | 3.67 | 0.060 | 0.106 |  |  |  |
| Red zone TD rate | 61.0% | 0.7% | 1.2% |  |  |  |

- **Points are at real** (26.5, real 26.3). Third downs are near it (38.4%, real 39.6%), a pass gains 0.25 yards too little and completions are 0.7 points short, while **a carry gains 0.6 yards too much** (5.66, real 5.10; tosses and jet sweeps most) and teams reach the red zone too often. 61.0% of those trips end in a touchdown (real 60.8%). The real throws, carries, sacks and interceptions a game are about 4% low (above).

## How to use it in an engine lane

- **Before and after:** play the same leagues on both builds and let `diff` read them league by league. Both builds play the same men, so a change shows long before the two means part:
  - `python3 -I tools/engine-baseline/baseline.py play <old match_check> nfl before.json`
  - `python3 -I tools/engine-baseline/baseline.py play <new match_check> nfl after.json`
  - `python3 -I tools/engine-baseline/baseline.py diff before.json after.json`
- **Against real:** use the mean of these 12 leagues, never one seed.
- **A new baseline** after engine lanes that move numbers: `play <match_check> nfl tools/engine-baseline/nfl.json 12 1000 8` (the other levels without the 8), then `table`, and put the tables here. The runs behind these tables are in `tools/engine-baseline/`.
- The classes are grown once and kept in the temp folder (`afm-test-league/`, `AFM_LEAGUE_STORE` another folder, `off` keeps none), in a folder named after the code that grows men: a change of player growth never reads old men. 32 classes take about six minutes on 4 cores the first time and seconds after.
