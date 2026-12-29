# The engine's baseline

What the match engine plays like today beside real football, and how sure each number is. Read this before sizing an engine lane: a number that sits inside "one league ±" on one test league says nothing.

Measured 2026-12-29 with throws into the end zone and to covered men (`docs/match-engine.md`), over main 58c1b7e. The baselines before it are in this file's history.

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
| Points | 23.4 | 0.51 | 0.90 | 22.5 | 21.8 to 23.0 | like real, +4% |
| Points, spread of a team's games | 11.0 | 0.21 | 0.38 | 9.9 | 9.3 to 10.3 | **off**, +12% |
| Games decided by 8 or less | 43.4% | 1.7% | 3.0% | 53.5% | 46.7% to 57.6% | **off**, -19% |
| Plays | 61.6 | 0.27 | 0.48 | 61.7 | 60.3 to 62.5 | like real, -0% |
| Drives | 11.0 | 0.07 | 0.12 | 10.8 | 10.5 to 11.1 | like real, +2% |
| Points per drive | 2.12 | 0.055 | 0.097 | 2.09 | 1.97 to 2.20 | like real, +2% |
| Pass attempts | 32.9 | 0.53 | 0.94 | 33.1 | 31.9 to 34.3 | like real, -1% |
| Completed | 61.0% | 0.4% | 0.7% | 64.9% | 64.4% to 65.5% | **off**, -6% |
| Yards a pass | 6.89 | 0.110 | 0.194 | 7.09 | 7.05 to 7.16 | **off**, -3% |
| Net pass yards | 210 | 6.3 | 11.1 | 219 | 210 to 228 | like real, -4% |
| Yards after a catch | 5.43 | 0.077 | 0.136 | 5.19 | 5.11 to 5.30 | **off**, +4% |
| Air yards a pass | 7.98 | 0.149 | 0.264 | 7.76 | 7.68 to 7.79 | **off**, +3% |
| Passes of 20 air yards and more | 11.2% | 0.3% | 0.5% | 11.5% | 11.4% to 11.8% | like real, -3% |
| Interceptions | 0.83 | 0.018 | 0.031 | 0.76 | 0.70 to 0.81 | **off**, +10% |
| Sacks | 2.75 | 0.181 | 0.320 | 2.41 | 2.29 to 2.59 | like real, +14% |
| Sack rate | 7.4% | 0.5% | 0.8% | 6.5% | 6.0% to 6.8% | **off**, +15% |
| Scrambles | 1.29 | 0.114 | 0.201 | 1.84 | 1.67 to 2.00 | **off**, -30% |
| Carries | 25.9 | 0.30 | 0.53 | 26.1 | 25.9 to 26.5 | like real, -1% |
| Rush yards | 118 | 2.9 | 5.1 | 118 | 114 to 122 | like real, -0% |
| Yards a carry | 4.56 | 0.066 | 0.116 | 4.51 | 4.36 to 4.62 | like real, +1% |
| Runs for 0 or less | 22.2% | 0.3% | 0.6% | 18.2% | 17.7% to 18.9% | **off**, +22% |
| Runs of 1 to 3 | 36.0% | 0.3% | 0.5% | 37.1% | 36.1% to 37.7% | like real, -3% |
| Runs of 4 to 6 | 20.7% | 0.2% | 0.4% | 23.9% | 23.5% to 24.2% | **off**, -13% |
| Runs of 7 to 9 | 9.5% | 0.2% | 0.4% | 10.3% | 9.7% to 10.9% | **off**, -8% |
| Runs of 10 to 19 | 9.2% | 0.1% | 0.3% | 8.2% | 7.8% to 8.5% | **off**, +12% |
| Runs of 20 to 39 | 1.8% | 0.1% | 0.2% | 1.8% | 1.6% to 2.0% | like real, +2% |
| Runs of 40 and more | 0.6% | 0.1% | 0.1% | 0.5% | 0.3% to 0.6% | like real, +31% |
| Pass TD | 1.57 | 0.066 | 0.116 | 1.46 | 1.38 to 1.54 | like real, +7% |
| Rush TD | 0.90 | 0.029 | 0.051 | 0.91 | 0.86 to 0.94 | like real, -1% |
| Fumbles lost | 0.42 | 0.015 | 0.026 | 0.45 | 0.40 to 0.49 | like real, -7% |
| Penalties | 6.11 | 0.130 | 0.230 | 6.00 | 5.59 to 6.43 | like real, +2% |
| Penalty yards | 47 | 1.0 | 1.8 | 49 | 46 to 52 | like real, -5% |
| Third downs converted | 36.5% | 0.8% | 1.4% | 39.8% | 39.1% to 40.6% | **off**, -8% |
| Fourth down tries | 1.61 | 0.042 | 0.075 | 1.46 | 1.35 to 1.62 | like real, +10% |
| Fourth downs converted | 46.8% | 0.8% | 1.4% | 53.6% | 50.8% to 56.8% | **off**, -13% |
| Punts | 4.31 | 0.108 | 0.191 | 3.87 | 3.55 to 4.16 | **off**, +11% |
| FG attempts | 1.98 | 0.033 | 0.058 | 1.97 | 1.89 to 2.05 | like real, +1% |
| Drives start, yards to goal | 69.0 | 0.09 | 0.16 | 70.7 | 69.4 to 71.5 | **off**, -2% |
| Red zone trips | 3.09 | 0.056 | 0.100 | 3.28 | 3.20 to 3.40 | **off**, -6% |
| Red zone TD rate | 59.5% | 0.9% | 1.6% | 56.2% | 54.2% to 57.8% | **off**, +6% |

