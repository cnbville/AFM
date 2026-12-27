# The value model, step 1: measure what wins

Design in progress with Cain, started 2026-12-05 (thread "Design how the world values players"). Every pick below is **proposed, not confirmed** until Cain answers its topic. All eight topics are settled. Cain agreed to the pilot, lane VM0, on 2026-12-06 ("agreed"); it is built and run ("VM0, the pilot: what it found" below). Cain agreed to VM1's three questions on 2026-12-07 ("agreed", below); VM1 is built and run ("VM1, the tables: what they found" below). Cain said yes to VM2 and then VM3 on 2026-12-07 ("yeah"); VM2 is built ("VM2, the engine against real: what it found" below) and VM3 is built ("VM3, measured again: how it works" below). Step 1 changes no game result and nothing in the world: it builds tables and a check.

## Why

The gap test on the developer's mindset (`docs/trials/gap-test-scouting-eye-unit-identity.md`, "The root cause") found that the world values players by one hand-set position overall (`positions.rs`, read 206 times in 61 files), which the engine never informs. Engine-measured fit is a small bolt-on per man. So evaluators differ only by noise, nobody values a man by what he does next to his teammates, no room has an identity, and nobody earns credit for seeing what others missed. Cain agreed to that root on 2026-12-05 and to treating it as its own issue.

The direction offered (proposed, not confirmed), in six steps:

1. Measure what wins, from the engine: worth by job, scheme, level and teammates, plus a skill-by-skill check of the engine against real football. **This doc.**
2. AI staffs, draft boards and the market read that model instead of the overall.
3. Each staff and club reads it through its own beliefs and philosophy.
4. Context: worth reads the teammates; a room's identity is stored; recruits weigh how they'd be used.
5. Credit: reputations as an evaluator and a developer.
6. Screens.

The overall stays on screen and as the services' and public's consensus.

## What is measured today

- `data/fit_values.csv` (lane SF11, 2026-11-21): what a point of each watched rating and of weight is worth in points a game, job by job, in each system. FBS only, on the typical team only, one straight line per rating, no teammates. Measured before the pass rush, tackle, second-level and quarterback-run lanes of 2026-11-25 to 27.
- `data/roster_values.csv` (lane SF10): what each call gains from the caller's own men, for the call lean.
- `ab_check`: one input moved for a whole position, against real NFL slopes (`data/real-world/ab_real.json`).

Nothing measures: a man's worth at the NFL, FCS or high school; curves (a 95 against an 85); height, arms, hands, the forty's pieces, tendencies, flaws and tools, Dynamic Links or chemistry; teammates (a blocking receiver beside a vision back, a doubled edge beside a gap tackle); worth against the man who would play instead.

From the moneyball table in the gap test (section 8): some ratings that carry real weight in the overall are paid nothing by the engine at their position (an offensive lineman's Strength, a tight end's Catching, a corner's Press, an edge's Power Rush), and some the overall barely weighs carry most of the engine's worth (a back's Speed, a tight end's Run Blocking).

## Topics

Each topic is brought to Cain on its own, problem first, with one question and a pick.

### 1. What worth is counted in, and against whom

- Counted in team points a game while he is on the field (scored plus kept off the board), never his own stats. So a man's pull on the defense counts as his: an edge who draws the double team is paid for the sacks his partner gets because of it.
- Proposed: worth counted above replacement at his job, as real front offices and WAR do. Replacement is the level's typical second man at his job (college: the typical backup there; the NFL: the typical man just past the 53). The table also keeps worth against the typical starter, so step 4 can read a roster's own backup.
- Kept two ways: worth "to anyone" (over the level-wide replacement: the market's number, the same for every team) and worth "to your team" (over his own team's next man up, read in step 4). A deep team values a man less than a thin one, as in real life.
- **Agreed** (Cain, 2026-12-06): "agree, but make sure every valuable attribute is taken into account". So topic 2 covers every input, and topic 6 makes sure a skill real football values is not left at zero.

### 2. Every input the engine reads

