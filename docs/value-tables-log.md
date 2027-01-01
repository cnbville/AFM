# The value tables, measured again

Each night the engine changed, the Value check workflow measures the value tables again at every level whose games changed (lane VM3, `docs/design/value-model.md`, topic 7) and lands them on main for the next app build. This page is its log, newest first: which levels were measured again, on which engine, and what moved past its noise since the last tables. The tables are in `crates/afm-engine/data/value/` (`measured.csv` says which engine each level is on); how they are read is `docs/value-tables.md`. Nothing in the world reads them yet (step 2); the player page's Attributes tab shows them (step 6), as exact numbers only under the sandbox's truth switch.

## 2027-01-01: FBS, FCS, the NFL and high school measured again

On engine `5e3d4fe` (the last tables: `20fd81b`), GitHub run 53141881273.

What changed the games or the measure since the last tables:

- `561be2a4a` Worlds whose whole past is played on Open development (#1806)
- `adb32b9ed` Screens gain like real ones again: the man with the ball waits for his blockers (#1807)
- `f7365eef8` Real speed in the open field, and screens that play out like real ones (#1768)
- `1a691ddcc` Gen 2: clubs stop drifting to three safeties, and undrafted rookies earn every place (#1797)
- `64642a057` Merge main: block roster moves while suspended
- `64cfdf9bc` Keep your plan until a suspension starts
- `bba26e3bf` First downs gain what real ones do, so FBS teams face fewer third and 10s (#1764)
- `7c0735c4a` Let build, injuries and habits decide who lasts (#1782)
- `969d96db1` Gen 2: extra work counts most in the first two college years, so more juniors go in round one (#1795)
- `14cdf1d32` Let undrafted stars emerge in standard careers (#1792)
- `d2a3de68a` Punish a skipped lift under your team rules (#1756)

What a typical starter is worth above the next man up, in points a game (\* moved past 3 of its noise):

| Job | FBS before | FBS now | FCS before | FCS now | NFL before | NFL now | HS before | HS now |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| QB1 | +4.22 | +3.90\* | +3.57 | +3.40\* | +3.80 | +3.76 | +3.10 | +3.04 |
| RB1 | +1.10 | +0.77\* | +0.88 | +0.60\* | +1.13 | +0.74\* | +1.14 | +0.89\* |
| FB | +0.31 | +0.23 | +0.40 | +0.28 | +0.28 | +0.37 | +0.62 | +0.61 |
| X | +0.97 | +0.98 | +0.71 | +0.68 | +1.09 | +1.22 | +0.69 | +0.73 |
| Z | +1.12 | +0.96 | +0.82 | +0.71 | +1.19 | +1.25 | +0.81 | +0.63 |
| SLOT | +0.99 | +0.87 | +0.87 | +0.78 | +0.90 | +1.00 | +0.74 | +0.73 |
| TE1 | +0.82 | +0.61\* | +0.70 | +0.57 | +0.70 | +0.55 | +0.99 | +0.80 |
| LT | +0.78 | +0.74 | +0.65 | +0.68 | +0.78 | +0.82 | +0.45 | +0.55 |
| LG | +0.57 | +0.67 | +0.47 | +0.58 | +0.58 | +0.71\* | +0.49 | +0.63 |
| C | +0.45 | +0.61\* | +0.42 | +0.51 | +0.44 | +0.46 | +0.52 | +0.75\* |
| RG | +0.47 | +0.66\* | +0.47 | +0.59\* | +0.46 | +0.65\* | +0.55 | +0.77\* |
| RT | +0.69 | +0.67 | +0.67 | +0.65 | +0.78 | +0.81 | +0.53 | +0.46 |
| EDGE1 | +1.10 | +0.90\* | +0.94 | +0.80 | +0.99 | +0.92 | +0.79 | +0.76 |
| EDGE2 | +1.09 | +0.94 | +0.95 | +0.90 | +0.99 | +0.89 | +0.99 | +0.87 |
| DT1 | +0.63 | +0.70 | +0.61 | +0.76 | +0.39 | +0.49 | +0.61 | +0.85\* |
| DT2 | +0.57 | +0.79\* | +0.61 | +0.82\* | +0.34 | +0.49\* | +0.62 | +0.86\* |
| SAM | +0.52 | +0.40 | +0.55 | +0.66 | +0.49 | +0.54 | +0.21 | +0.23 |
| MIKE | +2.58 | +2.57 | +2.63 | +2.63 | +2.10 | +2.02 | +0.94 | +0.91 |
| WILL | +2.43 | +2.32 | +2.20 | +2.26 | +1.69 | +1.44 | +1.00 | +0.96 |
| CB1 | +2.17 | +2.15 | +1.94 | +1.84 | +2.14 | +2.24 | -0.12 | -0.14 |
| CB2 | +2.21 | +2.09 | +1.91 | +1.95 | +2.25 | +2.30 | -0.12 | -0.01 |
| NCB | +1.73 | +1.72 | +1.72 | +1.78 | +1.50 | +1.52 | -0.11 | -0.14 |
| FS | +1.77 | +1.77 | +1.73 | +1.70 | +1.36 | +1.42 | -0.06 | -0.05 |
| SS | +1.85 | +1.83 | +1.96 | +1.81 | +1.69 | +1.64 | -0.03 | -0.02 |

20 of 96 jobs moved past 3 of their noise (luck alone would give about 0.3).

Inputs whose worth moved past 4 of their noise: 118 of 10,548 (luck alone would give about 0.7), the biggest first:

- FBS, QB1 tend:Gunslinger: 4 steps were worth +0.51 a game, now +0.02 (36.6 noises)
- FBS, QB1 tend:Hold: 4 steps were worth -0.43 a game, now -0.04 (29.0 noises)
- the NFL, QB1 PocketPresence: 10 points were worth +0.42 a game, now +0.24 (16.2 noises)
- high school, RB1 tend:Patience: 4 steps were worth -0.04 a game, now -0.19 (8.4 noises)
- the NFL, QB1 ThrowOnMove: 10 points were worth +0.69 a game, now +0.54 (15.5 noises)
- the NFL, QB1 tend:Gunslinger: 4 steps were worth +0.55 a game, now +0.69 (10.5 noises)
- FCS, RB1 tend:Patience: 4 steps were worth -0.03 a game, now -0.17 (10.0 noises)
- FCS, MIKE tend:BigHit: 4 steps were worth -0.02 a game, now -0.14 (7.5 noises)
- FCS, SS Tackling: 10 points were worth +0.50 a game, now +0.37 (9.6 noises)
- the NFL, QB1 Decisions: 10 points were worth +0.56 a game, now +0.68 (10.9 noises)
- FBS, QB1 ArmStrength: 10 points were worth +0.75 a game, now +0.63 (11.7 noises)
- FBS, RB1 tend:Patience: 4 steps were worth 0.00 a game, now -0.12 (8.8 noises)
- FCS, FS Pursuit: 10 points were worth +0.13 a game, now +0.24 (8.6 noises)
- FCS, WILL tend:Downhill: 4 steps were worth +0.06 a game, now +0.17 (6.4 noises)
- high school, RG RunBlocking: 10 points were worth +0.18 a game, now +0.28 (7.5 noises)
- the NFL, QB1 ArmStrength: 10 points were worth +0.68 a game, now +0.78 (9.3 noises)
- FCS, DT2 BlockShedding: 10 points were worth +0.16 a game, now +0.26 (7.8 noises)
- FBS, QB1 DeepAccuracy: 10 points were worth +0.50 a game, now +0.40 (10.0 noises)
- FCS, FS Tackling: 10 points were worth +0.53 a game, now +0.44 (7.6 noises)
- FCS, QB1 PocketPresence: 10 points were worth +0.68 a game, now +0.58 (9.5 noises)
- FCS, MIKE tend:Downhill: 4 steps were worth +0.12 a game, now +0.21 (5.5 noises)
- the NFL, QB1 tend:Hold: 4 steps were worth -0.50 a game, now -0.59 (7.1 noises)
- FBS, QB1 ThrowOnMove: 10 points were worth +0.70 a game, now +0.60 (9.2 noises)
- FBS, QB1 Consistency: 4 steps were worth +0.34 a game, now +0.25 (6.9 noises)
- FBS, WILL Tackling: 10 points were worth +0.37 a game, now +0.28 (8.2 noises)
- high school, C RunBlocking: 10 points were worth +0.16 a game, now +0.25 (6.5 noises)
- the NFL, QB1 Arm: an inch was worth +0.06 a game, now -0.03 (4.2 noises)
- FBS, TE1 RunBlocking: 10 points were worth +0.19 a game, now +0.10 (8.2 noises)
- the NFL, SS Tackling: 10 points were worth +0.30 a game, now +0.22 (7.4 noises)
- FBS, Z RouteRunning: 10 points were worth +0.36 a game, now +0.28 (7.8 noises)
- and 88 more

Pairs and rooms that hold on new games: 94 (before 113).
- now holds: FBS, FS Weight with FS tend:Contact
- now holds: FBS, QB1 ArmStrength with QB1 MediumAccuracy
- now holds: FBS, QB1 ArmStrength with QB1 PocketPresence
- now holds: FBS, QB1 ArmStrength with QB1 ShortAccuracy
- now holds: FBS, QB1 PocketPresence with QB1 tend:Contact
- now holds: FBS, X RouteRunning with X Arm
- now holds: FBS, the receivers' RouteRunning for QB1 Decisions
- now holds: FCS, CB1 ManCoverage with CB2 ManCoverage
- now holds: FCS, CB2 ZoneCoverage with CB2 Anticipation
- now holds: FCS, QB1 ArmStrength with QB1 ShortAccuracy
- now holds: FCS, Z RouteRunning with Z Height
- now holds: high school, QB1 Speed with QB1 Elusiveness
- now holds: high school, RG RunBlocking with RG HandUse
- now holds: high school, RG RunBlocking with RG LowerBody
- now holds: the NFL, CB1 ManCoverage with CB2 ManCoverage
- now holds: the NFL, QB1 Composure with QB1 tend:Scramble
- now holds: the NFL, QB1 PlayRecognition with QB1 Decisions
- now holds: the NFL, QB1 PocketPresence with QB1 Composure
- now holds: the NFL, QB1 PocketPresence with QB1 tend:Scramble
- now holds: the NFL, QB1 tend:Gunslinger with SLOT RouteRunning
- now holds: the NFL, TE1 Speed with TE1 RouteRunning
- now holds: the NFL, X Acceleration with X RouteRunning
- now holds: the NFL, X RouteRunning with X Release
- now holds: the NFL, Z Speed with Z Acceleration
- now holds: the NFL, the receivers' Speed for QB1 DeepAccuracy
- no longer holds: FBS, FS ZoneCoverage with FS Anticipation
- no longer holds: FBS, QB1 ArmStrength with QB1 Consistency
- no longer holds: FBS, QB1 ArmStrength with QB1 tend:Gunslinger
- no longer holds: FBS, QB1 DeepAccuracy with QB1 tend:Gunslinger
- no longer holds: FBS, QB1 PlayRecognition with QB1 Decisions
- no longer holds: FBS, QB1 PocketPresence with QB1 Weight
- no longer holds: FBS, QB1 PocketPresence with QB1 tend:Gunslinger
- no longer holds: FBS, QB1 PocketPresence with QB1 tend:Hold
- no longer holds: FBS, SLOT RouteRunning with SLOT Height
- no longer holds: FBS, SS Weight with SS tend:Contact
- no longer holds: FBS, X RouteRunning with SLOT RouteRunning
- no longer holds: FBS, X RouteRunning with X Release
- no longer holds: FBS, Z Acceleration with Z RouteRunning
- no longer holds: FBS, Z RouteRunning with SLOT RouteRunning
- no longer holds: FBS, Z Speed with Z RouteRunning
- no longer holds: FBS, the edges' spread in tend:Upfield
- no longer holds: FBS, the line's spread in RunBlocking
- no longer holds: FBS, the receivers' RouteRunning for QB1 DeepAccuracy
- no longer holds: FBS, the receivers' RouteRunning for QB1 ThrowOnMove
- no longer holds: FBS, the receivers' RouteRunning for TE1 RouteRunning
- no longer holds: FCS, FS ZoneCoverage with FS Anticipation
- no longer holds: FCS, QB1 ArmStrength with SLOT RouteRunning
- no longer holds: FCS, QB1 DeepAccuracy with QB1 tend:Gunslinger
- no longer holds: FCS, QB1 PocketPresence with QB1 tend:Contact
- no longer holds: FCS, QB1 PocketPresence with QB1 tend:Hold
- no longer holds: FCS, SLOT RouteRunning with SLOT Arm
- no longer holds: FCS, X RouteRunning with SLOT RouteRunning
- no longer holds: FCS, Z Speed with Z RouteRunning
- no longer holds: FCS, the linebackers' spread in Communication
- no longer holds: FCS, the receivers' RouteRunning for QB1 ThrowOnMove
- no longer holds: FCS, the receivers' RouteRunning for QB1 tend:Gunslinger
- no longer holds: high school, QB1 ArmStrength with QB1 PocketPresence
- no longer holds: high school, QB1 PocketPresence with QB1 tend:Hold
- no longer holds: high school, RT RunBlocking with RT LowerBody
- no longer holds: high school, X Catching with X RouteRunning
- no longer holds: high school, the edges' spread in tend:Upfield
- no longer holds: the NFL, CB1 ZoneCoverage with CB1 Anticipation
- no longer holds: the NFL, SLOT Catching with SLOT Height
- no longer holds: the NFL, X RouteRunning with SLOT RouteRunning
- no longer holds: the NFL, X RouteRunning with X Height
- no longer holds: the NFL, Z Acceleration with Z RouteRunning
- no longer holds: the NFL, Z BallTracking with Z RouteRunning
- no longer holds: the NFL, Z RouteRunning with Z Release
- no longer holds: the NFL, the receivers' RouteRunning for TE1 RouteRunning

Flaws and tools whose price moved past 4 of its noise: 102 of 609.
- FCS, DT2 ChestBlocker: -0.04 a game, now -0.07
- the NFL, RB1 Upright: -0.05 a game, now -0.02
- FCS, WILL ShockShed: +0.05 a game, now +0.08
- FCS, WILL CatchesBlocks: -0.05 a game, now -0.08
- FCS, DT1 ChestBlocker: -0.04 a game, now -0.06
- high school, DT2 ChestBlocker: -0.03 a game, now -0.06
- high school, RG OverToes: -0.04 a game, now -0.06
- FBS, TE1 OverToes: -0.05 a game, now -0.03
- FBS, DT2 ChestBlocker: -0.03 a game, now -0.05
- high school, DT1 ChestBlocker: -0.03 a game, now -0.06
- FBS, RB1 Upright: -0.04 a game, now -0.02
- the NFL, QB1 FirstRead: -0.12 a game, now -0.14
- high school, C OverToes: -0.03 a game, now -0.05
- FCS, RB1 Upright: -0.03 a game, now -0.02
- the NFL, QB1 EyesDown: -0.04 a game, now -0.02

Every job and rating is as sure as agreed.

## 2026-12-31: FBS, FCS, the NFL and high school measured again

On engine `20fd81b` (the last tables: `fd9ef43`), GitHub run 52965272072.

What changed the games or the measure since the last tables:

- `449ed368f` Ten coach attributes for everyone, and the Headhunter (#1760)
- `6f5183374` Make high school summer school count (#1783)
- `4eb5e013e` Teams weigh how a man works when they pick who stays (#1793)
- `68f7be393` Summer classes take hours from a man's own football (#1790)
- `fe9ca3a94` College throws near the goal go over the goal line, so they are caught as often as real (#1786)
- `7b3321590` Take a captaincy away for misconduct (#1784)
- `abcab25d1` NFL clubs draft each position like real ones (#1773)
- `482bb88c7` College staffs in standard careers switch positions like real ones (#1788)
- `ff38d6857` High school teams run as often as real ones, so passers are sacked as often as real (#1766)
- `6e804852c` Build the save reader once: the engine's test build in half the time (#1785)
- `86a038965` Film room: every position reads beside its own men (#1770)
- `b36bab93b` Make a player's yes to special teams, playing hurt and camp count (#1762)
- `87931a619` Ship the tables skill limits are read from instead of fitting them at every start (#1769)
- `f5373f612` Summer classes: every college man decides for himself (#1767)
- `5c01049e7` High schoolers' skipped classes count (#1758)
- `e4f349ada` Gen 2: clubs give high picks time; linemen, corners and tight ends age earlier (#1744)
- `2c01c164f` Red zones: everybody plays the field that is left (#1746)
- `efa03b9b3` Make agreed summer school earn credits (#1748)
- `862210b58` College staffs weigh who is ahead of a player before they move him (#1740)
- `128f256d5` Pocket Presence pays a quarterback's team (#1742)

What a typical starter is worth above the next man up, in points a game (\* moved past 3 of its noise):

| Job | FBS before | FBS now | FCS before | FCS now | NFL before | NFL now | HS before | HS now |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| QB1 | +3.92 | +4.22\* | +3.09 | +3.57\* | +3.40 | +3.80\* | +2.94 | +3.10 |
| RB1 | +1.10 | +1.10 | +0.92 | +0.88 | +1.15 | +1.13 | +1.14 | +1.14 |
| FB | +0.36 | +0.31 | +0.27 | +0.40 | +0.35 | +0.28 | +0.58 | +0.62 |
| X | +1.02 | +0.97 | +0.66 | +0.71 | +1.12 | +1.09 | +0.82 | +0.69 |
| Z | +1.15 | +1.12 | +0.78 | +0.82 | +1.22 | +1.19 | +1.01 | +0.81 |
| SLOT | +0.96 | +0.99 | +0.77 | +0.87 | +1.02 | +0.90 | +0.78 | +0.74 |
| TE1 | +0.66 | +0.82 | +0.66 | +0.70 | +0.66 | +0.70 | +0.89 | +0.99 |
| LT | +0.76 | +0.78 | +0.65 | +0.65 | +0.84 | +0.78 | +0.50 | +0.45 |
| LG | +0.55 | +0.57 | +0.52 | +0.47 | +0.62 | +0.58 | +0.50 | +0.49 |
| C | +0.49 | +0.45 | +0.45 | +0.42 | +0.45 | +0.44 | +0.52 | +0.52 |
| RG | +0.53 | +0.47 | +0.45 | +0.47 | +0.56 | +0.46 | +0.56 | +0.55 |
| RT | +0.74 | +0.69 | +0.70 | +0.67 | +0.84 | +0.78 | +0.52 | +0.53 |
| EDGE1 | +1.09 | +1.10 | +1.02 | +0.94 | +1.02 | +0.99 | +0.74 | +0.79 |
| EDGE2 | +1.14 | +1.09 | +0.96 | +0.95 | +1.03 | +0.99 | +1.00 | +0.99 |
| DT1 | +0.54 | +0.63 | +0.60 | +0.61 | +0.37 | +0.39 | +0.65 | +0.61 |
| DT2 | +0.55 | +0.57 | +0.59 | +0.61 | +0.37 | +0.34 | +0.64 | +0.62 |
| SAM | +0.55 | +0.52 | +0.59 | +0.55 | +0.55 | +0.49 | +0.27 | +0.21 |
| MIKE | +2.57 | +2.58 | +2.66 | +2.63 | +2.13 | +2.10 | +0.88 | +0.94 |
| WILL | +2.35 | +2.43 | +2.38 | +2.20 | +1.77 | +1.69 | +0.94 | +1.00 |
| CB1 | +2.35 | +2.17 | +1.93 | +1.94 | +2.40 | +2.14\* | -0.07 | -0.12 |
| CB2 | +2.22 | +2.21 | +2.05 | +1.91 | +2.36 | +2.25 | -0.18 | -0.12 |
| NCB | +1.86 | +1.73 | +1.64 | +1.72 | +1.47 | +1.50 | -0.14 | -0.11 |
| FS | +1.70 | +1.77 | +1.64 | +1.73 | +1.44 | +1.36 | +0.01 | -0.06 |
| SS | +1.81 | +1.85 | +1.94 | +1.96 | +1.66 | +1.69 | -0.11 | -0.03 |

4 of 96 jobs moved past 3 of their noise (luck alone would give about 0.3).

Inputs whose worth moved past 4 of their noise: 23 of 10,548 (luck alone would give about 0.7), the biggest first:

- the NFL, QB1 PocketPresence: 10 points were worth -0.42 a game, now +0.42 (76.7 noises)
- FCS, QB1 PocketPresence: 10 points were worth -0.12 a game, now +0.68 (77.2 noises)
- FBS, QB1 PocketPresence: 10 points were worth -0.18 a game, now +0.56 (72.8 noises)
- high school, QB1 PocketPresence: 10 points were worth -0.13 a game, now +0.44 (40.9 noises)
- FCS, CB1 ManCoverage: 10 points were worth +0.52 a game, now +0.45 (5.9 noises)
- high school, QB1 ArmStrength: 10 points were worth +0.73 a game, now +0.67 (4.5 noises)
- the NFL, CB1 ManCoverage: 10 points were worth +0.52 a game, now +0.46 (5.2 noises)
- FCS, CB2 ManCoverage: 10 points were worth +0.52 a game, now +0.46 (4.8 noises)
- the NFL, CB2 ManCoverage: 10 points were worth +0.50 a game, now +0.44 (5.0 noises)
- the NFL, LT PassBlocking: 10 points were worth +0.29 a game, now +0.24 (5.0 noises)
- the NFL, QB1 ThrowOnMove: 10 points were worth +0.75 a game, now +0.69 (5.7 noises)
- FBS, QB1 Speed: 10 points were worth +0.28 a game, now +0.23 (5.4 noises)
- FCS, QB1 ThrowOnMove: 10 points were worth +0.58 a game, now +0.63 (5.3 noises)
- the NFL, QB1 Speed: 10 points were worth +0.28 a game, now +0.22 (5.4 noises)
- FCS, QB1 Speed: 10 points were worth +0.26 a game, now +0.21 (5.2 noises)
- high school, CB1 ManCoverage: 10 points were worth +0.19 a game, now +0.14 (4.7 noises)
- high school, CB2 ManCoverage: 10 points were worth +0.18 a game, now +0.14 (4.7 noises)
- FBS, CB1 ManCoverage: 10 points were worth +0.52 a game, now +0.47 (4.2 noises)
- high school, CB2 ZoneCoverage: 10 points were worth +0.17 a game, now +0.12 (4.6 noises)
- FCS, LT PassBlocking: 10 points were worth +0.21 a game, now +0.17 (4.1 noises)
- the NFL, QB1 Elusiveness: 10 points were worth +0.07 a game, now +0.11 (4.2 noises)
- high school, SS ManCoverage: 10 points were worth +0.09 a game, now +0.05 (4.1 noises)
- the NFL, LT ContestedCatch: 10 points were worth -0.01 a game, now +0.03 (4.0 noises)

Pairs and rooms that hold on new games: 113 (before 111).
- now holds: FBS, QB1 Agility with QB1 PocketPresence
- now holds: FBS, QB1 ArmStrength with QB1 Consistency
- now holds: FBS, QB1 MediumAccuracy with QB1 PocketPresence
- now holds: FBS, QB1 PocketPresence with QB1 Elusiveness
- now holds: FBS, QB1 PocketPresence with QB1 Weight
- now holds: FBS, SLOT RouteRunning with SLOT Height
- now holds: FBS, SS Weight with SS tend:Contact
- now holds: FBS, X RouteRunning with X Release
- now holds: FBS, Z Acceleration with Z RouteRunning
- now holds: FBS, the corners' spread in ManCoverage
- now holds: FBS, the edges' spread in tend:Upfield
- now holds: FBS, the line's spread in RunBlocking
- now holds: FBS, the receivers' RouteRunning for QB1 ThrowOnMove
- now holds: FBS, the receivers' RouteRunning for TE1 RouteRunning
- now holds: FCS, QB1 ArmStrength with QB1 Consistency
- now holds: FCS, QB1 DeepAccuracy with QB1 tend:Gunslinger
- now holds: FCS, QB1 MediumAccuracy with QB1 PocketPresence
- now holds: FCS, QB1 PlayRecognition with QB1 Decisions
- now holds: FCS, SLOT RouteRunning with SLOT Arm
- now holds: FCS, X RouteRunning with SLOT RouteRunning
- now holds: FCS, the edges' spread in tend:Upfield
- now holds: FCS, the line's PassBlocking for QB1 ArmStrength
- now holds: FCS, the linebackers' spread in Communication
- now holds: FCS, the receivers' RouteRunning for QB1 tend:Gunslinger
- now holds: FCS, the receivers' spread in RouteRunning
- now holds: high school, LG RunBlocking with LG LowerBody
- now holds: high school, QB1 PocketPresence with QB1 Decisions
- now holds: high school, QB1 PocketPresence with QB1 tend:Hold
- now holds: high school, RT RunBlocking with RT LowerBody
- now holds: high school, the edges' spread in tend:Upfield
- now holds: the NFL, CB1 ZoneCoverage with CB1 Anticipation
- now holds: the NFL, QB1 Agility with QB1 PocketPresence
- now holds: the NFL, QB1 PocketPresence with QB1 Elusiveness
- now holds: the NFL, QB1 PocketPresence with QB1 Weight
- now holds: the NFL, SLOT Catching with SLOT Height
- now holds: the NFL, X RouteRunning with SLOT RouteRunning
- now holds: the NFL, X RouteRunning with X Height
- now holds: the NFL, X RouteRunning with Z RouteRunning
- now holds: the NFL, Z Acceleration with Z RouteRunning
- now holds: the NFL, Z BallTracking with Z RouteRunning
- now holds: the NFL, Z RouteRunning with Z Release
- now holds: the NFL, the receivers' RouteRunning for TE1 RouteRunning
- no longer holds: FBS, CB1 ManCoverage with CB2 ManCoverage
- no longer holds: FBS, FS Weight with FS tend:Contact
- no longer holds: FBS, QB1 ArmStrength with QB1 MediumAccuracy
- no longer holds: FBS, QB1 ArmStrength with QB1 PocketPresence
- no longer holds: FBS, QB1 PocketPresence with QB1 Composure
- no longer holds: FBS, QB1 PocketPresence with QB1 tend:Contact
- no longer holds: FBS, QB1 PocketPresence with QB1 tend:Scramble
- no longer holds: FBS, QB1 Speed with QB1 PocketPresence
- no longer holds: FBS, QB1 ThrowOnMove with QB1 tend:Scramble
- no longer holds: FBS, QB1 tend:Contact with QB1 tend:Scramble
- no longer holds: FBS, SLOT RouteRunning with SLOT Release
- no longer holds: FBS, X Catching with Z RouteRunning
- no longer holds: FBS, X RouteRunning with Z RouteRunning
- no longer holds: FBS, Z RouteRunning with Z Arm
- no longer holds: FBS, Z RouteRunning with Z Release
- no longer holds: FBS, the receivers' RouteRunning for QB1 Decisions
- no longer holds: FBS, the receivers' RouteRunning for QB1 tend:Gunslinger
- no longer holds: FCS, CB1 ManCoverage with CB2 ManCoverage
- no longer holds: FCS, FS Weight with FS tend:Contact
- no longer holds: FCS, QB1 ArmStrength with QB1 ShortAccuracy
- no longer holds: FCS, QB1 PocketPresence with QB1 tend:Scramble
- no longer holds: FCS, QB1 Speed with QB1 PocketPresence
- no longer holds: FCS, SLOT RouteRunning with SLOT Height
- no longer holds: FCS, X Speed with X RouteRunning
- no longer holds: FCS, Z RouteRunning with SLOT RouteRunning
- no longer holds: FCS, Z RouteRunning with Z Height
- no longer holds: FCS, Z RouteRunning with Z Release
- no longer holds: FCS, the receivers' RouteRunning for QB1 PocketPresence
- no longer holds: high school, RG RunBlocking with RG HandUse
- no longer holds: the NFL, CB1 ManCoverage with CB2 ManCoverage
- no longer holds: the NFL, QB1 PlayRecognition with QB1 Decisions
- no longer holds: the NFL, QB1 PocketPresence with QB1 Composure
- no longer holds: the NFL, QB1 PocketPresence with QB1 tend:Scramble
- no longer holds: the NFL, QB1 Speed with QB1 tend:Contact
- no longer holds: the NFL, QB1 ThrowOnMove with QB1 Decisions
- no longer holds: the NFL, QB1 tend:Contact with QB1 tend:Gunslinger
- no longer holds: the NFL, QB1 tend:Gunslinger with SLOT RouteRunning
- no longer holds: the NFL, QB1 tend:Gunslinger with Z RouteRunning
- no longer holds: the NFL, X Acceleration with X RouteRunning
- no longer holds: the NFL, the receivers' Speed for QB1 DeepAccuracy

Flaws and tools whose price moved past 4 of its noise: 13 of 610.
- FCS, QB1 EyesDown: +0.01 a game, now -0.08
- the NFL, QB1 EyesDown: +0.04 a game, now -0.04
- FBS, QB1 EyesDown: +0.02 a game, now -0.06
- high school, QB1 EyesDown: +0.01 a game, now -0.03
- the NFL, LT Oversets: -0.11 a game, now -0.09
- FCS, LT Oversets: -0.08 a game, now -0.06
- FBS, QB1 FirstRead: -0.10 a game, now -0.09
- high school, EDGE2 ChestBlocker: -0.04 a game, now -0.05
- high school, QB1 FirstRead: -0.02 a game, now -0.01
- FCS, QB1 FirstRead: -0.08 a game, now -0.07
- the NFL, CB2 Peeks: 0.00 a game, now 0.00
- high school, MIKE NoDepth: 0.00 a game, now 0.00
- the NFL, CB1 Bait: 0.00 a game, now 0.00

Every job and rating is as sure as agreed.

## 2026-12-30: FBS, FCS, the NFL and high school measured again

On engine `fd9ef43` (the last tables: `ce074fa`), GitHub run 52745807588.

What changed the games or the measure since the last tables:

- `fd9ef4348` College teams convert third downs more like real ones (#1737)
- `b8f2d62e3` Clubs keep and trust the good quarterback they have (#1736)
- `a5a200d56` Open development: who a junior is decides whether he leaves early (#1734)
- `6e7a3c66e` Let college coaches switch positions more in Open development (#1733)
- `08b082392` College offenses play at college pace (#1735)
- `494fa0ce2` A player's word on class, a tutor and study hall is kept (#1732)
- `98d38b63c` The NFL's pass rush gets there when a real one does (#1731)
- `284400990` NFL veterans play as long as real ones at edge, and learn early at most positions (#1729)
- `a2555543a` Passes are completed as often as real ones (#1728)

What a typical starter is worth above the next man up, in points a game (\* moved past 3 of its noise):

| Job | FBS before | FBS now | FCS before | FCS now | NFL before | NFL now | HS before | HS now |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| QB1 | +3.15 | +3.92\* | +2.58 | +3.09\* | +3.00 | +3.40\* | +2.47 | +2.94\* |
| RB1 | +1.27 | +1.10\* | +0.98 | +0.92 | +1.24 | +1.15 | +1.15 | +1.14 |
| FB | +0.27 | +0.36 | +0.34 | +0.27 | +0.26 | +0.35 | +0.63 | +0.58 |
| X | +0.99 | +1.02 | +0.79 | +0.66 | +1.19 | +1.12 | +0.77 | +0.82 |
| Z | +1.17 | +1.15 | +0.87 | +0.78 | +1.26 | +1.22 | +0.93 | +1.01 |
| SLOT | +1.05 | +0.96 | +0.88 | +0.77 | +0.96 | +1.02 | +0.82 | +0.78 |
| TE1 | +0.92 | +0.66\* | +0.74 | +0.66 | +0.87 | +0.66\* | +1.14 | +0.89 |
| LT | +0.83 | +0.76 | +0.72 | +0.65 | +1.00 | +0.84\* | +0.49 | +0.50 |
| LG | +0.60 | +0.55 | +0.52 | +0.52 | +0.75 | +0.62\* | +0.44 | +0.50 |
| C | +0.46 | +0.49 | +0.37 | +0.45 | +0.44 | +0.45 | +0.57 | +0.52 |
| RG | +0.60 | +0.53 | +0.51 | +0.45 | +0.61 | +0.56 | +0.53 | +0.56 |
| RT | +0.77 | +0.74 | +0.73 | +0.70 | +0.95 | +0.84 | +0.57 | +0.52 |
| EDGE1 | +1.09 | +1.09 | +1.09 | +1.02 | +1.25 | +1.02\* | +0.95 | +0.74\* |
| EDGE2 | +1.12 | +1.14 | +1.00 | +0.96 | +1.02 | +1.03 | +1.09 | +1.00 |
| DT1 | +0.52 | +0.54 | +0.46 | +0.60 | +0.25 | +0.37 | +0.63 | +0.65 |
| DT2 | +0.53 | +0.55 | +0.49 | +0.59 | +0.33 | +0.37 | +0.58 | +0.64 |
| SAM | +0.61 | +0.55 | +0.49 | +0.59 | +0.56 | +0.55 | +0.24 | +0.27 |
| MIKE | +2.42 | +2.57 | +2.41 | +2.66 | +1.97 | +2.13 | +0.96 | +0.88 |
| WILL | +2.40 | +2.35 | +2.19 | +2.38 | +1.75 | +1.77 | +1.05 | +0.94 |
| CB1 | +2.13 | +2.35 | +1.88 | +1.93 | +2.22 | +2.40 | -0.05 | -0.07 |
| CB2 | +2.14 | +2.22 | +1.82 | +2.05 | +2.40 | +2.36 | -0.07 | -0.18 |
| NCB | +1.72 | +1.86 | +1.66 | +1.64 | +1.73 | +1.47 | -0.16 | -0.14 |
| FS | +1.67 | +1.70 | +1.78 | +1.64 | +1.60 | +1.44 | -0.08 | +0.01 |
| SS | +1.83 | +1.81 | +1.91 | +1.94 | +1.60 | +1.66 | -0.11 | -0.11 |

11 of 96 jobs moved past 3 of their noise (luck alone would give about 0.3).

Inputs whose worth moved past 4 of their noise: 115 of 10,548 (luck alone would give about 0.7), the biggest first:

- the NFL, QB1 ThrowOnMove: 10 points were worth +0.07 a game, now +0.75 (66.4 noises)
- FBS, QB1 ThrowOnMove: 10 points were worth +0.09 a game, now +0.68 (57.7 noises)
- FCS, QB1 ThrowOnMove: 10 points were worth +0.08 a game, now +0.58 (48.3 noises)
- high school, QB1 ThrowOnMove: 10 points were worth +0.05 a game, now +0.45 (28.4 noises)
- the NFL, LG link:BigMover: on against off was worth +0.37 a game, now +0.05 (6.0 noises)
- the NFL, QB1 tend:Contact: 4 steps were worth +0.07 a game, now +0.25 (13.4 noises)
- FBS, QB1 ArmStrength: 10 points were worth +0.89 a game, now +0.71 (17.0 noises)
- the NFL, QB1 Speed: 10 points were worth +0.11 a game, now +0.28 (16.8 noises)
- FCS, QB1 ArmStrength: 10 points were worth +0.86 a game, now +0.69 (16.2 noises)
- FBS, QB1 Decisions: 10 points were worth +0.38 a game, now +0.54 (15.7 noises)
- FBS, QB1 tend:Hold: 4 steps were worth -0.25 a game, now -0.41 (11.6 noises)
- the NFL, EDGE2 tend:Upfield: 4 steps were worth +0.02 a game, now +0.18 (10.3 noises)
- FBS, QB1 tend:Contact: 4 steps were worth +0.06 a game, now +0.21 (10.8 noises)
- FCS, QB1 tend:Hold: 4 steps were worth -0.26 a game, now -0.40 (10.3 noises)
- the NFL, QB1 ArmStrength: 10 points were worth +0.79 a game, now +0.65 (12.5 noises)
- high school, QB1 tend:Contact: 4 steps were worth +0.09 a game, now +0.23 (7.4 noises)
- the NFL, QB1 FootballIq: 10 points were worth +0.19 a game, now +0.05 (11.9 noises)
- high school, QB1 ArmStrength: 10 points were worth +0.87 a game, now +0.73 (9.5 noises)
- the NFL, QB1 PocketPresence: 10 points were worth -0.29 a game, now -0.42 (11.9 noises)
- FCS, QB1 Decisions: 10 points were worth +0.31 a game, now +0.45 (13.0 noises)
- the NFL, LG PassBlocking: 10 points were worth +0.39 a game, now +0.26 (12.9 noises)
- the NFL, LG HandUse: 10 points were worth +0.24 a game, now +0.11 (12.3 noises)
- the NFL, EDGE1 FinesseRush: 10 points were worth +0.34 a game, now +0.22 (10.1 noises)
- high school, QB1 tend:Scramble: 4 steps were worth +0.17 a game, now +0.05 (6.2 noises)
- FCS, QB1 Anticipation: 10 points were worth +0.06 a game, now +0.17 (10.9 noises)
- the NFL, QB1 tend:Gunslinger: 4 steps were worth +0.63 a game, now +0.52 (8.2 noises)
- the NFL, QB1 Weight: 10 pounds were worth -0.04 a game, now -0.15 (9.8 noises)
- the NFL, QB1 PlayRecognition: 10 points were worth +0.04 a game, now -0.07 (9.8 noises)
- the NFL, QB1 DeepAccuracy: 10 points were worth +0.59 a game, now +0.48 (9.8 noises)
- FCS, QB1 tend:Scramble: 4 steps were worth +0.22 a game, now +0.11 (7.6 noises)
- and 85 more

Pairs and rooms that hold on new games: 111 (before 60).
- now holds: FBS, CB1 ManCoverage with CB2 ManCoverage
- now holds: FBS, QB1 ArmStrength with QB1 MediumAccuracy
- now holds: FBS, QB1 ArmStrength with QB1 PocketPresence
- now holds: FBS, QB1 ArmStrength with QB1 ThrowOnMove
- now holds: FBS, QB1 DeepAccuracy with QB1 Decisions
- now holds: FBS, QB1 DeepAccuracy with QB1 tend:Gunslinger
- now holds: FBS, QB1 PocketPresence with QB1 Composure
- now holds: FBS, QB1 PocketPresence with QB1 tend:Contact
- now holds: FBS, QB1 PocketPresence with QB1 tend:Gunslinger
- now holds: FBS, QB1 PocketPresence with QB1 tend:Hold
- now holds: FBS, QB1 PocketPresence with QB1 tend:Scramble
- now holds: FBS, QB1 Speed with QB1 PocketPresence
- now holds: FBS, QB1 ThrowOnMove with QB1 PocketPresence
- now holds: FBS, QB1 ThrowOnMove with QB1 tend:Scramble
- now holds: FBS, QB1 tend:Contact with QB1 tend:Scramble
- now holds: FBS, SLOT RouteRunning with SLOT Release
- now holds: FBS, X Catching with Z RouteRunning
- now holds: FBS, X RouteRunning with Z RouteRunning
- now holds: FBS, Z RouteRunning with SLOT RouteRunning
- now holds: FBS, Z RouteRunning with Z Arm
- now holds: FBS, Z RouteRunning with Z Release
- now holds: FBS, the receivers' RouteRunning for QB1 Decisions
- now holds: FBS, the receivers' RouteRunning for QB1 DeepAccuracy
- now holds: FCS, CB1 ManCoverage with CB2 ManCoverage
- now holds: FCS, FS Weight with FS tend:Contact
- now holds: FCS, FS ZoneCoverage with FS Anticipation
- now holds: FCS, QB1 ArmStrength with QB1 PocketPresence
- now holds: FCS, QB1 ArmStrength with QB1 ShortAccuracy
- now holds: FCS, QB1 ArmStrength with QB1 ThrowOnMove
- now holds: FCS, QB1 ArmStrength with QB1 tend:Gunslinger
- now holds: FCS, QB1 ArmStrength with QB1 tend:Hold
- now holds: FCS, QB1 PocketPresence with QB1 tend:Contact
- now holds: FCS, QB1 PocketPresence with QB1 tend:Gunslinger
- now holds: FCS, QB1 PocketPresence with QB1 tend:Hold
- now holds: FCS, QB1 PocketPresence with QB1 tend:Scramble
- now holds: FCS, QB1 Speed with QB1 PocketPresence
- now holds: FCS, QB1 ThrowOnMove with QB1 PocketPresence
- now holds: FCS, SLOT RouteRunning with SLOT Height
- now holds: FCS, Z RouteRunning with SLOT RouteRunning
- now holds: FCS, Z RouteRunning with Z Height
- now holds: FCS, Z RouteRunning with Z Release
- now holds: FCS, the corners' spread in ManCoverage
- now holds: FCS, the receivers' RouteRunning for QB1 PocketPresence
- now holds: FCS, the receivers' RouteRunning for QB1 ThrowOnMove
- now holds: high school, QB1 ArmStrength with QB1 PocketPresence
- now holds: high school, QB1 ThrowOnMove with QB1 PocketPresence
- now holds: high school, RG RunBlocking with RG HandUse
- now holds: high school, X Catching with X RouteRunning
- now holds: the NFL, CB1 ManCoverage with CB2 ManCoverage
- now holds: the NFL, QB1 ArmStrength with QB1 PocketPresence
- now holds: the NFL, QB1 DeepAccuracy with QB1 tend:Gunslinger
- now holds: the NFL, QB1 PocketPresence with QB1 Composure
- now holds: the NFL, QB1 PocketPresence with QB1 tend:Contact
- now holds: the NFL, QB1 PocketPresence with QB1 tend:Gunslinger
- now holds: the NFL, QB1 PocketPresence with QB1 tend:Hold
- now holds: the NFL, QB1 PocketPresence with QB1 tend:Scramble
- now holds: the NFL, QB1 Speed with QB1 PocketPresence
- now holds: the NFL, QB1 Speed with QB1 tend:Contact
- now holds: the NFL, QB1 ThrowOnMove with QB1 Decisions
- now holds: the NFL, QB1 ThrowOnMove with QB1 PocketPresence
- now holds: the NFL, QB1 tend:Contact with QB1 tend:Gunslinger
- now holds: the NFL, QB1 tend:Gunslinger with SLOT RouteRunning
- now holds: the NFL, QB1 tend:Gunslinger with Z RouteRunning
- now holds: the NFL, SLOT RouteRunning with SLOT Arm
- now holds: the NFL, SLOT RouteRunning with SLOT Height
- now holds: the NFL, X Acceleration with X RouteRunning
- now holds: the NFL, Z RouteRunning with Z Arm
- now holds: the NFL, the receivers' RouteRunning for QB1 tend:Gunslinger
- now holds: the NFL, the receivers' Speed for QB1 DeepAccuracy
- no longer holds: FBS, QB1 ArmStrength with SLOT RouteRunning
- no longer holds: FBS, QB1 Decisions with QB1 tend:Gunslinger
- no longer holds: FBS, X RouteRunning with X Release
- no longer holds: FCS, QB1 ArmStrength with X RouteRunning
- no longer holds: FCS, QB1 tend:Gunslinger with QB1 tend:Hold
- no longer holds: FCS, the linebackers' spread in Communication
- no longer holds: FCS, the receivers' RouteRunning for QB1 DeepAccuracy
- no longer holds: FCS, the receivers' spread in RouteRunning
- no longer holds: high school, QB1 Speed with QB1 Elusiveness
- no longer holds: the NFL, DT1 FinesseRush with DT1 Weight
- no longer holds: the NFL, QB1 Composure with QB1 tend:Scramble
- no longer holds: the NFL, QB1 tend:Gunslinger with QB1 tend:Hold
- no longer holds: the NFL, RB1 Speed with RB1 Acceleration
- no longer holds: the NFL, SLOT ContestedCatch with SLOT RouteRunning
- no longer holds: the NFL, TE1 Speed with TE1 RouteRunning
- no longer holds: the NFL, X RouteRunning with SLOT RouteRunning
- no longer holds: the NFL, X RouteRunning with X Release
- no longer holds: the NFL, the receivers' RouteRunning for TE1 RouteRunning

Flaws and tools whose price moved past 4 of its noise: 74 of 611.
- FBS, QB1 FirstRead: -0.04 a game, now -0.10
- the NFL, QB1 FirstRead: -0.07 a game, now -0.13
- FCS, QB1 FirstRead: -0.03 a game, now -0.08
- the NFL, LG Oversets: -0.15 a game, now -0.10
- the NFL, LG RefitsHands: +0.07 a game, now +0.03
- the NFL, SLOT LateHands: +0.05 a game, now +0.02
- the NFL, EDGE1 Spin: +0.08 a game, now +0.04
- the NFL, Z LateHands: +0.05 a game, now +0.02
- the NFL, EDGE1 NoPlan: -0.07 a game, now -0.04
- the NFL, EDGE1 RealCounter: +0.07 a game, now +0.04
- high school, TE1 LateHands: +0.02 a game, now 0.00
- the NFL, X LateHands: +0.03 a game, now +0.01
- the NFL, RG RefitsHands: +0.05 a game, now +0.03
- the NFL, EDGE2 RealCounter: +0.06 a game, now +0.04
- the NFL, EDGE2 NoPlan: -0.06 a game, now -0.04

Every job and rating is as sure as agreed.

## 2026-12-29: FBS, FCS, the NFL and high school measured again

On engine `ce074fa` (the last tables: `e168caf`), GitHub run 52524546930.

What changed the games or the measure since the last tables:

- `030139c39` NFL end zone throws from the 6 to the 20 are caught less often (#1726)
- `6f1377d52` Draft fewer first-round quarterbacks (#1718)
- `90877a7c7` Skipped classes cost a college player his grades (#1724)
- `e7dd5e4eb` A lift you see him skip is a lift his training doesn't have (#1722)
- `6fcfbe632` Lifting builds real strength at every position (#1721)
- `8a8315091` After a catch a tackler has to get to his man (#1716)
- `d55be9d1d` Keep the press conference after a late game (#1719)
- `a03d4217d` Draw race from every spot a player may end up at, and make snapping a craft (#1714)
- `f9b62fb11` Let young tackles take over jobs in standard careers (#1717)
- `dacfc1a09` Make college trouble cost realistic picks in the draft (#1715)

What a typical starter is worth above the next man up, in points a game (\* moved past 3 of its noise):

| Job | FBS before | FBS now | FCS before | FCS now | NFL before | NFL now | HS before | HS now |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| QB1 | +3.27 | +3.15 | +2.67 | +2.58 | +3.05 | +3.00 | +2.50 | +2.47 |
| RB1 | +1.22 | +1.27 | +0.97 | +0.98 | +1.13 | +1.24 | +1.12 | +1.15 |
| FB | +0.04 | +0.27 | +0.35 | +0.34 | +0.49 | +0.26 | +0.58 | +0.63 |
| X | +1.00 | +0.99 | +0.72 | +0.79 | +1.12 | +1.19 | +0.78 | +0.77 |
| Z | +1.10 | +1.17 | +0.80 | +0.87 | +1.18 | +1.26 | +1.03 | +0.93 |
| SLOT | +0.85 | +1.05\* | +0.74 | +0.88 | +1.02 | +0.96 | +0.86 | +0.82 |
| TE1 | +0.88 | +0.92 | +0.69 | +0.74 | +0.81 | +0.87 | +0.91 | +1.14 |
| LT | +0.85 | +0.83 | +0.73 | +0.72 | +0.96 | +1.00 | +0.54 | +0.49 |
| LG | +0.59 | +0.60 | +0.57 | +0.52 | +0.71 | +0.75 | +0.47 | +0.44 |
| C | +0.54 | +0.46 | +0.42 | +0.37 | +0.44 | +0.44 | +0.41 | +0.57 |
| RG | +0.57 | +0.60 | +0.52 | +0.51 | +0.62 | +0.61 | +0.55 | +0.53 |
| RT | +0.74 | +0.77 | +0.78 | +0.73 | +0.90 | +0.95 | +0.59 | +0.57 |
| EDGE1 | +1.16 | +1.09 | +1.01 | +1.09 | +1.24 | +1.25 | +0.90 | +0.95 |
| EDGE2 | +1.05 | +1.12 | +1.01 | +1.00 | +0.93 | +1.02 | +1.10 | +1.09 |
| DT1 | +0.52 | +0.52 | +0.49 | +0.46 | +0.34 | +0.25 | +0.67 | +0.63 |
| DT2 | +0.50 | +0.53 | +0.58 | +0.49 | +0.31 | +0.33 | +0.64 | +0.58 |
| SAM | +0.46 | +0.61 | +0.57 | +0.49 | +0.65 | +0.56 | +0.31 | +0.24 |
| MIKE | +2.45 | +2.42 | +2.28 | +2.41 | +2.05 | +1.97 | +0.92 | +0.96 |
| WILL | +2.42 | +2.40 | +2.22 | +2.19 | +1.68 | +1.75 | +1.00 | +1.05 |
| CB1 | +2.10 | +2.13 | +1.83 | +1.88 | +2.41 | +2.22 | -0.10 | -0.05 |
| CB2 | +2.16 | +2.14 | +1.87 | +1.82 | +2.31 | +2.40 | -0.09 | -0.07 |
| NCB | +1.51 | +1.72 | +1.51 | +1.66 | +1.46 | +1.73 | -0.08 | -0.16 |
| FS | +1.60 | +1.67 | +1.70 | +1.78 | +1.47 | +1.60 | -0.07 | -0.08 |
| SS | +1.82 | +1.83 | +1.89 | +1.91 | +1.75 | +1.60 | -0.14 | -0.11 |

1 of 96 jobs moved past 3 of their noise (luck alone would give about 0.3).

Inputs whose worth moved past 4 of their noise: 38 of 10,548 (luck alone would give about 0.7), the biggest first:

- FCS, MIKE tend:BigHit: 4 steps were worth -0.15 a game, now 0.00 (9.1 noises)
- the NFL, QB1 PocketPresence: 10 points were worth -0.17 a game, now -0.29 (10.1 noises)
- the NFL, EDGE1 Arm: an inch was worth +0.16 a game, now +0.06 (4.4 noises)
- FCS, CB1 tend:BigHit: 4 steps were worth -0.01 a game, now -0.11 (5.9 noises)
- the NFL, Z ContestedCatch: 10 points were worth +0.26 a game, now +0.17 (8.4 noises)
- the NFL, SLOT ContestedCatch: 10 points were worth +0.22 a game, now +0.14 (7.9 noises)
- the NFL, X ContestedCatch: 10 points were worth +0.23 a game, now +0.15 (7.4 noises)
- FBS, SLOT ContestedCatch: 10 points were worth +0.17 a game, now +0.09 (7.5 noises)
- FCS, QB1 ArmStrength: 10 points were worth +0.79 a game, now +0.86 (7.1 noises)
- FBS, QB1 ArmStrength: 10 points were worth +0.82 a game, now +0.89 (7.1 noises)
- high school, QB1 ArmStrength: 10 points were worth +0.80 a game, now +0.87 (5.0 noises)
- FBS, X ContestedCatch: 10 points were worth +0.18 a game, now +0.11 (6.9 noises)
- high school, SLOT ContestedCatch: 10 points were worth +0.11 a game, now +0.04 (4.8 noises)
- FBS, Z ContestedCatch: 10 points were worth +0.19 a game, now +0.12 (6.7 noises)
- FBS, SLOT RouteRunning: 10 points were worth +0.29 a game, now +0.36 (6.6 noises)
- the NFL, QB1 tend:Gunslinger: 4 steps were worth +0.69 a game, now +0.63 (4.7 noises)
- FCS, QB1 ShortAccuracy: 10 points were worth +0.19 a game, now +0.13 (6.3 noises)
- FCS, MIKE Weight: 10 pounds were worth -0.01 a game, now -0.07 (4.2 noises)
- FCS, Z ContestedCatch: 10 points were worth +0.15 a game, now +0.08 (6.2 noises)
- high school, X ContestedCatch: 10 points were worth +0.13 a game, now +0.06 (4.4 noises)
- FCS, SLOT ContestedCatch: 10 points were worth +0.14 a game, now +0.08 (5.7 noises)
- the NFL, QB1 Decisions: 10 points were worth +0.58 a game, now +0.52 (5.0 noises)
- FCS, QB1 tend:Gunslinger: 4 steps were worth +0.37 a game, now +0.32 (4.2 noises)
- the NFL, NCB ManCoverage: 10 points were worth +0.29 a game, now +0.34 (4.6 noises)
- the NFL, X Speed: 10 points were worth +0.22 a game, now +0.28 (5.2 noises)
- the NFL, CB1 Speed: 10 points were worth +0.13 a game, now +0.19 (4.5 noises)
- the NFL, QB1 MediumAccuracy: 10 points were worth +0.32 a game, now +0.38 (4.8 noises)
- FCS, NCB Speed: 10 points were worth +0.18 a game, now +0.24 (4.3 noises)
- FCS, X ContestedCatch: 10 points were worth +0.12 a game, now +0.07 (5.0 noises)
- FBS, QB1 ShortAccuracy: 10 points were worth +0.19 a game, now +0.14 (5.0 noises)
- and 8 more

Pairs and rooms that hold on new games: 60 (before 59).
- now holds: FBS, FS Weight with FS tend:Contact
- now holds: FBS, FS ZoneCoverage with FS Anticipation
- now holds: FBS, QB1 ArmStrength with SLOT RouteRunning
- now holds: FBS, QB1 Decisions with QB1 tend:Gunslinger
- now holds: FBS, SLOT Speed with SLOT RouteRunning
- now holds: FBS, X RouteRunning with SLOT RouteRunning
- now holds: FBS, X RouteRunning with X Release
- now holds: FBS, X Speed with X RouteRunning
- now holds: FBS, Z RouteRunning with Z Height
- now holds: FBS, the receivers' RouteRunning for QB1 tend:Gunslinger
- now holds: FCS, QB1 ArmStrength with SLOT RouteRunning
- now holds: FCS, QB1 ArmStrength with X RouteRunning
- now holds: FCS, QB1 tend:Gunslinger with QB1 tend:Hold
- now holds: FCS, X Speed with X RouteRunning
- now holds: FCS, Z Speed with Z RouteRunning
- now holds: FCS, the linebackers' spread in Communication
- now holds: high school, QB1 Speed with QB1 Elusiveness
- now holds: the NFL, FS ZoneCoverage with FS Anticipation
- now holds: the NFL, QB1 Composure with QB1 tend:Scramble
- now holds: the NFL, RB1 Speed with RB1 Acceleration
- now holds: the NFL, TE1 Speed with TE1 RouteRunning
- now holds: the NFL, X RouteRunning with X Release
- now holds: the NFL, the receivers' RouteRunning for TE1 RouteRunning
- no longer holds: FBS, QB1 ArmStrength with QB1 MediumAccuracy
- no longer holds: FBS, QB1 tend:Gunslinger with QB1 tend:Hold
- no longer holds: FBS, X Catching with X ContestedCatch
- no longer holds: FBS, the receivers' RouteRunning for QB1 DeepAccuracy
- no longer holds: FCS, FS Weight with FS tend:Contact
- no longer holds: FCS, FS ZoneCoverage with FS Anticipation
- no longer holds: FCS, QB1 ArmStrength with QB1 tend:Gunslinger
- no longer holds: FCS, QB1 ArmStrength with QB1 tend:Hold
- no longer holds: FCS, QB1 PlayRecognition with QB1 Decisions
- no longer holds: FCS, X RouteRunning with SLOT RouteRunning
- no longer holds: the NFL, CB1 ManCoverage with CB2 ManCoverage
- no longer holds: the NFL, DT2 Agility with DT2 FinesseRush
- no longer holds: the NFL, DT2 FinesseRush with DT2 Weight
- no longer holds: the NFL, EDGE1 FinesseRush with EDGE1 Weight
- no longer holds: the NFL, EDGE1 Stamina with EDGE1 FinesseRush
- no longer holds: the NFL, QB1 ArmStrength with QB1 Decisions
- no longer holds: the NFL, QB1 Decisions with QB1 tend:Gunslinger
- no longer holds: the NFL, SLOT RouteRunning with SLOT Height
- no longer holds: the NFL, Z Catching with Z ContestedCatch
- no longer holds: the NFL, Z RouteRunning with SLOT Catching
- no longer holds: the NFL, the corners' spread in ManCoverage
- no longer holds: the NFL, the receivers' ContestedCatch for QB1 tend:Gunslinger

Flaws and tools whose price moved past 4 of its noise: 26 of 610.
- the NFL, SLOT LateHands: +0.09 a game, now +0.05
- the NFL, Z LateHands: +0.09 a game, now +0.05
- FBS, SLOT LateHands: +0.07 a game, now +0.04
- the NFL, X LateHands: +0.06 a game, now +0.03
- FBS, Z LateHands: +0.06 a game, now +0.04
- high school, SLOT LateHands: +0.04 a game, now +0.01
- FCS, SLOT LateHands: +0.06 a game, now +0.03
- FCS, Z LateHands: +0.05 a game, now +0.03
- FBS, X LateHands: +0.04 a game, now +0.02
- high school, Z LateHands: +0.05 a game, now +0.03
- high school, X LateHands: +0.03 a game, now +0.01
- FCS, X LateHands: +0.03 a game, now +0.01
- the NFL, QB1 EyesDown: +0.02 a game, now +0.03
- the NFL, EDGE1 Spin: +0.06 a game, now +0.08
- the NFL, EDGE2 Spin: +0.05 a game, now +0.06

Every job and rating is as sure as agreed.

## 2026-12-28: FBS, FCS, the NFL and high school measured again

On engine `e168caf` (the last tables: `da6bfe3`), GitHub run 52305085782.

What changed the games or the measure since the last tables:

- `168250ac7` Let first-round quarterbacks play in standard careers (#1709)
- `62a9b3eb3` The Open career draft sees playing time as it is worth today (#1711)
- `b689dc58d` The man who needs the ball works less while he waits (#1710)
- `af367e928` One seed builds one world on every machine (#1708)
- `1af96f69d` Find out who players really are: effort from film, his week from people (#1707)
- `a62223124` Receivers get down the field at a real pace (#1706)
- `4873c9aca` Hard workers and hard players go together a bit more, for new players (#1704)
- `0bc974ea1` Hurt players at every position lift what their injury leaves them (#1702)
- `6c0dca38f` Merge remote-tracking branch 'origin/main' into claude/project-thread-kwiv0e
- `899b3a211` fit_check backers: the same seed writes the same sums on any machine
- `0bb324ec6` Rate the Mike, the Will and the Sam by what the games pay at each job
- `99c25f98f` Merge pull request #1696 from cnbville/claude/project-thread-yh2q1f
- `f33c67c3f` Rate each linebacker job by what the games pay it, and seat the three by what a job is worth (work in progress)
- `6de37bfa5` Merge claude/project-thread-zkp0es: read the room on top of what sets a pro apart
- `48845a87a` The room in the docs
- `9f91944fe` The room: the best worker lifts it, a starter who coasts pulls it down

What a typical starter is worth above the next man up, in points a game (\* moved past 3 of its noise):

| Job | FBS before | FBS now | FCS before | FCS now | NFL before | NFL now | HS before | HS now |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| QB1 | +3.12 | +3.27 | +2.86 | +2.67\* | +3.25 | +3.05\* | +2.61 | +2.50 |
| RB1 | +1.09 | +1.22 | +0.86 | +0.97 | +1.15 | +1.13 | +0.74 | +1.12\* |
| FB | +0.28 | +0.04 | +0.28 | +0.35 | +0.33 | +0.49 | +0.53 | +0.58 |
| X | +0.88 | +1.00 | +0.63 | +0.72 | +1.18 | +1.12 | +0.54 | +0.78 |
| Z | +0.99 | +1.10 | +0.77 | +0.80 | +1.34 | +1.18 | +0.93 | +1.03 |
| SLOT | +0.92 | +0.85 | +0.88 | +0.74 | +1.02 | +1.02 | +0.76 | +0.86 |
| TE1 | +0.84 | +0.88 | +0.84 | +0.69 | +0.91 | +0.81 | +0.99 | +0.91 |
| LT | +0.85 | +0.85 | +0.81 | +0.73 | +1.13 | +0.96\* | +0.57 | +0.54 |
| LG | +0.55 | +0.59 | +0.54 | +0.57 | +0.71 | +0.71 | +0.43 | +0.47 |
| C | +0.44 | +0.54 | +0.48 | +0.42 | +0.44 | +0.44 | +0.59 | +0.41 |
| RG | +0.54 | +0.57 | +0.55 | +0.52 | +0.55 | +0.62 | +0.61 | +0.55 |
| RT | +0.75 | +0.74 | +0.73 | +0.78 | +1.10 | +0.90\* | +0.46 | +0.59 |
| EDGE1 | +1.09 | +1.16 | +0.86 | +1.01 | +1.21 | +1.24 | +0.77 | +0.90 |
| EDGE2 | +1.08 | +1.05 | +0.91 | +1.01 | +1.28 | +0.93\* | +0.98 | +1.10 |
| DT1 | +0.54 | +0.52 | +0.49 | +0.49 | +0.28 | +0.34 | +0.57 | +0.67 |
| DT2 | +0.41 | +0.50 | +0.49 | +0.58 | +0.30 | +0.31 | +0.52 | +0.64 |
| SAM | +0.52 | +0.46 | +0.34 | +0.57 | +0.57 | +0.65 | +0.23 | +0.31 |
| MIKE | +2.34 | +2.45 | +2.36 | +2.28 | +1.86 | +2.05 | +0.79 | +0.92 |
| WILL | +2.31 | +2.42 | +2.14 | +2.22 | +1.69 | +1.68 | +0.87 | +1.00 |
| CB1 | +1.97 | +2.10 | +1.68 | +1.83 | +2.27 | +2.41 | -0.12 | -0.10 |
| CB2 | +1.89 | +2.16\* | +1.64 | +1.87 | +2.29 | +2.31 | -0.12 | -0.09 |
| NCB | +1.55 | +1.51 | +1.52 | +1.51 | +1.39 | +1.46 | -0.14 | -0.08 |
| FS | +1.46 | +1.60 | +1.50 | +1.70\* | +1.51 | +1.47 | -0.05 | -0.07 |
| SS | +1.63 | +1.82\* | +1.60 | +1.89\* | +1.46 | +1.75\* | -0.05 | -0.14 |

11 of 96 jobs moved past 3 of their noise (luck alone would give about 0.3).

Inputs whose worth moved past 4 of their noise: 90 of 10,548 (luck alone would give about 0.7), the biggest first:

- the NFL, QB1 PocketPresence: 10 points were worth +0.11 a game, now -0.17 (24.6 noises)
- the NFL, EDGE2 tend:Upfield: 4 steps were worth +0.26 a game, now +0.03 (15.7 noises)
- the NFL, QB1 Decisions: 10 points were worth +0.35 a game, now +0.58 (19.4 noises)
- FCS, RB1 link:BatteringRam: on against off was worth +0.70 a game, now +0.92 (4.3 noises)
- the NFL, QB1 ArmStrength: 10 points were worth +0.98 a game, now +0.80 (16.0 noises)
- FCS, QB1 PocketPresence: 10 points were worth +0.07 a game, now -0.10 (17.1 noises)
- the NFL, TE1 RouteRunning: 10 points were worth +0.22 a game, now +0.07 (14.3 noises)
- high school, QB1 tend:Gunslinger: 4 steps were worth +0.02 a game, now +0.16 (7.5 noises)
- the NFL, EDGE2 FinesseRush: 10 points were worth +0.40 a game, now +0.26 (11.2 noises)
- FCS, SS tend:BigHit: 4 steps were worth -0.18 a game, now -0.04 (8.4 noises)
- the NFL, QB1 tend:Hold: 4 steps were worth -0.29 a game, now -0.43 (10.1 noises)
- FBS, FS Speed: 10 points were worth +0.16 a game, now +0.29 (12.2 noises)
- high school, QB1 ArmStrength: 10 points were worth +0.93 a game, now +0.80 (9.5 noises)
- the NFL, QB1 DeepAccuracy: 10 points were worth +0.71 a game, now +0.58 (12.1 noises)
- FCS, FS Speed: 10 points were worth +0.17 a game, now +0.29 (9.5 noises)
- high school, QB1 tend:Hold: 4 steps were worth -0.01 a game, now -0.12 (5.9 noises)
- FCS, SS Speed: 10 points were worth +0.17 a game, now +0.27 (8.2 noises)
- the NFL, RT PassBlocking: 10 points were worth +0.36 a game, now +0.26 (8.4 noises)
- FCS, FS Weight: 10 pounds were worth -0.02 a game, now -0.12 (5.8 noises)
- high school, RB1 Speed: 10 points were worth +0.23 a game, now +0.33 (7.1 noises)
- the NFL, CB1 ManCoverage: 10 points were worth +0.44 a game, now +0.54 (8.0 noises)
- high school, RB1 BallCarrierVision: 10 points were worth +0.16 a game, now +0.25 (6.7 noises)
- the NFL, FS Anticipation: 10 points were worth +0.31 a game, now +0.22 (7.9 noises)
- FCS, TE1 RouteRunning: 10 points were worth +0.20 a game, now +0.11 (9.1 noises)
- FBS, FS Weight: 10 pounds were worth -0.04 a game, now -0.13 (6.4 noises)
- FBS, CB1 ManCoverage: 10 points were worth +0.38 a game, now +0.47 (8.3 noises)
- high school, QB1 DeepAccuracy: 10 points were worth +0.47 a game, now +0.38 (6.1 noises)
- the NFL, FS Speed: 10 points were worth +0.10 a game, now +0.19 (7.2 noises)
- FBS, FS tend:Downhill: 4 steps were worth +0.11 a game, now +0.19 (5.5 noises)
- FCS, QB1 ArmStrength: 10 points were worth +0.87 a game, now +0.79 (7.7 noises)
- and 60 more

Pairs and rooms that hold on new games: 59 (before 63).
- now holds: FBS, QB1 PlayRecognition with QB1 Decisions
- now holds: FBS, QB1 tend:Gunslinger with QB1 tend:Hold
- now holds: FBS, X Catching with X ContestedCatch
- now holds: FBS, Z Speed with Z RouteRunning
- now holds: FBS, the receivers' RouteRunning for QB1 ArmStrength
- now holds: FBS, the receivers' RouteRunning for QB1 DeepAccuracy
- now holds: FCS, FS ZoneCoverage with FS Anticipation
- now holds: FCS, QB1 ArmStrength with QB1 tend:Hold
- now holds: FCS, SLOT Speed with SLOT RouteRunning
- now holds: FCS, X RouteRunning with SLOT RouteRunning
- now holds: FCS, the receivers' RouteRunning for QB1 DeepAccuracy
- now holds: FCS, the receivers' spread in RouteRunning
- now holds: the NFL, DT1 FinesseRush with DT1 Weight
- now holds: the NFL, DT2 Agility with DT2 FinesseRush
- now holds: the NFL, EDGE1 FinesseRush with EDGE1 Weight
- now holds: the NFL, EDGE1 Stamina with EDGE1 FinesseRush
- now holds: the NFL, QB1 ArmStrength with QB1 Decisions
- now holds: the NFL, QB1 Decisions with QB1 tend:Gunslinger
- now holds: the NFL, SLOT ContestedCatch with SLOT RouteRunning
- now holds: the NFL, SLOT RouteRunning with SLOT Height
- now holds: the NFL, X Speed with X RouteRunning
- now holds: the NFL, Z Catching with Z ContestedCatch
- now holds: the NFL, Z RouteRunning with SLOT Catching
- now holds: the NFL, Z RouteRunning with Z Height
- now holds: the NFL, Z Speed with Z RouteRunning
- now holds: the NFL, the corners' spread in ManCoverage
- no longer holds: FBS, FS ZoneCoverage with FS Anticipation
- no longer holds: FBS, QB1 ArmStrength with QB1 Consistency
- no longer holds: FBS, QB1 Decisions with QB1 tend:Gunslinger
- no longer holds: FBS, QB1 DeepAccuracy with QB1 Decisions
- no longer holds: FBS, QB1 DeepAccuracy with QB1 tend:Gunslinger
- no longer holds: FBS, SLOT Acceleration with SLOT RouteRunning
- no longer holds: FBS, the corners' spread in ManCoverage
- no longer holds: FCS, QB1 ArmStrength with QB1 Consistency
- no longer holds: FCS, QB1 ArmStrength with QB1 ShortAccuracy
- no longer holds: FCS, QB1 ArmStrength with SLOT RouteRunning
- no longer holds: FCS, QB1 DeepAccuracy with QB1 tend:Gunslinger
- no longer holds: FCS, QB1 DeepAccuracy with SLOT RouteRunning
- no longer holds: FCS, QB1 PocketPresence with QB1 tend:Hold
- no longer holds: FCS, QB1 PocketPresence with QB1 tend:Scramble
- no longer holds: FCS, the corners' spread in ManCoverage
- no longer holds: FCS, the edges' spread in tend:Upfield
- no longer holds: high school, QB1 ArmStrength with QB1 DeepAccuracy
- no longer holds: the NFL, EDGE1 Flexibility with EDGE1 Height
- no longer holds: the NFL, EDGE2 Flexibility with EDGE2 Height
- no longer holds: the NFL, FS ZoneCoverage with FS Anticipation
- no longer holds: the NFL, QB1 ArmStrength with QB1 DeepAccuracy
- no longer holds: the NFL, QB1 ArmStrength with QB1 PocketPresence
- no longer holds: the NFL, QB1 DeepAccuracy with QB1 tend:Gunslinger
- no longer holds: the NFL, QB1 PocketPresence with QB1 tend:Gunslinger
- no longer holds: the NFL, QB1 PocketPresence with QB1 tend:Hold
- no longer holds: the NFL, QB1 tend:Hold with RT PassBlocking
- no longer holds: the NFL, Z Agility with Z RouteRunning
- no longer holds: the NFL, Z ContestedCatch with Z Height
- no longer holds: the NFL, the line's PassBlocking for QB1 tend:Hold
- no longer holds: the NFL, the receivers' RouteRunning for QB1 ArmStrength

Flaws and tools whose price moved past 4 of its noise: 45 of 607.
- the NFL, RT Oversets: -0.15 a game, now -0.11
- high school, RB1 SlowMesh: -0.05 a game, now -0.09
- the NFL, QB1 EyesDown: -0.01 a game, now +0.02
- the NFL, Z LateHands: +0.06 a game, now +0.09
- the NFL, LT Oversets: -0.15 a game, now -0.12
- FBS, Z LateHands: +0.04 a game, now +0.06
- the NFL, EDGE2 Spin: +0.07 a game, now +0.05
- FCS, QB1 EyesDown: -0.01 a game, now +0.01
- the NFL, SLOT LateHands: +0.07 a game, now +0.09
- the NFL, CB2 Lunges: -0.03 a game, now -0.01
- the NFL, CB2 MirrorPress: +0.03 a game, now +0.01
- the NFL, EDGE2 NoPlan: -0.08 a game, now -0.06
- the NFL, EDGE2 RealCounter: +0.08 a game, now +0.06
- FCS, RB1 SlowMesh: -0.07 a game, now -0.09
- FBS, SLOT LateHands: +0.05 a game, now +0.07

Every job and rating is as sure as agreed.

## 2026-12-27: FBS, FCS, the NFL and high school measured again

On engine `da6bfe3` (the last tables: `9476aa1`), GitHub run 52100468836.

What changed the games or the measure since the last tables:

- `da6bfe344` Merge pull request #1697 from cnbville/claude/project-thread-zkp0es
- `5e049c348` The usual man on the field, fitted again on the new coverage
- `ec2a93b19` wip: sizes
- `35140ad21` wip: zone men cover men, not grass
- `32ae443d3` What will set a man apart as a pro stays out of a boy's forecast
- `a1ec95499` Undrafted men can break out in an Open career: the sizes are settled
- `659460b23` The usual man fitted again, what the Mike's skills measure, a faked kick is no offense's look
- `3292d5842` Merge remote-tracking branch 'origin/main' into claude/project-thread-azgj5g
- `22d11d95e` The Mike's calls count for more, and the film shows a back's Football IQ
- `81b639be7` Merge remote-tracking branch 'origin/main' into claude/project-thread-zkp0es
- `0b875bb34` Merge pull request #1692 from cnbville/claude/project-thread-ao0wyu
- `987ff2139` Merge main: effort without the ball, screens at their real share
- `e2c08339d` The Mike's Football IQ, Communication and a linebacker's Traffic work through the plays
- `36970bdde` Merge main: screens at their real share, late risers
- `b01001526` Deals tests: an old deal is three years old
- `ee5df0cca` A payday is one read for hours and lost seasons; the sizes measured
- `ae0d13575` New deals and contract years move a man's own work by who he is
- `8a5293504` Merge main: late risers, running backs' ageing, storms and the week's plan
- `ad865591d` A return man keeps his returns on day one, and the season book is read on six leagues
- `109cbc737` Merge remote-tracking branch 'origin/main' into claude/project-thread-zkp0es
- and 69 more

What a typical starter is worth above the next man up, in points a game (\* moved past 3 of its noise):

| Job | FBS before | FBS now | FCS before | FCS now | NFL before | NFL now | HS before | HS now |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| QB1 | +3.31 | +3.12\* | +2.86 | +2.86 | +3.18 | +3.25 | +2.67 | +2.61 |
| RB1 | +1.06 | +1.09 | +0.88 | +0.86 | +1.15 | +1.15 | +0.77 | +0.74 |
| FB | +0.27 | +0.28 | +0.21 | +0.28 | +0.49 | +0.33 | +0.66 | +0.53 |
| X | +0.73 | +0.88 | +0.57 | +0.63 | +0.92 | +1.18\* | +0.73 | +0.54 |
| Z | +0.91 | +0.99 | +0.68 | +0.77 | +1.13 | +1.34\* | +0.79 | +0.93 |
| SLOT | +0.80 | +0.92 | +0.61 | +0.88\* | +0.93 | +1.02 | +0.74 | +0.76 |
| TE1 | +0.84 | +0.84 | +0.80 | +0.84 | +0.83 | +0.91 | +0.99 | +0.99 |
| LT | +0.83 | +0.85 | +0.76 | +0.81 | +0.99 | +1.13\* | +0.57 | +0.57 |
| LG | +0.53 | +0.55 | +0.58 | +0.54 | +0.69 | +0.71 | +0.47 | +0.43 |
| C | +0.41 | +0.44 | +0.39 | +0.48 | +0.44 | +0.44 | +0.56 | +0.59 |
| RG | +0.49 | +0.54 | +0.52 | +0.55 | +0.60 | +0.55 | +0.54 | +0.61 |
| RT | +0.77 | +0.75 | +0.77 | +0.73 | +0.91 | +1.10\* | +0.46 | +0.46 |
| EDGE1 | +1.11 | +1.09 | +0.86 | +0.86 | +1.14 | +1.21 | +0.65 | +0.77 |
| EDGE2 | +1.08 | +1.08 | +0.90 | +0.91 | +1.18 | +1.28 | +0.96 | +0.98 |
| DT1 | +0.51 | +0.54 | +0.55 | +0.49 | +0.32 | +0.28 | +0.65 | +0.57 |
| DT2 | +0.52 | +0.41 | +0.47 | +0.49 | +0.30 | +0.30 | +0.55 | +0.52 |
| SAM | +0.47 | +0.52 | +0.44 | +0.34 | +0.52 | +0.57 | +0.22 | +0.23 |
| MIKE | +2.14 | +2.34 | +1.98 | +2.36\* | +1.83 | +1.86 | +0.79 | +0.79 |
| WILL | +2.12 | +2.31 | +2.03 | +2.14 | +1.47 | +1.69 | +0.87 | +0.87 |
| CB1 | +1.77 | +1.97 | +1.53 | +1.68 | +2.28 | +2.27 | -0.10 | -0.12 |
| CB2 | +1.80 | +1.89 | +1.69 | +1.64 | +2.20 | +2.29 | -0.13 | -0.12 |
| NCB | +1.67 | +1.55 | +1.52 | +1.52 | +1.43 | +1.39 | -0.19 | -0.14 |
| FS | +1.48 | +1.46 | +1.50 | +1.50 | +1.48 | +1.51 | -0.05 | -0.05 |
| SS | +1.65 | +1.63 | +1.63 | +1.60 | +1.60 | +1.46 | -0.13 | -0.05 |

7 of 96 jobs moved past 3 of their noise (luck alone would give about 0.3).

Inputs whose worth moved past 4 of their noise: 114 of 10,548 (luck alone would give about 0.7), the biggest first:

- the NFL, QB1 tend:Gunslinger: 4 steps were worth +0.41 a game, now +0.66 (18.1 noises)
- the NFL, QB1 PocketPresence: 10 points were worth -0.13 a game, now +0.11 (20.5 noises)
- FCS, FS tend:BigHit: 4 steps were worth -0.02 a game, now -0.22 (12.0 noises)
- the NFL, Z RouteRunning: 10 points were worth +0.26 a game, now +0.43 (16.1 noises)
- FCS, WILL tend:BigHit: 4 steps were worth 0.00 a game, now -0.15 (9.5 noises)
- FCS, MIKE Traffic: 10 points were worth +0.02 a game, now +0.17 (12.4 noises)
- the NFL, X RouteRunning: 10 points were worth +0.24 a game, now +0.39 (13.8 noises)
- FCS, QB1 tend:Gunslinger: 4 steps were worth +0.24 a game, now +0.38 (10.9 noises)
- FBS, WILL Traffic: 10 points were worth 0.00 a game, now +0.15 (13.4 noises)
- FCS, WILL Traffic: 10 points were worth +0.01 a game, now +0.16 (11.7 noises)
- FCS, WILL ManCoverage: 10 points were worth +0.02 a game, now +0.16 (11.1 noises)
- the NFL, WILL ManCoverage: 10 points were worth +0.02 a game, now +0.15 (12.2 noises)
- FBS, MIKE Traffic: 10 points were worth +0.01 a game, now +0.14 (12.3 noises)
- the NFL, SS PlayRecognition: 10 points were worth +0.28 a game, now +0.15 (11.3 noises)
- FBS, MIKE FootballIq: 10 points were worth 0.00 a game, now +0.11 (10.6 noises)
- FCS, MIKE FootballIq: 10 points were worth 0.00 a game, now +0.11 (9.3 noises)
- the NFL, SS FootballIq: 10 points were worth +0.03 a game, now +0.14 (10.0 noises)
- the NFL, WILL ZoneCoverage: 10 points were worth +0.22 a game, now +0.11 (9.6 noises)
- FCS, QB1 ShortAccuracy: 10 points were worth +0.29 a game, now +0.19 (10.5 noises)
- FBS, WILL ZoneCoverage: 10 points were worth +0.25 a game, now +0.15 (9.7 noises)
- FBS, WILL ManCoverage: 10 points were worth +0.04 a game, now +0.15 (9.4 noises)
- the NFL, Z Arm: an inch was worth +0.13 a game, now +0.23 (4.8 noises)
- FBS, QB1 tend:Gunslinger: 4 steps were worth +0.31 a game, now +0.40 (7.4 noises)
- FBS, TE1 Motor: 10 points were worth -0.01 a game, now +0.09 (9.9 noises)
- FBS, SS PlayRecognition: 10 points were worth +0.29 a game, now +0.20 (8.9 noises)
- FCS, SLOT RouteRunning: 10 points were worth +0.21 a game, now +0.30 (9.5 noises)
- FCS, SS FootballIq: 10 points were worth +0.02 a game, now +0.12 (7.8 noises)
- the NFL, MIKE FootballIq: 10 points were worth 0.00 a game, now +0.09 (8.0 noises)
- the NFL, QB1 MediumAccuracy: 10 points were worth +0.43 a game, now +0.33 (8.1 noises)
- FCS, X RouteRunning: 10 points were worth +0.19 a game, now +0.28 (9.2 noises)
- and 84 more

Pairs and rooms that hold on new games: 63 (before 47).
- now holds: FBS, QB1 Decisions with QB1 tend:Gunslinger
- now holds: FBS, QB1 DeepAccuracy with QB1 Decisions
- now holds: FBS, QB1 PocketPresence with QB1 Decisions
- now holds: FBS, SLOT Acceleration with SLOT RouteRunning
- now holds: FCS, FS Weight with FS tend:Contact
- now holds: FCS, QB1 ArmStrength with QB1 ShortAccuracy
- now holds: FCS, QB1 ArmStrength with QB1 tend:Gunslinger
- now holds: FCS, QB1 ArmStrength with SLOT RouteRunning
- now holds: FCS, QB1 DeepAccuracy with QB1 tend:Gunslinger
- now holds: FCS, QB1 DeepAccuracy with SLOT RouteRunning
- now holds: FCS, QB1 PlayRecognition with QB1 Decisions
- now holds: FCS, QB1 PocketPresence with QB1 Decisions
- now holds: FCS, QB1 PocketPresence with QB1 tend:Hold
- now holds: FCS, QB1 PocketPresence with QB1 tend:Scramble
- now holds: FCS, X Catching with X RouteRunning
- now holds: FCS, Z Catching with Z RouteRunning
- now holds: FCS, the corners' spread in ManCoverage
- now holds: FCS, the receivers' RouteRunning for QB1 ArmStrength
- now holds: the NFL, CB1 ManCoverage with CB2 ManCoverage
- now holds: the NFL, DT2 FinesseRush with DT2 Weight
- now holds: the NFL, QB1 ArmStrength with QB1 PocketPresence
- now holds: the NFL, QB1 PocketPresence with QB1 Decisions
- now holds: the NFL, QB1 PocketPresence with QB1 tend:Gunslinger
- now holds: the NFL, QB1 PocketPresence with QB1 tend:Hold
- now holds: the NFL, QB1 tend:Gunslinger with QB1 tend:Hold
- now holds: the NFL, QB1 tend:Hold with RT PassBlocking
- now holds: the NFL, SLOT Catching with SLOT RouteRunning
- now holds: the NFL, SLOT Speed with SLOT RouteRunning
- now holds: the NFL, X Catching with X RouteRunning
- now holds: the NFL, X RouteRunning with SLOT RouteRunning
- now holds: the NFL, Z ContestedCatch with Z Height
- now holds: the NFL, Z RouteRunning with SLOT RouteRunning
- now holds: the NFL, the line's PassBlocking for QB1 tend:Hold
- now holds: the NFL, the receivers' ContestedCatch for QB1 tend:Gunslinger
- now holds: the NFL, the receivers' RouteRunning for QB1 ArmStrength
- no longer holds: FBS, CB1 ManCoverage with CB2 ManCoverage
- no longer holds: FBS, FS Weight with FS tend:Contact
- no longer holds: FBS, QB1 ArmStrength with QB1 ShortAccuracy
- no longer holds: FBS, QB1 Footwork with QB1 PocketPresence
- no longer holds: FBS, SS ZoneCoverage with SS Anticipation
- no longer holds: FBS, the receivers' ContestedCatch for QB1 DeepAccuracy
- no longer holds: FBS, the receivers' RouteRunning for QB1 ArmStrength
- no longer holds: FCS, FS ZoneCoverage with FS Anticipation
- no longer holds: FCS, QB1 tend:Gunslinger with QB1 tend:Hold
- no longer holds: FCS, the receivers' spread in RouteRunning
- no longer holds: the NFL, CB2 ManCoverage with CB2 Press
- no longer holds: the NFL, DT1 FinesseRush with DT1 Weight
- no longer holds: the NFL, EDGE1 Stamina with EDGE1 FinesseRush
- no longer holds: the NFL, LG Agility with LG PassBlocking
- no longer holds: the NFL, QB1 Composure with QB1 tend:Scramble
- no longer holds: the NFL, RG Agility with RG PassBlocking
- no longer holds: the NFL, SS ZoneCoverage with SS Anticipation
- no longer holds: the NFL, the receivers' ContestedCatch for QB1 DeepAccuracy
- no longer holds: the NFL, the receivers' RouteRunning for TE1 RouteRunning

Flaws and tools whose price moved past 4 of its noise: 25 of 608.
- the NFL, RT Oversets: -0.12 a game, now -0.15
- the NFL, LT Oversets: -0.12 a game, now -0.15
- the NFL, QB1 EyesDown: +0.01 a game, now -0.01
- the NFL, QB1 FirstRead: -0.04 a game, now -0.06
- the NFL, FS EyesOnQb: -0.05 a game, now -0.03
- FCS, RT Oversets: -0.08 a game, now -0.09
- FCS, FS EyesOnQb: -0.05 a game, now -0.04
- FBS, FS EyesOnQb: -0.04 a game, now -0.03
- the NFL, EDGE1 RealCounter: +0.07 a game, now +0.08
- the NFL, EDGE1 NoPlan: -0.07 a game, now -0.08
- FBS, QB1 FirstRead: -0.02 a game, now -0.04
- the NFL, SS EyesOnQb: -0.03 a game, now -0.01
- FCS, QB1 FirstRead: -0.02 a game, now -0.03
- FCS, QB1 EyesDown: 0.00 a game, now -0.01
- FCS, SS EyesOnQb: -0.03 a game, now -0.02

Every job and rating is as sure as agreed.

## 2026-12-26: FBS, FCS, the NFL and high school measured again

On engine `9476aa1` (the last tables: `66c7821`), GitHub run 51939073641.

What changed the games or the measure since the last tables:

- `8c4dc7857` A safety's and a linebacker's first day reads where he lined up last season
- `21b3c917e` A passer who gets hit gets rid of the ball sooner, and his caller goes short (Gen 2 D07)
- `73ea05df5` Merge the playstyle branch's fix for boys who play both ways
- `6ab889f1b` A boy who plays both ways fades at his second spot by the days he works there
- `88cfbf971` The usual man read again on the call's first look; D06 with its code and tests
- `fbe9eb708` Merge remote-tracking branch 'origin/claude/project-thread-sc7kjp' into claude/project-thread-eo1q29
- `5b48da9c3` Merge remote-tracking branch 'origin/main' into claude/project-thread-sc7kjp
- `a8b168854` Every spot a man plays counts on its own, and against its own usual man
- `4afcd3516` The four stat models fitted again on the first look
- `5bd43f46e` Style fixes from the checks, and what the final rule measures
- `248bea6a3` Star tight ends read first, defenders expect a fed man, how often a bracket comes; coaches' tables rebuilt
- `b4c45acbf` A man who plays both ways learns both spots
- `ad761f41f` Merge main: the draft grade by what a man has done
- `23eeaf31f` Every Gen 2 decision with its code and its test
- `ec39da47e` The drill test compares his weeks with most men's
- `7ab22a013` Draft prices from two filmed seasons, one with playstyle driving growth
- `f5204fbf9` Merge pull request #1670 from cnbville/claude/project-thread-6zzg1j
- `2e266c963` A new open career starts with what every man really did
- `b56f3b492` The call sets the passer's first look: second man sized, screens left to their own lane
- `ebf5804f7` The draft grade's prices settled again on four worlds
- and 313 more

What a typical starter is worth above the next man up, in points a game (\* moved past 3 of its noise):

| Job | FBS before | FBS now | FCS before | FCS now | NFL before | NFL now | HS before | HS now |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| QB1 | +3.91 | +3.31\* | +3.43 | +2.86\* | +3.49 | +3.18\* | +2.89 | +2.67 |
| RB1 | +1.52 | +1.06\* | +1.52 | +0.88\* | +1.29 | +1.15 | +1.19 | +0.77\* |
| FB | +0.12 | +0.27 | +0.15 | +0.21 | +0.39 | +0.49 | +0.49 | +0.66 |
| X | +0.95 | +0.73\* | +0.68 | +0.57 | +1.14 | +0.92\* | +0.51 | +0.73 |
| Z | +0.83 | +0.91 | +0.75 | +0.68 | +1.10 | +1.13 | +0.55 | +0.79 |
| SLOT | +0.94 | +0.80 | +0.80 | +0.61\* | +1.03 | +0.93 | +0.62 | +0.74 |
| TE1 | +0.92 | +0.84 | +0.88 | +0.80 | +0.84 | +0.83 | +0.90 | +0.99 |
| LT | +1.06 | +0.83\* | +1.00 | +0.76\* | +1.07 | +0.99 | +0.72 | +0.57 |
| LG | +0.68 | +0.53\* | +0.60 | +0.58 | +0.55 | +0.69\* | +0.60 | +0.47 |
| C | +0.54 | +0.41 | +0.54 | +0.39\* | +0.37 | +0.44 | +0.57 | +0.56 |
| RG | +0.67 | +0.49\* | +0.64 | +0.52 | +0.46 | +0.60\* | +0.64 | +0.54 |
| RT | +0.82 | +0.77 | +0.70 | +0.77 | +0.77 | +0.91\* | +0.73 | +0.46\* |
| EDGE1 | +1.03 | +1.11 | +0.91 | +0.86 | +1.05 | +1.14 | +0.91 | +0.65\* |
| EDGE2 | +1.19 | +1.08 | +1.09 | +0.90\* | +1.11 | +1.18 | +1.10 | +0.96 |
| DT1 | +0.63 | +0.51 | +0.64 | +0.55 | +0.26 | +0.32 | +0.82 | +0.65 |
| DT2 | +0.54 | +0.52 | +0.58 | +0.47 | +0.28 | +0.30 | +0.78 | +0.55\* |
| SAM | +0.43 | +0.47 | +0.47 | +0.44 | +0.43 | +0.52 | +0.42 | +0.22\* |
| MIKE | +1.69 | +2.14\* | +1.85 | +1.98 | +1.41 | +1.83\* | +0.99 | +0.79\* |
| WILL | +1.86 | +2.12 | +1.96 | +2.03 | +1.42 | +1.47 | +1.04 | +0.87 |
| CB1 | +1.33 | +1.77\* | +1.13 | +1.53\* | +1.89 | +2.28\* | -0.04 | -0.10 |
| CB2 | +1.32 | +1.80\* | +1.05 | +1.69\* | +1.75 | +2.20\* | -0.05 | -0.13 |
| NCB | +1.38 | +1.67\* | +1.20 | +1.52\* | +1.31 | +1.43 | -0.07 | -0.19 |
| FS | +1.10 | +1.48\* | +0.90 | +1.50\* | +0.95 | +1.48\* | +0.01 | -0.05 |
| SS | +1.28 | +1.65\* | +1.15 | +1.63\* | +1.21 | +1.60\* | -0.08 | -0.13 |

39 of 96 jobs moved past 3 of their noise (luck alone would give about 0.3).

Inputs whose worth moved past 4 of their noise: 268 of 10,548 (luck alone would give about 0.7), the biggest first:

- FCS, RB1 link:BatteringRam: on against off was worth +1.01 a game, now +0.57 (7.5 noises)
- FBS, QB1 PocketPresence: 10 points were worth +0.20 a game, now -0.17 (34.5 noises)
- high school, QB1 PocketPresence: 10 points were worth +0.22 a game, now -0.05 (19.2 noises)
- FBS, RB1 link:BatteringRam: on against off was worth +0.94 a game, now +0.71 (4.2 noises)
- the NFL, QB1 PocketPresence: 10 points were worth +0.10 a game, now -0.13 (19.3 noises)
- FCS, QB1 PocketPresence: 10 points were worth +0.23 a game, now 0.00 (19.8 noises)
- high school, QB1 tend:Hold: 4 steps were worth -0.20 a game, now +0.02 (11.5 noises)
- FCS, QB1 ArmStrength: 10 points were worth +1.01 a game, now +0.81 (17.0 noises)
- high school, QB1 ArmStrength: 10 points were worth +0.71 a game, now +0.90 (14.0 noises)
- FBS, QB1 ArmStrength: 10 points were worth +1.07 a game, now +0.88 (17.4 noises)
- FCS, RB1 Elusiveness: 10 points were worth +0.33 a game, now +0.15 (15.7 noises)
- FCS, FS tend:Contact: 4 steps were worth +0.02 a game, now +0.19 (11.6 noises)
- high school, QB1 tend:Gunslinger: 4 steps were worth +0.17 a game, now 0.00 (9.6 noises)
- FCS, FS PlayRecognition: 10 points were worth +0.13 a game, now +0.30 (14.5 noises)
- the NFL, FS ZoneCoverage: 10 points were worth +0.23 a game, now +0.39 (14.4 noises)
- FCS, RB1 Speed: 10 points were worth +0.42 a game, now +0.26 (14.3 noises)
- FCS, RB1 LegDrive: 10 points were worth +0.30 a game, now +0.14 (14.2 noises)
- FCS, CB2 ManCoverage: 10 points were worth +0.24 a game, now +0.40 (13.8 noises)
- FCS, CB1 ManCoverage: 10 points were worth +0.24 a game, now +0.40 (13.8 noises)
- FCS, QB1 MediumAccuracy: 10 points were worth +0.58 a game, now +0.43 (13.7 noises)
- FCS, WILL Tackling: 10 points were worth +0.50 a game, now +0.35 (13.1 noises)
- FBS, MIKE PlayRecognition: 10 points were worth +0.05 a game, now +0.20 (14.5 noises)
- FCS, RB1 tend:Contact: 4 steps were worth +0.24 a game, now +0.10 (9.4 noises)
- FBS, WILL Pursuit: 10 points were worth +0.01 a game, now +0.15 (13.7 noises)
- FCS, EDGE2 FinesseRush: 10 points were worth +0.34 a game, now +0.20 (12.2 noises)
- FBS, CB2 ManCoverage: 10 points were worth +0.26 a game, now +0.40 (13.4 noises)
- FCS, RB1 LowerBody: 10 points were worth +0.29 a game, now +0.15 (12.1 noises)
- FBS, EDGE2 FinesseRush: 10 points were worth +0.35 a game, now +0.21 (13.2 noises)
- FBS, RB1 Speed: 10 points were worth +0.41 a game, now +0.27 (12.7 noises)
- FBS, QB1 MediumAccuracy: 10 points were worth +0.57 a game, now +0.44 (12.7 noises)
- and 238 more

Pairs and rooms that hold on new games: 47 (before 42).
- now holds: FBS, CB1 ManCoverage with CB2 ManCoverage
- now holds: FBS, FS Weight with FS tend:Contact
- now holds: FBS, FS ZoneCoverage with FS Anticipation
- now holds: FBS, QB1 ArmStrength with QB1 Decisions
- now holds: FBS, QB1 ArmStrength with QB1 ShortAccuracy
- now holds: FBS, QB1 DeepAccuracy with QB1 tend:Gunslinger
- now holds: FBS, QB1 Footwork with QB1 PocketPresence
- now holds: FBS, SLOT Catching with SLOT RouteRunning
- now holds: FBS, SS ZoneCoverage with SS Anticipation
- now holds: FBS, X Catching with X RouteRunning
- now holds: FBS, Z Catching with Z RouteRunning
- now holds: FBS, the corners' spread in ManCoverage
- now holds: FBS, the receivers' ContestedCatch for QB1 DeepAccuracy
- now holds: FBS, the receivers' spread in RouteRunning
- now holds: FCS, FS ZoneCoverage with FS Anticipation
- now holds: FCS, QB1 ArmStrength with QB1 Decisions
- now holds: FCS, QB1 tend:Gunslinger with QB1 tend:Hold
- now holds: FCS, SLOT Catching with SLOT RouteRunning
- now holds: FCS, the edges' spread in tend:Upfield
- now holds: FCS, the receivers' spread in RouteRunning
- now holds: the NFL, CB2 ManCoverage with CB2 Press
- now holds: the NFL, DT1 FinesseRush with DT1 Weight
- now holds: the NFL, EDGE1 Stamina with EDGE1 FinesseRush
- now holds: the NFL, LG Agility with LG PassBlocking
- now holds: the NFL, QB1 Composure with QB1 tend:Scramble
- now holds: the NFL, QB1 PlayRecognition with QB1 Decisions
- now holds: the NFL, RG Agility with RG PassBlocking
- now holds: the NFL, SS ZoneCoverage with SS Anticipation
- now holds: the NFL, Z Agility with Z RouteRunning
- now holds: the NFL, Z Catching with Z RouteRunning
- now holds: the NFL, the receivers' ContestedCatch for QB1 DeepAccuracy
- now holds: the NFL, the receivers' RouteRunning for TE1 RouteRunning
- no longer holds: FBS, EDGE1 Flexibility with EDGE1 Height
- no longer holds: FBS, EDGE2 FinesseRush with EDGE2 tend:Upfield
- no longer holds: FBS, EDGE2 Flexibility with EDGE2 Height
- no longer holds: FBS, EDGE2 PowerRush with EDGE2 FinesseRush
- no longer holds: FBS, QB1 ArmStrength with QB1 PocketPresence
- no longer holds: FBS, QB1 PocketPresence with QB1 Decisions
- no longer holds: FBS, QB1 PocketPresence with QB1 tend:Hold
- no longer holds: FBS, QB1 PocketPresence with QB1 tend:Scramble
- no longer holds: FBS, QB1 ShortAccuracy with QB1 MediumAccuracy
- no longer holds: FCS, EDGE1 Flexibility with EDGE1 Height
- no longer holds: FCS, EDGE2 Flexibility with EDGE2 Height
- no longer holds: FCS, QB1 MediumAccuracy with QB1 Consistency
- no longer holds: FCS, RG Acceleration with RG RunBlocking
- no longer holds: high school, MIKE Tackling with MIKE LowerBody
- no longer holds: high school, WILL Tackling with WILL LowerBody
- no longer holds: the NFL, DT2 Agility with DT2 FinesseRush
- no longer holds: the NFL, DT2 PowerRush with DT2 FinesseRush
- no longer holds: the NFL, EDGE2 FinesseRush with EDGE2 tend:Upfield
- no longer holds: the NFL, EDGE2 PowerRush with EDGE2 FinesseRush
- no longer holds: the NFL, QB1 ArmStrength with QB1 PocketPresence
- no longer holds: the NFL, QB1 PocketPresence with QB1 Decisions
- no longer holds: the NFL, QB1 PocketPresence with QB1 tend:Hold
- no longer holds: the NFL, QB1 PocketPresence with QB1 tend:Scramble
- no longer holds: the NFL, X Catching with X RouteRunning
- no longer holds: the NFL, X RouteRunning with SLOT RouteRunning
- no longer holds: the NFL, X RouteRunning with X Release
- no longer holds: the NFL, the receivers' RouteRunning for QB1 DeepAccuracy

Flaws and tools whose price moved past 4 of its noise: 159 of 613.
- the NFL, SLOT LateHands: 0.00 a game, now +0.07
- FBS, LT Oversets: -0.14 a game, now -0.08
- FCS, LT Oversets: -0.14 a game, now -0.08
- FCS, RB1 Upright: -0.10 a game, now -0.05
- high school, RT Oversets: -0.08 a game, now -0.03
- the NFL, Z LateHands: 0.00 a game, now +0.06
- the NFL, LT Oversets: -0.17 a game, now -0.12
- FBS, SLOT LateHands: +0.01 a game, now +0.05
- high school, RB1 Upright: -0.08 a game, now -0.04
- FBS, EDGE2 NoPlan: -0.08 a game, now -0.03
- FBS, EDGE2 RealCounter: +0.08 a game, now +0.03
- FCS, EDGE2 NoPlan: -0.07 a game, now -0.03
- FCS, EDGE2 RealCounter: +0.07 a game, now +0.03
- FBS, QB1 EyesDown: -0.02 a game, now +0.02
- high school, LT Oversets: -0.08 a game, now -0.04

Every job and rating is as sure as agreed.

## 2026-12-22: FBS, FCS, the NFL and high school measured again

On engine `66c7821` (the last tables: `a0dfa62`), GitHub run 51049015502.

What changed the games or the measure since the last tables:

- `903c30265` Fill the academies' classes: every applicant on the admissions list (#1350)
- `39626d755` Draw a heavier man slower for his size inside his position (#1287)
- `098b7772c` Give the contested deep ball's room only to a race, not into help over the top (#1348)
- `9df253b72` Judge each coordinator on his own side, not a flat roll (lane PB5) (#1343)
- `135361058` Size the coverage families' mixes on real NFL calls (#1338)
- `ce1af8302` Close up receivers against short zone (#1323)
- `b5dabcbb3` Read a defender's closing speed as a typical starter's in the passer's window (#1321)
- `0818353ab` Put a heavier man's overall where his body plays (#1306)
- `e6053ec83` Stop a player's build tilting his skills inside his position (#1284)
- `a9ea1d00c` Bring receiver separation from speed to real (#1315)
- `38bd9f41c` Make high school passes reach real depth (#1318)
- `1940e58eb` Send safeties and corners on blitzes as real coordinators do (#1311)

What a typical starter is worth above the next man up, in points a game (\* moved past 3 of its noise):

| Job | FBS before | FBS now | FCS before | FCS now | NFL before | NFL now | HS before | HS now |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| QB1 | +3.92 | +3.91 | +3.60 | +3.43 | +3.51 | +3.49 | +3.06 | +2.89 |
| RB1 | +1.49 | +1.52 | +1.47 | +1.52 | +1.25 | +1.29 | +1.21 | +1.19 |
| FB | +0.30 | +0.12 | +0.27 | +0.15 | +0.27 | +0.39 | +0.55 | +0.49 |
| X | +0.85 | +0.95 | +0.75 | +0.68 | +1.07 | +1.14 | +0.38 | +0.51 |
| Z | +0.94 | +0.83 | +0.68 | +0.75 | +1.04 | +1.10 | +0.60 | +0.55 |
| SLOT | +1.06 | +0.94 | +0.89 | +0.80 | +1.14 | +1.03 | +0.62 | +0.62 |
| TE1 | +0.88 | +0.92 | +0.82 | +0.88 | +0.79 | +0.84 | +0.96 | +0.90 |
| LT | +1.06 | +1.06 | +0.96 | +1.00 | +1.07 | +1.07 | +0.78 | +0.72 |
| LG | +0.68 | +0.68 | +0.66 | +0.60 | +0.51 | +0.55 | +0.56 | +0.60 |
| C | +0.55 | +0.54 | +0.56 | +0.54 | +0.37 | +0.37 | +0.51 | +0.57 |
| RG | +0.68 | +0.67 | +0.64 | +0.64 | +0.49 | +0.46 | +0.68 | +0.64 |
| RT | +0.80 | +0.82 | +0.71 | +0.70 | +0.79 | +0.77 | +0.57 | +0.73 |
| EDGE1 | +0.99 | +1.03 | +0.86 | +0.91 | +0.95 | +1.05 | +0.98 | +0.91 |
| EDGE2 | +1.14 | +1.19 | +1.07 | +1.09 | +1.09 | +1.11 | +1.07 | +1.10 |
| DT1 | +0.55 | +0.63 | +0.64 | +0.64 | +0.25 | +0.26 | +0.70 | +0.82 |
| DT2 | +0.51 | +0.54 | +0.63 | +0.58 | +0.26 | +0.28 | +0.81 | +0.78 |
| SAM | +0.41 | +0.43 | +0.49 | +0.47 | +0.26 | +0.43 | +0.52 | +0.42 |
| MIKE | +1.65 | +1.69 | +1.74 | +1.85 | +1.53 | +1.41 | +0.89 | +0.99 |
| WILL | +1.88 | +1.86 | +1.98 | +1.96 | +1.37 | +1.42 | +1.05 | +1.04 |
| CB1 | +1.50 | +1.33 | +1.12 | +1.13 | +1.85 | +1.89 | -0.01 | -0.04 |
| CB2 | +1.36 | +1.32 | +1.10 | +1.05 | +1.69 | +1.75 | +0.05 | -0.05 |
| NCB | +1.43 | +1.38 | +1.23 | +1.20 | +1.20 | +1.31 | -0.07 | -0.07 |
| FS | +1.03 | +1.10 | +0.84 | +0.90 | +1.05 | +0.95 | -0.09 | +0.01 |
| SS | +1.34 | +1.28 | +1.09 | +1.15 | +1.28 | +1.21 | -0.09 | -0.08 |

0 of 96 jobs moved past 3 of their noise (luck alone would give about 0.3).

Inputs whose worth moved past 4 of their noise: 15 of 10,548 (luck alone would give about 0.7), the biggest first:

- high school, QB1 ArmStrength: 10 points were worth +0.98 a game, now +0.71 (19.7 noises)
- FCS, QB1 ArmStrength: 10 points were worth +1.14 a game, now +1.01 (11.0 noises)
- FBS, QB1 ArmStrength: 10 points were worth +1.16 a game, now +1.07 (8.3 noises)
- the NFL, QB1 ArmStrength: 10 points were worth +1.13 a game, now +1.06 (6.2 noises)
- high school, QB1 DeepAccuracy: 10 points were worth +0.23 a game, now +0.30 (5.6 noises)
- FBS, SLOT Speed: 10 points were worth +0.25 a game, now +0.18 (6.5 noises)
- the NFL, SS Blitzing: 10 points were worth +0.01 a game, now +0.07 (6.2 noises)
- FCS, NCB PlayRecognition: 10 points were worth +0.11 a game, now +0.17 (5.6 noises)
- FBS, NCB PlayRecognition: 10 points were worth +0.09 a game, now +0.15 (6.1 noises)
- the NFL, SLOT RouteRunning: 10 points were worth +0.28 a game, now +0.23 (4.6 noises)
- the NFL, SLOT Acceleration: 10 points were worth +0.22 a game, now +0.17 (4.5 noises)
- FBS, SS Blitzing: 10 points were worth +0.01 a game, now +0.06 (5.2 noises)
- FCS, CB2 Anticipation: 10 points were worth +0.07 a game, now +0.12 (4.8 noises)
- FBS, X Speed: 10 points were worth +0.11 a game, now +0.16 (4.4 noises)
- FBS, NCB ManCoverage: 10 points were worth +0.32 a game, now +0.27 (4.1 noises)

Pairs and rooms that hold on new games: 42 (before 57).
- now holds: FBS, QB1 ArmStrength with QB1 tend:Gunslinger
- now holds: FBS, QB1 PocketPresence with QB1 Decisions
- now holds: FBS, QB1 PocketPresence with QB1 tend:Scramble
- now holds: FCS, EDGE1 Flexibility with EDGE1 Height
- now holds: FCS, QB1 MediumAccuracy with QB1 Consistency
- now holds: FCS, RG Acceleration with RG RunBlocking
- now holds: the NFL, DT2 Agility with DT2 FinesseRush
- now holds: the NFL, DT2 PowerRush with DT2 FinesseRush
- now holds: the NFL, EDGE2 PowerRush with EDGE2 FinesseRush
- now holds: the NFL, FS ZoneCoverage with FS Anticipation
- now holds: the NFL, QB1 ArmStrength with QB1 PocketPresence
- now holds: the NFL, QB1 PocketPresence with QB1 tend:Scramble
- now holds: the NFL, X RouteRunning with SLOT RouteRunning
- now holds: the NFL, X RouteRunning with X Release
- now holds: the NFL, the receivers' RouteRunning for QB1 DeepAccuracy
- no longer holds: FBS, DT1 PowerRush with DT1 FinesseRush
- no longer holds: FBS, EDGE1 PowerRush with EDGE1 FinesseRush
- no longer holds: FBS, EDGE2 Flexibility with EDGE2 FinesseRush
- no longer holds: FBS, NCB Tackling with NCB LowerBody
- no longer holds: FBS, QB1 MediumAccuracy with QB1 Consistency
- no longer holds: FBS, QB1 Speed with QB1 ArmStrength
- no longer holds: FCS, EDGE2 Flexibility with EDGE2 FinesseRush
- no longer holds: FCS, EDGE2 PowerRush with EDGE2 FinesseRush
- no longer holds: FCS, QB1 ArmStrength with QB1 PocketPresence
- no longer holds: FCS, QB1 PocketPresence with QB1 Decisions
- no longer holds: FCS, QB1 PocketPresence with QB1 tend:Hold
- no longer holds: FCS, QB1 ShortAccuracy with QB1 MediumAccuracy
- no longer holds: FCS, QB1 Speed with QB1 ArmStrength
- no longer holds: high school, QB1 ArmStrength with QB1 Consistency
- no longer holds: high school, QB1 ArmStrength with QB1 MediumAccuracy
- no longer holds: high school, QB1 Speed with QB1 ArmStrength
- no longer holds: the NFL, CB1 ManCoverage with CB2 ManCoverage
- no longer holds: the NFL, DT1 FinesseRush with DT1 Weight
- no longer holds: the NFL, DT1 PowerRush with DT1 FinesseRush
- no longer holds: the NFL, EDGE1 Flexibility with EDGE1 FinesseRush
- no longer holds: the NFL, EDGE2 FinesseRush with EDGE2 Weight
- no longer holds: the NFL, LG Agility with LG PassBlocking
- no longer holds: the NFL, X RouteRunning with TE1 RouteRunning
- no longer holds: the NFL, Z Catching with Z RouteRunning
- no longer holds: the NFL, Z RouteRunning with Z Release
- no longer holds: the NFL, Z Speed with Z RouteRunning
- no longer holds: the NFL, the corners' spread in ManCoverage
- no longer holds: the NFL, the line's PassBlocking for QB1 DeepAccuracy
- no longer holds: the NFL, the receivers' RouteRunning for QB1 ArmStrength
- no longer holds: the NFL, the receivers' Speed for QB1 ArmStrength

Flaws and tools whose price moved past 4 of its noise: 4 of 616.
- FBS, X BodyCatcher: 0.00 a game, now -0.01
- FCS, MIKE AnkleDiver: -0.02 a game, now -0.03
- FCS, WILL AnkleDiver: -0.02 a game, now -0.03
- the NFL, NCB Peeks: 0.00 a game, now 0.00

Less sure than agreed: FBS's FB above the next man up: ±0.104 (target ±0.1); FCS's FB above the next man up: ±0.102 (target ±0.1); the NFL's FB above the next man up: ±0.101 (target ±0.1).

## 2026-12-21: FBS, FCS, the NFL and high school measured again

On engine `a0dfa62` (the last tables: `9da027b`), GitHub run 50795439619.

What changed the games or the measure since the last tables:

- `a0dfa6295` Size the two-high lean against a burner on real charting (#1304)
- `1bb5149c9` Fast slow screens: read the people through a small scan table (#1317)
- `d9509ad3b` Stop heavy edges losing pressures (#1274)
- `693eb22df` Knowledge follows the playbook, not the program (#1313)
- `2599bb7c2` Stop heavier men being drawn quicker and bendier inside a position (#1302)
- `21ab3e2bd` Let passers escape the pocket like real (#1294)
- `7214c78f6` Ball speed follows Arm Strength on the real throw speed map (#1296)
- `1065f1742` Drop the heavy linebacker's extra hip delay in coverage (#1268)
- `ce7976a09` Read years in school and years on the team, not seasons played (#1288)
- `401b50af1` A meeting he asked for opens as his (#1290)
- `29ada4603` Sacks through a block: a man on his block reaches the passer only as far as he has won the rep (#1276)
- `970d959e1` The travelling corner lines up on the man he takes (#1265)
- `a8326b465` Move high school grades up at each state's school year's end (#1283)
- `facb0bf37` Stop heavier men being drawn too strong inside a position (#1263)
- `078b583a1` Postseason bans: NIL cases at Level II, bans only for lost control or a cover-up (#1269)
- `4a0d5ab08` Throwaways: the passer reads the sack coming in time (#1271)
- `ce75ac0c3` Program's bar PB1: the bar store and the ladder by level and season (#1261)
- `16e9a7a6a` Play action protection: the half-slide paired in order, the run-action set (#1256)
- `2a1e6adde` Charge a throw to the man responsible in the coverage (heavy Mike lane) (#1254)
- `47b3b0929` One number helper for the game's own text (#1244)
- and 5 more

What a typical starter is worth above the next man up, in points a game (\* moved past 3 of its noise):

| Job | FBS before | FBS now | FCS before | FCS now | NFL before | NFL now | HS before | HS now |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| QB1 | +4.03 | +3.92 | +3.48 | +3.60 | +3.69 | +3.51 | +3.13 | +3.06 |
| RB1 | +1.38 | +1.49 | +1.37 | +1.47 | +1.18 | +1.25 | +1.02 | +1.21 |
| FB | +0.22 | +0.30 | +0.13 | +0.27 | +0.12 | +0.27 | +0.45 | +0.55 |
| X | +0.99 | +0.85 | +0.77 | +0.75 | +1.13 | +1.07 | +0.52 | +0.38 |
| Z | +1.02 | +0.94 | +0.96 | +0.68\* | +1.19 | +1.04 | +0.69 | +0.60 |
| SLOT | +1.17 | +1.06 | +1.00 | +0.89 | +1.17 | +1.14 | +0.73 | +0.62 |
| TE1 | +0.80 | +0.88 | +0.69 | +0.82 | +0.73 | +0.79 | +0.91 | +0.96 |
| LT | +1.04 | +1.06 | +0.98 | +0.96 | +0.97 | +1.07 | +0.69 | +0.78 |
| LG | +0.69 | +0.68 | +0.66 | +0.66 | +0.53 | +0.51 | +0.66 | +0.56 |
| C | +0.49 | +0.55 | +0.54 | +0.56 | +0.39 | +0.37 | +0.61 | +0.51 |
| RG | +0.72 | +0.68 | +0.63 | +0.64 | +0.51 | +0.49 | +0.66 | +0.68 |
| RT | +0.81 | +0.80 | +0.71 | +0.71 | +0.80 | +0.79 | +0.71 | +0.57 |
| EDGE1 | +1.06 | +0.99 | +0.96 | +0.86 | +1.11 | +0.95 | +0.99 | +0.98 |
| EDGE2 | +1.21 | +1.14 | +1.11 | +1.07 | +1.13 | +1.09 | +1.18 | +1.07 |
| DT1 | +0.57 | +0.55 | +0.54 | +0.64 | +0.28 | +0.25 | +0.67 | +0.70 |
| DT2 | +0.52 | +0.51 | +0.64 | +0.63 | +0.26 | +0.26 | +0.68 | +0.81 |
| SAM | +0.33 | +0.41 | +0.46 | +0.49 | +0.32 | +0.26 | +0.37 | +0.52 |
| MIKE | +1.60 | +1.65 | +1.69 | +1.74 | +1.31 | +1.53 | +0.83 | +0.89 |
| WILL | +1.79 | +1.88 | +1.91 | +1.98 | +1.36 | +1.37 | +1.05 | +1.05 |
| CB1 | +1.71 | +1.50 | +1.36 | +1.12\* | +2.07 | +1.85 | -0.00 | -0.01 |
| CB2 | +1.66 | +1.36\* | +1.41 | +1.10\* | +2.00 | +1.69\* | -0.18 | +0.05 |
| NCB | +1.37 | +1.43 | +1.24 | +1.23 | +1.18 | +1.20 | -0.15 | -0.07 |
| FS | +1.04 | +1.03 | +0.91 | +0.84 | +1.03 | +1.05 | -0.06 | -0.09 |
| SS | +1.26 | +1.34 | +1.02 | +1.09 | +1.21 | +1.28 | -0.03 | -0.09 |

5 of 96 jobs moved past 3 of their noise (luck alone would give about 0.3).

Inputs whose worth moved past 4 of their noise: 96 of 10,548 (luck alone would give about 0.7), the biggest first:

- high school, QB1 ArmStrength: 10 points were worth +0.48 a game, now +0.98 (36.7 noises)
- FCS, QB1 ArmStrength: 10 points were worth +0.74 a game, now +1.14 (32.1 noises)
- FBS, QB1 ArmStrength: 10 points were worth +0.86 a game, now +1.16 (26.7 noises)
- the NFL, CB1 Speed: 10 points were worth +0.33 a game, now +0.12 (18.9 noises)
- the NFL, QB1 Composure: 10 points were worth +0.45 a game, now +0.24 (16.7 noises)
- FBS, CB2 Speed: 10 points were worth +0.28 a game, now +0.08 (19.9 noises)
- the NFL, QB1 PocketPresence: 10 points were worth +0.28 a game, now +0.09 (15.1 noises)
- the NFL, CB2 Speed: 10 points were worth +0.29 a game, now +0.10 (16.9 noises)
- FBS, CB1 Speed: 10 points were worth +0.27 a game, now +0.09 (18.5 noises)
- the NFL, QB1 tend:Hold: 4 steps were worth -0.40 a game, now -0.23 (12.0 noises)
- FBS, QB1 Composure: 10 points were worth +0.41 a game, now +0.23 (15.5 noises)
- FCS, CB2 Speed: 10 points were worth +0.24 a game, now +0.08 (15.3 noises)
- FCS, CB1 Speed: 10 points were worth +0.24 a game, now +0.08 (15.0 noises)
- FBS, QB1 tend:Hold: 4 steps were worth -0.40 a game, now -0.25 (9.8 noises)
- FCS, QB1 Composure: 10 points were worth +0.39 a game, now +0.24 (11.8 noises)
- FBS, CB1 Acceleration: 10 points were worth +0.22 a game, now +0.09 (13.8 noises)
- the NFL, EDGE2 FinesseRush: 10 points were worth +0.53 a game, now +0.40 (11.7 noises)
- the NFL, Z Speed: 10 points were worth +0.37 a game, now +0.24 (10.7 noises)
- the NFL, CB2 Acceleration: 10 points were worth +0.24 a game, now +0.12 (11.4 noises)
- the NFL, QB1 ArmStrength: 10 points were worth +1.02 a game, now +1.13 (9.5 noises)
- the NFL, CB1 Acceleration: 10 points were worth +0.26 a game, now +0.14 (11.0 noises)
- FCS, CB2 Acceleration: 10 points were worth +0.18 a game, now +0.06 (10.7 noises)
- high school, QB1 DeepAccuracy: 10 points were worth +0.34 a game, now +0.23 (8.4 noises)
- FBS, CB2 Acceleration: 10 points were worth +0.20 a game, now +0.09 (11.7 noises)
- FCS, CB1 Acceleration: 10 points were worth +0.19 a game, now +0.07 (10.6 noises)
- the NFL, SLOT Speed: 10 points were worth +0.38 a game, now +0.27 (9.7 noises)
- the NFL, EDGE1 FinesseRush: 10 points were worth +0.45 a game, now +0.34 (10.0 noises)
- FBS, Z Speed: 10 points were worth +0.26 a game, now +0.15 (9.6 noises)
- the NFL, EDGE2 Weight: 10 pounds were worth -0.09 a game, now +0.01 (11.3 noises)
- FBS, EDGE2 FinesseRush: 10 points were worth +0.44 a game, now +0.33 (10.6 noises)
- and 66 more

Pairs and rooms that hold on new games: 57 (before 58).
- now holds: FBS, DT1 PowerRush with DT1 FinesseRush
- now holds: FBS, EDGE1 PowerRush with EDGE1 FinesseRush
- now holds: FBS, EDGE2 PowerRush with EDGE2 FinesseRush
- now holds: FBS, NCB Tackling with NCB LowerBody
- now holds: FBS, QB1 ArmStrength with QB1 Consistency
- now holds: FBS, QB1 ArmStrength with QB1 MediumAccuracy
- now holds: FBS, QB1 ArmStrength with QB1 PocketPresence
- now holds: FBS, QB1 PocketPresence with QB1 tend:Hold
- now holds: FBS, QB1 Speed with QB1 ArmStrength
- now holds: FCS, EDGE2 Flexibility with EDGE2 FinesseRush
- now holds: FCS, EDGE2 PowerRush with EDGE2 FinesseRush
- now holds: FCS, QB1 ArmStrength with QB1 Consistency
- now holds: FCS, QB1 ArmStrength with QB1 MediumAccuracy
- now holds: FCS, QB1 ArmStrength with QB1 PocketPresence
- now holds: FCS, QB1 PocketPresence with QB1 Decisions
- now holds: FCS, QB1 PocketPresence with QB1 tend:Hold
- now holds: FCS, QB1 Speed with QB1 ArmStrength
- now holds: high school, QB1 ArmStrength with QB1 MediumAccuracy
- now holds: high school, QB1 Speed with QB1 ArmStrength
- now holds: the NFL, CB1 ManCoverage with CB2 ManCoverage
- now holds: the NFL, EDGE1 Flexibility with EDGE1 FinesseRush
- now holds: the NFL, LG Agility with LG PassBlocking
- now holds: the NFL, QB1 PocketPresence with QB1 Decisions
- now holds: the NFL, X RouteRunning with TE1 RouteRunning
- now holds: the NFL, Z Catching with Z RouteRunning
- now holds: the NFL, Z RouteRunning with Z Release
- now holds: the NFL, Z Speed with Z RouteRunning
- now holds: the NFL, the corners' spread in ManCoverage
- now holds: the NFL, the line's PassBlocking for QB1 DeepAccuracy
- now holds: the NFL, the receivers' RouteRunning for QB1 ArmStrength
- now holds: the NFL, the receivers' Speed for QB1 ArmStrength
- no longer holds: FBS, EDGE1 Stamina with EDGE1 FinesseRush
- no longer holds: FBS, QB1 Composure with QB1 tend:Scramble
- no longer holds: FBS, QB1 DeepAccuracy with QB1 tend:Gunslinger
- no longer holds: FBS, QB1 PocketPresence with QB1 Composure
- no longer holds: FBS, QB1 PocketPresence with QB1 Decisions
- no longer holds: FBS, SLOT Speed with SLOT Acceleration
- no longer holds: FBS, Z Speed with SLOT Speed
- no longer holds: FBS, the corners' spread in ManCoverage
- no longer holds: FBS, the receivers' spread in Speed
- no longer holds: FCS, EDGE1 Flexibility with EDGE1 Height
- no longer holds: FCS, EDGE2 FinesseRush with EDGE2 tend:Upfield
- no longer holds: FCS, NCB Tackling with NCB LowerBody
- no longer holds: FCS, QB1 Composure with QB1 tend:Scramble
- no longer holds: FCS, QB1 MediumAccuracy with QB1 Consistency
- no longer holds: FCS, QB1 PocketPresence with QB1 tend:Scramble
- no longer holds: FCS, QB1 tend:Gunslinger with QB1 tend:Hold
- no longer holds: FCS, SLOT Speed with SLOT Acceleration
- no longer holds: high school, EDGE2 FinesseRush with EDGE2 tend:Upfield
- no longer holds: high school, EDGE2 Flexibility with EDGE2 FinesseRush
- no longer holds: high school, QB1 ShortAccuracy with QB1 MediumAccuracy
- no longer holds: the NFL, DT2 FinesseRush with DT2 Weight
- no longer holds: the NFL, EDGE1 FinesseRush with EDGE1 tend:Upfield
- no longer holds: the NFL, EDGE1 Speed with EDGE1 FinesseRush
- no longer holds: the NFL, QB1 Composure with QB1 tend:Scramble
- no longer holds: the NFL, QB1 PocketPresence with QB1 Composure
- no longer holds: the NFL, QB1 PocketPresence with QB1 tend:Scramble
- no longer holds: the NFL, QB1 tend:Gunslinger with QB1 tend:Hold
- no longer holds: the NFL, RB1 Speed with RB1 Stamina
- no longer holds: the NFL, SLOT Speed with SLOT Acceleration
- no longer holds: the NFL, X Catching with X ContestedCatch
- no longer holds: the NFL, X Speed with X Acceleration
- no longer holds: the NFL, the receivers' spread in Speed

Flaws and tools whose price moved past 4 of its noise: 41 of 615.
- the NFL, EDGE2 NoPlan: -0.13 a game, now -0.10
- the NFL, EDGE2 RealCounter: +0.12 a game, now +0.10
- the NFL, EDGE1 NoPlan: -0.11 a game, now -0.08
- the NFL, EDGE1 RealCounter: +0.11 a game, now +0.08
- FBS, EDGE2 NoPlan: -0.09 a game, now -0.07
- the NFL, EDGE2 Spin: +0.09 a game, now +0.07
- FBS, EDGE2 RealCounter: +0.09 a game, now +0.07
- the NFL, QB1 EyesDown: -0.03 a game, now -0.01
- the NFL, EDGE1 Spin: +0.08 a game, now +0.06
- FCS, EDGE2 RealCounter: +0.09 a game, now +0.07
- FCS, EDGE2 NoPlan: -0.09 a game, now -0.07
- high school, EDGE2 RealCounter: +0.06 a game, now +0.04
- high school, EDGE2 NoPlan: -0.06 a game, now -0.04
- FCS, EDGE1 NoPlan: -0.07 a game, now -0.05
- FCS, EDGE1 RealCounter: +0.07 a game, now +0.05

Less sure than agreed: FBS's FB above the next man up: ±0.104 (target ±0.1); FCS's FB above the next man up: ±0.102 (target ±0.1); the NFL's FB above the next man up: ±0.101 (target ±0.1).

## 2026-12-14: FBS, FCS, the NFL and high school measured again

On engine `9da027b` (the last tables: `6995e65`), GitHub run 49392850629.

What changed the games or the measure since the last tables:

- `d2722fa88` Attributes tab: what each skill is worth at his job (#1156)

What a typical starter is worth above the next man up, in points a game (\* moved past 3 of its noise):

| Job | FBS before | FBS now | FCS before | FCS now | NFL before | NFL now | HS before | HS now |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| QB1 | +4.03 | +4.03 | +3.48 | +3.48 | +3.69 | +3.69 | +3.13 | +3.13 |
| RB1 | +1.38 | +1.38 | +1.37 | +1.37 | +1.18 | +1.18 | +1.02 | +1.02 |
| FB | +0.22 | +0.22 | +0.13 | +0.13 | +0.12 | +0.12 | +0.45 | +0.45 |
| X | +0.99 | +0.99 | +0.77 | +0.77 | +1.13 | +1.13 | +0.52 | +0.52 |
| Z | +1.02 | +1.02 | +0.96 | +0.96 | +1.19 | +1.19 | +0.69 | +0.69 |
| SLOT | +1.17 | +1.17 | +1.00 | +1.00 | +1.17 | +1.17 | +0.73 | +0.73 |
| TE1 | +0.80 | +0.80 | +0.69 | +0.69 | +0.73 | +0.73 | +0.91 | +0.91 |
| LT | +1.04 | +1.04 | +0.98 | +0.98 | +0.97 | +0.97 | +0.69 | +0.69 |
| LG | +0.69 | +0.69 | +0.66 | +0.66 | +0.53 | +0.53 | +0.66 | +0.66 |
| C | +0.49 | +0.49 | +0.54 | +0.54 | +0.39 | +0.39 | +0.61 | +0.61 |
| RG | +0.72 | +0.72 | +0.63 | +0.63 | +0.51 | +0.51 | +0.66 | +0.66 |
| RT | +0.81 | +0.81 | +0.71 | +0.71 | +0.80 | +0.80 | +0.71 | +0.71 |
| EDGE1 | +1.06 | +1.06 | +0.96 | +0.96 | +1.11 | +1.11 | +0.99 | +0.99 |
| EDGE2 | +1.21 | +1.21 | +1.11 | +1.11 | +1.13 | +1.13 | +1.18 | +1.18 |
| DT1 | +0.57 | +0.57 | +0.54 | +0.54 | +0.28 | +0.28 | +0.67 | +0.67 |
| DT2 | +0.52 | +0.52 | +0.64 | +0.64 | +0.26 | +0.26 | +0.68 | +0.68 |
| SAM | +0.33 | +0.33 | +0.46 | +0.46 | +0.32 | +0.32 | +0.37 | +0.37 |
| MIKE | +1.60 | +1.60 | +1.69 | +1.69 | +1.31 | +1.31 | +0.83 | +0.83 |
| WILL | +1.79 | +1.79 | +1.91 | +1.91 | +1.36 | +1.36 | +1.05 | +1.05 |
| CB1 | +1.71 | +1.71 | +1.36 | +1.36 | +2.07 | +2.07 | -0.00 | -0.00 |
| CB2 | +1.66 | +1.66 | +1.41 | +1.41 | +2.00 | +2.00 | -0.18 | -0.18 |
| NCB | +1.37 | +1.37 | +1.24 | +1.24 | +1.18 | +1.18 | -0.15 | -0.15 |
| FS | +1.04 | +1.04 | +0.91 | +0.91 | +1.03 | +1.03 | -0.06 | -0.06 |
| SS | +1.26 | +1.26 | +1.02 | +1.02 | +1.21 | +1.21 | -0.03 | -0.03 |

0 of 96 jobs moved past 3 of their noise (luck alone would give about 0.3).

No input's worth moved past 4 of its noise (10,548 read; luck alone would give about 0.7).

Pairs and rooms that hold on new games: 58 (before 58).

Flaws and tools whose price moved past 4 of its noise: 0 of 616.

Less sure than agreed: FBS's FB above the next man up: ±0.105 (target ±0.1); FCS's FB above the next man up: ±0.102 (target ±0.1); the NFL's FB above the next man up: ±0.102 (target ±0.1).

## 2026-12-11: FBS, FCS, the NFL and high school measured again

On engine `6995e65` (the last tables: `76a0408`), GitHub run 48874759938.

What changed the games or the measure since the last tables:

- `f1f4878a8` Third down as a passing down (realism audit item 11, lane D3) (#1119)
- `d744cc88f` Grades can cost practice: the grades rule and academic support's say (talk direction TD13) (#1118)
- `3a457dc35` The long dropback (audit item 11, lane D2) (#1095)
- `ee7ba09cc` The passer under pressure plays like real (QB under pressure lane) (#1094)
- `a416c7551` The four-man rush wins late (audit item 11, lane D1) (#1050)
- `0f162c8f1` Custom promises PW5: promises spoken with no key (#1070)
- `bc14a96c0` Blocks in space land by the man's path past the blocker (#1071)
- `2d098f1f8` Term grades and the NCAA's progress rules: the academic report reads real grades (#1065)
- `e9e8ee3f9` The jam at the line: Press against Release, rep by rep (#1068)
- `0001285da` Use the right pronouns for women: one he/she read everywhere (#1060)
- `d1d1c99ab` Line up the fastest receiver on the deep route (fast receivers' deep targets) (#1057)
- `7c3131968` Speed floors lift only kids the services rate (FBS classes lean on 2-stars, traced) (#1064)
- `613a7c669` The 24-team playoff measured on a world; no league games, no league title (#1036)
- `58e73abdf` Late-game play calling: the score against the clock (realism audit item 11) (#1032)
- `8faddd3c2` Looking into a coach shows what you learned (#1053)
- `371b8c95a` Let 7v7 directors and trainers send their sheets from anywhere (national recruiting NR6) (#1004)
- `42256fa95` Punt return men hold up and run with their man (audit item 11, field position leftovers) (#1031)
- `756efdb76` The 24-team College Football Playoff from 2027 (#1028)
- `a0b0ec581` Route running beats zone: the zone read reads the route runner (#1010)

What a typical starter is worth above the next man up, in points a game (\* moved past 3 of its noise):

| Job | FBS before | FBS now | FCS before | FCS now | NFL before | NFL now | HS before | HS now |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| QB1 | +3.68 | +4.03\* | +3.18 | +3.48\* | +3.27 | +3.69\* | +2.73 | +3.13\* |
| RB1 | +1.31 | +1.38 | +1.29 | +1.37 | +1.02 | +1.18 | +0.92 | +1.02 |
| FB | +0.32 | +0.22 | +0.22 | +0.13 | +0.23 | +0.12 | +0.49 | +0.45 |
| X | +0.91 | +0.99 | +0.72 | +0.77 | +0.94 | +1.13\* | +0.62 | +0.52 |
| Z | +1.03 | +1.02 | +0.87 | +0.96 | +1.19 | +1.19 | +0.74 | +0.69 |
| SLOT | +1.22 | +1.17 | +1.03 | +1.00 | +1.12 | +1.17 | +0.88 | +0.73 |
| TE1 | +0.73 | +0.80 | +0.73 | +0.69 | +0.73 | +0.73 | +0.84 | +0.91 |
| LT | +0.73 | +1.04\* | +0.73 | +0.98\* | +0.69 | +0.97\* | +0.51 | +0.69\* |
| LG | +0.61 | +0.69 | +0.59 | +0.66 | +0.45 | +0.53 | +0.51 | +0.66 |
| C | +0.48 | +0.49 | +0.48 | +0.54 | +0.35 | +0.39 | +0.49 | +0.61 |
| RG | +0.54 | +0.72\* | +0.61 | +0.63 | +0.42 | +0.51 | +0.61 | +0.66 |
| RT | +0.57 | +0.81\* | +0.53 | +0.71\* | +0.50 | +0.80\* | +0.51 | +0.71\* |
| EDGE1 | +0.82 | +1.06\* | +0.74 | +0.96\* | +0.75 | +1.11\* | +0.75 | +0.99\* |
| EDGE2 | +0.98 | +1.21\* | +0.90 | +1.11\* | +0.75 | +1.13\* | +0.91 | +1.18\* |
| DT1 | +0.54 | +0.57 | +0.56 | +0.54 | +0.27 | +0.28 | +0.74 | +0.67 |
| DT2 | +0.50 | +0.52 | +0.56 | +0.64 | +0.23 | +0.26 | +0.69 | +0.68 |
| SAM | +0.34 | +0.33 | +0.36 | +0.46 | +0.42 | +0.32 | +0.41 | +0.37 |
| MIKE | +1.75 | +1.60 | +1.93 | +1.69 | +1.56 | +1.31 | +0.95 | +0.83 |
| WILL | +1.99 | +1.79 | +2.14 | +1.91 | +1.51 | +1.36 | +1.07 | +1.05 |
| CB1 | +1.88 | +1.71 | +1.50 | +1.36 | +2.21 | +2.07 | -0.12 | -0.00 |
| CB2 | +1.90 | +1.66\* | +1.56 | +1.41 | +2.17 | +2.00 | -0.14 | -0.18 |
| NCB | +1.48 | +1.37 | +1.28 | +1.24 | +1.41 | +1.18 | -0.11 | -0.15 |
| FS | +1.25 | +1.04\* | +1.01 | +0.91 | +1.14 | +1.03 | -0.13 | -0.06 |
| SS | +1.38 | +1.26 | +1.11 | +1.02 | +1.32 | +1.21 | -0.13 | -0.03 |

24 of 96 jobs moved past 3 of their noise (luck alone would give about 0.3).

Inputs whose worth moved past 4 of their noise: 148 of 10,548 (luck alone would give about 0.7), the biggest first:

- the NFL, EDGE2 FinesseRush: 10 points were worth +0.17 a game, now +0.53 (30.8 noises)
- the NFL, LT link:BigMover: on against off was worth +0.06 a game, now +0.39 (5.9 noises)
- the NFL, EDGE1 FinesseRush: 10 points were worth +0.15 a game, now +0.45 (26.3 noises)
- the NFL, QB1 PocketPresence: 10 points were worth +0.02 a game, now +0.28 (21.3 noises)
- FBS, EDGE2 FinesseRush: 10 points were worth +0.20 a game, now +0.44 (22.8 noises)
- FCS, EDGE2 FinesseRush: 10 points were worth +0.18 a game, now +0.41 (20.8 noises)
- FBS, QB1 PocketPresence: 10 points were worth +0.04 a game, now +0.27 (20.4 noises)
- FCS, QB1 PocketPresence: 10 points were worth +0.05 a game, now +0.28 (18.4 noises)
- the NFL, LT PassBlocking: 10 points were worth +0.18 a game, now +0.39 (16.9 noises)
- the NFL, QB1 tend:Hold: 4 steps were worth -0.20 a game, now -0.40 (13.8 noises)
- high school, EDGE1 FinesseRush: 10 points were worth +0.08 a game, now +0.27 (16.9 noises)
- FBS, QB1 Composure: 10 points were worth +0.21 a game, now +0.41 (17.3 noises)
- high school, QB1 PocketPresence: 10 points were worth +0.04 a game, now +0.24 (14.2 noises)
- FBS, EDGE1 FinesseRush: 10 points were worth +0.15 a game, now +0.35 (18.7 noises)
- high school, EDGE2 FinesseRush: 10 points were worth +0.15 a game, now +0.33 (15.7 noises)
- FCS, QB1 Composure: 10 points were worth +0.21 a game, now +0.39 (14.4 noises)
- FBS, LT PassBlocking: 10 points were worth +0.16 a game, now +0.34 (15.7 noises)
- the NFL, EDGE2 tend:Upfield: 4 steps were worth +0.17 a game, now +0.34 (12.7 noises)
- the NFL, QB1 Composure: 10 points were worth +0.27 a game, now +0.45 (14.2 noises)
- FCS, EDGE1 FinesseRush: 10 points were worth +0.16 a game, now +0.33 (15.3 noises)
- FBS, QB1 tend:Hold: 4 steps were worth -0.24 a game, now -0.40 (10.3 noises)
- FCS, LT PassBlocking: 10 points were worth +0.17 a game, now +0.32 (12.4 noises)
- the NFL, EDGE1 tend:Upfield: 4 steps were worth +0.14 a game, now +0.29 (11.2 noises)
- the NFL, QB1 tend:Gunslinger: 4 steps were worth +0.48 a game, now +0.62 (9.4 noises)
- the NFL, RT PassBlocking: 10 points were worth +0.14 a game, now +0.28 (10.7 noises)
- FBS, EDGE2 tend:Upfield: 4 steps were worth +0.19 a game, now +0.33 (9.6 noises)
- high school, QB1 Composure: 10 points were worth +0.15 a game, now +0.28 (9.3 noises)
- the NFL, LT HandUse: 10 points were worth +0.08 a game, now +0.21 (10.4 noises)
- FCS, QB1 tend:Hold: 4 steps were worth -0.28 a game, now -0.40 (7.4 noises)
- high school, EDGE2 tend:Upfield: 4 steps were worth +0.15 a game, now +0.28 (7.9 noises)
- and 118 more

Pairs and rooms that hold on new games: 58 (before 41).
- now holds: FBS, EDGE1 Flexibility with EDGE1 Height
- now holds: FBS, EDGE1 Stamina with EDGE1 FinesseRush
- now holds: FBS, EDGE2 FinesseRush with EDGE2 tend:Upfield
- now holds: FBS, EDGE2 Flexibility with EDGE2 FinesseRush
- now holds: FBS, EDGE2 Flexibility with EDGE2 Height
- now holds: FBS, QB1 Composure with QB1 tend:Scramble
- now holds: FBS, QB1 PocketPresence with QB1 Decisions
- now holds: FBS, QB1 ShortAccuracy with QB1 MediumAccuracy
- now holds: FBS, Z Speed with SLOT Speed
- now holds: FBS, the corners' spread in ManCoverage
- now holds: FBS, the receivers' RouteRunning for QB1 ArmStrength
- now holds: FCS, EDGE1 Flexibility with EDGE1 Height
- now holds: FCS, EDGE2 FinesseRush with EDGE2 tend:Upfield
- now holds: FCS, EDGE2 Flexibility with EDGE2 Height
- now holds: FCS, QB1 Composure with QB1 tend:Scramble
- now holds: FCS, QB1 tend:Gunslinger with QB1 tend:Hold
- now holds: FCS, SLOT Speed with SLOT Acceleration
- now holds: high school, EDGE2 FinesseRush with EDGE2 tend:Upfield
- now holds: high school, EDGE2 Flexibility with EDGE2 FinesseRush
- now holds: high school, QB1 ArmStrength with QB1 Consistency
- now holds: the NFL, DT1 PowerRush with DT1 FinesseRush
- now holds: the NFL, EDGE1 FinesseRush with EDGE1 tend:Upfield
- now holds: the NFL, EDGE1 Flexibility with EDGE1 Height
- now holds: the NFL, EDGE1 Speed with EDGE1 FinesseRush
- now holds: the NFL, EDGE2 FinesseRush with EDGE2 Weight
- now holds: the NFL, EDGE2 FinesseRush with EDGE2 tend:Upfield
- now holds: the NFL, EDGE2 Flexibility with EDGE2 Height
- now holds: the NFL, QB1 Composure with QB1 tend:Scramble
- now holds: the NFL, QB1 DeepAccuracy with QB1 tend:Gunslinger
- now holds: the NFL, QB1 PocketPresence with QB1 tend:Hold
- now holds: the NFL, RB1 Speed with RB1 Stamina
- now holds: the NFL, X Catching with X RouteRunning
- no longer holds: FBS, FS ZoneCoverage with FS Anticipation
- no longer holds: FBS, QB1 PocketPresence with QB1 tend:Scramble
- no longer holds: FBS, QB1 tend:Scramble with QB1 tend:Hold
- no longer holds: FCS, CB1 Tackling with CB1 LowerBody
- no longer holds: FCS, FS ZoneCoverage with FS Anticipation
- no longer holds: FCS, QB1 PocketPresence with QB1 Composure
- no longer holds: FCS, QB1 ShortAccuracy with QB1 Consistency
- no longer holds: FCS, the edges' spread in tend:Upfield
- no longer holds: FCS, the receivers' spread in Acceleration
- no longer holds: FCS, the receivers' spread in Speed
- no longer holds: high school, QB1 PocketPresence with QB1 Composure
- no longer holds: the NFL, QB1 tend:Scramble with QB1 tend:Hold
- no longer holds: the NFL, Z Speed with Z Acceleration
- no longer holds: the NFL, the corners' spread in ManCoverage
- no longer holds: the NFL, the line's PassBlocking for QB1 Composure

Flaws and tools whose price moved past 4 of its noise: 65 of 614.
- the NFL, LT Oversets: -0.07 a game, now -0.16
- the NFL, EDGE2 NoPlan: -0.04 a game, now -0.13
- the NFL, EDGE2 RealCounter: +0.04 a game, now +0.12
- FBS, LT Oversets: -0.07 a game, now -0.15
- the NFL, EDGE1 NoPlan: -0.04 a game, now -0.11
- the NFL, EDGE1 RealCounter: +0.04 a game, now +0.11
- FCS, LT Oversets: -0.07 a game, now -0.14
- the NFL, EDGE2 Spin: +0.03 a game, now +0.09
- the NFL, RT Oversets: -0.06 a game, now -0.12
- the NFL, EDGE1 Spin: +0.03 a game, now +0.08
- FBS, RT Oversets: -0.05 a game, now -0.10
- FBS, EDGE2 NoPlan: -0.05 a game, now -0.09
- FCS, EDGE2 RealCounter: +0.04 a game, now +0.09
- FCS, EDGE2 NoPlan: -0.04 a game, now -0.09
- FBS, EDGE2 RealCounter: +0.05 a game, now +0.09

Less sure than agreed: FBS's FB above the next man up: ±0.105 (target ±0.1); FCS's FB above the next man up: ±0.102 (target ±0.1); the NFL's FB above the next man up: ±0.102 (target ±0.1).

## 2026-12-10: FBS, FCS, the NFL and high school measured again

On engine `76a0408` (the last tables: `ab2c1eb`), GitHub run 48632981542.

What changed the games or the measure since the last tables:

- `b2cdf220a` NFL kickoff field position at real 2025 (audit item 11) (#993)
- `c4d793e8c` Junior college and prep school coaches call about their movers (national recruiting NR4) (#1007)
- `093fdac56` Talks that weigh what you say: the weighing for a recruit's talks (lane WA1) (#952)
- `260506939` Let the draft read the coaches' calls (logic lane L4, the draft) (#979)
- `b2f53a168` Passers check down in rhythm from their second look (the checkdown lane) (#987)
- `876152872` Your coaching tree calls you from anywhere (national recruiting NR3) (#966)
- `6404dad61` Your players from away bring names from home (national recruiting NR5) (#968)
- `2f25c359d` Pass interference reads whether the defender found the ball (realism audit item 16) (#927)
- `d40867022` National recruiting NR7: the kids who reach out to you (#969)
- `6ef54f8d2` Show the unlock: who sprang the long runs and who drew the doubles (DL12) (#956)
- `b745c3533` Credit that lands: the developer record and the finder's first call (developer's loop DL9) (#958)
- `6faf8dd53` Zone defenders draw holds and illegal contact too (engine gaps item 23) (#910)
- `59f8c38a7` Leverage and respect in talks: a coach on your staff reads where he stands (lane LV1) (#957)
- `78154485d` People name the projection (developer's loop lane DL1) (#955)
- `ecb0b1bdb` Backs' yards after contact: the back's own skill counts in the tackle fight (#944)
- `c52180964` Air yards are where the target stood (engine gaps item 26) (#922)
- `e11679734` Feed the best receiver at the real share (realism audit item 8) (#936)
- `83e0f957a` Realism audit item 19: the FBS home edge and finals by 3 and 7 (#937)
- `b90d41210` Talks: every press, boss and parents' question gets its own answers (logic lane L5) (#925)
- `6d26767a5` One helper for capitals: names never lose theirs (sanity fix O5) (#929)
- and 3 more

What a typical starter is worth above the next man up, in points a game (\* moved past 3 of its noise):

| Job | FBS before | FBS now | FCS before | FCS now | NFL before | NFL now | HS before | HS now |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| QB1 | +3.83 | +3.68 | +3.37 | +3.18 | +3.70 | +3.27\* | +2.82 | +2.73 |
| RB1 | +0.95 | +1.31\* | +0.91 | +1.29\* | +0.89 | +1.02 | +0.68 | +0.92\* |
| FB | +0.17 | +0.32 | +0.32 | +0.22 | +0.23 | +0.23 | +0.46 | +0.49 |
| X | +0.80 | +0.91 | +0.62 | +0.72 | +0.82 | +0.94 | +0.57 | +0.62 |
| Z | +0.89 | +1.03 | +0.72 | +0.87 | +1.06 | +1.19 | +0.66 | +0.74 |
| SLOT | +1.07 | +1.22 | +0.85 | +1.03 | +1.16 | +1.12 | +0.74 | +0.88 |
| TE1 | +0.67 | +0.73 | +0.71 | +0.73 | +0.80 | +0.73 | +0.79 | +0.84 |
| LT | +0.83 | +0.73 | +0.74 | +0.73 | +0.76 | +0.69 | +0.71 | +0.51\* |
| LG | +0.61 | +0.61 | +0.60 | +0.59 | +0.44 | +0.45 | +0.57 | +0.51 |
| C | +0.49 | +0.48 | +0.51 | +0.48 | +0.35 | +0.35 | +0.54 | +0.49 |
| RG | +0.64 | +0.54 | +0.63 | +0.61 | +0.45 | +0.42 | +0.57 | +0.61 |
| RT | +0.68 | +0.57 | +0.58 | +0.53 | +0.57 | +0.50 | +0.56 | +0.51 |
| EDGE1 | +0.89 | +0.82 | +0.82 | +0.74 | +0.86 | +0.75 | +0.78 | +0.75 |
| EDGE2 | +1.06 | +0.98 | +1.02 | +0.90 | +0.76 | +0.75 | +0.91 | +0.91 |
| DT1 | +0.61 | +0.54 | +0.60 | +0.56 | +0.24 | +0.27 | +0.83 | +0.74 |
| DT2 | +0.56 | +0.50 | +0.62 | +0.56 | +0.30 | +0.23 | +0.68 | +0.69 |
| SAM | +0.32 | +0.34 | +0.34 | +0.36 | +0.33 | +0.42 | +0.38 | +0.41 |
| MIKE | +1.68 | +1.75 | +1.91 | +1.93 | +1.42 | +1.56 | +0.96 | +0.95 |
| WILL | +1.93 | +1.99 | +1.98 | +2.14 | +1.46 | +1.51 | +1.05 | +1.07 |
| CB1 | +1.74 | +1.88 | +1.38 | +1.50 | +2.16 | +2.21 | +0.06 | -0.12 |
| CB2 | +1.65 | +1.90\* | +1.35 | +1.56 | +1.94 | +2.17 | -0.10 | -0.14 |
| NCB | +1.53 | +1.48 | +1.31 | +1.28 | +1.36 | +1.41 | -0.03 | -0.11 |
| FS | +1.10 | +1.25 | +1.00 | +1.01 | +1.08 | +1.14 | -0.00 | -0.13 |
| SS | +1.52 | +1.38 | +1.26 | +1.11 | +1.45 | +1.32 | -0.14 | -0.13 |

6 of 96 jobs moved past 3 of their noise (luck alone would give about 0.3).

Inputs whose worth moved past 4 of their noise: 48 of 10,548 (luck alone would give about 0.7), the biggest first:

- FCS, RB1 Elusiveness: 10 points were worth +0.11 a game, now +0.29 (14.8 noises)
- FBS, RB1 Elusiveness: 10 points were worth +0.09 a game, now +0.27 (15.7 noises)
- FCS, RB1 LegDrive: 10 points were worth +0.10 a game, now +0.28 (14.3 noises)
- high school, RB1 LegDrive: 10 points were worth +0.08 a game, now +0.24 (11.7 noises)
- FBS, RB1 LegDrive: 10 points were worth +0.08 a game, now +0.22 (11.9 noises)
- high school, RB1 Balance: 10 points were worth +0.05 a game, now +0.16 (8.1 noises)
- the NFL, RB1 Elusiveness: 10 points were worth +0.08 a game, now +0.18 (9.3 noises)
- FCS, RB1 LowerBody: 10 points were worth +0.18 a game, now +0.29 (8.7 noises)
- high school, RB1 Elusiveness: 10 points were worth +0.09 a game, now +0.19 (7.9 noises)
- the NFL, QB1 tend:Scramble: 4 steps were worth +0.32 a game, now +0.21 (7.0 noises)
- FBS, RB1 LowerBody: 10 points were worth +0.14 a game, now +0.24 (8.7 noises)
- FCS, RB1 Balance: 10 points were worth +0.08 a game, now +0.18 (7.5 noises)
- FBS, MIKE ManCoverage: 10 points were worth +0.08 a game, now +0.17 (8.2 noises)
- the NFL, MIKE ManCoverage: 10 points were worth +0.10 a game, now +0.18 (7.6 noises)
- high school, RB1 LowerBody: 10 points were worth +0.16 a game, now +0.24 (6.0 noises)
- FBS, RB1 Balance: 10 points were worth +0.08 a game, now +0.16 (7.2 noises)
- the NFL, RB1 LegDrive: 10 points were worth +0.07 a game, now +0.15 (7.1 noises)
- the NFL, RB1 LowerBody: 10 points were worth +0.09 a game, now +0.17 (6.9 noises)
- the NFL, QB1 PocketPresence: 10 points were worth +0.09 a game, now +0.02 (5.7 noises)
- FBS, QB1 DeepAccuracy: 10 points were worth +0.74 a game, now +0.67 (6.1 noises)
- the NFL, QB1 Speed: 10 points were worth +0.08 a game, now +0.01 (6.2 noises)
- FCS, RB1 Speed: 10 points were worth +0.29 a game, now +0.36 (5.4 noises)
- the NFL, QB1 ArmStrength: 10 points were worth +1.11 a game, now +1.05 (5.4 noises)
- the NFL, QB1 MediumAccuracy: 10 points were worth +0.57 a game, now +0.50 (5.2 noises)
- FCS, QB1 DeepAccuracy: 10 points were worth +0.66 a game, now +0.60 (5.2 noises)
- the NFL, QB1 DeepAccuracy: 10 points were worth +0.85 a game, now +0.79 (5.5 noises)
- FBS, CB2 Speed: 10 points were worth +0.19 a game, now +0.26 (5.9 noises)
- the NFL, SS ZoneCoverage: 10 points were worth +0.42 a game, now +0.36 (5.3 noises)
- the NFL, Z RouteRunning: 10 points were worth +0.13 a game, now +0.19 (4.9 noises)
- FCS, Z Speed: 10 points were worth +0.17 a game, now +0.22 (4.6 noises)
- and 18 more

Pairs and rooms that hold on new games: 41 (before 49).
- now holds: FBS, QB1 PocketPresence with QB1 tend:Scramble
- now holds: FBS, QB1 tend:Scramble with QB1 tend:Hold
- now holds: FBS, SLOT Speed with SLOT Acceleration
- now holds: FCS, CB1 Tackling with CB1 LowerBody
- now holds: FCS, FS ZoneCoverage with FS Anticipation
- now holds: FCS, NCB Tackling with NCB LowerBody
- now holds: FCS, the edges' spread in tend:Upfield
- now holds: FCS, the receivers' spread in Acceleration
- now holds: FCS, the receivers' spread in Speed
- now holds: high school, MIKE Tackling with MIKE LowerBody
- now holds: the NFL, DT2 FinesseRush with DT2 Weight
- now holds: the NFL, X Catching with X ContestedCatch
- now holds: the NFL, X Speed with X Acceleration
- now holds: the NFL, the line's PassBlocking for QB1 Composure
- now holds: the NFL, the receivers' spread in RouteRunning
- no longer holds: FBS, DT2 Strength with DT2 PowerRush
- no longer holds: FBS, QB1 PocketPresence with QB1 FootballIq
- no longer holds: FBS, QB1 ShortAccuracy with QB1 Consistency
- no longer holds: FBS, QB1 ShortAccuracy with QB1 MediumAccuracy
- no longer holds: FBS, the corners' spread in ManCoverage
- no longer holds: FBS, the receivers' spread in Acceleration
- no longer holds: FCS, DT1 PowerRush with DT1 FinesseRush
- no longer holds: FCS, DT2 Strength with DT2 PowerRush
- no longer holds: FCS, QB1 ArmStrength with QB1 tend:Scramble
- no longer holds: FCS, the corners' spread in ManCoverage
- no longer holds: high school, QB1 ArmStrength with QB1 tend:Scramble
- no longer holds: the NFL, FS ZoneCoverage with FS Anticipation
- no longer holds: the NFL, LG Agility with LG PassBlocking
- no longer holds: the NFL, QB1 ArmStrength with QB1 tend:Scramble
- no longer holds: the NFL, QB1 DeepAccuracy with QB1 tend:Gunslinger
- no longer holds: the NFL, QB1 DeepAccuracy with Z Speed
- no longer holds: the NFL, QB1 PocketPresence with QB1 tend:Hold
- no longer holds: the NFL, QB1 tend:Scramble with QB1 tend:Gunslinger
- no longer holds: the NFL, SS ZoneCoverage with SS Anticipation
- no longer holds: the NFL, the line's PassBlocking for QB1 tend:Hold
- no longer holds: the NFL, the receivers' Height for QB1 tend:Gunslinger
- no longer holds: the NFL, the receivers' Speed for QB1 DeepAccuracy
- no longer holds: the NFL, the receivers' spread in Acceleration

Flaws and tools whose price moved past 4 of its noise: 22 of 614.
- FCS, RB1 Upright: -0.03 a game, now -0.09
- high school, RB1 Upright: -0.03 a game, now -0.08
- FBS, RB1 Upright: -0.03 a game, now -0.07
- the NFL, RB1 Upright: -0.03 a game, now -0.06
- the NFL, EDGE2 RealCounter: +0.06 a game, now +0.04
- the NFL, EDGE2 NoPlan: -0.06 a game, now -0.04
- FCS, EDGE2 NoPlan: -0.05 a game, now -0.04
- FCS, EDGE2 RealCounter: +0.05 a game, now +0.04
- FBS, RT RefitsHands: +0.03 a game, now +0.02
- the NFL, EDGE2 Spin: +0.04 a game, now +0.03
- FCS, RB1 JumpCut: 0.00 a game, now +0.01
- FBS, RB1 JumpCut: 0.00 a game, now +0.01
- the NFL, QB1 EyesDown: -0.01 a game, now 0.00
- FCS, QB1 EyesDown: -0.01 a game, now 0.00
- FCS, EDGE2 Spin: +0.02 a game, now +0.02

Less sure than agreed: FBS's FB above the next man up: ±0.101 (target ±0.1).

## 2026-12-09: FBS, FCS, the NFL and high school measured again

On engine `ab2c1eb` (the last tables: `0813060`), GitHub run 48368430349.

What changed the games or the measure since the last tables:

- `c1619da9` Infractions lane IF0: the rule book by level and era, the real targets and infractions_check (#909)
- `3a114184` Receiver separation: defenders drive to the catch point, the receiver fights for the ball (engine gaps item 14) (#911)
- `b0e82b3b` Fouls on kick plays come from the blocks, at real rates and by each level's book (engine gaps item 21) (#896)
- `eb044ca2` The passer's eyes stay on the man he decided on (engine gaps item 15) (#906)
- `d8be953e` Kickoff legs and short returns: the leg by level, the hang, the NFHS touchback, the NFL's standing start, the wall and the returner on the move (#904)
- `30c8afb7` Every high school boy can transfer for real reasons (high school differences lane HS3) (#903)
- `e7a464ae` The passer's movement under pressure: the step up, the slide and the break-out (the pocket lane) (#897)
- `c4df362b` Strip sacks: the passer buried under the rusher, blockers' eyes on their man (engine gaps item 22) (#890)
- `e4082448` Muffed punts are live balls at the real rate (engine gaps item 20) (#886)
- `80c53b89` A better passer or back never costs points: the free man's wait, the feed and the zone read's throw (value model gaps) (#898)
- `8686bae0` Let the sideline's call read the medical staff, the stakes and the score (#882)
- `5b8801e6` Let AI staffs choose kickoffs: deep, a hang kick or a squib (engine gaps item 19's follow-on) (#900)
- `c000c8fc` The throw's miss: deep balls at the real rate, and defenders play the ball off target (#891)
- `5ff95d7f` Goal-line runs: the goal line is every run fit's last line (engine gaps item 12) (#887)
- `e5ac054e` Kneels and the two-minute warning as real teams have them (engine gaps item 27) (#892)
- `2058ef56` Kickoff fair catch: the returner's own call (engine gaps item 19) (#888)
- `644b2038` Double-team tally and the star edge's A/B arm (measures only) (#883)
- `17661f7d` Timeouts when real teams call them: the clock between snaps (#884)
- `f02c7724` Re-injury: a hurt or healing part goes again more easily and for longer (engine gaps item 17) (#885)

What a typical starter is worth above the next man up, in points a game (\* moved past 3 of its noise):

| Job | FBS before | FBS now | FCS before | FCS now | NFL before | NFL now | HS before | HS now |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| QB1 | +3.56 | +3.83\* | +3.19 | +3.37 | +3.62 | +3.70 | +2.65 | +2.82 |
| RB1 | +0.82 | +0.95 | +0.81 | +0.91 | +0.71 | +0.89\* | +0.60 | +0.68 |
| FB | +0.29 | +0.17 | +0.14 | +0.32 | +0.22 | +0.23 | +0.59 | +0.46 |
| X | +0.77 | +0.80 | +0.67 | +0.62 | +0.94 | +0.82 | +0.40 | +0.57 |
| Z | +0.80 | +0.89 | +0.69 | +0.72 | +1.06 | +1.06 | +0.54 | +0.66 |
| SLOT | +1.13 | +1.07 | +0.91 | +0.85 | +1.16 | +1.16 | +0.68 | +0.74 |
| TE1 | +0.72 | +0.67 | +0.79 | +0.71 | +0.79 | +0.80 | +0.63 | +0.79 |
| LT | +0.79 | +0.83 | +0.77 | +0.74 | +0.77 | +0.76 | +0.59 | +0.71 |
| LG | +0.65 | +0.61 | +0.57 | +0.60 | +0.41 | +0.44 | +0.57 | +0.57 |
| C | +0.50 | +0.49 | +0.47 | +0.51 | +0.36 | +0.35 | +0.54 | +0.54 |
| RG | +0.60 | +0.64 | +0.63 | +0.63 | +0.37 | +0.45 | +0.68 | +0.57 |
| RT | +0.57 | +0.68 | +0.52 | +0.58 | +0.49 | +0.57 | +0.46 | +0.56 |
| EDGE1 | +0.75 | +0.89 | +0.70 | +0.82 | +0.70 | +0.86 | +0.77 | +0.78 |
| EDGE2 | +0.92 | +1.06 | +0.85 | +1.02\* | +0.75 | +0.76 | +0.81 | +0.91 |
| DT1 | +0.56 | +0.61 | +0.60 | +0.60 | +0.27 | +0.24 | +0.66 | +0.83 |
| DT2 | +0.55 | +0.56 | +0.61 | +0.62 | +0.29 | +0.30 | +0.70 | +0.68 |
| SAM | +0.36 | +0.32 | +0.36 | +0.34 | +0.35 | +0.33 | +0.40 | +0.38 |
| MIKE | +1.78 | +1.68 | +1.84 | +1.91 | +1.51 | +1.42 | +0.88 | +0.96 |
| WILL | +1.99 | +1.93 | +1.91 | +1.98 | +1.42 | +1.46 | +1.00 | +1.05 |
| CB1 | +1.62 | +1.74 | +1.31 | +1.38 | +1.95 | +2.16 | +0.01 | +0.06 |
| CB2 | +1.65 | +1.65 | +1.32 | +1.35 | +1.82 | +1.94 | -0.10 | -0.10 |
| NCB | +1.56 | +1.53 | +1.32 | +1.31 | +1.42 | +1.36 | -0.18 | -0.03 |
| FS | +0.93 | +1.10 | +0.85 | +1.00 | +0.95 | +1.08 | -0.03 | -0.00 |
| SS | +1.39 | +1.52 | +1.09 | +1.26 | +1.34 | +1.45 | -0.06 | -0.14 |

3 of 96 jobs moved past 3 of their noise (luck alone would give about 0.3).

Inputs whose worth moved past 4 of their noise: 59 of 10,548 (luck alone would give about 0.7), the biggest first:

- the NFL, QB1 Composure: 10 points were worth -0.08 a game, now +0.30 (30.8 noises)
- FCS, QB1 tend:Scramble: 4 steps were worth +0.08 a game, now +0.36 (17.6 noises)
- FCS, QB1 Composure: 10 points were worth -0.06 a game, now +0.21 (21.8 noises)
- FBS, QB1 Composure: 10 points were worth -0.04 a game, now +0.22 (23.7 noises)
- FCS, QB1 Speed: 10 points were worth -0.24 a game, now +0.02 (20.8 noises)
- FBS, QB1 Speed: 10 points were worth -0.24 a game, now +0.01 (22.2 noises)
- FBS, QB1 tend:Scramble: 4 steps were worth +0.10 a game, now +0.33 (16.0 noises)
- high school, QB1 tend:Scramble: 4 steps were worth +0.05 a game, now +0.26 (11.3 noises)
- high school, QB1 Composure: 10 points were worth -0.04 a game, now +0.16 (14.4 noises)
- the NFL, QB1 tend:Scramble: 4 steps were worth +0.13 a game, now +0.32 (12.7 noises)
- FBS, QB1 EyeManipulation: 10 points were worth +0.26 a game, now +0.07 (16.8 noises)
- FCS, QB1 EyeManipulation: 10 points were worth +0.25 a game, now +0.07 (15.2 noises)
- the NFL, QB1 Speed: 10 points were worth -0.10 a game, now +0.08 (15.9 noises)
- the NFL, QB1 EyeManipulation: 10 points were worth +0.21 a game, now +0.04 (15.5 noises)
- FCS, QB1 MediumAccuracy: 10 points were worth +0.95 a game, now +0.79 (12.8 noises)
- high school, QB1 Speed: 10 points were worth -0.03 a game, now +0.12 (11.1 noises)
- FBS, QB1 MediumAccuracy: 10 points were worth +0.92 a game, now +0.78 (13.0 noises)
- high school, QB1 MediumAccuracy: 10 points were worth +0.75 a game, now +0.63 (8.6 noises)
- the NFL, QB1 MediumAccuracy: 10 points were worth +0.69 a game, now +0.57 (9.3 noises)
- the NFL, QB1 Consistency: 4 steps were worth +0.63 a game, now +0.52 (7.5 noises)
- high school, QB1 ArmStrength: 10 points were worth +0.36 a game, now +0.46 (7.8 noises)
- FCS, QB1 ArmStrength: 10 points were worth +0.68 a game, now +0.78 (8.5 noises)
- the NFL, QB1 DeepAccuracy: 10 points were worth +0.95 a game, now +0.85 (8.7 noises)
- FBS, QB1 ArmStrength: 10 points were worth +0.78 a game, now +0.87 (8.7 noises)
- the NFL, RB1 Catching: 10 points were worth -0.09 a game, now 0.00 (8.3 noises)
- the NFL, RB1 RouteRunning: 10 points were worth -0.09 a game, now 0.00 (7.9 noises)
- the NFL, X Speed: 10 points were worth +0.15 a game, now +0.24 (7.2 noises)
- FBS, FS ZoneCoverage: 10 points were worth +0.20 a game, now +0.28 (8.1 noises)
- FBS, RB1 RouteRunning: 10 points were worth -0.06 a game, now +0.01 (6.6 noises)
- FCS, SS ZoneCoverage: 10 points were worth +0.27 a game, now +0.34 (6.3 noises)
- and 29 more

Pairs and rooms that hold on new games: 49 (before 38).
- now holds: FBS, DT2 Strength with DT2 PowerRush
- now holds: FBS, FS ZoneCoverage with FS Anticipation
- now holds: FBS, QB1 DeepAccuracy with QB1 tend:Gunslinger
- now holds: FBS, QB1 PocketPresence with QB1 Composure
- now holds: FBS, QB1 PocketPresence with QB1 FootballIq
- now holds: FBS, QB1 ShortAccuracy with QB1 Consistency
- now holds: FBS, the receivers' spread in Acceleration
- now holds: FCS, DT1 PowerRush with DT1 FinesseRush
- now holds: FCS, DT2 Strength with DT2 PowerRush
- now holds: FCS, QB1 ArmStrength with QB1 tend:Scramble
- now holds: FCS, QB1 PocketPresence with QB1 Composure
- now holds: FCS, QB1 PocketPresence with QB1 tend:Scramble
- now holds: FCS, QB1 ShortAccuracy with QB1 Consistency
- now holds: high school, QB1 ArmStrength with QB1 tend:Scramble
- now holds: high school, QB1 PocketPresence with QB1 Composure
- now holds: high school, WILL Tackling with WILL LowerBody
- now holds: the NFL, DT1 FinesseRush with DT1 Weight
- now holds: the NFL, LG Agility with LG PassBlocking
- now holds: the NFL, QB1 ArmStrength with QB1 tend:Scramble
- now holds: the NFL, QB1 PocketPresence with QB1 Composure
- now holds: the NFL, QB1 PocketPresence with QB1 tend:Hold
- now holds: the NFL, QB1 PocketPresence with QB1 tend:Scramble
- now holds: the NFL, QB1 tend:Scramble with QB1 tend:Gunslinger
- now holds: the NFL, QB1 tend:Scramble with QB1 tend:Hold
- now holds: the NFL, Z Speed with Z Acceleration
- now holds: the NFL, the line's PassBlocking for QB1 tend:Hold
- now holds: the NFL, the receivers' Height for QB1 tend:Gunslinger
- now holds: the NFL, the receivers' Speed for QB1 DeepAccuracy
- now holds: the NFL, the receivers' spread in Acceleration
- no longer holds: FBS, EDGE1 Flexibility with EDGE1 Height
- no longer holds: FBS, QB1 ArmStrength with QB1 Consistency
- no longer holds: FBS, QB1 EyeManipulation with QB1 tend:Hold
- no longer holds: FBS, QB1 Speed with QB1 MediumAccuracy
- no longer holds: FBS, QB1 tend:Gunslinger with QB1 tend:Hold
- no longer holds: FBS, SLOT Speed with SLOT Acceleration
- no longer holds: FBS, the edges' spread in tend:Upfield
- no longer holds: FBS, the line's PassBlocking for QB1 tend:Hold
- no longer holds: FCS, DT2 PowerRush with DT2 LowerBody
- no longer holds: FCS, NCB Tackling with NCB LowerBody
- no longer holds: FCS, QB1 ArmStrength with QB1 Consistency
- no longer holds: the NFL, EDGE2 LowerBody with EDGE2 Weight
- no longer holds: the NFL, QB1 EyeManipulation with QB1 PlayRecognition
- no longer holds: the NFL, QB1 EyeManipulation with QB1 tend:Hold
- no longer holds: the NFL, QB1 MediumAccuracy with QB1 Consistency
- no longer holds: the NFL, QB1 ShortAccuracy with QB1 MediumAccuracy
- no longer holds: the NFL, QB1 Speed with QB1 tend:Hold
- no longer holds: the NFL, RB1 Catching with RB1 RouteRunning

Flaws and tools whose price moved past 4 of its noise: 34 of 615.
- FBS, QB1 PumpFake: +0.09 a game, now +0.02
- FCS, QB1 PumpFake: +0.09 a game, now +0.02
- the NFL, QB1 PumpFake: +0.08 a game, now +0.01
- the NFL, RT Oversets: -0.05 a game, now -0.08
- high school, QB1 PumpFake: +0.04 a game, now +0.02
- the NFL, QB1 FirstRead: -0.06 a game, now -0.04
- FCS, QB1 FirstRead: -0.04 a game, now -0.03
- FBS, QB1 FirstRead: -0.05 a game, now -0.03
- high school, QB1 FirstRead: -0.03 a game, now -0.01
- the NFL, EDGE2 NoPlan: -0.04 a game, now -0.06
- the NFL, EDGE2 RealCounter: +0.04 a game, now +0.06
- the NFL, EDGE1 NoPlan: -0.03 a game, now -0.05
- the NFL, EDGE1 RealCounter: +0.04 a game, now +0.05
- FCS, EDGE2 NoPlan: -0.04 a game, now -0.05
- FBS, EDGE2 NoPlan: -0.04 a game, now -0.05

Less sure than agreed: FBS's FB above the next man up: ±0.101 (target ±0.1).

## 2026-12-08: FBS, FCS, the NFL and high school measured again

On engine `0813060` (the last tables: `0356a57`), GitHub run 48096147929.

What changed the games or the measure since the last tables:

- `6ee8b4e4` Fix main's four failing Full tests at their causes (#873)
- `dd56f619` VM3: the value tables measured again each night the engine changes (#867)
- `c636e312` Men in their own places in the secondary (realism audit item 3, men out of position) (#861)
- `4c63fe24` VM2: the engine against real (#865)
- `c57878af` VM1: the value tables at four levels (#856)

What a typical starter is worth above the next man up, in points a game (\* moved past 3 of its noise):

| Job | FBS before | FBS now | FCS before | FCS now | NFL before | NFL now | HS before | HS now |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| QB1 | +3.68 | +3.56 | +3.18 | +3.19 | +3.60 | +3.62 | +2.71 | +2.65 |
| RB1 | +0.85 | +0.82 | +0.80 | +0.81 | +0.79 | +0.71 | +0.71 | +0.60 |
| FB | +0.23 | +0.29 | +0.23 | +0.14 | +0.21 | +0.22 | +0.57 | +0.59 |
| X | +0.81 | +0.77 | +0.58 | +0.67 | +0.85 | +0.94 | +0.40 | +0.40 |
| Z | +0.80 | +0.80 | +0.72 | +0.69 | +0.99 | +1.06 | +0.49 | +0.54 |
| SLOT | +1.01 | +1.13 | +0.87 | +0.91 | +1.24 | +1.16 | +0.72 | +0.68 |
| TE1 | +0.82 | +0.72 | +0.73 | +0.79 | +0.93 | +0.79 | +0.73 | +0.63 |
| LT | +0.83 | +0.79 | +0.77 | +0.77 | +0.76 | +0.77 | +0.62 | +0.59 |
| LG | +0.67 | +0.65 | +0.55 | +0.57 | +0.43 | +0.41 | +0.59 | +0.57 |
| C | +0.50 | +0.50 | +0.54 | +0.47 | +0.42 | +0.36 | +0.55 | +0.54 |
| RG | +0.61 | +0.60 | +0.56 | +0.63 | +0.45 | +0.37 | +0.69 | +0.68 |
| RT | +0.59 | +0.57 | +0.53 | +0.52 | +0.48 | +0.49 | +0.50 | +0.46 |
| EDGE1 | +0.81 | +0.75 | +0.69 | +0.70 | +0.76 | +0.70 | +0.72 | +0.77 |
| EDGE2 | +0.96 | +0.92 | +0.91 | +0.85 | +0.81 | +0.75 | +0.82 | +0.81 |
| DT1 | +0.54 | +0.56 | +0.60 | +0.60 | +0.27 | +0.27 | +0.68 | +0.66 |
| DT2 | +0.60 | +0.55 | +0.49 | +0.61 | +0.28 | +0.29 | +0.69 | +0.70 |
| SAM | +0.22 | +0.36 | +0.41 | +0.36 | +0.40 | +0.35 | +0.36 | +0.40 |
| MIKE | +1.61 | +1.78 | +1.63 | +1.84 | +1.52 | +1.51 | +0.83 | +0.88 |
| WILL | +2.01 | +1.99 | +2.01 | +1.91 | +1.53 | +1.42 | +0.94 | +1.00 |
| CB1 | +1.50 | +1.62 | +1.30 | +1.31 | +1.96 | +1.95 | -0.04 | +0.01 |
| CB2 | +1.51 | +1.65 | +1.21 | +1.32 | +1.82 | +1.82 | -0.07 | -0.10 |
| NCB | +1.50 | +1.56 | +1.27 | +1.32 | +1.38 | +1.42 | -0.11 | -0.18 |
| FS | +1.03 | +0.93 | +0.82 | +0.85 | +0.82 | +0.95 | +0.61 | -0.03\* |
| SS | +1.18 | +1.39\* | +1.06 | +1.09 | +1.22 | +1.34 | +0.84 | -0.06\* |

3 of 96 jobs moved past 3 of their noise (luck alone would give about 0.3).

Inputs whose worth moved past 4 of their noise: 1 of 10,548 (luck alone would give about 0.7), the biggest first:

- FCS, EDGE2 Competitiveness: 10 points were worth +0.04 a game, now -0.01 (4.0 noises)

Pairs and rooms that hold on new games: 38 (before 39).
- now holds: FBS, EDGE1 Flexibility with EDGE1 Height
- now holds: FBS, QB1 Speed with QB1 MediumAccuracy
- now holds: FBS, QB1 tend:Gunslinger with QB1 tend:Hold
- now holds: FBS, the edges' spread in tend:Upfield
- now holds: FBS, the line's PassBlocking for QB1 tend:Hold
- now holds: FCS, DT2 PowerRush with DT2 LowerBody
- now holds: the NFL, EDGE2 LowerBody with EDGE2 Weight
- now holds: the NFL, FS ZoneCoverage with FS Anticipation
- now holds: the NFL, QB1 DeepAccuracy with Z Speed
- now holds: the NFL, QB1 EyeManipulation with QB1 tend:Hold
- now holds: the NFL, QB1 Speed with QB1 tend:Hold
- now holds: the NFL, the receivers' spread in Speed
- no longer holds: FBS, NCB Tackling with NCB LowerBody
- no longer holds: FBS, QB1 ArmStrength with QB1 MediumAccuracy
- no longer holds: FCS, CB2 Tackling with CB2 LowerBody
- no longer holds: FCS, DT1 PowerRush with DT1 FinesseRush
- no longer holds: FCS, FS ZoneCoverage with FS Anticipation
- no longer holds: FCS, QB1 Speed with QB1 MediumAccuracy
- no longer holds: high school, DT2 Strength with DT2 PowerRush
- no longer holds: high school, QB1 Speed with QB1 MediumAccuracy
- no longer holds: high school, WILL Tackling with WILL LowerBody
- no longer holds: the NFL, DT1 FinesseRush with DT1 Weight
- no longer holds: the NFL, EDGE2 FinesseRush with EDGE2 Weight
- no longer holds: the NFL, QB1 Height with QB1 tend:Gunslinger
- no longer holds: the NFL, Z Speed with Z Acceleration

Flaws and tools whose price moved past 4 of its noise: 0 of 614.

Every job and rating is as sure as agreed.

## 2026-12-07: Every level measured (lane VM1)

On engine `0356a57`, GitHub run 47856594055: FBS 1,200,000 games, FCS 1,000,000, the NFL 1,000,000 and high school 640,000, with the second tests on new games. The first tables, so nothing moved; what they found is `docs/value-tables.md`. The nightly run (lane VM3, 2026-12-08) takes these as each level's last tables: main at `0cef59f` plays the measure's games the same, since nothing the games read changed between them (only the world, the screens and the tools).
