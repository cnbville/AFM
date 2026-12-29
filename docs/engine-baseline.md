# The engine's baseline

What the match engine plays like today beside real football, and how sure each number is. Read this before sizing an engine lane: a number that sits inside "one league ±" on one test league says nothing.

Measured 2026-12-28 with the moments after a catch (`docs/match-engine.md`), over main 7b8ce4f. The baseline before it, of the same day on main b689dc5, is in this file's history.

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
| Points | 23.8 | 0.41 | 0.72 | 22.5 | 21.8 to 23.0 | **off**, +6% |
| Points, spread of a team's games | 11.1 | 0.21 | 0.36 | 9.9 | 9.3 to 10.3 | **off**, +12% |
| Games decided by 8 or less | 44.3% | 1.7% | 2.9% | 53.5% | 46.7% to 57.6% | **off**, -17% |
| Plays | 61.5 | 0.34 | 0.61 | 61.7 | 60.3 to 62.5 | like real, -0% |
| Drives | 11.0 | 0.07 | 0.13 | 10.8 | 10.5 to 11.1 | like real, +2% |
| Points per drive | 2.16 | 0.044 | 0.078 | 2.09 | 1.97 to 2.20 | like real, +4% |
| Pass attempts | 32.9 | 0.53 | 0.93 | 33.1 | 31.9 to 34.3 | like real, -1% |
| Completed | 61.5% | 0.4% | 0.6% | 64.9% | 64.4% to 65.5% | **off**, -5% |
| Yards a pass | 6.89 | 0.073 | 0.129 | 7.09 | 7.05 to 7.16 | **off**, -3% |
| Net pass yards | 210 | 5.0 | 8.8 | 219 | 210 to 228 | like real, -4% |
| Yards after a catch | 5.37 | 0.074 | 0.131 | 5.19 | 5.11 to 5.30 | like real, +3% |
| Air yards a pass | 7.85 | 0.134 | 0.237 | 7.76 | 7.68 to 7.79 | like real, +1% |
| Passes of 20 air yards and more | 10.9% | 0.3% | 0.5% | 11.5% | 11.4% to 11.8% | **off**, -5% |
| Interceptions | 0.86 | 0.035 | 0.062 | 0.76 | 0.70 to 0.81 | **off**, +13% |
| Sacks | 2.77 | 0.132 | 0.233 | 2.41 | 2.29 to 2.59 | **off**, +15% |
| Sack rate | 7.5% | 0.4% | 0.6% | 6.5% | 6.0% to 6.8% | **off**, +17% |
| Scrambles | 1.14 | 0.082 | 0.144 | 1.84 | 1.67 to 2.00 | **off**, -38% |
| Carries | 25.8 | 0.23 | 0.40 | 26.1 | 25.9 to 26.5 | like real, -1% |
| Rush yards | 117 | 3.2 | 5.6 | 118 | 114 to 122 | like real, -1% |
| Yards a carry | 4.52 | 0.090 | 0.160 | 4.51 | 4.36 to 4.62 | like real, +0% |
| Runs for 0 or less | 22.2% | 0.5% | 0.8% | 18.2% | 17.7% to 18.9% | **off**, +22% |
| Runs of 1 to 3 | 36.4% | 0.4% | 0.8% | 37.1% | 36.1% to 37.7% | like real, -2% |
| Runs of 4 to 6 | 20.5% | 0.3% | 0.5% | 23.9% | 23.5% to 24.2% | **off**, -14% |
| Runs of 7 to 9 | 9.3% | 0.2% | 0.4% | 10.3% | 9.7% to 10.9% | **off**, -10% |
| Runs of 10 to 19 | 9.1% | 0.2% | 0.4% | 8.2% | 7.8% to 8.5% | **off**, +11% |
| Runs of 20 to 39 | 1.8% | 0.1% | 0.1% | 1.8% | 1.6% to 2.0% | like real, +2% |
| Runs of 40 and more | 0.7% | 0.1% | 0.1% | 0.5% | 0.3% to 0.6% | **off**, +40% |
| Pass TD | 1.62 | 0.056 | 0.099 | 1.46 | 1.38 to 1.54 | **off**, +11% |
| Rush TD | 0.93 | 0.025 | 0.045 | 0.91 | 0.86 to 0.94 | like real, +2% |
| Fumbles lost | 0.43 | 0.014 | 0.024 | 0.45 | 0.40 to 0.49 | like real, -5% |
| Penalties | 6.20 | 0.119 | 0.210 | 6.00 | 5.59 to 6.43 | like real, +3% |
| Penalty yards | 48 | 1.0 | 1.7 | 49 | 46 to 52 | like real, -2% |
| Third downs converted | 37.0% | 0.6% | 1.1% | 39.8% | 39.1% to 40.6% | **off**, -7% |
| Fourth down tries | 1.58 | 0.040 | 0.070 | 1.46 | 1.35 to 1.62 | like real, +8% |
| Fourth downs converted | 47.4% | 0.5% | 1.0% | 53.6% | 50.8% to 56.8% | **off**, -12% |
| Punts | 4.24 | 0.087 | 0.155 | 3.87 | 3.55 to 4.16 | like real, +10% |
| FG attempts | 1.92 | 0.039 | 0.069 | 1.97 | 1.89 to 2.05 | like real, -3% |
| Drives start, yards to goal | 69.0 | 0.07 | 0.12 | 70.7 | 69.4 to 71.5 | **off**, -2% |
| Red zone trips | 3.12 | 0.055 | 0.096 | 3.28 | 3.20 to 3.40 | **off**, -5% |
| Red zone TD rate | 61.8% | 0.8% | 1.4% | 56.2% | 54.2% to 57.8% | **off**, +10% |