All 67 ratings, the body (height, weight, arms, hands, the forty's pieces), the 15 tendencies, flaws and tools, Dynamic Links and chemistry. An input the engine never reads gets worth 0 and goes to topic 6's list. Realism is the floor, so no question here.

### 3. Curves, not lines

Worth measured along each input's range, from the level's replacement to its best, so a 95 is not read as an 85 plus ten more of the same. Moves wide enough to see the curve, fitted as a curve. No question here.

### 4. Teammates

Every man is moved at once in every game (as SF11 does), so how two moves work together comes out of the same games.

- Every pair on the same side, not only the pairs football points to (the blockers and the carrier, the rushers together, the rush and the coverage, the passer and each receiver), so a pairing nobody thought of can still show up. That is two men's inputs and one man's own two inputs (a tall receiver's height with his ball skills). On SF11's 316 watched skills it was about 22,800 pairs between men; on topic 2's full list (about 90 inputs for each of the 12 jobs a side, before flaws and tools and Links) it is more than a million.
- The room's shape too: a group's skill read as a group for the man it serves (the receivers' blocking for the back, the line's pass blocking for the passer).
- Read from each game and its flipped twin added together. SF11's difference cancels pairs and curves exactly, so the slopes stay as they are, and a pair comes from the twins' sum against the product of its two moves.
- At SF11's bar (2.5 of its noise) about 1 pair in 80 looks real by luck, so the bar rises with the number of pairs tested to keep those few, and every pair that passes gets a second test of its own on new games (both moved, each alone, neither). It counts only if it holds.
- A pilot on FBS sizes the noise, the games, the bar and the second tests before the full run. Its cost is asked first.
- **Agreed** (Cain, 2026-12-06): "agreed": every pair, not only the linked ones (my pick).

### 5. Levels and schemes

One table per level (high school, FCS, FBS, NFL), every system as today. No question here.

### 6. The engine against real football, skill by skill

Each input's worth by position against real evidence (the real slopes in `ab_real.json`, positional value from the real draft and contracts, play-level charting). The engine is the world's truth, so a skill real football pays and the engine doesn't is an engine gap for `GAPS.md` and its own engine lane, never patched in the table. The value table always shows what the engine pays.

- Known today from the fit table (2026-11-21, before the pass rush, tackle and quarterback-run lanes, so some may pay now): about nothing for an offensive lineman's Strength (and a tackle's Anchor), a tight end's Catching, a corner's Press, Ball Tracking and Communication, an edge's Power Rush and a receiver's Release. Height, arms, hands, tendencies, flaws and tools and Dynamic Links were never priced.
- **Agreed** (Cain, 2026-12-06): "fix the engine". Not a borrowed real-world number.

### 7. Measured again with the engine

Every table carries the engine commit it was measured on. Today nothing measures a table again on its own: the world's fit table is from 2026-11-21, and about ten lanes since have changed play (EG6, EG7 and the realism audit's items 1 and 3), so the world still prices men by that day's engine (`GAPS.md`, "Tables measured before the even run block and the block's bend").

- A nightly run measures every table again when the engine changed that day and lands them on green for the next app build, as Full tests run nightly. A lane meant to make a skill pay (topic 6) measures that skill itself before it merges.
- **Agreed** (Cain, 2026-12-06): "once a night" (my pick).

### 8. Nobody in the world sees it

The measured model is the world's truth. Staffs, services and you read it through your own eyes (step 3). Exact values only in debug and trial tools, as potential is. No question here.

## Build plan (proposed, not confirmed)

All eight topics are settled: 1, 4, 6 and 7 by Cain, while 2, 3, 5 and 8 needed no question. Step 1 is built in four lanes, each in its own fresh thread, in this order. Nothing in the world reads the tables until step 2.

