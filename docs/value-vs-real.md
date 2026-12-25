# The engine against real football (value model lane VM2)

Lane VM1 measured what every job, rating and body number is worth in the engine, in team points a game (`docs/value-tables.md`). This lane sets those numbers against real NFL football: contracts and the draft for what a job is worth, and five seasons of play-by-play for what a skill or a body number is worth. Where real football pays a skill and the engine doesn't, the skill is now its own engine lane in `GAPS.md` (topic 6 of `docs/design/value-model.md`: fix the engine, never borrow a real number). Nothing here changes a game.

- The engine's numbers: the NFL rows of `crates/afm-engine/data/value/` (VM1), with how far apart the starters are in each rating (`spreads.csv`, new in this lane: the men who hold the tables' jobs, the nickel corner and the third linebacker among them).
- The real numbers: `data/real-world/value_real.json` (new) and `ab_real.json`.
- The tables below: `python3 tools/value/vs_real.py`.
- Read again 2026-12-11 (the QB under pressure lane, `docs/match-engine.md`, "The passer under pressure"): the real pressure numbers come from 2023-25 only, since nflverse's 2022 participation data flags no sack as pressured, and every sack counts as pressured. The real columns of the rows that read them are corrected below (the quarterback's two parts, the pass rushers' pressures, a quarterback's speed and a defensive tackle's weight); the engine columns are still this lane's tables.

## 1. How to read it

- **Points a game**: team points a game, as in VM1.
- **A step**: the gap between an average starter and a good one, a man better than about five starters in six. Real side: how far apart real regulars are in that part of the game over a season, with the luck of the season taken out, times how often it comes up in a game, times what it is worth in points. Engine side: each rating's worth a point times how far apart the starters are in it.
- **Real numbers carry the team.** A receiver's catching includes his quarterback's throws, a back's running includes his line, a corner's yards include his pass rush. So the real number is the most the man himself can be worth.
- **The engine side adds its ratings.** A good starter in the engine tends to be good in all of a part's ratings at once, so the sum is the top of the engine's range.
- Everything is at the NFL. Real per-man charting doesn't exist for free below it, and the same engine plays every level; section 4 gives the other levels' engine numbers where they matter.

## 2. What a job is worth

A starter's worth to anyone (points a game above the man past the 53) as a share of the quarterback's, against four real reads: what teams pay a starter at the job (cap share above a veteran minimum, contracts active 2021-2025), first-round picks a year per starting slot (2011-2025), the draft chart's value per starting slot (Johnson's chart), and PFF's WAR for the top 32 at each position in 2020.

| Job | Engine, points a game | Engine share | Pay | First round | Draft chart | PFF WAR | Verdict |
| --- | --- | --- | --- | --- | --- | --- | --- |
| QB1 | 9.04 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | |
| RB1 | 2.23 | 0.25 | 0.24 | 0.43 | 0.51 | | inside |
| X | 2.26 | 0.25 | 0.31 | 0.41 | 0.37 | | inside |
| Z | 2.65 | 0.29 | 0.31 | 0.41 | 0.37 | | inside |
| SLOT | 3.41 | 0.38 | 0.31 | 0.41 | 0.37 | | inside |
| TE1 | 2.65 | 0.29 | 0.30 | 0.31 | 0.38 | | inside |
| LT | 1.84 | 0.20 | 0.39 | 0.60 | 0.44 | 0.11 | inside, charting end |
| RT | 1.06 | 0.12 | 0.39 | 0.60 | 0.44 | 0.11 | inside, charting end |
| LG | 0.88 | 0.10 | 0.22 | 0.25 | 0.24 | 0.05 | inside, charting end |
| C | 0.88 | 0.10 | 0.22 | 0.25 | 0.24 | 0.05 | inside, charting end |
| RG | 0.96 | 0.11 | 0.22 | 0.25 | 0.24 | 0.05 | inside, charting end |
| EDGE1 | 1.71 | 0.19 | 0.45 | 0.77 | 0.65 | 0.14 | inside, charting end |
| EDGE2 | 1.96 | 0.22 | 0.45 | 0.77 | 0.65 | 0.14 | inside, charting end |
| DT1 | 0.56 | 0.06 | 0.36 | 0.53 | 0.45 | 0.08 | at the floor |
| DT2 | 0.53 | 0.06 | 0.36 | 0.53 | 0.45 | 0.08 | at the floor |
| MIKE | 2.94 | 0.33 | 0.23 | 0.30 | 0.28 | | inside |
| WILL | 2.97 | 0.33 | 0.23 | 0.30 | 0.28 | | inside |
| CB1 | 3.17 | 0.35 | 0.23 | 0.40 | 0.33 | 0.50 | inside |
| CB2 | 2.95 | 0.33 | 0.23 | 0.40 | 0.33 | 0.50 | inside |
| NCB | 2.31 | 0.26 | 0.23 | 0.40 | 0.33 | 0.50 | inside |
| FS | 1.54 | 0.17 | 0.23 | 0.21 | 0.26 | 0.47 | at the floor |
| SS | 2.20 | 0.24 | 0.23 | 0.21 | 0.26 | 0.47 | inside |