What is off, in order of what it does to a game:
- **Too few passes are caught** (61 in 100, real 65; 62 before 2026-12-29, when a throw to a covered man began to miss as often as real ones do). A pass gains 0.2 yards too little, all of it completions. Too few throws go 0 to 4 yards, too many go to a man in tight cover, and open men drop out of too many (76% caught with nobody within 2.5 yards, real 84%).
- **Drives stall more.** Third and fourth downs are made less often (36.5%, real 39.8%), with the completions.
- **Points are 0.9 a team over real**, and 59.5% of a team's trips inside the 20 end in a touchdown (62% before, real 56%). Slants into the end zone and balls a covered man still holds are what is left there.
- **Interceptions are a tenth too many.**
- **Passers don't run when they should.** Scrambles are about 70% of real, while sacks are a little high.
- **Runs are right on average and wrong in shape**: too many for nothing and too many of 10 yards and more, too few of 4 to 9.
- **Games are less close than real**: 45 in 100 end within 8 points, real 53.

## FBS

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 26.8 | 0.49 | 0.87 | 27.0 |  | like real, -1% |
| Points, spread of a team's games | 16.6 | 0.81 | 1.44 |  |  |  |
| Games decided by 8 or less | 25.3% | 2.0% | 3.5% |  |  |  |
| Plays | 64.6 | 0.25 | 0.44 | 66.6 |  | **off**, -3% |
| Drives | 11.5 | 0.11 | 0.19 |  |  |  |
| Points per drive | 2.33 | 0.052 | 0.093 |  |  |  |
| Pass attempts | 29.0 | 0.32 | 0.57 | 31.0 |  | **off**, -7% |
| Completed | 56.1% | 0.5% | 1.0% | 60.6% |  | **off**, -8% |
| Yards a pass | 7.32 | 0.057 | 0.101 | 7.29 |  | like real, +0% |
| Net pass yards | 199 | 3.8 | 6.7 |  |  |  |
| Yards after a catch | 6.59 | 0.092 | 0.163 |  |  |  |
| Air yards a pass | 8.71 | 0.165 | 0.292 |  |  |  |
| Passes of 20 air yards and more | 11.9% | 0.6% | 1.0% |  |  |  |
| Interceptions | 0.76 | 0.022 | 0.039 | 0.80 |  | **off**, -5% |
| Sacks | 1.96 | 0.089 | 0.158 | 2.00 |  | like real, -2% |
| Sack rate | 6.1% | 0.3% | 0.6% |  |  |  |
| Scrambles | 0.92 | 0.032 | 0.057 |  |  |  |
| Carries | 33.6 | 0.16 | 0.29 | 33.5 |  | like real, +0% |
| Rush yards | 174 | 3.0 | 5.4 | 172 |  | like real, +1% |
| Yards a carry | 5.17 | 0.082 | 0.146 | 5.12 |  | like real, +1% |
| Runs for 0 or less | 20.6% | 0.4% | 0.7% |  |  |  |
| Runs of 1 to 3 | 34.6% | 0.3% | 0.5% |  |  |  |
| Runs of 4 to 6 | 19.2% | 0.2% | 0.3% |  |  |  |
| Runs of 7 to 9 | 10.0% | 0.2% | 0.3% |  |  |  |
| Runs of 10 to 19 | 11.7% | 0.2% | 0.4% |  |  |  |
| Runs of 20 to 39 | 3.0% | 0.1% | 0.2% |  |  |  |
| Runs of 40 and more | 0.8% | 0.1% | 0.1% |  |  |  |
| Pass TD | 1.65 | 0.039 | 0.069 | 1.57 |  | **off**, +5% |
| Rush TD | 1.51 | 0.046 | 0.082 | 1.58 |  | **off**, -5% |
| Fumbles lost | 0.42 | 0.013 | 0.023 |  |  |  |
| Penalties | 6.27 | 0.028 | 0.050 |  |  |  |
| Penalty yards | 52 | 0.2 | 0.4 |  |  |  |
| Third downs converted | 36.2% | 0.6% | 1.1% | 40.3% |  | **off**, -10% |
| Fourth down tries | 2.07 | 0.036 | 0.063 |  |  |  |
| Fourth downs converted | 47.6% | 0.7% | 1.2% |  |  |  |
| Punts | 4.52 | 0.132 | 0.233 |  |  |  |
| FG attempts | 1.43 | 0.025 | 0.044 |  |  |  |
| Drives start, yards to goal | 70.7 | 0.14 | 0.25 |  |  |  |
| Red zone trips | 3.48 | 0.054 | 0.095 |  |  |  |
| Red zone TD rate | 65.8% | 0.7% | 1.2% |  |  |  |

