# The engine's baseline

What the match engine plays like today beside real football, and how sure each number is. Read this before sizing an engine lane: a number that sits inside "one league ±" on one test league says nothing.

Measured 2026-12-29 with balls that get there in time (`docs/match-engine.md`, "The ball gets there in time"), over main 030139c. The baselines before it are in this file's history.

**Read differently since:** until this measure `match_check` counted plays a flag had wiped out in some sums (yards after a catch, air yards, passes of 20 air yards and more, touchdowns, scrambles, the runs by length) and left them out of what it divided by. Those rows read up to a tenth too high before: NFL air yards 8.71, now 7.87, with next to no change on the field.

## How it was measured

- 12 test leagues a level, 1,000 games each (`match_check <level> 1000 <seed>`, seeds 1 to 12). The test league is `crates/afm-tools/src/league.rs`: 32 teams on a world's depth charts, with men from the class sim.
- At the NFL each league has 8 national classes of its own, so no two leagues share a man. At the other levels all 12 draw from the same 4 classes, which moves little there (below).
- **Sure to ±**: the 95% range of the mean. **One league ±**: how far a single league sits from the mean (one standard deviation).
- Real NFL: nflverse, regular seasons 2021-25, counted as `match_check` counts the engine (`data/real-world/scripts/nfl_baseline.py`). "Real seasons" is the lowest and the highest of the five. A row reads "like real" when the engine lies inside those five seasons, give or take what it is sure to.
- Real college: `college_game_targets.json` (one number, no seasons). Real high school: 11-man games on MaxPreps (`hs_games.json`). With one number and no seasons to compare, a row is "off" as soon as the gap is past luck, so read the last column's size.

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
| Points | 22.9 | 0.48 | 0.84 | 22.5 | 21.8 to 23.0 | like real, +2% |
| Points, spread of a team's games | 10.9 | 0.18 | 0.32 | 9.9 | 9.3 to 10.3 | **off**, +10% |
| Games decided by 8 or less | 44.7% | 1.6% | 2.9% | 53.5% | 46.7% to 57.6% | **off**, -17% |
| Plays | 60.9 | 0.29 | 0.51 | 61.7 | 60.3 to 62.5 | like real, -1% |
| Drives | 10.7 | 0.09 | 0.16 | 10.8 | 10.5 to 11.1 | like real, -1% |
| Points per drive | 2.15 | 0.056 | 0.098 | 2.09 | 1.97 to 2.20 | like real, +3% |
| Pass attempts | 32.6 | 0.44 | 0.78 | 33.1 | 31.9 to 34.3 | like real, -1% |
| Completed | 64.1% | 0.4% | 0.8% | 64.9% | 64.4% to 65.5% | like real, -1% |
| Yards a pass | 6.85 | 0.098 | 0.173 | 7.09 | 7.05 to 7.16 | **off**, -3% |
| Net pass yards | 205 | 4.7 | 8.4 | 219 | 210 to 228 | like real, -6% |
| Yards after a catch | 5.05 | 0.106 | 0.188 | 5.19 | 5.11 to 5.30 | like real, -3% |
| Air yards a pass | 7.55 | 0.202 | 0.358 | 7.76 | 7.68 to 7.79 | like real, -3% |
| Passes of 20 air yards and more | 10.6% | 0.4% | 0.7% | 11.5% | 11.4% to 11.8% | **off**, -8% |
| Interceptions | 0.81 | 0.027 | 0.048 | 0.76 | 0.70 to 0.81 | like real, +7% |
| Sacks | 2.86 | 0.157 | 0.277 | 2.41 | 2.29 to 2.59 | **off**, +19% |
| Sack rate | 7.8% | 0.4% | 0.7% | 6.5% | 6.0% to 6.8% | **off**, +21% |
| Scrambles | 1.18 | 0.122 | 0.216 | 1.84 | 1.67 to 2.00 | **off**, -36% |
| Carries | 25.4 | 0.29 | 0.52 | 26.1 | 25.9 to 26.5 | **off**, -3% |
| Rush yards | 115 | 2.9 | 5.2 | 118 | 114 to 122 | like real, -3% |
| Yards a carry | 4.50 | 0.072 | 0.127 | 4.51 | 4.36 to 4.62 | like real, -0% |
| Runs for 0 or less | 22.4% | 0.5% | 0.9% | 18.2% | 17.7% to 18.9% | **off**, +23% |
| Runs of 1 to 3 | 36.2% | 0.2% | 0.4% | 37.1% | 36.1% to 37.7% | like real, -2% |
| Runs of 4 to 6 | 20.4% | 0.3% | 0.4% | 23.9% | 23.5% to 24.2% | **off**, -14% |
| Runs of 7 to 9 | 9.2% | 0.2% | 0.3% | 10.3% | 9.7% to 10.9% | **off**, -12% |
| Runs of 10 to 19 | 9.4% | 0.2% | 0.4% | 8.2% | 7.8% to 8.5% | **off**, +14% |
| Runs of 20 to 39 | 1.9% | 0.1% | 0.1% | 1.8% | 1.6% to 2.0% | like real, +6% |
| Runs of 40 and more | 0.6% | 0.0% | 0.1% | 0.5% | 0.3% to 0.6% | like real, +26% |
| Pass TD | 1.49 | 0.048 | 0.085 | 1.46 | 1.38 to 1.54 | like real, +2% |
| Rush TD | 0.94 | 0.037 | 0.065 | 0.91 | 0.86 to 0.94 | like real, +3% |
| Fumbles lost | 0.39 | 0.006 | 0.011 | 0.45 | 0.40 to 0.49 | **off**, -12% |
| Penalties | 5.98 | 0.118 | 0.208 | 6.00 | 5.59 to 6.43 | like real, -0% |
| Penalty yards | 47 | 1.0 | 1.7 | 49 | 46 to 52 | like real, -6% |
| Third downs converted | 37.8% | 0.7% | 1.2% | 39.8% | 39.1% to 40.6% | **off**, -5% |
| Fourth down tries | 1.60 | 0.033 | 0.058 | 1.46 | 1.35 to 1.62 | like real, +10% |
| Fourth downs converted | 48.8% | 0.7% | 1.3% | 53.6% | 50.8% to 56.8% | **off**, -9% |
| Punts | 4.10 | 0.122 | 0.216 | 3.87 | 3.55 to 4.16 | like real, +6% |
| FG attempts | 1.92 | 0.019 | 0.034 | 1.97 | 1.89 to 2.05 | like real, -3% |
| Drives start, yards to goal | 69.1 | 0.08 | 0.14 | 70.7 | 69.4 to 71.5 | **off**, -2% |
| Red zone trips | 3.10 | 0.061 | 0.107 | 3.28 | 3.20 to 3.40 | **off**, -6% |
| Red zone TD rate | 61.5% | 0.7% | 1.2% | 56.2% | 54.2% to 57.8% | **off**, +9% |