The Sam (0.79, a share of 0.09) is left out: he is a third linebacker, and the real reads count two a team. PFF's summary gives only centers among the interior line, so its number stands for the guards too.

What it says:

1. **The quarterback is about right.** In the engine a starting NFL quarterback is worth 3.60 points a game over his backup. In real play, each team's starter against the fill-ins who played (50 or more dropbacks) is 4.74 points a game on dropbacks alone.
2. **Every job but two sits inside what real football shows.** The backs, receivers, tight ends, corners and linebackers are inside on every read.
3. **The real reads disagree about the lines, and the engine sits at the charting end.** Teams pay a starting edge rusher almost half of what they pay a quarterback, and a defensive tackle more than a third. PFF's charting credits them a seventh and a twelfth. The engine gives an edge a fifth, a left tackle a fifth, a guard a tenth. Which read a lineman should follow is question 1 in section 7 (the charting, decided under Cain's proxy on 2026-12-08).
4. **The defensive tackle and the free safety sit at the floor**, a little under every read (within the tables' own ±0.01 to ±0.02 of a share). For the tackle the cause is weight: the engine charges the starter's extra 25 pounds over the man past the 53 a third of a point a game (section 5). Without that charge he would be worth about 0.9 a game, a tenth of the quarterback. Part of what real teams pay a tackle for, the double team a dominant one draws on runs, the engine doesn't play yet (`GAPS.md`, "Run-game doubles never follow the player").

## 3. What each skill is worth, position by position

One step in each part of a man's game, points a game. The engine's column adds the ratings listed (the six biggest shown).

| Job | Part of his game | Real | Engine | Engine's ratings (step each) |
| --- | --- | --- | --- | --- |
| QB1 | in a clean pocket | 1.89 | 2.20 | Arm Strength +0.61, Deep Accuracy +0.57, Medium Accuracy +0.34, Eye Manipulation +0.15, Decisions +0.13, Short Accuracy +0.13 |
| QB1 | under pressure | 1.02 | 0.00 | Composure -0.05, Pocket Presence +0.04, Throw on the Move +0.01 |
| QB1 | scrambles and designed runs | 0.90 | -0.01 | Speed -0.06, Acceleration +0.02, Agility +0.02, Elusiveness +0.01 |
| RB1 | running | 0.55 | 0.64 | Speed +0.21, Acceleration +0.10, Vision +0.07, Lower Body +0.07, Agility +0.06, Elusiveness +0.05 |
| RB1 | catching | 0.22 | -0.14 | Catching -0.05, Route Running -0.04, Release -0.03, Contested Catch -0.03 |
| SLOT | catching | 0.58 | 0.88 | Speed +0.19, Route Running +0.15, Acceleration +0.15, Agility +0.12, Catching +0.08, Contested Catch +0.07 |
| X | catching | 0.58 | 0.60 | Route Running +0.13, Speed +0.09, Catching +0.08, Agility +0.08, Acceleration +0.07, Contested Catch +0.07 |
| TE1 | catching | 0.46 | 0.52 | Route Running +0.12, Agility +0.07, Acceleration +0.07, Contested Catch +0.07, Speed +0.05, Catching +0.04 |
| CB1 | coverage | 0.14 | 0.99 | Man +0.20, Zone +0.19, Speed +0.15, Acceleration +0.13, Play Recognition +0.12, Agility +0.11 |
| CB1 | interceptions and breakups | 0.25 | 0.06 | Jumping +0.03, Catching +0.02, Ball Tracking +0.01 |
| CB1 | missed tackles | 0.04 | 0.13 | Tackling +0.13 |
| FS | coverage | 0.23 | 0.59 | Zone +0.17, Anticipation +0.13, Play Recognition +0.10, Agility +0.06 |
| FS | interceptions and breakups | 0.30 | 0.03 | Jumping +0.01, Ball Tracking +0.01, Catching +0.01 |
| FS | missed tackles | 0.04 | 0.11 | Tackling +0.11 |
| SS | interceptions and breakups | 0.30 | 0.06 | Jumping +0.03, Ball Tracking +0.02, Catching +0.01 |
| SS | missed tackles | 0.04 | 0.16 | Tackling +0.16 |
| MIKE | coverage | 0.12 | 0.54 | Zone +0.16, Speed +0.10, Agility +0.09, Acceleration +0.08, Man +0.07 |
| MIKE | interceptions and breakups | 0.13 | 0.02 | Ball Tracking +0.02 |
| MIKE | missed tackles | 0.07 | 0.11 | Tackling +0.11 |
| MIKE | pressures | 0.09 | 0.05 | Blitzing +0.05 |
| EDGE1 | pressures | 0.21 | 0.31 | Finesse Rush +0.08, Hand Use +0.07, Flexibility +0.06, Acceleration +0.05, Speed +0.04, Power Rush +0.02 |
| DT1 | pressures | 0.18 | 0.26 | Acceleration +0.07, Hand Use +0.06, Finesse Rush +0.05, Power Rush +0.04, Speed +0.03 |

The nickel corner, the strong safety's coverage and the Will read like the rows above them (`tools/value/vs_real.py` prints them all).

### Quarterback

- **In a clean pocket the engine matches real.** A step there is 1.89 points a game in real play and 2.20 at the top of the engine's range: arm, accuracy and decisions carry it.
- **Under pressure the engine paid nothing, and real football pays about half what the clean pocket does.** Two real passers differ by 1.02 points a game a step once the rush gets home (2023-25). Most of that goes with how good he is in a clean pocket (the two agree at 0.69 with the luck taken out, and his throws under pressure with his clean ones at 0.98); what is his own under pressure is about 0.73 a step, and most of that is avoiding the sack (0.60 a step, a third of it going with his clean play). Split a season's pressured plays in two and the halves agree at 0.27 (0.34 in a clean pocket). In these tables Pocket Presence (+0.04), Composure (-0.05) and Throw on the Move (+0.01) cancel out; the 12-10 tables read 0.19, and A/B tests on the NFL's typical team after lane D1 and the QB under pressure lane about 0.6 (`docs/match-engine.md`, "The passer under pressure"). The first read (1.85 a step, the halves at 0.54, the sack at 0.91) took 2022, whose sacks carry no pressure flag, so every pressured play that season was a throw or a scramble and the passers' seasons were spread by the year.
- **His legs pay nothing in the engine.** Real scrambles are worth 0.53 a step and designed runs 0.37. In the engine his Speed costs points.

### Running back

- **Running is about real**, 0.64 at the top of the engine's range against 0.55 with his line's share in it. Speed is a third of the engine's number, and it pays too much (section 5).
- **Catching pays the wrong way.** A good receiving back is worth 0.22 a step in real play (with his quarterback's share). In the engine his Catching and Route Running cost points, so a Christian McCaffrey type is worth less than a back who never catches.
- Ball security has no real step: real regulars' fumbles are all luck over a season (`ab_real.json`), so nothing to compare.

### Receivers and tight ends

- **Catching matches.** A step is 0.58 a game for a real receiver and 0.46 for a tight end, with the quarterback's share in it; the engine gives a receiver 0.60 to 0.88 and a tight end 0.52. Route running, speed and quickness carry it, hands after.

### Corners, safeties and linebackers

- **Ball skills pay almost nothing in the engine.** In real play the interceptions and breakups a good corner adds are worth 0.25 a step, more than the yards he saves (0.14), and a safety's 0.30 against 0.23. They are a skill of their own: a real corner's interception rate has almost nothing to do with the yards he gives up, and a corner who picks balls off one year does it again the next more often than one who gives up few yards keeps doing that. In the engine his hands (Catching, Ball Tracking, Jumping) are worth 0.03 to 0.06 a step, a twentieth of his coverage. The ballhawk who gives up some yards but takes the ball away, a Trevon Diggs type, can't exist.
- **Coverage pays well, but the real number can't size it.** Real charting counts yards on the balls thrown at a man, and a good corner is thrown at less, which no free file counts. So the engine's much bigger coverage step (0.54 to 0.99) is no verdict.
- **Tackling pays about three times what real misses cost** for corners and safeties (0.11 to 0.16 a step against 0.04), about one and a half times for linebackers, and about real for the line. Real charting counts only the misses: a sure tackler who still gives up yards after contact is not in it. So this is a flag, not a verdict (`GAPS.md`).
- **The linebacker's blitz is about real** (0.05 against 0.07).

### Pass rush

- **Edges and tackles are about real.** A step in pressures is 0.21 a game for a real edge and 0.18 for a real tackle; the engine's top of range is 0.31 and 0.26, and the engine's number also holds what those ratings do on run plays.
- **An edge's Power Rush pays a quarter of his Finesse Rush** (0.02 against 0.08 a step), a tackle's two thirds of it. No free file charts the moves, but the bull-rushing edge is as real as the speed rusher (a Khalil Mack type), so it stays a lane, beside the lineman's Anchor, the other side of the same fight.

## 4. The other levels

The same patterns hold at FBS, FCS and high school: a defensive back's hands pay a tenth to a twentieth of his coverage and his tackling about as much as his coverage, weight costs every receiver and defender, and a back's speed pays most (section 5). The value tables (VM1) give every level's numbers.

## 5. Body: size and speed

What an inch, 10 pounds or 0.1 s of forty is worth, points a game at the NFL. The engine's forty reads Speed and Acceleration (`game/roster.rs`, `forty`), so 0.1 s faster is 8 points of both. The real side holds the draft slot, so two men of the same talent are compared (`ab_real.json`).

| What | Engine | Real | What moves in real play |
| --- | --- | --- | --- |
| A quarterback 0.1 s faster | +0.08 | +0.03 | scrambles +0.25, sacks -0.22; designed runs not split by speed |
| A back 0.1 s faster | +0.43 | +0.10 | 0.13 yards a carry over expected (+0.18 at a designed run's yard) |
| A corner 0.1 s faster | +0.47 | -0.02 | yards a dropback he is on the field +0.014 (95% -0.024 to +0.051), so at most +0.04 a game counting the throws he takes away; targets a dropback +0.0025 |
| A back 10 lb heavier | -0.06 | -0.05 | +0.06 yards a carry after contact, -0.12 before it |
| A slot receiver 10 lb heavier | -0.15 | -0.01 | yards after the catch about the same |
| A corner 10 lb heavier | -0.13 | -0.01 | yards a target about the same, fewer missed tackles |
| A Mike 10 lb heavier | -0.08 | -0.01 | fewer missed tackles; more run stops, not in points |
| A defensive tackle 10 lb heavier | -0.10 | -0.04 | fewer pressures; what weight buys against the run has no free charting |
| An edge 10 lb heavier | -0.07 | -0.00 | pressures the same; more run stops, not in points |
| A quarterback an inch taller | +0.11 | -0.06 | middle-of-the-field completions slightly lower, batted balls the same |
| A slot receiver's arms an inch longer | +0.16 | -0.00 | deep catches the same; all catches lower, since longer arms are thrown deeper |
| An X receiver's arms an inch longer | +0.15 | -0.00 | the same |
| A corner's arms an inch longer | +0.05 | +0.03 | more breakups |

Read again 2026-12-20 on the tables measured 2026-12-14 (before the pass rush lane, `docs/match-engine.md`, "Weight in the pass rush"); the corner's speed row is new. The corner's speed row's real side was read again the same day by every dropback a corner is on the field, so the throws a faster corner takes away count (`data/real-world/cb_speed.json`): a faster corner is not thrown at less and gives up no fewer yards a dropback, at most 0.04 a game for 0.1 s. The engine's +0.47 is from before the travelling corner was fixed; on the same twin games it fell to about 0.32 (`docs/trials/corner-speed-trace.md`), and the nightly measure reads it again.

### Weight like for like

The weight rows above don't compare the same men. The engine's row moves a man's weight and keeps his ratings, so his forty slows 0.033 s every 10 lb at every position (`body.rs`, `forty_weight`). The real row holds the draft slot, and real heavier men at the same slot don't run 0.033 s slower: a corner runs 0.021 s slower, a slot receiver 0.018, a back 0.031, a linebacker 0.044, an edge 0.051 and a defensive tackle 0.060 (`data/real-world/forty_weight.json`, the combine 2005-2025). So the table below gives the engine's heavier twin the forty real heavier men at his position run at the same slot, at his own forty's worth on the same table (0.1 s is 8 points of Speed and Acceleration). Their bench was checked too: real heavier men at the same slot bench within a third of a rep of what the twin benches, under 0.01 a game, so it is left out. Bands: the engine's two noises, the real slopes' 95%. From `python3 tools/value/vs_real.py`, its last table.

| What | Engine, ratings held | His forty for 10 lb, engine / real at the same slot | Engine, like for like | Real | Verdict |
| --- | --- | --- | --- | --- | --- |
| A back 10 lb heavier | -0.06 | 0.033 s / 0.031 s | -0.05 ±0.02 | -0.05 ±0.07 | inside |
| A slot receiver 10 lb heavier | -0.15 | 0.033 s / 0.018 s | -0.07 ±0.02 | -0.01 ±0.02 | costs more than real |
| A corner 10 lb heavier | -0.13 | 0.033 s / 0.021 s | -0.08 ±0.02 | -0.01 ±0.03 | costs more than real |
| A Mike 10 lb heavier | -0.08 | 0.033 s / 0.044 s | -0.10 ±0.02 | -0.01 ±0.03 | costs more than real |
| A defensive tackle 10 lb heavier | -0.10 | 0.033 s / 0.060 s | -0.13 ±0.01 | -0.04 ±0.01 | costs more than real |
| An edge 10 lb heavier | -0.07 | 0.033 s / 0.051 s | -0.11 ±0.01 | -0.00 ±0.02 | costs more than real |

What it says:

1. **Weight, like for like.** Compared on the same men, a corner's 10 pounds cost 0.08 a game (0.13 with his ratings held; real 0.01), a slot receiver's 0.07 (0.15; real 0.01), and a back's are at real. What is left at the corner and the slot is speed, not weight: with his forty held a heavier corner costs nothing in the engine (`docs/trials/weight-lane-trace.md`), so the 0.08 is the 0.021 s real heavier corners do lose, at the engine's price for a corner's forty, 0.47 a game for 0.1 s (about 0.32 since the travelling corner was fixed) where real play shows at most 0.04, the throws a faster corner takes away counted (`docs/trials/corner-speed-trace.md`). The Mike, the tackle and the edge cost more like for like, since real heavier men there are slower than the twin: the Mike's cost is his job placement (the heavy Mike lane), and the tackle's and the edge's rows are from tables measured before the pass rush lane, so they are read again once the nightly measures them.
2. **A back's speed pays two to four times real.** 0.1 s of forty is worth 0.40 a game to an NFL back in the engine (FBS 0.35) and 0.10 to 0.18 in real play.
3. **A quarterback's speed costs a little where real play is about even.** The scrambles a faster real passer adds about pay for the sacks he takes, and designed runs come on top. The engine charges 0.06 a game for 0.1 s at the NFL and 0.18 at FBS.
4. **Size pays where real play shows nothing.** An inch on a quarterback is worth 0.07 a game in the engine, an inch of arm on a receiver 0.11 to 0.16. Real taller passers and longer-armed receivers do no better.
5. **A corner's arms are about real.**

## 6. Engine lanes added to GAPS.md

Each is its own engine lane (topic 6). None is built here; each waits for Cain's yes.

1. A quarterback's play under pressure pays nothing (the Composure entry, now with the real numbers and Pocket Presence). Built 2026-12-11 (the QB under pressure lane), with the real numbers read again.
2. A defensive back's hands pay almost nothing. Built 2026-12-25 (the catch point lane, `docs/match-engine.md`, "Who gets a hand on a thrown ball, and who holds it"): one team's corners and safeties 20 points better against 20 worse in all four hands ratings are worth 3.1 points a game (1.3 in the tables before), and a step in picks, read the way section 3 reads real ones, 0.24 for a corner and 0.17 for a safety (real 0.13 and 0.23). The tables read it at their next nightly measure.
3. Weight only slows a man (2026-12-20: compared like for like, section 5).
4. A back's speed pays two to four times real.
5. Size pays where real play shows nothing (a quarterback's height, a receiver's arms and height).
6. A defensive back's tackling pays three times what real misses cost (a flag: real charting counts only misses).
7. The jam at the line pays nothing (a corner's Press, a receiver's Release).
8. An edge's Power Rush pays a quarter of his Finesse Rush.
9. A lineman's Anchor and Strength pay little.
10. A linebacker's Play Recognition pays little.
11. A corner's Communication pays nothing.

Items 7 to 11 were one entry before (VM1's re-read of the skills every price reads). They have no free real number to size them: no free file charts the jam, the pass-rush moves, a lineman's blocks, a linebacker's fit or a busted coverage man by man. Each is a real skill real football pays, so each is a gap by the realism floor. A safety's Speed, on the old entry too, pays since the pass-rush lanes. The quarterback's speed and the back's hands already had their entries; both now carry the real numbers.

## 7. Questions for Cain

1. **Which real read should a lineman's worth follow?** Teams pay a starting edge almost half of a quarterback and a defensive tackle a third; PFF's charting credits them a seventh and a twelfth; the engine sits at the charting end (section 2). My proposal: the engine follows what happens on the field, so the charting, and the market's higher price for linemen comes from step 2, which reads the man past the 53 from the world's own players: if big men who can play are rarer there, as in real life, a lineman's worth to anyone grows by itself. The other way is an engine lane to make every lineman matter about twice as much on the field and a defensive tackle five times. An older check, `dynasty_check value`, holds the lines near the top by the markets (proposed in 2026-10, never confirmed); with the charting it would follow the charting too. My pick: the charting. **Cain: "yes", 2026-12-08** (first taken under his overnight proxy): the charting; the engine follows what happens on the field, and any market premium for linemen comes later from step 2's replacement reading.

## 8. What real data can't say

- **Linemen's blocking man by man.** No free file charts pass blocking or run blocking by man (PFF's grades are not free and can't be reached from the cloud).
- **The jam, run fits and communication.** Not charted in any free file.
- **Throws a good corner takes away.** Real coverage counts only the balls thrown at a man. For a corner's speed this is now read through every dropback he is on the field (nflverse participation, `cb_speed.json`); for his coverage ratings there is still no free read.
- **College and high school.** No free per-man charting below the NFL.
- **Hand size** is never read by the engine (already in `GAPS.md`), so there is nothing to compare.

## 9. Proposed, not confirmed

- **The pay read**: contracts active each season 2021-2025, one a player (his highest), the top 32 per starting slot as the starters; above a veteran minimum of 0.47% of the cap (2024).
- **What a yard is worth**: 0.06 points, between the expected points' slope on first and ten (0.049) and a designed run's (0.109).
- **What a missed tackle costs**: 6.8 yards, a real back's yards after contact against his broken tackles.
- **The engine's step adds a part's ratings** (the top of its range).
- **A fifth either side** of the real reads before a job is called outside them.
- **PFF's WAR** from PFF's published summary of 2020 (the top 32 at each position), the only season and positions it gives.

## 10. Measuring it again

1. `cargo run --release -p afm-tools --bin fit_check -- worth-spread crates/afm-engine/data/value` writes the starters' spreads (two seconds; rerun whenever the value tables are rebuilt).
2. `python3 data/real-world/scripts/value_real.py [download folder]` rebuilds `value_real.json` from nflverse (downloads about 250 MB the first time, then ten seconds).
3. `python3 tools/value/vs_real.py` prints the three tables.
