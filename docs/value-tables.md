# The value tables: what each player is worth in points (lane VM1)

What every input the engine reads is worth, in team points a game, for each of the 24 starting jobs at each level: high school, FCS, FBS and the NFL. The design is `docs/design/value-model.md` (step 1, "measure what wins"). The tables are in `crates/afm-engine/data/value/`. They are for debug and trial tools only: nothing in the world reads them yet (step 2), and no screen shows them (topic 8).

Measured on 2026-12-07 on engine `0356a57` (the same engine as main `1d07e8f`: only docs changed between them). Raw reads are in the project folder at `afm/value-model/vm1/`.

The numbers below are these first tables'. Since lane VM3 (2026-12-08) the tables are measured again each night the engine changes the measure's games, level by level, and land on main: `crates/afm-engine/data/value/measured.csv` says which engine each level is on now, and `docs/value-tables-log.md` lists every new measure and what moved since this report.

## 1. How it was measured

- **The games.** 3.84 million games: FBS 1,200,000, FCS 1,000,000, the NFL 1,000,000 and high school 640,000, on seed 151 (the NFL 161). They ran on 16 GitHub machines side by side, 26 to 60 minutes each (12.4 machine-hours of games in all), each machine keeping only its sums, and one job adding them (`fit_check worth-shard`, `worth-read`; the Value check workflow).
- **One team, every input moved.** Team 0 of each level's test league is the level's typical team. In every game, every input of each of its 24 watched men moves a little up or down at random: the 67 ratings, height, weight and arms, the 15 tendencies, chemistry, consistency, temperament and recovery, the 12 Dynamic Links and every flaw and tool his position can carry. Each game has a twin with every move flipped, on the same seed. What changes between the twins' scores is what the moves did.
- **Worth above whom.** A job's worth is what its typical starter adds above the next man up: the typical man past the position's watched jobs on the level's depth charts (the second quarterback, the fourth receiver, the sixth offensive lineman, the fourth corner). At the NFL it is also read above the typical man just past the 53 (the man a club signs off the street), which is the NFL's "to anyone" number (topic 1). In college and high school the two are the same man.
- **Systems.** The five offenses, two fronts and four coverage shells share one table. A system gets its own number for an input only where its games differ past their luck (lane SF11's way, agreed 2026-12-07).
- **Flaws and tools** are priced through their owner rating: what 5 points of that rating are worth at the job, times how often the flaw's or tool's own situation comes up (agreed 2026-12-07). How often comes from 4,000 more games a level, where every man carries six of his position's flaws and tools in turn and the tape tags each rep (`fit_check worth-situations`).
- **Second tests.** Every pair, room shape and spread that passed its bar was played again on new games (seed 651, the NFL 661): both moved, each alone and neither, until its reading was sharp to a fifth of its first one, or 160,000 games (3.9 million games in all). One NFL test, whose machine had no games left in its share (the safeties' spread in Ball Security), was played on its own afterwards; the workflow now gives the second tests six machines a level, each with room for four tests.

## 2. How sure the tables are

Both targets Cain set on 2026-12-07 are met at every level.

| Level | Games | A job above the next man up: worst | A rating's 10 points: worst |
| --- | --- | --- | --- |
| FBS | 1,200,000 | ±0.10 (fullback) | ±0.008 |
| FCS | 1,000,000 | ±0.10 (fullback) | ±0.009 |
| NFL | 1,000,000 | ±0.10 (fullback) | ±0.009 |
| High school | 640,000 | ±0.10 (the safeties) | ±0.010 |

The targets were ±0.1 points a game and ±0.02. "±" is how far a reading can be off by luck. The NFL's second number, above the man past the 53, is less sure (±0.06 for the guards to ±0.19 for the linebackers), because that man is further down and every gap is bigger. Getting it to ±0.1 too would take about 3.7 times the NFL games.

## 3. What each job is worth

A typical starter above the next man up, in points a game (±0.03 to ±0.10):

| Job | FBS | FCS | NFL | High school | NFL, above a man past the 53 |
| --- | --- | --- | --- | --- | --- |
| Quarterback | +3.68 | +3.18 | +3.60 | +2.71 | +9.04 (±0.18) |
| Running back | +0.85 | +0.80 | +0.79 | +0.71 | +2.23 (±0.18) |
| Fullback | +0.23 | +0.23 | +0.21 | +0.57 | +0.35 (±0.18) |
| X receiver | +0.81 | +0.58 | +0.85 | +0.40 | +2.26 (±0.18) |
| Z receiver | +0.80 | +0.72 | +0.99 | +0.49 | +2.65 (±0.18) |
| Slot receiver | +1.01 | +0.87 | +1.24 | +0.72 | +3.41 (±0.18) |
| Tight end | +0.82 | +0.73 | +0.93 | +0.73 | +2.65 (±0.18) |
| Left tackle | +0.83 | +0.77 | +0.76 | +0.62 | +1.84 (±0.10) |
| Left guard | +0.67 | +0.55 | +0.43 | +0.59 | +0.88 (±0.06) |
| Center | +0.50 | +0.54 | +0.42 | +0.55 | +0.88 (±0.06) |
| Right guard | +0.61 | +0.56 | +0.45 | +0.69 | +0.96 (±0.06) |
| Right tackle | +0.59 | +0.53 | +0.48 | +0.50 | +1.06 (±0.10) |
| Edge 1 | +0.81 | +0.69 | +0.76 | +0.72 | +1.71 (±0.13) |
| Edge 2 | +0.96 | +0.91 | +0.81 | +0.82 | +1.96 (±0.13) |
| Defensive tackle 1 | +0.54 | +0.60 | +0.27 | +0.68 | +0.56 (±0.09) |
| Defensive tackle 2 | +0.60 | +0.49 | +0.28 | +0.69 | +0.53 (±0.09) |
| Sam | +0.22 | +0.41 | +0.40 | +0.36 | +0.79 (±0.19) |
| Mike | +1.61 | +1.63 | +1.52 | +0.83 | +2.94 (±0.19) |
| Will | +2.01 | +2.01 | +1.53 | +0.94 | +2.97 (±0.19) |
| Corner 1 | +1.50 | +1.30 | +1.96 | -0.04 | +3.17 (±0.11) |
| Corner 2 | +1.51 | +1.21 | +1.82 | -0.07 | +2.95 (±0.11) |
| Nickel corner | +1.50 | +1.27 | +1.38 | -0.11 | +2.31 (±0.11) |
| Free safety | +1.03 | +0.82 | +0.82 | +0.61 | +1.54 (±0.13) |
| Strong safety | +1.18 | +1.06 | +1.22 | +0.84 | +2.20 (±0.13) |

What it says, with the why where it is known:

- **The quarterback is worth the most everywhere.** An NFL club that loses its typical starter to its own backup loses 3.6 points a game; to a man off the street, 9.0.
- **Corners and the Mike and Will come next in college and the NFL** (+1.2 to +2.0). Likely why: their best-paid skills, coverage and tackling, come into play on most snaps, the one on passes and the other on runs.
- **The fullback and the Sam are worth the least** (+0.2 to +0.4): they are off the field the most (the fullback in most personnel groups, the Sam in nickel). In high school the fullback is worth +0.57: his blocking pays there (Run Blocking 0.08 for 10 points), where elsewhere nothing of his pays past 0.03.
- **NFL defensive tackles are worth +0.27** above the next man, about half of college's. Why was not traced. The likely part: the inside line rotates at every level, sharing the snaps by how close the room's ratings are (`flow.rs`, `line_waves`), so where the men are close the next man up plays a big share anyway.
- **High school corners are worth nothing above the fourth corner.** The typical high school team's fourth corner is a bigger man (158 pounds against 146) who tackles, reads plays and plays zone better than its starters, who are better in man coverage. The engine pays a high school corner more for zone coverage (0.15 for 10 points), play recognition (0.10) and tackling than for man coverage (0.11), so the two even out. The order comes from the typical team's depth charts. Whether the world's high school staffs order their corners the same way was not checked (`GAPS.md`).

## 4. What wins at each job

What 10 points of a rating are worth at the typical starter, in points a game, for each job's four best-paid ratings (each ±0.01):

| Job | FBS | NFL |
| --- | --- | --- |
| Quarterback | Medium Accuracy 0.93, Arm Strength 0.76, Deep Accuracy 0.75, Short Accuracy 0.42 | Arm Strength 1.06, Deep Accuracy 0.96, Medium Accuracy 0.69, Decisions 0.25 |
| Running back | Speed 0.31, Lower Body 0.14, Vision 0.14, Acceleration 0.12 | Speed 0.32, Acceleration 0.17, Lower Body 0.12, Vision 0.11 |
| Fullback | nothing past 0.03 | nothing past 0.03 |
| X receiver | Route Running 0.15, Speed 0.15, Catching 0.11, Agility 0.11 | Route Running 0.21, Speed 0.15, Agility 0.13, Catching 0.13 |
| Z receiver | Speed 0.19, Catching 0.14, Acceleration 0.14, Agility 0.11 | Speed 0.28, Acceleration 0.21, Route Running 0.18, Catching 0.15 |
| Slot receiver | Speed 0.30, Acceleration 0.20, Route Running 0.17, Agility 0.14 | Speed 0.33, Route Running 0.26, Acceleration 0.25, Agility 0.21 |
| Tight end | Run Blocking 0.17, Route Running 0.13, Acceleration 0.08, Catching 0.08 | Route Running 0.17, Run Blocking 0.14, Agility 0.11, Acceleration 0.10 |
| Left tackle | Pass Blocking 0.18, Run Blocking 0.16, Hand Use 0.14, Agility 0.13 | Pass Blocking 0.19, Agility 0.14, Run Blocking 0.09, Lower Body 0.09 |
| Guards and center | Pass Blocking 0.09 to 0.18, Run Blocking 0.10 to 0.14, Agility 0.11 | Pass Blocking 0.11 to 0.18, Agility 0.11 to 0.13 |
| Edges | Finesse Rush 0.14 to 0.19, Block Shedding 0.11 to 0.16, Hand Use 0.12 | Finesse Rush 0.15 to 0.16, Block Shedding 0.09 to 0.11, Hand Use 0.09 to 0.11 |
| Defensive tackles | Block Shedding 0.13 to 0.14, Acceleration 0.11, Lower Body 0.10, Hand Use 0.10 | Acceleration 0.11 to 0.12, Finesse Rush 0.07 to 0.09, Hand Use 0.08 to 0.09 |
| Mike and Will | Tackling 0.34 to 0.37, Zone Coverage 0.22 to 0.32, Agility 0.16 to 0.18 | Zone Coverage 0.24 to 0.33, Tackling 0.18 to 0.19, Agility 0.15 to 0.16 |
| Corners | Zone Coverage 0.32 to 0.36, Man Coverage 0.24 to 0.30, Tackling 0.24 to 0.30, Speed 0.16 to 0.22 | Zone Coverage 0.31 to 0.34, Man Coverage 0.26 to 0.28, Speed 0.15 to 0.23 |
| Safeties | Tackling 0.30 to 0.39, Zone Coverage 0.23 to 0.28, Anticipation 0.15 to 0.18 | Zone Coverage 0.25 to 0.35, Tackling 0.16 to 0.24, Anticipation 0.18 to 0.19 |

FCS reads like FBS and high school like a smaller FBS (its quarterback's Medium Accuracy 0.75, Arm Strength 0.37). The full lists, with every body number, tendency, Link and trait, are in `inputs.csv`. Of each level's 2,637 inputs, 265 (high school) to 374 (FBS) pay past four times their luck.

Beyond the ratings:

- **Dynamic Links.** A back's Battering Ram pays the most at every level (+0.66 to +0.83 a game). A guard's or tackle's Anchor and Low Center pay +0.2 to +0.35 in college.
- **Chemistry.** The receivers' chemistry with the passer pays +0.25 to +0.46 for its whole range at every level.
- **Consistency.** Only the quarterback's pays: +0.12 to +0.17 a game for each point of its 20.
- **Body.** Height pays receivers and the quarterback (+0.03 to +0.07 an inch). Weight costs receivers, corners, linebackers and defensive tackles (0.04 to 0.16 points a game for 10 pounds): at the same Speed a heavier man runs a slower forty in the engine (`body::forty_weight`), and at these jobs that costs more than his mass gives.

## 5. Skills the engine pays the wrong way or not at all

These are for lane VM2, which sets each one against real football. Points a game for 10 points, ±0.01:

| What | FBS | NFL | High school | Real football |
| --- | --- | --- | --- | --- |
| A quarterback's Speed | -0.24 | -0.11 | -0.03 | a mobile passer adds points (already in `GAPS.md`) |
| A quarterback's Composure | -0.05 | -0.08 | -0.03 | a calm passer plays better under pressure |
| A back's Catching | -0.04 | -0.09 | -0.03 | a receiving back adds a target |
| A back's Route Running | -0.05 | -0.07 | -0.02 | the same |
| A corner's Press | -0.01 | 0.00 to +0.02 | 0.00 | a press corner wins at the line |
| A receiver's Release | 0.00 to +0.02 | +0.03 to +0.04 | -0.01 to +0.01 | beating press is a receiver's first job |
| An edge's Power Rush | +0.04 | +0.03 to +0.04 | +0.03 | a quarter to a third of his Finesse Rush (0.08 to 0.19) |
| A corner's Communication | +0.01 | -0.01 | 0.00 | the strip on today's Attributes tab calls it a corner's best skill |

Why each happens was not traced here (VM1 measures only). Two that look right as they are: the tendency to go for the big hit costs defenders points (more missed tackles and flags), and a passer who holds the ball costs points (more sacks).

## 6. Systems

Most inputs pay the same in every system. Of each side's about 1,300 inputs, luck alone would make about 65 differ by system. By offense 84 to 111 differ, by coverage shell 83 to 97 and by front 67 to 96, so most kinds have a few dozen real differences (FBS fronts none past luck). The jobs whose worth moves most with the system, most of them at the NFL (`men_systems.csv`, points a game against the pooled worth):

- **NFL slot receiver:** +0.58 in the spread option, +0.47 in the air raid, -0.44 in power gap and -0.34 in wide zone.
- **Corners in man pressure:** +0.41 to +0.43 at the NFL, +0.21 to +0.22 at FBS. In Cover 2 they are worth -0.25 to -0.33 at the NFL and -0.15 to -0.21 at FBS: the safeties help them over the top.
- **NFL Sam:** +0.37 in the 4-3 and -0.37 in the 3-4.
- **NFL quarterback:** +0.41 in the air raid.
- **Tight end:** +0.19 in wide zone at FBS, -0.17 in the spread option.
- **High school:** nothing moves past 0.16.

## 7. Bends

Inside the moves (a rating 20 points either way of the typical starter) most inputs pay in a straight line. Of 2,160 inputs read for a bend at each level, 10 (high school) to 24 (FBS) bend past the bar. Luck alone would put about one there per level. For ratings, here is what 10 points pay at 20 below the typical starter, at him and 20 above:

- **The NFL quarterback's Arm Strength: 1.72, 1.06, 0.40.** A strong arm stops paying as much once it is strong. His Medium Accuracy bends the same way (1.28, 0.69, 0.10), and it bends down at FBS, FCS and in high school too.
- **Deep Accuracy bends up in college and high school** (FBS 0.56, 0.75, 0.93): the deep ball pays more the better it gets. At the NFL it bends a little down (1.10, 0.96, 0.82).
- **Slot speed bends up** (FBS 0.08, 0.30, 0.52; the NFL's the same): a burner's next step pays more than a slow man's.
- **College corners' Tackling bends up** (FCS nickel -0.02, 0.24, 0.50), and so does high school linebackers' (Will -0.03, 0.22, 0.47).
- **The NFL left tackle's Pass Blocking bends down** (0.40, 0.19, -0.01): past a point his edge stops counting.

Bends are not played a second time; the tables carry each with its luck.

## 8. Pairs and rooms, and their second tests

Every pair of inputs on the same side was tested (1,737,196 a level), every room's input together with another man's (716,142 a level) and every room's spread, whether a room does better with its talent even or bunched in one man (714 a level). The bars were set so luck alone passes about one of each kind a level. What passed: 14 at FBS, 14 at FCS, 21 at the NFL and 9 in high school. Each was played again on new games (3.9 million games in all, `second.csv`): 39 of the 58 hold.

What holds, in points a game for 10 points of both, beyond what each pays alone (the reading on new games, each about ±0.01):

- **A quarterback's arm with his deep accuracy, at every level: +0.08 to +0.13.** A strong arm pays more when the deep ball lands, and the other way round.
- **His short accuracy with his medium accuracy, at every level: -0.05 to -0.06.** The two cover some of the same throws, so a passer good at both gains a little less than the two apart.
- **His consistency** (4 points of its 20) with his medium accuracy -0.07 to -0.08 and with his arm +0.05 to +0.07 (FBS, FCS, the NFL). At FBS his arm with his medium accuracy +0.035.
- **NFL passers who take chances.** The gunslinger habit with holding the ball +0.13 (4 steps of each) and with deep accuracy +0.06; with his height -0.07 (an inch). His Eye Manipulation with his Play Recognition -0.04. At FBS his Eye Manipulation with holding the ball +0.05.
- **His speed with his medium accuracy: -0.03 at FCS and -0.035 in high school.**
- **Speed with acceleration for the slot (FBS +0.025, NFL +0.045) and the Z (NFL +0.03).** A fast receiver who gets there sooner pays more than the two apart.
- **A back's catching with his route running at the NFL: -0.06.** Together they cost more than apart (section 5).
- **Tackling with lower body strength:** the nickel (FBS +0.024, FCS +0.033), the second corner at FCS (+0.032), the Will in high school (+0.034).
- **Zone coverage with anticipation:** the NFL strong safety +0.06, the FCS free safety +0.025.
- **The rush.** At the NFL a defensive tackle's and an edge's finesse rush with his weight -0.03 to -0.04 (for 10 pounds): a heavier man gains less from his moves. At FCS a defensive tackle's power rush with his finesse rush -0.03 (two ways to the same win). In high school a defensive tackle's strength with his power rush +0.04.
- **The corners, at FBS, FCS and the NFL: +0.04 to +0.065** when all three are 10 points better in man coverage, beyond what each gives alone. A secondary is as strong as its worst corner: the passer goes after him.
- **The FBS receivers: -0.03** when all three are 10 points faster. There is one ball, so three fast men gain a little less than each alone.

What doesn't hold (19):

- **Two different men's inputs that football doesn't link:** a corner's blitzing with the free safety's anchor (FBS), the Mike's finesse rush with the nickel's weight (high school). Luck.
- **Seven read exactly nothing on new games**, because one of the two is never read at that job: a lineman's bounce habit (FBS), the linebackers' leg drive (FBS), the edges' pass blocking (FCS), a defensive tackle's upfield habit (the NFL), the safeties' ball security (the NFL), a receiver's passing habit and an edge's return habit (high school). Luck on the first run.
- **Ten came back smaller and inside three times their luck:** the passer's medium with deep accuracy (FBS), his arm with short accuracy (FCS), his Eye Manipulation with holding the ball (the NFL), the first corner's tackling with lower body (FCS), the Z's speed with route running (the NFL), the NFL receivers' footwork with the back's play recognition, and the spreads of the FCS safeties' tackling, the NFL receivers' acceleration and route running and the high school defensive tackles' weight. Some may be real but smaller than the bar can see.

## 9. Flaws and tools

- **Priced: 153 to 155 of each level's 189.** Each is worth under a tenth of a point a game. The biggest: a quarterback's Pump Fake (+0.09 at FBS and +0.085 at the NFL), a tackle's or guard's Oversets (-0.05 to -0.08), a back's Slow Mesh (-0.05 to -0.07), the NFL quarterback's First Read (-0.06), the Mike's and Will's Catches Blocks (-0.05) and Shock Shed (+0.05) at FBS.
- **Checked against the games.** Each flaw and tool was also read straight from the games, beside its price. One by one, all but at most three a level sit within their luck of the price. Taken all together, the straight readings come out at about two thirds of the prices (FBS 0.73, FCS 0.60, the NFL 0.67 and high school 0.58 of them, each about ±0.12). The likely why: the price counts the 5 points on every snap his owner rating is read in the situation, where many flaws and tools work in only one part of the play. The tables carry both numbers.
- **Never tagged, so never priced: 9 flaws and tools** the engine reads but never tags on the tape: a receiver's Rounds Breaks, Tips Breaks and Sudden Stop, a blocker's Heavy Climb, a linebacker's Overruns and Wheel Loss, a corner's Opens Hips, a safety's Late Rotation and a quarterback's Hard Count. The engine reads them with `Sim::craft` or `craft_vs`, which leave no tag, where the others use `Sim::craft_at`. So they never show on your tape either (`GAPS.md`). Their straight readings are in the table.
- **Outside its rating: No Hands** on a corner or safety is tagged more often than his Catching is read, so its price counts every snap.

## 10. The files

Each file starts with a line naming the engine commit, the day and each level's games and seed. Every row has its level.

- **`inputs.csv`**: one row per job and input. `starter`, `backup` and `replacement` are the typical starter's value, the next man up's and the replacement's (at the NFL the man past the 53). `slope` is what one unit is worth in points a game at the typical starter (`unit`: a point, an inch, a pound, a step of 20, the whole range, on against off), `bend` how much that changes per unit, `worth` what the starter's value adds above the replacement. Each has its `noise`, how far it can be off by luck.
- **`men.csv`**: each job's worth above the replacement (`worth`) and above the typical next man up (`worth_above_backup`), with their depth on the depth chart.
- **`systems.csv`**: a system's own slope, only where its kind's systems differ past their luck.
- **`men_systems.csv`**: how much a job's worth moves in each system.
- **`crafts.csv`**: each flaw and tool: its owner rating and that rating's slope, how much of the typical starter carries it, how often its situation comes up against its owner rating being read (`situation_share`), the price, and the straight reading (`direct`).
- **`second.csv`**: every pair, room shape and spread that passed, its first reading, its second, its games and whether it holds.

## 11. Measuring them again

The Value check workflow (Actions, Value check, Run workflow) plays all four levels on 16 machines, then the second tests on six machines a level, in about 2¾ hours with the builds. `reuse` reads an earlier run's sums again without playing. By hand: `fit_check worth-shard`, `worth-read`, `worth-situations` (with `--features engine-reads`), `worth-second`, `worth-second-join` and `worth-tables` (`CLAUDE.md`, Commands). Lane VM3 makes it nightly.

## 12. Proposed, not confirmed

Choices made in the build, beside the three Cain agreed:

- The pooling keeps each system's number with its luck, without SF11's small-difference trim (that trim is for the fit scores).
- A bend counts only as far as the moves reached (20 rating points, 2.5 inches, a twelfth of his weight, 6 steps); past that the line goes straight on. It matters only for the man past the 53.
- The man past the 53 is built from 256 test-league clubs: each rating steps down from the last man at the position on the 53 by the step from the man above him to him, and his body is the last man's.
- A second test holds when it reads the same way as the first and is at least three times its luck. It plays until its luck is a fifth of the first reading or 160,000 games.
- A flaw's or tool's situation counts at most once a snap.