What is off, in order of what it does to a game:
- **Too few passes are caught** (62 in 100, real 65). A caught one now runs as far as a real one, so a pass gains 0.2 yards too little (0.53 before), and what is left is completions. Too few throws go 0 to 4 yards, and too many are broken up.
- **Drives stall more.** Third and fourth downs are made less often. The yards after the catch hardly moved them (36.7% to 37.0%).
- **Points are a point over**, and more of a team's trips inside the 20 end in a touchdown than in real games (62%, real 56%): throws into the end zone from the 6 to the 20 are caught too often. It was there before, covered by the short passes.
- **Passers don't run when they should.** Scrambles are about 60% of real, while sacks are a little high.
- **Interceptions are an eighth too many.**
- **Runs are right on average and wrong in shape**: too many for nothing and too many of 10 yards and more, too few of 4 to 9.
- **Games are less close than real**: 45 in 100 end within 8 points, real 53.

## FBS

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 26.7 | 0.61 | 1.07 | 27.0 |  | like real, -1% |
| Points, spread of a team's games | 16.4 | 0.87 | 1.53 |  |  |  |
| Games decided by 8 or less | 25.2% | 1.7% | 3.1% |  |  |  |
| Plays | 64.2 | 0.24 | 0.43 | 66.6 |  | **off**, -4% |
| Drives | 11.3 | 0.10 | 0.17 |  |  |  |
| Points per drive | 2.36 | 0.063 | 0.111 |  |  |  |
| Pass attempts | 28.7 | 0.31 | 0.55 | 31.0 |  | **off**, -7% |
| Completed | 57.1% | 0.6% | 1.1% | 60.6% |  | **off**, -6% |
| Yards a pass | 7.31 | 0.074 | 0.131 | 7.29 |  | like real, +0% |
| Net pass yards | 197 | 3.7 | 6.5 |  |  |  |
| Yards after a catch | 6.41 | 0.092 | 0.163 |  |  |  |
| Air yards a pass | 8.54 | 0.175 | 0.310 |  |  |  |
| Passes of 20 air yards and more | 11.4% | 0.5% | 1.0% |  |  |  |
| Interceptions | 0.75 | 0.024 | 0.042 | 0.80 |  | **off**, -6% |
| Sacks | 1.93 | 0.085 | 0.151 | 2.00 |  | like real, -3% |
| Sack rate | 6.1% | 0.3% | 0.5% |  |  |  |
| Scrambles | 0.90 | 0.038 | 0.066 |  |  |  |
| Carries | 33.5 | 0.22 | 0.39 | 33.5 |  | like real, -0% |
| Rush yards | 173 | 3.8 | 6.6 | 172 |  | like real, +1% |
| Yards a carry | 5.16 | 0.094 | 0.166 | 5.12 |  | like real, +1% |
| Runs for 0 or less | 20.5% | 0.4% | 0.6% |  |  |  |
| Runs of 1 to 3 | 34.8% | 0.3% | 0.6% |  |  |  |
| Runs of 4 to 6 | 19.2% | 0.1% | 0.3% |  |  |  |
| Runs of 7 to 9 | 10.0% | 0.2% | 0.3% |  |  |  |
| Runs of 10 to 19 | 11.7% | 0.3% | 0.5% |  |  |  |
| Runs of 20 to 39 | 3.0% | 0.1% | 0.2% |  |  |  |
| Runs of 40 and more | 0.8% | 0.1% | 0.1% |  |  |  |
| Pass TD | 1.68 | 0.042 | 0.074 | 1.57 |  | **off**, +7% |
| Rush TD | 1.51 | 0.061 | 0.108 | 1.58 |  | **off**, -4% |
| Fumbles lost | 0.43 | 0.011 | 0.019 |  |  |  |
| Penalties | 6.33 | 0.048 | 0.084 |  |  |  |
| Penalty yards | 52 | 0.4 | 0.7 |  |  |  |
| Third downs converted | 37.0% | 0.6% | 1.0% | 40.3% |  | **off**, -8% |
| Fourth down tries | 2.02 | 0.029 | 0.051 |  |  |  |
| Fourth downs converted | 49.0% | 0.9% | 1.6% |  |  |  |
| Punts | 4.41 | 0.114 | 0.202 |  |  |  |
| FG attempts | 1.37 | 0.029 | 0.051 |  |  |  |
| Drives start, yards to goal | 70.8 | 0.16 | 0.28 |  |  |  |
| Red zone trips | 3.50 | 0.063 | 0.111 |  |  |  |
| Red zone TD rate | 67.6% | 0.9% | 1.5% |  |  |  |