- Points, runs and yards a pass are at real, interceptions a little under. Too few passes are caught, as in the NFL (56 in 100, real 61), and third downs fall short with it.
- Screens off a play fake gain about 10 yards at FBS (`screens` in `crates/afm-tools-tests`, seeds 21 to 23), where real NFL screens gain 5 to 7: the test fails on the old league too.

## High school

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 25.4 | 0.43 | 0.76 | 25.2 |  | like real, +1% |
| Points, spread of a team's games | 14.7 | 0.43 | 0.77 |  |  |  |
| Games decided by 8 or less | 24.9% | 1.2% | 2.1% | 22.0% |  | **off**, +13% |
| Plays | 52.6 | 0.37 | 0.65 | 45.8 |  | **off**, +15% |
| Drives | 9.9 | 0.07 | 0.13 |  |  |  |
| Points per drive | 2.57 | 0.038 | 0.067 |  |  |  |
| Pass attempts | 22.8 | 0.51 | 0.91 | 16.6 |  | **off**, +37% |
| Completed | 53.2% | 0.5% | 0.9% | 56.3% |  | **off**, -6% |
| Yards a pass | 7.54 | 0.057 | 0.100 | 7.85 |  | **off**, -4% |
| Net pass yards | 159 | 4.4 | 7.8 |  |  |  |
| Yards after a catch | 8.51 | 0.125 | 0.221 |  |  |  |
| Air yards a pass | 8.03 | 0.132 | 0.233 |  |  |  |
| Passes of 20 air yards and more | 10.8% | 0.4% | 0.7% |  |  |  |
| Interceptions | 0.53 | 0.017 | 0.031 | 0.65 |  | **off**, -18% |
| Sacks | 1.96 | 0.056 | 0.099 | 1.08 |  | **off**, +83% |
| Sack rate | 7.7% | 0.3% | 0.4% |  |  |  |
| Scrambles | 0.89 | 0.061 | 0.108 |  |  |  |
| Carries | 27.9 | 0.29 | 0.51 |  |  |  |
| Rush yards | 177 | 2.8 | 4.9 |  |  |  |
| Yards a carry | 6.35 | 0.063 | 0.112 |  |  |  |
| Runs for 0 or less | 18.5% | 0.4% | 0.6% |  |  |  |
| Runs of 1 to 3 | 32.5% | 0.3% | 0.5% |  |  |  |
| Runs of 4 to 6 | 18.4% | 0.2% | 0.4% |  |  |  |
| Runs of 7 to 9 | 9.4% | 0.1% | 0.3% |  |  |  |
| Runs of 10 to 19 | 15.0% | 0.2% | 0.4% |  |  |  |
| Runs of 20 to 39 | 4.8% | 0.1% | 0.1% |  |  |  |
| Runs of 40 and more | 1.4% | 0.1% | 0.1% |  |  |  |
| Pass TD | 1.51 | 0.046 | 0.080 |  |  |  |
| Rush TD | 1.75 | 0.037 | 0.065 |  |  |  |
| Fumbles lost | 0.30 | 0.014 | 0.025 |  |  |  |
| Penalties | 5.98 | 0.057 | 0.100 |  |  |  |
| Penalty yards | 50 | 0.5 | 1.0 |  |  |  |
| Third downs converted | 35.7% | 0.3% | 0.6% |  |  |  |
| Fourth down tries | 1.95 | 0.030 | 0.053 |  |  |  |
| Fourth downs converted | 45.1% | 0.5% | 0.8% |  |  |  |
| Punts | 3.38 | 0.049 | 0.086 | 1.98 |  | **off**, +71% |
| FG attempts | 1.04 | 0.022 | 0.039 |  |  |  |
| Drives start, yards to goal | 65.8 | 0.19 | 0.34 |  |  |  |
| Red zone trips | 3.37 | 0.045 | 0.080 |  |  |  |
| Red zone TD rate | 67.2% | 0.7% | 1.2% |  |  |  |