What is off, in order of what it does to a game:
- **A pass gains 0.24 yards too little** (6.85, real 7.09). Completions are nearly there (64 in 100, real 65; 61 until balls got there in time). What is left is throws of 15 to 19 yards, caught 48% of the time (real 58%): outs and corners are caught too far from the sideline.
- **Sacks are a fifth too many** (2.86, real 2.41), and passers throw a quarter second earlier than real ones all the same: the rush gets home too soon.
- **Third downs are made a little less often** than real (37.8%, real 39.8%).
- **Points are 0.4 a team over real, inside the real seasons**, but 61.5% of a team's trips inside the 20 end in a touchdown (real 56%). Slants into the end zone are what is known of it.
- **Passers don't run when they should.** Scrambles are under two thirds of real.
- **Runs are right on average and wrong in shape**: too many for nothing and too many of 10 yards and more, too few of 4 to 9.
- **Games are less close than real**: 45 in 100 end within 8 points, real 53.

## FBS

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 25.7 | 0.45 | 0.80 | 27.0 |  | **off**, -5% |
| Points, spread of a team's games | 16.2 | 0.74 | 1.30 |  |  |  |
| Games decided by 8 or less | 25.5% | 2.0% | 3.6% |  |  |  |
| Plays | 63.2 | 0.22 | 0.39 | 66.6 |  | **off**, -5% |
| Drives | 11.2 | 0.11 | 0.19 |  |  |  |
| Points per drive | 2.30 | 0.051 | 0.091 |  |  |  |
| Pass attempts | 28.2 | 0.31 | 0.55 | 31.0 |  | **off**, -9% |
| Completed | 59.4% | 0.6% | 1.1% | 60.6% |  | **off**, -2% |
| Yards a pass | 7.18 | 0.057 | 0.101 | 7.29 |  | **off**, -2% |
| Net pass yards | 189 | 2.8 | 5.0 |  |  |  |
| Yards after a catch | 5.84 | 0.101 | 0.178 |  |  |  |
| Air yards a pass | 8.42 | 0.207 | 0.365 |  |  |  |
| Passes of 20 air yards and more | 12.4% | 0.6% | 1.1% |  |  |  |
| Interceptions | 0.75 | 0.028 | 0.049 | 0.80 |  | **off**, -6% |
| Sacks | 2.04 | 0.084 | 0.149 | 2.00 |  | like real, +2% |
| Sack rate | 6.6% | 0.3% | 0.5% |  |  |  |
| Scrambles | 0.89 | 0.044 | 0.078 |  |  |  |
| Carries | 33.0 | 0.21 | 0.37 | 33.5 |  | **off**, -2% |
| Rush yards | 169 | 3.4 | 6.0 | 172 |  | like real, -2% |
| Yards a carry | 5.12 | 0.091 | 0.161 | 5.12 |  | like real, -0% |
| Runs for 0 or less | 20.7% | 0.4% | 0.7% |  |  |  |
| Runs of 1 to 3 | 35.0% | 0.4% | 0.7% |  |  |  |
| Runs of 4 to 6 | 19.2% | 0.2% | 0.3% |  |  |  |
| Runs of 7 to 9 | 9.7% | 0.2% | 0.3% |  |  |  |
| Runs of 10 to 19 | 11.8% | 0.3% | 0.5% |  |  |  |
| Runs of 20 to 39 | 3.0% | 0.1% | 0.2% |  |  |  |
| Runs of 40 and more | 0.8% | 0.0% | 0.1% |  |  |  |
| Pass TD | 1.54 | 0.028 | 0.050 | 1.57 |  | like real, -2% |
| Rush TD | 1.50 | 0.050 | 0.088 | 1.58 |  | **off**, -5% |
| Fumbles lost | 0.40 | 0.012 | 0.021 |  |  |  |
| Penalties | 6.08 | 0.045 | 0.080 |  |  |  |
| Penalty yards | 50 | 0.4 | 0.7 |  |  |  |
| Third downs converted | 36.5% | 0.6% | 1.0% | 40.3% |  | **off**, -9% |
| Fourth down tries | 2.03 | 0.027 | 0.048 |  |  |  |
| Fourth downs converted | 48.9% | 0.5% | 0.8% |  |  |  |
| Punts | 4.41 | 0.121 | 0.213 |  |  |  |
| FG attempts | 1.38 | 0.020 | 0.035 |  |  |  |
| Drives start, yards to goal | 70.7 | 0.12 | 0.21 |  |  |  |
| Red zone trips | 3.43 | 0.055 | 0.097 |  |  |  |
| Red zone TD rate | 66.7% | 0.7% | 1.2% |  |  |  |

