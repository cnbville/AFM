# Playstyle as what drives growth (Open development), measured

2026-12-26, thread "Make playstyle shape player growth" (D17 in `docs/design/gen-2-decisions.md`). How the rule works: [open-development.md](../reference/how-it-works/open-development.md#what-he-does-is-what-he-becomes). This page says why it is there, how its size was chosen, what it does to one man and to a league, and what the runs found that had to be fixed first. Every size here is Claude's pick under Cain's proxy of 26 December, proposed, not confirmed.

## The question

Cain: "when i created the gen 2 is speficically wanted playstyle to matter"; "it's the groundwork of the entire "no ceiling" aspect"; "It needs to be the [...] driving point". Two uses of the same man have to make two different players, at every position, and the league around him has to stay as real as it was.

## Why it was missing

- The research had it (`docs/design/gen-2/development.md`, E1 and E2): the same passer under two call sheets became two passers, in 72 of 72 pairs.
- The open patch switched off learning from plays for all 56 taught skills, so that the same work wouldn't be paid twice (`results/mod.rs`, `apply_in`), and nothing took its place.
- The integration filled the hole with one equal lesson for every skill of a position, sized by snaps alone (`training/mod.rs`, `reps_land`; `training/instruction.rs`, `everyday_work`). The drill a staff picked read neither its scheme nor the man's role.
- No test asked whether two men used differently end up different. Two do now (`training/jobs/tests.rs`, `the_same_man_becomes_what_he_does`, `his_role_moves_him_as_far_as_a_focus`).

## The size

One number sets how far apart two uses drive two men: the most a skill can get against the usual man's (`MOST`). The rest of the curve follows from it.

- The research's curve stopped at 2. On it a back thrown to six times as often as another came out three points better at catching after three seasons, less than half of what one focus gives. That isn't a driving point.
- At 4, a man's role moves the skills it is about as far as a focus does: 12 points against 11 after three years as a college starter, on average over two uses of one man at every position (`his_role_moves_him_as_far_as_a_focus`).
- Twenty years of real pros say the same, with a wide margin. nflverse, 2006 to 2025: how much a man's results in a kind of play moved from one year to the next against how much more than his peers he did it, about 1.7 rating points a year for one more usual man's worth of use, give or take 3.1. The rule at 4 gives a pro in his middle twenties 0.9. Results a year apart are mostly luck, so this checks the direction and rules out a size several times as big; it can't choose between 2 and 4 ("Real players", below).
- Coordinators' view of practice agrees: a team period is run by role, and the part of a week every man at a spot does together is about a quarter (`SAME`).

## How it was measured

Everything below runs the game's own code: the match engine, the practice week, Monday's lessons, the staff's drill, fading, age, coaches and own hours.

- **A closed league.** 32 teams that play a full season on the engine, practice every week, grow, age, leave and are replaced by a class, for twelve seasons at each of the five levels. Every man learns from his own plays. The same league without the rule stands beside it.
- **The same man used two ways.** 60 men a spot, copied, each copy living one role for years: from high school at 14, from a college start at 18, from an NFL start at 23, to 34. The two roles are real ones of the engine's games: the tenth of a level's regulars used most one way and the tenth used most the other. Starters, backups, and men who change role at 25.
- **The whole world.** Full-size Gen 2 worlds with every team at every level and every game on the engine, the same world played twice: with the rule, and with everybody at a spot learning the same.
- **Real players.** The NFL's play-by-play of 2006 to 2025: who was used how, and what he did better a year later.

## One man, two roles

The same college freshman, 60 of each, used one way or the other for four years. "Apart" is the average gap over every skill his spot is taught.

| Spot | One use / the other | Overall at 22 | Apart a skill | What each is better at | Apart a skill at 28, from 14 |
| --- | --- | --- | --- | --- | --- |
| QB | deep passer / short passer | 69.1 / 69.0 | 5.2 | Deep Accuracy 79/61, Touch 74/66; Short Accuracy 68/77 | 8.7 |
| QB | runner / pocket passer | 68.5 / 69.2 | 6.8 | Ball Carrier Vision 80/54, Leg Drive 78/54; Medium Accuracy 69/75 | 14.9 |
| RB | power back / receiving back | 69.6 / 67.9 | 6.9 | Leg Drive 68/57, Ball Carrier Vision 70/62; Catching 54/63, Ball Tracking 53/62 | 11.8 |
| RB | inside runner / outside runner | 68.6 / 69.0 | 3.4 | Leg Drive 65/60; Elusiveness 64/71 | 6.9 |
| WR | deep threat / slot | 70.7 / 70.3 | 4.7 | Ball Tracking 73/63, Body Control 74/66; Ball Carrier Vision 58/69, Elusiveness 66/76 | 10.1 |
| WR | first read / blocker | 71.8 / 68.1 | 6.8 | Catching 74/64, Elusiveness 74/64; Blocking in Space 60/65, Run Blocking 55/61 | 13.4 |
| TE | inline blocker / receiving end | 65.4 / 68.4 | 11.2 | Run Blocking 72/63, Pass Blocking 70/62; Catching 63/80, Ball Tracking 58/81 | 21.4 |
| OT | gap run team / zone run team | 70.7 / 70.8 | 5.2 | Anchor 75/65; Blocking in Space 59/71 | 10.4 |
| OT | run-first team / pass-first team | 70.3 / 71.1 | 3.5 | Run Blocking 72/66; Pass Blocking 69/76 | 8.1 |
| IOL | gap run team / zone run team | 67.7 / 67.9 | 5.2 | Anchor 73/64; Blocking in Space 57/69 | 10.0 |
| IOL | run-first team / pass-first team | 67.6 / 67.8 | 3.6 | Run Blocking 72/66; Pass Blocking 64/71 | 7.3 |
| Edge | speed rusher / run end | 69.0 / 68.8 | 3.4 | Finesse Rush 74/64; Power Rush 69/74, Block Shedding 64/68 | 6.2 |
| Edge | power rusher / finesse rusher | 68.9 / 68.7 | 2.5 | Power Rush 76/65; Finesse Rush 64/73 | 4.6 |
| DT | pass rusher / run stuffer | 68.2 / 68.8 | 5.3 | Power Rush 72/65, Anticipation 68/60; Block Shedding 67/74, Traffic 64/70 | 9.1 |
| LB | coverage man / blitzer | 66.2 / 65.8 | 4.3 | Block Shedding 66/62; Blitzing 53/84 | 6.1 |
| LB | run stopper / coverage man | 66.5 / 65.6 | 5.1 | Block Shedding 68/61, Anchor 67/60; Zone Coverage 64/70, Blitzing 62/72 | 10.3 |
| CB | man corner / zone corner | 69.2 / 67.1 | 6.5 | Man Coverage 79/58, Press 70/56; Zone Coverage 59/71 | 13.7 |
| S | box safety / deep safety | 67.4 / 66.9 | 5.7 | Man Coverage 78/67, Blitzing 70/59; Zone Coverage 66/73 | 12.9 |
| K | long kicks / short kicks | 63.7 / 65.0 | 4.5 | Kickoff Technique 64/58; Short Kick Accuracy 62/69 | 6.7 |
| P | open field / pin punts | 65.2 / 65.3 | 0.3 | nothing: both kinds of punt teach the same leg | 0.4 |

- On average 5.0 points a skill after four college years, 9.6 from 14 to 28, 2.4 from an NFL start at 23 to 28. A grown man changes slower, as real ones do.
- The two are about as good as each other overall. A role changes what a man is, not how much he learns.
- Without the rule every row is 0: two copies of a man stay the same man for life, whatever they do.

## Starters, backups and a change of role

- **The rule is the same for both.** A backup learns from his practice week, a starter from that and his games, so a backup's two uses end closer: 6.6 points a skill at 28 against 9.7 for starters from 14, 5.4 against 7.4 from a college start, 1.8 against 2.4 from an NFL start.
- **What one more helping of use is worth a year** (a full usual man's lesson more): NFL starters 1.5 points, their backups 1.3, men who only practice 1.6; college starters 3.4, backups 2.7, men who only practice 3.1. So a man on the practice field is shaped by his work as much as one who plays, only less of it comes his way.
- **In a year** the tenth of the NFL starters' skills used least lose a third of a point and the tenth used most gain two thirds. In college they gain 1.8 and 4.2.
- **A man can turn.** One who changes role after his fourth pro season, at 27, is 43% of the way to the other man at 32 if he only lived the first role as a pro, 23% if he lived it since college and 18% since high school.

## Pros in two roles

Grown men change slower. NFL starters at 24, three seasons, the staff drilling them for the role (no focus set). Before the rule both columns were the same man.

| Man | Role | What moved, start / after three seasons |
| --- | --- | --- |
| Jeremiah Brown | power back (Derrick Henry's 2024) | Leg Drive 88.9 / 88.9, Ball Carrier Vision 79.6 / 81.6, Catching 80.5 / 78.4, Ball Tracking 62.0 / 58.8, Route Running 65.6 / 64.0 |
| | receiving back (James White's 2018) | Leg Drive 88.9 / 87.2, Ball Carrier Vision 79.6 / 79.5, Catching 80.5 / 83.2, Ball Tracking 62.0 / 65.4, Route Running 65.6 / 67.4 |
| | split (Aaron Jones's 2022) | Leg Drive 88.9 / 87.7, Ball Carrier Vision 79.6 / 80.7, Catching 80.5 / 81.0, Ball Tracking 62.0 / 62.4, Route Running 65.6 / 65.7 |
| | power, with a Leg Drive focus | Leg Drive 91.6 |
| | receiving, with a Route Running focus | Route Running 72.8 |
| Receiver | deep threat (Alec Pierce's 2024) | Ball Tracking 73.6 / 77.0, Body Control 74.0 / 76.4, Contested Catch 71.1 / 74.1, Catching 78.0 / 77.6, Elusiveness 74.7 / 72.5 |
| | slot (Wan'Dale Robinson's 2024) | Ball Tracking 73.6 / 73.3, Body Control 74.0 / 72.3, Contested Catch 71.1 / 70.9, Catching 78.0 / 80.4, Elusiveness 74.7 / 75.5 |
| Tight end | inline blocker | Run Blocking 76.0 / 78.6, Pass Blocking 69.9 / 74.1, Catching 79.5 / 79.0 |
| | receiving end | Run Blocking 76.0 / 76.2, Pass Blocking 69.9 / 69.4, Catching 79.5 / 82.5 |
| Tackle | run-first team | Run Blocking 73.5 / 75.9, Pass Blocking 77.5 / 78.5 |
| | pass-first team | Run Blocking 73.5 / 73.3, Pass Blocking 77.5 / 80.3 |
| Guard, center | gap run team | Anchor 74.2 / 75.7, Blocking in Space 70.6 / 68.9 |
| | zone run team | Anchor 74.2 / 74.2, Blocking in Space 70.6 / 72.0 |
| Edge | power rusher | Power Rush 74.0 / 77.5, Finesse Rush 74.7 / 74.6 |
| | finesse rusher | Power Rush 74.0 / 73.9, Finesse Rush 74.7 / 76.8 |
| Linebacker | run stopper | Block Shedding 73.3 / 76.0, Zone Coverage 76.0 / 76.5 |
| | coverage man | Block Shedding 73.3 / 73.7, Zone Coverage 76.0 / 78.5 |
| Corner | man corner | Man Coverage 76.0 / 80.6, Zone Coverage 73.5 / 72.7, Press 70.0 / 73.4 |
| | zone corner | Man Coverage 76.0 / 74.5, Zone Coverage 73.5 / 76.9, Press 70.0 / 68.8 |
| Safety | box safety | Man Coverage 76.6 / 80.3, Blitzing 72.3 / 75.9, Zone Coverage 79.6 / 80.5 |
| | deep safety | Man Coverage 76.6 / 77.0, Blitzing 72.3 / 71.1, Zone Coverage 79.6 / 82.0 |

All of them stay within a point of each other overall. A role moves five or six skills at once by 2 to 5 points, a focus one skill by 3 to 7.

On the field the three Jeremiahs still play much alike on the same touches: 4.28, 4.26 and 4.27 yards a carry over 2,000 games each, short yardage won 65 or 66% of the time, 2.1 catches a game for all three. The engine pays a back's hands and routes little (`docs/value-vs-real.md`, "a back's hands", a known gap with its own lane), and 2 to 5 points are small beside a man's body.

## Five offenses and eight defenses, the same men

Sixty men a spot, ten years under one coordinator's scheme with the work that scheme really asks of the usual man there. Ratings at 28.

| Spot | What a scheme makes of him |
| --- | --- |
| QB | Spread option: Ball Carrier Vision 83, Elusiveness 83, Leg Drive 79 (64 to 78 elsewhere), Throw on the Move 66. Wide zone: Medium Accuracy 77, Throw on the Move 79. Power gap: Deep Accuracy 74. |
| RB | Wide zone: Elusiveness 63, Leg Drive 54. Power gap: Leg Drive 62, Pass Blocking 59. West Coast: Catching 64 (53 in the wide zone). |
| WR | Power gap, all play action and deep balls: Ball Tracking 68 (61 in the West Coast). Air raid: Catching 69, Route Running 68. |
| TE | Wide zone: Pass Blocking 74 (55 in the air raid). Power gap: Run Blocking 70. Air raid: Contested Catch 77. |
| OT | Wide zone: Blocking in Space 72, Run Blocking 71. Power gap: Anchor 75, Blocking in Space 53. Air raid: Pass Blocking 75. |
| IOL | Wide zone: Blocking in Space 71, Run Blocking 72. Power gap: Anchor 71. Air raid: Pass Blocking 70. |
| Edge | A 3-4 with Cover 3 drops him: Zone Coverage 68, against 61 in a 4-3 that plays man. |
| DT | 4-3: Anchor 68. 3-4: 65 to 67. |
| LB | Man pressure: Man Coverage 73 to 74, against 52 to 61 elsewhere. A 3-4 that blitzes: Blitzing 73 to 76, against 57 in a 4-3 Cover 2. |
| CB | Man pressure: Man Coverage 77 to 78, Press 67 to 68. Cover 2 and quarters: Man Coverage 60, Zone Coverage 67 to 69. |
| S | Man pressure: Man Coverage 77 to 80. Cover 2: Zone Coverage 71 to 73, Man Coverage 59 to 63. |

Overall at 28 stays within 2 points across schemes at every spot.

## The league stays as real as it was

Closed leagues, twelve seasons on the engine, seed 601, the average of seasons 5 to 12: with the rule / as it was before it.

| Level | Overall, all | Starters | Points a team | Yards a carry | Yards an attempt | Sacks | Interceptions |
| --- | --- | --- | --- | --- | --- | --- | --- |
| NFL | 73.6 / 74.0 | 76.0 / 76.4 | 23.1 / 22.1 | 4.50 / 4.28 | 6.82 / 6.71 | 1.67 / 1.80 | 0.59 / 0.63 |
| FBS | 55.9 / 56.0 | 62.7 / 62.7 | 25.0 / 26.0 | 4.96 / 5.10 | 7.09 / 7.10 | 1.47 / 1.21 | 0.83 / 0.82 |
| FCS | 51.1 / 51.3 | 56.1 / 56.2 | 26.0 / 24.8 | 5.45 / 5.19 | 6.83 / 6.71 | 1.61 / 1.41 | 0.81 / 0.87 |
| Small colleges | 46.9 / 47.1 | 51.8 / 52.1 | 25.8 / 25.9 | 5.55 / 5.48 | 6.71 / 6.79 | 1.78 / 1.53 | 0.83 / 0.85 |
| High school | 30.2 / 30.3 | 33.1 / 33.3 | 23.1 / 23.2 | 6.08 / 5.99 | 6.69 / 6.85 | 1.84 / 1.72 | 0.56 / 0.52 |

- No level moves one way: points go up by one in two leagues, down by one in another and stay in two. A second FBS league with other players (seed 602) says the same: overall 55.9, starters 62.7, 25.0 points, 5.04 a carry. Against the same league on today's code where only the use doesn't count, the rule moves points by half a point and nothing else (25.0 / 25.5 points, 5.04 / 5.02 a carry, starters 62.7 / 62.6).
- A second NFL (seed 602) says the same as the first: overall 73.5 / 74.0, starters 75.9 / 76.5, 23.3 / 22.6 points, 4.53 / 4.29 a carry (real 4.50), 6.71 / 6.81 an attempt.
- The average starter's skill stays within a quarter of a point at every level. What changes is that two men at a spot differ more: skills spread 5 to 7% wider at the NFL, 10 to 15% wider in college and about the same in high school.
- The best at each skill are the men whose job it is. At the NFL 1.7 to 1.9% of all starters' skills are 90 or better, against 1.6 to 1.8% on the first day and 2.1 to 2.4% as it was.
- Starting tight ends are the ones who catch now: 18% of them catch at 90 or better, none did before.

## Once more with the passer's first look

The passer's first look (D06, PR 1674) merged right after this. It moves who gets the ball, so the usual man was read again on both changes together and everything above was played again (seed 601, seasons 5 to 12): both together / this change alone.

| Level | Overall, all | Starters | Points a team | Yards a carry | Yards an attempt |
| --- | --- | --- | --- | --- | --- |
| NFL | 73.5 / 73.6 | 76.0 / 76.0 | 22.1 / 23.1 | 4.34 / 4.50 | 6.62 / 6.82 |
| FBS | 55.9 / 55.9 | 62.7 / 62.7 | 26.1 / 25.0 | 5.28 / 4.96 | 7.01 / 7.09 |
| FCS | 51.1 / 51.1 | 56.0 / 56.1 | 25.8 / 26.0 | 5.42 / 5.45 | 6.77 / 6.83 |
| Small colleges | 47.0 / 46.9 | 51.9 / 51.8 | 26.4 / 25.8 | 5.58 / 5.55 | 6.80 / 6.71 |
| High school | 30.1 / 30.2 | 33.1 / 33.1 | 22.9 / 23.1 | 6.00 / 6.08 | 6.85 / 6.69 |

- With everybody at a spot learning the same instead: NFL overall 73.5, starters 75.9, 22.2 points, 4.33 a carry; FBS 55.9, 62.6, 25.9 points, 5.17 a carry. So the rule still moves nothing for a league as a whole.
- Two uses of one man end as far apart as before: 5.0 points a skill at 22 from a college start and 7.5 at 28, 9.8 at 28 from high school, 2.4 over the first five seasons in the NFL. The thirteen schemes, the pros in two roles and the three Jeremiahs stand within half a point of the tables above.

Then a full-size world with everything merged by that morning (seed 421, three seasons, every game on the engine), beside the same world played with everybody at a spot learning the same and none of the other changes. On 1 January 2029:

| Level | Overall | Stars |
| --- | --- | --- |
| High school | 27.6 / 27.7 | 8,969 / 9,389 |
| FBS | 54.4 / 54.5 | 186 / 171 |
| FCS | 48.3 / 48.3 | 139 / 114 |
| D2, NAIA, D3, JUCO | 45.1 / 45.2 | 550 / 500 |
| NFL | 73.5 / 73.7 | 26 / 23 |

- The usual man fits the world: the regulars of every spot at every level use their skills 0.95 to 1.04 times as much as the file says, NFL receivers 1.00 with no skill off by a tenth.
- The NFL scores 23.9 points (real 22.5) and the FBS 26.4 (27.6). 9.2 of 100 high school boys are running backs, 10.5 before the fix (11, below).
- Its first morning showed one more thing to fix (14, below).

## With everything in

The other learning fixes came in the same day (PR 1676: who a man faces in practice, a drill that pays less every week it comes back, learning without coachability, Physicality from his own hits), and so did the first day's log (PR 1678, below). Everything was played once more on all of it together, with the usual man measured again.

- **Two uses of one man end just as far apart:** 3.2 points a skill for pros, 8.9 from a college start and 9.8 from high school, over the skills the pair shares (3.2, 8.9 and 9.8 before; the same men in both runs). The thirteen schemes part the same men as far too: 5.6 points a skill over 120 skills (5.5 before).
- **The three Jeremiahs** stand where they stood after three seasons, none of them off by more than 0.3: Leg Drive 88.7 for the power back, 87.5 split and 87.0 receiving, Catching 78.2, 80.9 and 83.1. The eight other pros moved as far in their roles as in the table above, within a few tenths.
- **Twelve seasons of the closed leagues** (seed 601, seasons 5 to 12), with everything in / with the passer's first look alone:

| Level | Overall, all | Starters | Points a team | Yards a carry | Yards an attempt |
| --- | --- | --- | --- | --- | --- |
| NFL | 73.4 / 73.5 | 75.8 / 76.0 | 22.4 / 22.1 | 4.54 / 4.34 | 6.55 / 6.62 |
| FBS | 55.8 / 55.9 | 62.6 / 62.7 | 24.8 / 26.1 | 5.15 / 5.28 | 6.86 / 7.01 |
| FCS | 51.2 / 51.1 | 56.1 / 56.0 | 25.1 / 25.8 | 5.39 / 5.42 | 6.53 / 6.77 |
| Small colleges | 46.9 / 47.0 | 51.8 / 51.9 | 25.6 / 26.4 | 5.54 / 5.58 | 6.67 / 6.80 |
| High school | 30.1 / 30.1 | 33.1 / 33.1 | 22.9 / 22.9 | 5.90 / 6.00 | 6.95 / 6.85 |

- **A class of 250,000 from 14 to the NFL,** three seeds, a standard career / open / open with a role for everyone: 30.0 / 29.7 / 29.9 at 17, college men at 21 50.8 / 49.9 / 50.5, the best 1 in 100 of them 66.4 / 66.0 / 66.9.

Then the two full-size worlds of "The whole world" below, once more from 1 January 2026 with every game on the engine, beside the same worlds with everybody at a spot learning the same and beside a standard career. The average of seeds 431 and 451 on 1 January 2029, with the rule / learning the same / standard:

| Level | Overall | Stars |
| --- | --- | --- |
| High school | 27.6 / 27.6 / 27.7 | 9,272 / 8,701 / 9,622 |
| FBS | 54.4 / 54.2 / 54.4 | 171 / 164 / 159 |
| FCS | 48.3 / 48.2 / 48.6 | 122 / 122 / 102 |
| D2, NAIA, D3, JUCO | 45.1 / 45.0 / 45.4 | 498 / 482 / 535 |
| NFL | 73.8 / 73.7 / 74.5 | 22 / 23 / 24 |

- **The rule moves no level.** In both worlds every level ends within 0.25 points of everybody learning the same (seeds 431 and 451: high school -0.02 and -0.01, FBS +0.24 and +0.09, FCS +0.01 and +0.05, the small colleges +0.04 and +0.04, the NFL +0.10 and +0.18).
- **Use pays what it paid.** Between the fifth of a spot's regulars who used a skill most and the fifth who used it least, the four skills that part most at each spot still part by 1.8 points a year in high school, 2.4 in the FBS and the FCS, 2.2 in the small colleges and 1.2 in the NFL (1.8, 2.5, 2.4, 2.3 and 1.2 before). With everybody learning the same it is 0.2, and 0.5 in the NFL. Over all of a spot's skills the check prints 1.0 points a skill a year in high school, 1.1 to 1.3 at the colleges and 0.6 in the NFL, against 1.1, 1.3 to 1.4 and 0.6 before: since the toughness fix it counts Physicality among them, one more skill that use moves little at most spots. Over the same skills as before it moved by less than 0.1, and in the closed leagues, read over the same 120 skills, it is 1.18 in high school, 1.46 in the FBS, 1.43 in the FCS, 1.34 at the small colleges and 0.62 in the NFL (1.22, 1.40, 1.41, 1.29 and 0.61 before).
- **Beside a standard career** every level but the NFL ends within 0.4 points. The NFL ends 0.64 points lower in both worlds, the same with and without the rule: backs, tight ends and defensive tackles stand 1.2 to 1.3 lower, tackles and the interior line about 1.
- **Where the colleges' extra sits.** In the eight-season world (seed 421) most of the colleges' 0.3 to 0.6 sits where two men's use differs most: FBS tight ends +1.8 (levelling off at +1.9 to +2.0), receivers +1.1, corners +0.7, backs +0.5, safeties +0.4, quarterbacks and defensive tackles +0.3, the lines 0. College quarterbacks also run better than with everybody learning the same (FBS seeds 431 and 451: ball carrier vision +2.6 and +1.9, leg drive +2.2 and +1.7, elusiveness +1.8 and +1.0) while their accuracy stays within 0.6. They arrive that way: in three classes of 250,000 the ones who sign stand 2.2 points better in the running skills at 18 and 1.8 at 20, since a boy who runs in high school learns it there. A closed FBS league, which signs no class, gains nothing in them (-0.2 to -0.7).
- **Scoring.** The NFL scores 25.3 / 24.7 / 25.5 points a team (real 22.5) at 7.3 / 7.2 / 7.2 yards an attempt (7.05) and 4.7 / 4.6 / 4.8 a carry (4.5); the FBS 26.7 / 27.1 / 26.8 points (27.6) at 7.0 / 7.1 / 7.2 (7.3) and 5.5 / 5.4 / 5.4 (5.1). The NFL's points over real come from one world: seed 431's league scores 26.9 / 25.9 / 27.3, seed 451's 23.7 / 23.5 / 23.7. It does so with the rule, without it and in a standard career, so it is the world's own (a lead stands in section 1 of `docs/trials/worlds-421-431-451.md`).

## The whole world

Two full-size worlds (seeds 431 and 451), an open career from 1 January 2026 to 1 January 2029 with nobody touching anything: a million high school boys, 100,000 college players and the NFL, every game of every team on the engine. Each world was played twice, with the rule and with everybody at a spot learning the same (`open_check`, the Draft check workflow). The average of the two worlds on the last day, with the rule / learning the same:

| Level | Overall | Stars | What use was worth, points a skill a year |
| --- | --- | --- | --- |
| High school | 27.7 / 27.7 | 9,800 / 9,589 | +1.1 / 0.0 |
| FBS | 54.5 / 54.5 | 184 / 161 | +1.4 / -0.1 |
| FCS | 48.4 / 48.4 | 130 / 119 | +1.3 / -0.1 |
| D2, NAIA, D3, JUCO | 45.2 / 45.2 | 545 / 523 | +1.3 / 0.0 |
| NFL | 74.0 / 73.9 | 21 / 22 | +0.6 / 0.0 |

The last column is the point of it all: the fifth of a spot's regulars who used a skill most, against the fifth who used it least, and how much more the first gained in it in a year. Learning the same, using a skill was worth nothing. With the rule it is worth 1.1 to 1.4 points a skill a year below the NFL, from about half a point for defensive tackles to nearly two points for college tight ends and corners, and 0.5 to 0.8 for pros.

- **Every level stands where it stood,** within 0.15 points in both worlds, and nearly every spot within half a point (the widest: NFL safeties in one world, 1.1 better).
- **Games are as real as they were.** FBS teams score 26.9 points with the rule and 26.7 without it (real 27.6), with 7.1 yards an attempt both ways (7.3) and 5.4 a carry (5.1). NFL teams score 24.5 and 25.7 (real 22.5), with 7.1 and 7.3 yards an attempt (7.05) and 4.6 and 4.75 a carry (4.5).
- **Drafts tell as much.** Up to three years on, the order of the picks goes with how good the men turned out by 0.65 with the rule and 0.63 without it.
- **Beside a standard career.** The second of these worlds (seed 451) was played as a standard career too. After the same three seasons, open with the rule / standard: high school 27.7 / 27.7, FBS 54.6 / 54.4, FCS 48.4 / 48.6, D2 and below 45.2 / 45.4, NFL 74.1 / 74.6. The NFL scores 22.6 / 23.7 points (real 22.5) and the FBS 27.4 / 28.0 (real 27.6).

A third world (seed 421) ran longer, from 1 January 2026 to 1 January 2034. The average man at the end of each of these seasons, with the rule / learning the same:

| Level | 2028 | 2030 | 2032 | 2034 |
| --- | --- | --- | --- | --- |
| High school | 27.7 / 27.7 | 27.9 / 27.9 | 27.9 / 27.9 | 27.9 / 27.9 |
| FBS | 54.0 / 53.8 | 54.8 / 54.5 | 55.1 / 54.5 | 55.0 / 54.6 |
| FCS | 48.1 / 48.1 | 48.4 / 48.0 | 48.8 / 48.2 | 49.0 / 48.4 |
| D2, NAIA, D3, JUCO | 45.2 / 45.1 | 44.9 / 44.8 | 45.7 / 45.3 | 45.8 / 45.5 |
| NFL | 73.9 / 74.0 | 73.7 / 73.5 | 73.7 / 73.5 | 73.8 / 73.7 |

- The NFL and the high schools stand where they stood. Colleges end 0.3 to 0.6 better, and that stops growing after six seasons. It comes in from below: a year in college teaches as much both ways (2.6 points at FBS), but the best boys come out of high school a little better, since a boy who does what his spot is about gets more of what he needs (the best tenth of high school players 36.9 / 36.7, the best hundredth 45.2 / 44.9).
- Scoring doesn't follow: the NFL 22.7 / 22.2 points (real 22.5), the FBS 25.7 / 26.0 (real 27.6).
- Use was worth 1.2 to 1.4 points a skill a year in high school and at every college level and 0.7 in the NFL, and 0.1 at most when everybody learned the same.
- The first version of the rule, from before the first three fixes below, cost the FBS 0.9 points in seven seasons of the same world (53.7 / 54.6). That is gone.

## A whole class, from 14 to the NFL

A national class of 250,000 grown three ways (seed 2026): a standard career, an open career where everybody does what the usual man does, and an open career where every boy has a role of his own, drawn from the men of the engine's games at his spot.

| | Standard | Open | Open, a role for everyone |
| --- | --- | --- | --- |
| Overall at 17 | 30.0 | 29.8 | 30.0 |
| College men at 21 | 50.8 | 49.9 | 50.5 |
| The best 1 in 100 at 21 | 66.4 | 66.1 | 67.2 |
| Pros, every season | 74.3 | 71.9 | 72.4 |

Roles make a class no worse at any age and a little better at the top: a man who does more of what his spot is about than the usual man learns more, and he is the one who moves on. (This class has no games and no practice weeks, so it stands a little under the leagues above for pros.)

## The first day

An open career starts from a world that never kept a log. Every college player and pro gets one from the books of his last two seasons (`last_season.rs`). On test games, where both his book and his real plays are known, how far each man stands from the usual one agrees between the two (1 is the same): 0.94 or better for passers, backs, receivers, tight ends, corners, safeties, linebackers and kickers, 0.92 to 0.97 for guards, centers and the defensive line, and 0.58 to 0.73 for offensive tackles, whose books keep least of what sets two of them apart. Safeties and linebackers got there on 2026-12-26, when the read took in where each of them lined up: before, a free safety and a strong safety of one team began a career with the same share of man coverage.

A book holds games and no practices, though, and maybe an older engine's games. Set beside a usual man whose year holds both, whole spots started short: on the first morning of a full-size world receivers stood at 0.72 to 0.78 of the usual man's work, corners at 0.81 with half the usual work on the ball, backs at 0.82 to 0.88 with 0.6 to 0.8 of the usual catching. Each season is read beside everybody who played his spot at his level that year now (`beside`). Checked on a small world that had played the 2025 season with logs, where the log its books make can be set beside the one each man really had, games and practices: what a whole spot learns is off by 4% on average, 6% before, and by 3 to 4% in the FBS and the NFL. One man's skill is off by 9%: what his own practices added is in no book.

## A standard career

Nothing changes. South Carolina's head coach on a small July 2025 world (seed 823, 83,000 people), 60 days with every game on the engine, once on main and once on this build: all 125 stores of the world are the same to the last number, and so is every engine game at high school, college and the NFL.

With the other learning fixes and the corrected first day in too (PRs 1676 and 1678), the same 60 days were played again beside the game without them: all 126 stores and every engine game the same to the last number.

## Real players

nflverse's play-by-play, 2006 to 2025. For every pro with enough plays, how his results in one kind of play moved against how much more of it he had than most men at his spot. Ten kinds: a passer's short, intermediate and deep throws, a receiver's short and deep targets, a back's targets, carries, inside runs, outside runs and short yardage. In rating points a year for one more usual man's worth of use.

| Read | Points a year |
| --- | --- |
| The rule, NFL starters of 23 to 26 in the closed league | 0.9 |
| The rule, all of them | 0.7 |
| Real, each season against his later ones, by what he had done before it (which takes out the lucky year that falls back) | 1.7, give or take 3.1 |
| Real, the first two seasons against the fourth to sixth, spread over those years | about 1.8, give or take 1.8 |
| Real, plain comparison, lucky years left in | 0.3, give or take 1.3 |

- One kind at a time it is mostly noise. Backs' outside runs (+41.9, error 17.8) and catching (+8.0, error 4.3) go with the rule, quarterbacks' deep throws go against it (-19.8, error 7.7), and the other seven are within one error of nothing.
- So real results agree with the direction, allow the size, and rule out one several times as big. They can't choose between half of it and twice of it. The size was set so that a role weighs as much as a focus, and checked not to run past real.

## What the runs found, and what was fixed

1. **The usual man was measured on games only.** Practice has another mix, so a whole level learned a little less than it should. He is read on a year of games and practices now (`job_mix fit`).
2. **The staff's drill put nearly the whole year on the one skill furthest behind**, whatever the man did. It is a rotation over his job's skills now, most weeks on what his role uses (`instruction.rs`, `drills`).
3. **Practice was dealt out by snaps alone**, so a receiving back got his room's inside runs. Each man gets the work he does in his own log now (`jobs.rs`, `deal`, `role`).
4. **Deep targets taught no ball tracking.** They do now, a third of a deep throw's lesson.
5. **A high school boy who plays both ways learned nothing of his second spot.** One boy in ten does it, most of them the best of a small school. Each spot keeps its own log now: a skill both use gets the work of both, each beside the usual man at that spot, and what only the other one uses comes from the snaps he takes there (`jobs.rs`, `Log.also`, `Second`). A boy with a quarter of his snaps on the other side gains 2.6 points a year at his own spot, as before, and stands at 38.3 at the other one against 37.3 for the starters there. Twelve high school seasons with it and without it are the same league: 30.2 overall both ways, 23.3 and 23.0 points a team.
6. **A few edge rushers ran away to 98 and past it in Power Rush.** The engine's rushers stay with their best move far more than real ones: an edge there bull rushes on 1% to 60% of his rushes, a real one on 13% to 34% (Sports Info Solutions). The moves alone made each of them better only at that one. Half of a rusher's craft comes with every rush now, and the best edge in twelve seasons is 96 in Power Rush, against 92 as it was before the rule.
7. **Corners had a kind of work that taught them nothing** (run blocks taken on), found by the test that asks every job to teach. It is gone.
8. **On the first day of a career nobody had a past.** A power back would have started as an average back. Every college player and pro starts with the work of his last two seasons now, read from the books.
9. **A high school kicker who also plays receiver hardly learned to kick.** The first whole world showed it: kickers with 300 snaps or more kicked a tenth as often as the usual one, because their snaps as a receiver counted against their kicks. Kicks and punts are parts of the game of their own now, like offense and defense, so every spot a boy plays counts on its own.
10. **The usual man was read from too few games.** He came from four league years a level. Over eight more NFL leagues corners and safeties played man coverage 11% more often than the file said and tight ends caught 9% more, so everybody at those spots learned a little too much of it. `job_mix fit` reads 24 league years a level now, each week of the year counted by the lessons it holds, and a test plays new games against the file (`crates/afm-tools-tests/tests/usual_man.rs`): an engine change that moves what men do says so before it merges, and brings a new file. The passer's first look (D06, PR 1674), which merges right after this, is the first to do it.
11. **Too many boys ended up at running back.** The whole worlds had 10.5 of 100 high school boys there by 2029, with the rule and without it, against 8.4 at the start: it came with Open development itself. A staff puts a boy where he fits best against a yardstick for each spot (`athlete::OPEN_FIT`), and those didn't fit how open boys grow. They are set again on classes of 250,000, once with every boy used like most men and once with a role for each. A senior class has 9.7 of 100 backs now, 10.7 before and 9.5 in a standard career, and every spot stands within half a boy of 100 of a standard class, in two classes (`tests/open_spots.rs`).
12. **A boy with two spots was set beside the wrong man.** What both his spots use, ball tracking for a back who also plays linebacker, got the work of both, but all of it was set beside the usual back, who does little of it, so he learned it three times as fast as a linebacker does. Each spot's work stands beside its own usual man now: 0.3 points a year as a back, 2.4 as a linebacker, 3.2 as both.
13. **What only his second spot uses faded as if he lived there.** He gets three quarters of that room's days at most, since he does his own room's drills, but time took from those skills for every day, so a back who also played linebacker full time lost half a point a year at holding his ground while a linebacker gained half a point. Those skills fade by the days he gets there now, and he gains 0.1. One test found this and the one before it, and it reads every skill of both spots (`a_boy_who_plays_both_ways_learns_both_spots`).
14. **On the first day whole spots started short of the usual man**, corners at half the usual work on the ball, because a book of last season holds no practices. They would have learned a little less of it through their first spring, and a typical corner's card would have said he plays the ball less than most. It was gone by the first January. A season is read beside the men who played his spot that year now ("The first day", above). Careers begun in between have their logs made again on their next Monday.

## Picked by proxy

Cain slept through this build and left the picks to Claude. Each is the most realistic one Claude could find, proposed, not confirmed.

| Pick | Size | Why |
| --- | --- | --- |
| The most a skill can get against the usual man's (`MOST`) | 4 | A role then weighs as much as a focus ("The size", above) |
| The part of a practice week that is the same for the whole room (`SAME`) | a quarter | The minutes a room drills together in the usual weeks, 15 to 34% by the time of year |
| What his staff's system asks of his spot, beside his own snaps (`SYSTEM_SNAPS`) | 120 snaps | A man who hasn't played learns the system's work; two games of his own outweigh it |
| How fast old plays stop counting (`FADES`) | 3% a week | A new role shows within a season; last year still counts a fifth |
| A practice team snap beside a game snap (`PRACTICE_JOBS`) | a quarter | A starter's week of team snaps then comes to a little under his game |
| His staff's drill: how far his role decides it, and how far what lags (`ROLE`, `BEHIND`) | twice the use, four times the weeks | A coach drills what he plays a man for |
| Half of a rusher's craft in every rush | half | The engine's rushers stay with their best move more than real ones |
| The part of a deep throw at a receiver that teaches Ball Tracking | a third | Finding the ball over the shoulder is what the deep ball is |
| A boy who plays both ways, or kicks too | every spot, by his snaps there | He practices with both rooms |
| What catching the snap teaches a punter's hands | a tenth of a target | It comes to him standing still |
| The forecast others judge him by | his role lasts three years | A staff that scouts him sees what he is used for |