- Points, runs, interceptions and yards a pass are at real. Too few passes are caught, as in the NFL (57 in 100, real 61), and third downs fall short with it.
- Screens off a play fake gain about 10 yards at FBS (`screens` in `crates/afm-tools-tests`, seeds 21 to 23), where real NFL screens gain 5 to 7: the test fails on the old league too.

## High school

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 25.5 | 0.39 | 0.70 | 25.2 |  | like real, +1% |
| Points, spread of a team's games | 14.7 | 0.38 | 0.68 |  |  |  |
| Games decided by 8 or less | 25.3% | 1.1% | 2.0% | 22.0% |  | **off**, +15% |
| Plays | 52.4 | 0.37 | 0.65 | 45.8 |  | **off**, +14% |
| Drives | 9.8 | 0.07 | 0.13 |  |  |  |
| Points per drive | 2.61 | 0.034 | 0.060 |  |  |  |
| Pass attempts | 22.6 | 0.50 | 0.88 | 16.6 |  | **off**, +36% |
| Completed | 53.9% | 0.4% | 0.7% | 56.3% |  | **off**, -4% |
| Yards a pass | 7.52 | 0.042 | 0.075 | 7.85 |  | **off**, -4% |
| Net pass yards | 158 | 3.6 | 6.3 |  |  |  |
| Yards after a catch | 8.26 | 0.106 | 0.188 |  |  |  |
| Air yards a pass | 7.98 | 0.141 | 0.249 |  |  |  |
| Passes of 20 air yards and more | 10.8% | 0.4% | 0.7% |  |  |  |
| Interceptions | 0.51 | 0.015 | 0.027 | 0.65 |  | **off**, -21% |
| Sacks | 1.96 | 0.061 | 0.108 | 1.08 |  | **off**, +82% |
| Sack rate | 7.7% | 0.3% | 0.5% |  |  |  |
| Scrambles | 0.89 | 0.065 | 0.115 |  |  |  |
| Carries | 27.9 | 0.30 | 0.52 |  |  |  |
| Rush yards | 177 | 3.3 | 5.8 |  |  |  |
| Yards a carry | 6.36 | 0.081 | 0.142 |  |  |  |
| Runs for 0 or less | 18.5% | 0.4% | 0.6% |  |  |  |
| Runs of 1 to 3 | 32.4% | 0.3% | 0.6% |  |  |  |
| Runs of 4 to 6 | 18.4% | 0.2% | 0.4% |  |  |  |
| Runs of 7 to 9 | 9.4% | 0.2% | 0.3% |  |  |  |
| Runs of 10 to 19 | 15.1% | 0.3% | 0.5% |  |  |  |
| Runs of 20 to 39 | 4.8% | 0.1% | 0.1% |  |  |  |
| Runs of 40 and more | 1.4% | 0.1% | 0.1% |  |  |  |
| Pass TD | 1.52 | 0.041 | 0.073 |  |  |  |
| Rush TD | 1.76 | 0.040 | 0.071 |  |  |  |
| Fumbles lost | 0.31 | 0.010 | 0.018 |  |  |  |
| Penalties | 6.04 | 0.051 | 0.091 |  |  |  |
| Penalty yards | 51 | 0.4 | 0.7 |  |  |  |
| Third downs converted | 36.3% | 0.4% | 0.8% |  |  |  |
| Fourth down tries | 1.92 | 0.025 | 0.043 |  |  |  |
| Fourth downs converted | 45.9% | 0.4% | 0.7% |  |  |  |
| Punts | 3.34 | 0.047 | 0.084 | 1.98 |  | **off**, +69% |
| FG attempts | 0.99 | 0.020 | 0.035 |  |  |  |
| Drives start, yards to goal | 65.9 | 0.16 | 0.29 |  |  |  |
| Red zone trips | 3.39 | 0.048 | 0.086 |  |  |  |
| Red zone TD rate | 68.9% | 0.5% | 0.9% |  |  |  |