- Runs, sacks and yards a pass are at real, and completions a point short. **Points are 1.3 under real because teams run too few plays** (63.2, real 66.6): the points of a drive didn't change when more passes were caught, the number of drives did, since the clock runs on after a catch. Third downs are short (36.5%, real 40.3%).
- Screens off a play fake gain about 10 yards at FBS (`screens` in `crates/afm-tools-tests`, seeds 21 to 23), where real NFL screens gain 5 to 7: the test fails on the old league too.

## High school

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 24.6 | 0.45 | 0.80 | 25.2 |  | **off**, -3% |
| Points, spread of a team's games | 14.5 | 0.43 | 0.75 |  |  |  |
| Games decided by 8 or less | 25.4% | 1.7% | 3.0% | 22.0% |  | **off**, +15% |
| Plays | 52.0 | 0.31 | 0.55 | 45.8 |  | **off**, +13% |
| Drives | 9.7 | 0.08 | 0.14 |  |  |  |
| Points per drive | 2.54 | 0.039 | 0.069 |  |  |  |
| Pass attempts | 22.4 | 0.37 | 0.66 | 16.6 |  | **off**, +35% |
| Completed | 56.4% | 0.4% | 0.6% | 56.3% |  | like real, +0% |
| Yards a pass | 7.40 | 0.059 | 0.104 | 7.85 |  | **off**, -6% |
| Net pass yards | 153 | 2.5 | 4.5 |  |  |  |
| Yards after a catch | 7.78 | 0.105 | 0.185 |  |  |  |
| Air yards a pass | 7.73 | 0.137 | 0.242 |  |  |  |
| Passes of 20 air yards and more | 11.5% | 0.3% | 0.6% |  |  |  |
| Interceptions | 0.61 | 0.020 | 0.036 | 0.65 |  | **off**, -6% |
| Sacks | 1.98 | 0.061 | 0.108 | 1.08 |  | **off**, +84% |
| Sack rate | 7.8% | 0.2% | 0.4% |  |  |  |
| Scrambles | 0.82 | 0.050 | 0.088 |  |  |  |
| Carries | 27.6 | 0.28 | 0.49 |  |  |  |
| Rush yards | 175 | 3.0 | 5.4 |  |  |  |
| Yards a carry | 6.34 | 0.077 | 0.136 |  |  |  |
| Runs for 0 or less | 18.4% | 0.3% | 0.5% |  |  |  |
| Runs of 1 to 3 | 32.4% | 0.3% | 0.5% |  |  |  |
| Runs of 4 to 6 | 18.5% | 0.2% | 0.3% |  |  |  |
| Runs of 7 to 9 | 9.4% | 0.1% | 0.2% |  |  |  |
| Runs of 10 to 19 | 15.0% | 0.3% | 0.5% |  |  |  |
| Runs of 20 to 39 | 4.8% | 0.1% | 0.1% |  |  |  |
| Runs of 40 and more | 1.3% | 0.1% | 0.1% |  |  |  |
| Pass TD | 1.41 | 0.027 | 0.048 |  |  |  |
| Rush TD | 1.77 | 0.045 | 0.080 |  |  |  |
| Fumbles lost | 0.29 | 0.010 | 0.018 |  |  |  |
| Penalties | 5.81 | 0.058 | 0.103 |  |  |  |
| Penalty yards | 48 | 0.5 | 0.8 |  |  |  |
| Third downs converted | 36.3% | 0.4% | 0.7% |  |  |  |
| Fourth down tries | 1.92 | 0.038 | 0.066 |  |  |  |
| Fourth downs converted | 45.9% | 0.5% | 0.9% |  |  |  |
| Punts | 3.28 | 0.060 | 0.106 | 1.98 |  | **off**, +66% |
| FG attempts | 1.00 | 0.022 | 0.039 |  |  |  |
| Drives start, yards to goal | 65.8 | 0.18 | 0.33 |  |  |  |
| Red zone trips | 3.34 | 0.044 | 0.079 |  |  |  |
| Red zone TD rate | 68.0% | 0.5% | 0.9% |  |  |  |