| Lane | What it builds | After |
| --- | --- | --- |
| VM0, the pilot | `fit_check values` grows into the value measure, on FBS. Every input topic 2 lists is moved on every watched man in every game: the ratings, the body and the tendencies, with flaws and tools and Dynamic Links switched on or off. Each game has its flipped twin. The slopes come from the difference as today, and the curves and pairs from the twins' sum. Worth is read above the typical backup at his job (`synthetic::typical_at`, depth 1) and against the typical starter. The pilot sizes each input's noise, the games each table needs, the pairs' bar and how many second tests that leaves. | Cain's go on its cost |
| VM1, the tables | The full measure at each level (high school, FCS, FBS, NFL) and in every system, at the pilot's sizes. At the NFL, replacement is the typical man just past the 53. Every pair that passes gets its second test on new games (both moved, each alone, neither), and the room's shapes are read. The tables go in `crates/afm-engine/data/` with the engine commit on each, plus a plain report for debug and trial tools only (topic 8). | VM0, and its cost asked |
| VM2, the engine against real | Each input's worth by position is set against real evidence (`data/real-world/ab_real.json`, positional value from the real draft and contracts, play charting). Every skill real football pays and the engine doesn't goes to `GAPS.md` as its own engine lane (topic 6). | VM1 |
| VM3, measured again | A nightly workflow, like Full tests. When the engine changed that day, it measures every table again and lands them on green for the next app build (topic 7). | VM1 |

### VM0, the pilot: what it found (2026-12-06)

Built as `fit_check worth` (`crates/afm-tools/src/fit/worth.rs`) with its workflow `value-check.yml`, and run on main `d0b7959` plus the tool: 200,000 FBS games on seed 151 on GitHub (35 minutes of games on 4 cores, 70 with the build), and 16,000 games at the NFL, FCS and high school to size their noise and speed. Every one of the 24 watched men had all 2,637 inputs moved in every game: the 67 ratings, height, weight and arms, the 15 tendencies, chemistry, consistency, temperament and recovery, the 12 Dynamic Links and every flaw and tool his position can carry. A game player carries no hand size, so the engine never reads hands (`GAPS.md`); the forty's pieces are his Speed, Acceleration, Agility and Flexibility, so the ratings price them. The raw tables are in the project folder at `afm/value-model/vm0/`.

**Noise.** How far a reading can be off by luck (one noise), in points a game, at 200,000 FBS games:

| Input | A typical move | Noise |
| --- | --- | --- |
| A rating | 10 points | 0.019 |
| Height, weight, arms | an inch, 10 pounds | 0.021 |
| A tendency, a hidden trait | 4 steps | 0.026 |
| Chemistry | a fifth of its range | 0.031 |
| A flaw or tool | on against off | 0.073 |
| A Dynamic Link | on against off | 0.099 |
| A job's typical starter above the next man up | | 0.08 to 0.16 (the fullback 0.24, on the field least) |

182 inputs pay past 4 of their noise (luck alone would give none): 164 ratings, 9 tendencies, 7 body numbers, the quarterback's consistency and one Link (a back's Battering Ram, +1.0 points a game). No flaw or tool and no chemistry pays past its noise. A flaw or tool is worth up to 5 points of its owner rating in its own situation, a few hundredths of a point a game, so one by one they are too small for this measure at any size.

**What a typical starter is worth above the next man up** (FBS, points a game): QB +3.8, Will +2.0, the corners +1.6 to +1.7, Mike +1.6, strong safety +1.3, slot +1.0, free safety +1.0, the other receivers, tight end, back, line and edges +0.6 to +0.9, Sam +0.5, fullback +0.2. The next man up is the typical man past the position's watched jobs on the level's depth charts (the second quarterback, as `synthetic::typical_at` depth 1, then the fourth receiver, the sixth offensive lineman, the fourth linebacker and corner), from the 64 teams the level's typical men come from.

**Bends.** Of 2,160 inputs read along a range, 12 bend past 3 of their noise (luck alone gives 6) and none past 4. Inside the moves (a rating 20 points either way of the typical starter) the engine pays almost every input in a straight line. At 20 points out a bend would need to be worth about 0.2 points a game to show.