- Points are at real, on another kind of game: a third more passes, almost twice the sacks and punts, more plays, and fewer interceptions. All of it was known before (`GAPS.md`, the high school entries) and is only sized again here. `match_check hs` sets winners, losers and margins beside MaxPreps one by one, and a world's own schools with `AFM_AB_WORLD`.

## FCS

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 27.3 | 0.63 | 1.11 | 26.3 |  | **off**, +4% |
| Points, spread of a team's games | 13.0 | 0.28 | 0.50 |  |  |  |
| Games decided by 8 or less | 37.0% | 2.0% | 3.6% |  |  |  |
| Plays | 65.8 | 0.28 | 0.50 | 63.1 |  | **off**, +4% |
| Drives | 11.5 | 0.08 | 0.14 |  |  |  |
| Points per drive | 2.38 | 0.063 | 0.112 |  |  |  |
| Pass attempts | 29.6 | 0.41 | 0.72 | 29.2 |  | like real, +1% |
| Completed | 55.2% | 0.6% | 1.0% | 59.4% |  | **off**, -7% |
| Yards a pass | 7.24 | 0.086 | 0.152 | 7.04 |  | **off**, +3% |
| Net pass yards | 202 | 4.5 | 7.9 |  |  |  |
| Yards after a catch | 6.73 | 0.082 | 0.146 |  |  |  |
| Air yards a pass | 8.89 | 0.198 | 0.350 |  |  |  |
| Passes of 20 air yards and more | 12.7% | 0.6% | 1.0% |  |  |  |
| Interceptions | 0.81 | 0.027 | 0.048 | 0.83 |  | like real, -2% |
| Sacks | 1.88 | 0.068 | 0.120 | 1.82 |  | like real, +3% |
| Sack rate | 5.9% | 0.2% | 0.4% |  |  |  |
| Scrambles | 0.84 | 0.034 | 0.060 |  |  |  |
| Carries | 34.4 | 0.21 | 0.37 | 32.1 |  | **off**, +7% |
| Rush yards | 189 | 3.5 | 6.3 | 164 |  | **off**, +16% |
| Yards a carry | 5.50 | 0.096 | 0.170 | 5.10 |  | **off**, +8% |
| Runs for 0 or less | 19.4% | 0.3% | 0.5% |  |  |  |
| Runs of 1 to 3 | 34.2% | 0.3% | 0.6% |  |  |  |
| Runs of 4 to 6 | 19.3% | 0.2% | 0.3% |  |  |  |
| Runs of 7 to 9 | 10.1% | 0.1% | 0.2% |  |  |  |
| Runs of 10 to 19 | 12.6% | 0.3% | 0.5% |  |  |  |
| Runs of 20 to 39 | 3.5% | 0.1% | 0.1% |  |  |  |
| Runs of 40 and more | 0.9% | 0.1% | 0.1% |  |  |  |
| Pass TD | 1.63 | 0.053 | 0.094 | 1.58 |  | like real, +3% |
| Rush TD | 1.64 | 0.050 | 0.089 | 1.53 |  | **off**, +7% |
| Fumbles lost | 0.41 | 0.011 | 0.019 |  |  |  |
| Penalties | 6.58 | 0.045 | 0.079 |  |  |  |
| Penalty yards | 54 | 0.4 | 0.7 |  |  |  |
| Third downs converted | 37.4% | 0.6% | 1.1% | 40.6% |  | **off**, -8% |
| Fourth down tries | 2.09 | 0.029 | 0.051 |  |  |  |
| Fourth downs converted | 49.0% | 0.7% | 1.3% |  |  |  |
| Punts | 4.33 | 0.108 | 0.191 |  |  |  |
| FG attempts | 1.49 | 0.027 | 0.047 |  |  |  |
| Drives start, yards to goal | 70.6 | 0.08 | 0.15 |  |  |  |
| Red zone trips | 3.67 | 0.052 | 0.092 |  |  |  |
| Red zone TD rate | 64.5% | 0.8% | 1.5% |  |  |  |

- Points are a point over real. Teams run two more times a game and gain 0.4 yards a carry too many; a pass gains 0.2 too much with too few caught. Interceptions and sacks are at real.

## How to use it in an engine lane

- **Before and after:** play the same leagues on both builds and let `diff` read them league by league. Both builds play the same men, so a change shows long before the two means part:
  - `python3 -I tools/engine-baseline/baseline.py play <old match_check> nfl before.json`
  - `python3 -I tools/engine-baseline/baseline.py play <new match_check> nfl after.json`
  - `python3 -I tools/engine-baseline/baseline.py diff before.json after.json`
- **Against real:** use the mean of these 12 leagues, never one seed.
- **A new baseline** after engine lanes that move numbers: `play <match_check> nfl tools/engine-baseline/nfl.json 12 1000 8` (the other levels without the 8), then `table`, and put the tables here. The runs behind these tables are in `tools/engine-baseline/`.
- The classes are grown once and kept in the temp folder (`afm-test-league/`, `AFM_LEAGUE_STORE` another folder, `off` keeps none), in a folder named after the code that grows men: a change of player growth never reads old men. 32 classes take about six minutes on 4 cores the first time and seconds after.
