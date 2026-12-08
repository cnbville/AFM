# The value tables, measured again

Each night the engine changed, the Value check workflow measures the value tables again at every level whose games changed (lane VM3, `docs/design/value-model.md`, topic 7) and lands them on main for the next app build. This page is its log, newest first: which levels were measured again, on which engine, and what moved past its noise since the last tables. The tables are in `crates/afm-engine/data/value/` (`measured.csv` says which engine each level is on); how they are read is `docs/value-tables.md`. Nothing in the world reads them yet (step 2), and no screen shows them (topic 8).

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