**Pairs.** 1,737,196 same-side pairs were tested. At every bar the count matches luck alone: 4,692 past 3 of their noise (luck 4,690), 121 past 4 (110), 17 past 4.5 (12), 1 past 5 (1). The one past the bar is an edge's tendency to bounce with the other edge's short kicking accuracy: luck. So no two inputs on a side work together in this engine by more than about 0.09 points a game for two 10-point moves. The nearest real-looking one is the quarterback's arm with his deep accuracy (4.9 noises). The bar that leaves about one lucky pass among 1.7 million pairs is 5 noises; at 200,000 games that is 0.09 points a game for two 10-point rating moves, and it shrinks with the square root of the games.

**Games a table needs** (confirmed by Cain 2026-12-07: every job's worth above the next man up to ±0.1 points a game, a rating's 10-point move to ±0.02). The job's worth decides it; the fullback is the hardest.

| Level | Seconds a game on 4 cores | Games, every job to ±0.1 | Games, a rating's 10 points to ±0.02 |
| --- | --- | --- | --- |
| FBS | 0.0104 | 1,180,000 | 185,000 |
| FCS | 0.0104 | 960,000 | 214,000 |
| NFL | 0.0099 | 950,000 | 176,000 |
| High school | 0.0081 | 610,000 | 167,000 |

A system's own table sees only its own games (a fifth of them for each offense), so a full table for every system needs five times as many. Pooling the systems as SF11 does (they share one worth unless they differ past their noise) needs no more.

**VM1's cost** (asked of Cain): the four levels at the sizes above, with the systems pooled, are about 3.7 million games, about 10 hours of one 4-core machine; the pairs come from the same games, their bar falls to about 0.04 points a game for two 10-point moves, and a second test costs minutes a pair. Every system's own full table instead is about 51 machine-hours. GitHub's machines are free for this repository and run side by side, so either runs as shards on several machines (about 2 hours, or about 3 for every system's own table); VM1 builds that sharding (each machine keeps its sums, one job adds them).

**Flaws and tools** (confirmed by Cain 2026-12-07): price each through its owner rating's worth at the job and how often its own situation comes up, since one by one they sit under any measure's noise.

### VM1, the tables: what they found (2026-12-07)

Built as `fit::tables` (`crates/afm-tools/src/fit/tables.rs`; `fit_check worth-shard`, `worth-read`, `worth-situations`, `worth-second`, `worth-second-join` and `worth-tables`) with the Value check workflow on 16 machines, and run on engine `0356a57` (main `1d07e8f` plays the same): FBS 1,200,000 games, FCS 1,000,000, the NFL 1,000,000 and high school 640,000, 12.4 machine-hours of games, about 2¾ hours on GitHub with the builds and the second tests (3.9 million games more). The tables are in `crates/afm-engine/data/value/` with the engine commit on each file, the plain report with every number in `docs/value-tables.md`, and the raw reads in the project folder at `afm/value-model/vm1/`.

