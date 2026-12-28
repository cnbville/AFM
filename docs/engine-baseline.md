# The engine's baseline

What the match engine plays like today beside real football, and how sure each number is. Read this before sizing an engine lane: a number that sits inside "one league ±" on one test league says nothing.

Measured 2026-12-28 on main b689dc5 (after PR 1710). Nothing in the engine was changed for it.

## How it was measured

- 12 test leagues a level, 1,000 games each (`match_check <level> 1000 <seed>`, seeds 1 to 12). The test league is `crates/afm-tools/src/league.rs`: 32 teams on a world's depth charts, with men from the class sim.
- At the NFL each league has 8 national classes of its own, so no two leagues share a man. At the other levels all 12 draw from the same 4 classes, which moves little there (below).
- **Sure to ±**: the 95% range of the mean. **One league ±**: how far a single league sits from the mean (one standard deviation).
- Real NFL: nflverse, regular seasons 2021-25, counted as `match_check` counts the engine (`data/real-world/scripts/nfl_baseline.py`). "Real seasons" is the lowest and the highest of the five. A row reads "like real" when the engine lies inside those five seasons, give or take what it is sure to.
- Real college: `college_game_targets.json` (one number, no seasons). Real high school: points only (`hs_scores.json`).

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
- So PR 1708's reading (about 12 passing yards of luck) was right, and neither of the two lanes before it had the true numbers. Interceptions were read as 0.80 and 0.93: they are 0.88. Yards a pass were read as 6.4: they are 6.56.
- NFL numbers from the test league written between 2026-12-22 and 2026-12-28 carry that luck. A lane's own before and after on the same seeds still holds, since both sides had the same men.

## NFL

| A team game | Engine | Sure to ± | One league ± | Real | Real seasons | Engine against real |
|---|---|---|---|---|---|---|
| Points | 22.7 | 0.41 | 0.73 | 22.5 | 21.8 to 23.0 | like real, +1% |
| Points, spread of a team's games | 10.9 | 0.21 | 0.36 | 9.9 | 9.3 to 10.3 | **off**, +10% |
| Games decided by 8 or less | 44.6% | 1.1% | 1.9% | 53.5% | 46.7% to 57.6% | **off**, -17% |
| Plays | 61.4 | 0.30 | 0.53 | 61.7 | 60.3 to 62.5 | like real, -0% |
| Drives | 11.0 | 0.07 | 0.13 | 10.8 | 10.5 to 11.1 | like real, +2% |
| Points per drive | 2.07 | 0.046 | 0.082 | 2.09 | 1.97 to 2.20 | like real, -1% |
| Pass attempts | 32.9 | 0.51 | 0.91 | 33.1 | 31.9 to 34.3 | like real, -1% |
| Completed | 61.9% | 0.4% | 0.7% | 64.9% | 64.4% to 65.5% | **off**, -5% |
| Yards a pass | 6.56 | 0.079 | 0.139 | 7.09 | 7.05 to 7.16 | **off**, -7% |
| Net pass yards | 199 | 5.1 | 8.9 | 219 | 210 to 228 | **off**, -9% |
| Yards after a catch | 4.66 | 0.071 | 0.125 | 5.19 | 5.11 to 5.30 | **off**, -10% |
| Air yards a pass | 8.71 | 0.149 | 0.263 | 7.76 | 7.68 to 7.79 | **off**, +12% |
| Passes of 20 air yards and more | 11.6% | 0.3% | 0.5% | 11.5% | 11.4% to 11.8% | like real, +0% |
| Interceptions | 0.88 | 0.038 | 0.068 | 0.76 | 0.70 to 0.81 | **off**, +16% |
| Sacks | 2.69 | 0.123 | 0.218 | 2.41 | 2.29 to 2.59 | like real, +11% |
| Sack rate | 7.3% | 0.4% | 0.6% | 6.5% | 6.0% to 6.8% | **off**, +14% |
| Scrambles | 1.15 | 0.077 | 0.135 | 1.84 | 1.67 to 2.00 | **off**, -37% |
| Carries | 25.8 | 0.25 | 0.44 | 26.1 | 25.9 to 26.5 | like real, -1% |
| Rush yards | 117 | 3.2 | 5.6 | 118 | 114 to 122 | like real, -1% |
| Yards a carry | 4.54 | 0.087 | 0.154 | 4.51 | 4.36 to 4.62 | like real, +1% |
| Runs for 0 or less | 21.9% | 0.5% | 0.9% | 18.2% | 17.7% to 18.9% | **off**, +20% |
| Runs of 1 to 3 | 36.1% | 0.4% | 0.7% | 37.1% | 36.1% to 37.7% | like real, -3% |
| Runs of 4 to 6 | 20.7% | 0.2% | 0.4% | 23.9% | 23.5% to 24.2% | **off**, -13% |
| Runs of 7 to 9 | 9.5% | 0.3% | 0.6% | 10.3% | 9.7% to 10.9% | like real, -8% |
| Runs of 10 to 19 | 9.2% | 0.2% | 0.4% | 8.2% | 7.8% to 8.5% | **off**, +12% |
| Runs of 20 to 39 | 1.8% | 0.1% | 0.1% | 1.8% | 1.6% to 2.0% | like real, +2% |
| Runs of 40 and more | 0.6% | 0.1% | 0.1% | 0.5% | 0.3% to 0.6% | **off**, +35% |
| Pass TD | 1.50 | 0.053 | 0.093 | 1.46 | 1.38 to 1.54 | like real, +3% |
| Rush TD | 0.92 | 0.024 | 0.042 | 0.91 | 0.86 to 0.94 | like real, +0% |
| Fumbles lost | 0.42 | 0.014 | 0.025 | 0.45 | 0.40 to 0.49 | like real, -6% |
| Penalties | 6.11 | 0.108 | 0.191 | 6.00 | 5.59 to 6.43 | like real, +2% |
| Penalty yards | 48 | 0.9 | 1.6 | 49 | 46 to 52 | like real, -3% |
| Third downs converted | 36.7% | 0.5% | 0.9% | 39.8% | 39.1% to 40.6% | **off**, -8% |
| Fourth down tries | 1.61 | 0.032 | 0.057 | 1.46 | 1.35 to 1.62 | like real, +11% |
| Fourth downs converted | 48.0% | 1.0% | 1.8% | 53.6% | 50.8% to 56.8% | **off**, -10% |
| Punts | 4.34 | 0.089 | 0.157 | 3.87 | 3.55 to 4.16 | **off**, +12% |
| FG attempts | 1.90 | 0.032 | 0.056 | 1.97 | 1.89 to 2.05 | like real, -3% |
| Drives start, yards to goal | 69.1 | 0.09 | 0.15 | 70.7 | 69.4 to 71.5 | **off**, -2% |
| Red zone trips | 3.01 | 0.055 | 0.098 | 3.28 | 3.20 to 3.40 | **off**, -8% |
| Red zone TD rate | 61.4% | 0.7% | 1.3% | 56.2% | 54.2% to 57.8% | **off**, +9% |