- Points are at real, on another kind of game: a third more passes, almost twice the sacks and punts, more plays, and fewer interceptions. All of it was known before (`GAPS.md`, the high school entries) and is only sized again here. `match_check hs` sets winners, losers and margins beside MaxPreps one by one, and a world's own schools with `AFM_AB_WORLD`.

## FCS

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 27.2 | 0.53 | 0.93 | 26.3 |  | **off**, +4% |
| Points, spread of a team's games | 13.1 | 0.32 | 0.57 |  |  |  |
| Games decided by 8 or less | 37.0% | 1.0% | 1.7% |  |  |  |
| Plays | 65.4 | 0.27 | 0.48 | 63.1 |  | **off**, +4% |
| Drives | 11.4 | 0.08 | 0.15 |  |  |  |
| Points per drive | 2.40 | 0.055 | 0.097 |  |  |  |
| Pass attempts | 29.3 | 0.42 | 0.74 | 29.2 |  | like real, +0% |
| Completed | 56.1% | 0.6% | 1.0% | 59.4% |  | **off**, -6% |
| Yards a pass | 7.20 | 0.071 | 0.126 | 7.04 |  | **off**, +2% |
| Net pass yards | 199 | 4.0 | 7.1 |  |  |  |
| Yards after a catch | 6.54 | 0.074 | 0.131 |  |  |  |
| Air yards a pass | 8.73 | 0.189 | 0.335 |  |  |  |
| Passes of 20 air yards and more | 12.3% | 0.5% | 0.9% |  |  |  |
| Interceptions | 0.80 | 0.023 | 0.041 | 0.83 |  | **off**, -3% |
| Sacks | 1.91 | 0.078 | 0.137 | 1.82 |  | **off**, +5% |
| Sack rate | 6.0% | 0.3% | 0.5% |  |  |  |
| Scrambles | 0.83 | 0.047 | 0.082 |  |  |  |
| Carries | 34.3 | 0.20 | 0.35 | 32.1 |  | **off**, +7% |
| Rush yards | 188 | 2.2 | 3.9 | 164 |  | **off**, +15% |
| Yards a carry | 5.48 | 0.060 | 0.106 | 5.10 |  | **off**, +8% |
| Runs for 0 or less | 19.3% | 0.3% | 0.5% |  |  |  |
| Runs of 1 to 3 | 34.4% | 0.4% | 0.6% |  |  |  |
| Runs of 4 to 6 | 19.3% | 0.1% | 0.2% |  |  |  |
| Runs of 7 to 9 | 10.0% | 0.1% | 0.3% |  |  |  |
| Runs of 10 to 19 | 12.5% | 0.2% | 0.4% |  |  |  |
| Runs of 20 to 39 | 3.5% | 0.1% | 0.1% |  |  |  |
| Runs of 40 and more | 0.9% | 0.1% | 0.1% |  |  |  |
| Pass TD | 1.63 | 0.045 | 0.080 | 1.58 |  | **off**, +3% |
| Rush TD | 1.65 | 0.042 | 0.073 | 1.53 |  | **off**, +8% |
| Fumbles lost | 0.42 | 0.012 | 0.022 |  |  |  |
| Penalties | 6.72 | 0.057 | 0.100 |  |  |  |
| Penalty yards | 55 | 0.5 | 1.0 |  |  |  |
| Third downs converted | 37.9% | 0.6% | 1.0% | 40.6% |  | **off**, -7% |
| Fourth down tries | 2.06 | 0.031 | 0.055 |  |  |  |
| Fourth downs converted | 50.0% | 0.7% | 1.2% |  |  |  |
| Punts | 4.25 | 0.103 | 0.181 |  |  |  |
| FG attempts | 1.43 | 0.027 | 0.048 |  |  |  |
| Drives start, yards to goal | 70.6 | 0.09 | 0.16 |  |  |  |
| Red zone trips | 3.66 | 0.045 | 0.080 |  |  |  |
| Red zone TD rate | 66.4% | 0.7% | 1.2% |  |  |  |

- Points are a point over real. Teams run two more times a game and gain 0.4 yards a carry too many; a pass gains 0.2 too much with too few caught. Interceptions and sacks are close to real.

## How to use it in an engine lane

- **Before and after:** play the same leagues on both builds and let `diff` read them league by league. Both builds play the same men, so a change shows long before the two means part:
  - `python3 -I tools/engine-baseline/baseline.py play <old match_check> nfl before.json`
  - `python3 -I tools/engine-baseline/baseline.py play <new match_check> nfl after.json`
  - `python3 -I tools/engine-baseline/baseline.py diff before.json after.json`
- **Against real:** use the mean of these 12 leagues, never one seed.
- **A new baseline** after engine lanes that move numbers: `play <match_check> nfl tools/engine-baseline/nfl.json 12 1000 8` (the other levels without the 8), then `table`, and put the tables here. The runs behind these tables are in `tools/engine-baseline/`.
- The classes are grown once and kept in the temp folder (`afm-test-league/`, `AFM_LEAGUE_STORE` another folder, `off` keeps none), in a folder named after the code that grows men: a change of player growth never reads old men. 32 classes take about six minutes on 4 cores the first time and seconds after.