- **Both targets are met at every level.** Every job's worth above the next man up is within ±0.10 points a game and every rating's 10 points within ±0.010. At the NFL the worth above the man past the 53 is within ±0.06 to ±0.19; getting it to ±0.1 would take about 3.7 times the NFL games.
- **What a typical starter is worth above the next man up** (FBS and NFL, points a game): the quarterback +3.7 and +3.6 (+9.0 above a man past the 53), the Will +2.0 and +1.5, the Mike +1.6 and +1.5, the corners +1.5 and +1.4 to +2.0, the strong safety +1.2, the slot +1.0 and +1.2, the other receivers, tight end, back, edges and tackles +0.5 to +1.0, the guards and center +0.4 to +0.7, the defensive tackles +0.5 to +0.6 and +0.3, the Sam +0.2 and +0.4, the fullback +0.2. High school corners are worth nothing above the fourth corner (the report's section 3 says why).
- **What the engine pays the wrong way**, for VM2: a quarterback's Speed and Composure and a back's Catching and Route Running cost points; a corner's Press, a receiver's Release and a corner's Communication pay about nothing, and an edge's Power Rush a quarter of his Finesse Rush (the report's section 5, `GAPS.md`).
- **Systems:** most inputs pay the same in every system, with a few dozen real differences per kind, the most at the NFL (the slot +0.58 a game in the spread option, the corners +0.4 in man pressure and -0.3 in Cover 2).
- **Bends:** 10 to 24 a level past the bar, about one of them by luck. Most are on the quarterback (a strong arm and medium accuracy pay less the better they get) and on speed in the slot (a fast man's next step pays more).
- **Pairs and rooms:** every same-side pair (1,737,196 a level), every room's input with each other man's and every room's spread was tested; 58 passed their bar and 39 of them hold on new games. At every level the quarterback's arm with his deep accuracy (+0.08 to +0.13 points a game for 10 points of both) and, the other way, his short with his medium accuracy (-0.05 to -0.06); the corners' room (+0.04 to +0.065 when all three are 10 points better in man coverage: the passer goes after the worst); speed with acceleration in the slot; tackling with lower body strength in the nickel. The 19 that don't hold are luck: seven of them read exactly nothing on new games, because one of the two is never read at that job.
- **Flaws and tools:** 153 to 155 a level priced; none is worth a tenth of a point a game (the biggest, a quarterback's pump fake, +0.09). Read straight from the games they come out at about two thirds of their price; 9 are never tagged on the tape, so they have no price (`GAPS.md`).
- **Choices made in the build** are at the report's end, proposed, not confirmed.

### VM2, the engine against real: what it found (2026-12-07)

Built as `fit_check worth-spread` (how far apart each level's starters are in every input, `crates/afm-engine/data/value/spreads.csv`), `data/real-world/scripts/value_real.py` (`data/real-world/value_real.json`: what each play result is worth in real points, a step in each part of a real regular's game, real pay and the draft by job, PFF's WAR) and `tools/value/vs_real.py` (the tables). The plain report is `docs/value-vs-real.md`. All at the NFL: real per-man charting is free only there.

- **Jobs:** every job's worth sits inside what real football shows, a fifth either side, except the defensive tackle and the free safety, at the floor. The quarterback over his backup is 3.6 points a game in the engine and 4.7 in real play (each team's starter against the fill-ins who played). The real reads disagree about the lines (pay and the draft put an edge at about half a quarterback and a defensive tackle at a third; PFF's charting at a seventh and a twelfth), and the engine sits at the charting end. Which read the lines follow is question 1 below (the charting, decided under Cain's proxy on 2026-12-08).
- **Skills:** a passer in a clean pocket, a back's running and a receiver's catching match real. Real football pays and the engine doesn't: a passer under pressure (1.85 points a game a step, as big as the clean pocket; the engine about 0; read again 2026-12-11 on 2023-25 alone, since 2022's sacks carry no pressure flag: 1.02, 0.73 of it his own under pressure, and the engine about 0.6 after lane D1 and the QB under pressure lane, `docs/match-engine.md`, "The passer under pressure"), a defensive back's hands (interceptions and breakups 0.25 to 0.30 a step, a skill of its own; the engine a tenth to a twentieth of his coverage), a back's catching (0.22; the engine -0.14) and a passer's legs (0.90; the engine about 0). A defensive back's tackling pays about three times what real misses cost (a flag).
- **Body:** weight only slows a man in the engine (a corner -0.12 a game for 10 pounds, real -0.01; a defensive tackle -0.09, real -0.03, the cause of his low job worth); a back's 0.1 s pays 0.40 against 0.10 to 0.18; an inch on a passer and an inch of a receiver's arm pay where real play shows nothing; a back's weight, an edge's weight and a corner's arms match.
- **Engine lanes in `GAPS.md`:** eleven, each its own (topic 6): play under pressure, a defensive back's hands, weight, a back's speed, size, a defensive back's tackling (a flag), the jam at the line, an edge's Power Rush, a lineman's Anchor and Strength, a linebacker's Play Recognition and a corner's Communication. The last five have no free real number to size them (no free file charts the jam, the moves, blocks, fits or busts man by man); each is a real skill, so each is a gap by the realism floor.
- **Choices made** (the yard's worth, the pay read, the fifth either side) are in the report's section 9, proposed, not confirmed.
- **Question for Cain** (asked 2026-12-07): which real read a lineman's worth follows. My pick: the charting, with the market's higher price for linemen left to step 2, which reads the man past the 53 from the world's own players. **Cain: "yes", 2026-12-08** (first taken under his overnight proxy): the charting; the engine follows what happens on the field, and any market premium comes later from step 2's replacement reading.

### VM3, measured again: how it works (2026-12-08)

Built as the Value check workflow's nightly run (`.github/workflows/value-check.yml`), `fit_check worth-prints` (`crates/afm-tools/src/fit/tables.rs`, `prints`) and `tools/value/nightly.py`. How it works, job by job: `docs/reference/how-it-works/value-tables.md`. What each night moved: `docs/value-tables-log.md`.

- **When.** Each night at 04:23 UTC, after Full tests. When no code the measure reads changed since the last night's check (the crates, the real data, the tool and the Cargo files; the tables left out), it stops there.
- **Which levels.** It plays the measure's first 4,000 games at every level as the machines do and prints them bit for bit, with the setup (every watched man's numbers, the men who would play instead, the measure's own code) and the flaws' and tools' situations. A level whose prints match the ones its tables were measured on (`crates/afm-engine/data/value/measured.csv`) would come out the same, so only a level whose prints changed is measured again. A change that alters fewer than about one game in 4,000 can slip past; it moves no table past about a thousandth of a point a game.
- **The measure.** VM1's, at VM1's games and seeds, for those levels. The same seeds mean a small engine change leaves most games as they were, so what it moved reads sharper than two separate runs would.
- **Landing.** The new levels' rows replace theirs and the other levels keep theirs, each table's first line naming every level's engine. They land on main as a commit of their own, as the patch notes do, when every level read, the second tests finished and the check passed; the next app build carries them. Nothing lands from a branch, from a run at less than the full games, or when something else wrote the tables on main after the commit measured.
- **What moved.** Each landing puts an entry at the top of `docs/value-tables-log.md`: the engine before and after with the commits between them that touch the games, every job before and after, the inputs that moved past 4 of their noise (with how many luck alone would give), the pairs and rooms that now hold or no longer do, and the flaws and tools that moved.
- **A lane meant to make a skill pay** (topic 7's second half) runs Value check by hand on its branch: `changed` measures the levels the branch changed against main's tables, and the run's page shows what moved; `watch` names rows to show whatever they did, and `scale` makes it cheaper and less sure.
- **Cost.** Nothing on a night when no code changed; about 45 minutes of two machines when code changed and no level's games did; when levels changed, their share of a VM1-sized run (all four about 2¾ hours, at most 14 machines at once so the other workflows keep room).
- **Choices made under Cain's proxy** (2026-12-08, proposed, not confirmed): (1) only a level whose prints changed is measured again, since the others would come out the same; (2) "on green" is the night's own check (every level read, the second tests finished, the files whole), and the tables land as a commit of their own like the patch notes, because a pull request opened with the repository's own token starts no CI; (3) a reading up to 1.5 times less sure than agreed lands with a line in the log, more keeps the night off main; (4) 04:23 UTC, after Full tests; (5) at most 14 machines at once; (6) VM1's seeds every night, so a small change reads sharper; (7) a change to the measure's own code counts as a change, since it reads the same games differently.

### Cost

- **VM0:** one build thread, then about as many games as SF11's table: 200,000 FBS games, about 40 minutes on 4 cores. Moving every input costs no time in a game; only the stored rows grow, to about 2 GB. It runs on GitHub's machines from a workflow like Coach check's, so about an hour with the build.
- **VM1:** four levels at the pilot's sizes, plus the second tests. The pilot sizes it, and its cost is asked before it runs.
- **VM3:** one VM1-sized run on each night the engine changed, for the levels whose games changed (see "VM3, measured again: how it works" above).

## What step 1 does not do

No world reads it yet (step 2 on), no screens, no change to any game.

## Carried to step 2

Problems found after step 1 whose fix is step 2's: the world reading the tables in place of the overall. Each is kept here so step 2's design starts from them.

### Safeties' and linebackers' hands (engine gaps list item 16, agreed 2026-12-09)

- **The problem.** A head coach places each new class by every spot's overall (`athlete.rs`, `place_class`, through `fits` and `overall_for`), and a staff moves a man the same way later (`better_position`). A safety's and a linebacker's overall give Catching no weight (`positions.rs`; a corner's 0.3, a receiver's far more). So a boy with good hands scores nothing extra at safety and goes to receiver or corner, and the men left at safety carry almost none: on world seed 321 a safety's Catching is 9.1 at FBS (the typical starter's 48.6), 16.2 on the NFL clubs (64.8) and 6.4 in high school (30.1); linebackers 19.8, 29.4 and 10.0 (43.6, 58.5, 27.4). The engine reads a defender's Catching for a pick (`scrimmage::ball_hands`), so the world's picks are short at every level (FBS 1.9% of throws, real 2.6%; NFL clubs 1.9%, real 2.3%). Moving the high school safeties and linebackers to the typical man's hands lifts picks from 1.3% to 1.5% (`GAPS.md`, "A world's safeties carry almost no hands").
- **The fix (agreed).** No hand-set Catching weight goes into the overall. Step 2's placement and position moves read what a man is worth at each job from the tables, where a safety's and a linebacker's Catching is already a watched input at every level (`crates/afm-engine/data/value/inputs.csv`). A boy then goes where his whole game, hands included, wins the most.
- **What it waits on.** Today the tables pay a safety's Catching 0.005 to 0.024 points a game for 10 points at the four levels, within three of its noise of nothing, against 0.13 to 0.37 for his Zone Coverage; a linebacker's 0.00 to 0.017. That is the engine gap "A defensive back's hands pay almost nothing" (`GAPS.md`; real play pays a safety's interceptions and breakups 0.30 a step), its own engine lane under topic 6. So the order is: that lane makes the hands pay, the nightly measure (lane VM3) prices them, then step 2 places by them. Step 2 built before the hands lane would still leave safeties without hands (proposed, not confirmed).
- **The hands lane is built** (2026-12-25, the catch point lane; `docs/match-engine.md`, "Who gets a hand on a thrown ball, and who holds it"). It found a second cause of the missing hands, in the player maker: a skill only a rival spot uses gave way without end until a boy's own spot was his best one, so one point of overall too many cost a safety 30 points of Catching (`athlete.rs`, `best_spot`). A safety now keeps the hands he was born with. What is left for step 2 is where a boy with good hands plays, since a safety's overall still gives Catching no weight.
- **How step 2 checks it** (proposed, not confirmed). On a world built with step 2: safeties' and linebackers' Catching against the level's typical starter at each level, and picks of throws against real (`hs_games.json`, cfbfastR, nflverse). The test leagues draw safeties with the typical man's hands, so the lanes that sized picks on them (SF5, SF6) are read again on the world's own teams then.

### Linebackers' jobs (Cain's yes 2026-12-26, built 2026-12-27)

- The Mike's, the Will's and the Sam's ratings come from the games now, not from hand-written lists (`crates/afm-engine/data/spot_values.csv`, `fit_check backers`; `docs/match-engine.md`, "Each linebacker job's rating from the games"). Staffs seat the three by what a job is worth over a game.
- Left for step 2: who the three starters are, and every other position's jobs, still come from the overall and its lists.

## Cain's answers

- **Topic 1, 2026-12-06:** agreed: worth in team points a game above replacement, both "to anyone" and "to your team", on the condition that every valuable attribute is taken into account. Before agreeing he asked how an okay starter differs from an elite one (the size above replacement: about +1 against +4 and up, as WAR reads), how it scales for good and bad teams (the two numbers), and to see it on the real screens: the mock-ups are on the canvas https://claude.ai/artifact/Xd26f5DoPLX7Hz1hnjfWV8 and the real Attributes tab with worth drawn in is in the project folder at `afm/value-model/` (Louisville save, today's measured slopes, a guessed replacement mark). That screen showed the root: today's strip calls a corner's Communication his best skill, and the engine pays it nothing at his job.
- **Topic 6, 2026-12-06:** "fix the engine": when a skill real football values pays about nothing in the engine, it gets an engine fix in its own lane, and the value table keeps showing what the engine pays, never a borrowed real-world number (my pick, his answer).
- **Topic 4, 2026-12-06:** "agreed": every pair on the same side is tested, not only the pairs football links, and a pair that looks real gets a second test before it counts (my pick, his answer). Before agreeing he asked for a plainer explanation ("Can you give me a more normal explaination"), what finding the pairs would bring, and how he would see them in the game. The mock-ups on the real screens are in the project folder at `afm/value-model/`: `pairs-depth-defense.png` (lines between men who make each other better; a man alone against with his unit), `pairs-depth-offense.png` (who holds a man back) and `pairs-board-roster-fit.png` (a recruit's worth to a typical team against his worth to you, and who helps or holds him back). Their numbers are made up; the stories come from the Louisville save's real ratings. The screens themselves are step 6's, not decided here. The count he was shown (about 23,000) was SF11's skills only; topic 2's full list makes it more than a million, told to him the same day.
- **Topic 7, 2026-12-06:** "once a night": every table is measured again on any night the engine changed and lands on green for the next app build; a lane meant to make a skill pay measures that skill itself before it merges (my pick, his answer). The example he was shown: the world's fit table is from 21 November, and about ten engine lanes changed play after it.
- **VM1, 2026-12-07:** "agreed", after the pilot's findings in plain words, to all three (my picks, his answer): (1) the systems share one table, the way SF11 pools them, and a system gets its own numbers only where it plays differently past its noise (about 3.7 million games at the four levels, about 2 hours on free GitHub machines in shards); (2) flaws and tools are priced through their owner rating's worth at the job times how often their own situation comes up, not one by one; (3) the targets: every job's worth above the next man up to within a tenth of a point a game, and a rating's 10-point move to within 0.02. So the pilot's sizes in "Games a table needs" are confirmed.
- **VM2, 2026-12-08:** "yes": a lineman's worth follows the charting (what happens on the field, PFF's read), not the market; the market's higher price for linemen comes from step 2, which reads the man past the 53 from the world's own players (my pick, his answer; `docs/value-vs-real.md`, section 7).
- **Step 6, the Attributes tab, 2026-12-13:** "agreed on the screen questions" (thread "Show what each attribute is worth"), the six asked with Cain's own example, a run-blocking guard who is weak in body in a heavy run scheme: (1) each skill in play shows what 10 more points add at his job, in points a game; (2) a "why" hover: what the engine does with the skill at his job and how often it changed his snaps, measured each night with the tables; (3) his whole worth at the job in your systems, with a menu for the others; (4) Compare splits the worth gap skill by skill; (5) without the sandbox's truth switch the coordinator's word (A lot, Some, Little), exact numbers only with it on. (6), starting the agreed engine lanes "Anchor and Strength" and "Weight" first, waits for more usage ("leave the world for when we have more usage available"). Built 2026-12-13 (`crates/afm-game/src/lane_ratings/attrs/worth.rs`; how it works in `docs/reference/how-it-works/value-tables.md`, "On the Attributes tab"). Its picks, proposed, not confirmed: the words' bars (a skill "A lot" at 40% or more of the job's most valuable skill in play, "Some" at 12%, "Little" below or inside two noises of nothing; his whole worth's words by his worth against the typical starter's, 1.35, 1.1, 0.9 and 0.5 of it; Compare's "a lot" at a gap of a quarter of the typical starter's worth, "some" at 8%), the job from his listed spot (a guard is the right guard, a 3-4 nose the first tackle, an outside linebacker the Will), your level's table and your installed systems where you have a team, the small colleges on the FCS table, and the engine's reads on 96 games a level.