What is off, in order of what it does to a game:
- **The passing game is short.** A pass gains half a yard too little: too few are caught and a catch runs half a yard short, though passes travel almost a yard further than real ones. The deep share is right (20 air yards and more), so the extra depth is in the short and middle passes.
- **Passers don't run when they should.** Scrambles are about 60% of real, while sacks are a little high.
- **Interceptions are a sixth too many.**
- **Drives stall more.** Third and fourth downs are made less often and punts are up by half a punt a game. Points still come out right, because a red zone trip ends in a touchdown more often than real.
- **Runs are right on average and wrong in shape**: too many for nothing and too many of 10 yards and more, too few of 4 to 9.
- **Games are less close than real**: 45 in 100 end within 8 points, real 53.

## FBS

Being measured.

## High school

Being measured.

## FCS

Being measured.

## How to use it in an engine lane

- **Before and after:** play the same leagues on both builds and let `diff` read them league by league. Both builds play the same men, so a change shows long before the two means part:
  - `python3 -I tools/engine-baseline/baseline.py play <old match_check> nfl before.json`
  - `python3 -I tools/engine-baseline/baseline.py play <new match_check> nfl after.json`
  - `python3 -I tools/engine-baseline/baseline.py diff before.json after.json`
- **Against real:** use the mean of these 12 leagues, never one seed.
- **A new baseline** after engine lanes that move numbers: `play <match_check> nfl tools/engine-baseline/nfl.json 12 1000 8` (the other levels without the 8), then `table`, and put the tables here. The runs behind these tables are in `tools/engine-baseline/`.
- The classes are grown once and kept in the temp folder (`afm-test-league/`, `AFM_LEAGUE_STORE` another folder, `off` keeps none), in a folder named after the code that grows men: a change of player growth never reads old men. 32 classes take about six minutes on 4 cores the first time and seconds after.