- Points are near real, on another kind of game: a third more passes, almost twice the sacks and punts, and more plays. Completions and interceptions are at real. All of it was known before (`GAPS.md`, the high school entries) and is only sized again here. `match_check hs` sets winners, losers and margins beside MaxPreps one by one, and a world's own schools with `AFM_AB_WORLD`.

## FCS

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 26.2 | 0.60 | 1.06 | 26.3 |  | like real, -0% |
| Points, spread of a team's games | 13.0 | 0.40 | 0.71 |  |  |  |
| Games decided by 8 or less | 36.8% | 1.7% | 3.1% |  |  |  |
| Plays | 64.6 | 0.31 | 0.54 | 63.1 |  | **off**, +2% |
| Drives | 11.2 | 0.08 | 0.15 |  |  |  |
| Points per drive | 2.33 | 0.058 | 0.102 |  |  |  |
| Pass attempts | 28.8 | 0.50 | 0.88 | 29.2 |  | like real, -1% |
| Completed | 58.1% | 0.7% | 1.2% | 59.4% |  | **off**, -2% |
| Yards a pass | 7.06 | 0.090 | 0.159 | 7.04 |  | like real, +0% |
| Net pass yards | 191 | 5.6 | 9.9 |  |  |  |
| Yards after a catch | 5.95 | 0.095 | 0.167 |  |  |  |
| Air yards a pass | 8.66 | 0.209 | 0.369 |  |  |  |
| Passes of 20 air yards and more | 13.4% | 0.6% | 1.1% |  |  |  |
| Interceptions | 0.84 | 0.028 | 0.050 | 0.83 |  | like real, +2% |
| Sacks | 1.93 | 0.094 | 0.166 | 1.82 |  | **off**, +6% |
| Sack rate | 6.1% | 0.4% | 0.6% |  |  |  |
| Scrambles | 0.82 | 0.042 | 0.074 |  |  |  |
| Carries | 33.9 | 0.27 | 0.48 | 32.1 |  | **off**, +6% |
| Rush yards | 186 | 3.4 | 6.0 | 164 |  | **off**, +14% |
| Yards a carry | 5.49 | 0.084 | 0.148 | 5.10 |  | **off**, +8% |
| Runs for 0 or less | 19.4% | 0.2% | 0.4% |  |  |  |
| Runs of 1 to 3 | 34.5% | 0.3% | 0.6% |  |  |  |
| Runs of 4 to 6 | 19.3% | 0.1% | 0.2% |  |  |  |
| Runs of 7 to 9 | 9.9% | 0.2% | 0.3% |  |  |  |
| Runs of 10 to 19 | 12.6% | 0.2% | 0.4% |  |  |  |
| Runs of 20 to 39 | 3.5% | 0.1% | 0.2% |  |  |  |
| Runs of 40 and more | 0.9% | 0.1% | 0.1% |  |  |  |
| Pass TD | 1.49 | 0.056 | 0.098 | 1.58 |  | **off**, -6% |
| Rush TD | 1.65 | 0.046 | 0.081 | 1.53 |  | **off**, +8% |
| Fumbles lost | 0.39 | 0.011 | 0.020 |  |  |  |
| Penalties | 6.37 | 0.063 | 0.112 |  |  |  |
| Penalty yards | 53 | 0.7 | 1.2 |  |  |  |
| Third downs converted | 37.7% | 0.6% | 1.1% | 40.6% |  | **off**, -7% |
| Fourth down tries | 2.07 | 0.028 | 0.050 |  |  |  |
| Fourth downs converted | 49.8% | 0.7% | 1.2% |  |  |  |
| Punts | 4.23 | 0.105 | 0.186 |  |  |  |
| FG attempts | 1.43 | 0.020 | 0.035 |  |  |  |
| Drives start, yards to goal | 70.6 | 0.10 | 0.17 |  |  |  |
| Red zone trips | 3.59 | 0.054 | 0.095 |  |  |  |
| Red zone TD rate | 65.2% | 0.6% | 1.1% |  |  |  |

- Points, yards a pass and interceptions are at real, completions a point short. Teams run a play and a half more a game and gain 0.4 yards a carry too many.

## How to use it in an engine lane

- **Before and after:** play the same leagues on both builds and let `diff` read them league by league. Both builds play the same men, so a change shows long before the two means part:
  - `python3 -I tools/engine-baseline/baseline.py play <old match_check> nfl before.json`
  - `python3 -I tools/engine-baseline/baseline.py play <new match_check> nfl after.json`
  - `python3 -I tools/engine-baseline/baseline.py diff before.json after.json`
- **Against real:** use the mean of these 12 leagues, never one seed.
- **A new baseline** after engine lanes that move numbers: `play <match_check> nfl tools/engine-baseline/nfl.json 12 1000 8` (the other levels without the 8), then `table`, and put the tables here. The runs behind these tables are in `tools/engine-baseline/`.
- The classes are grown once and kept in the temp folder (`afm-test-league/`, `AFM_LEAGUE_STORE` another folder, `off` keeps none), in a folder named after the code that grows men: a change of player growth never reads old men. 32 classes take about six minutes on 4 cores the first time and seconds after.
