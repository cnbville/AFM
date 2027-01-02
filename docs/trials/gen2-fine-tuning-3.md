# Gen 2 fine-tuning, round three: every skill, every position, and why today's careers climb

2026-12-30 to 2027-01-01, for Cain ("I want more finetuning, broaders specs"). Open development careers only. **Cain answered every item on 2027-01-01 (below). Both agreed items are built: the coach fix (PR 1809) and the snaps rule (PR 1810, measured alone in section 2).** Round one: [gen2-fine-tuning.md](gen2-fine-tuning.md), round two: [gen2-fine-tuning-2.md](gen2-fine-tuning-2.md).

Rounds one and two looked at levels and at who plays. This one reads each skill of each position, from high school to retirement, and each man's season lines beside real ones.

How it's read: four full-size worlds (seeds 421, 431, 451, 651), 12 seasons each from 1 January 2026, college and NFL games on the engine (the Draft check workflow, `check` on `growth`, then `specs`, `careers` and `misses`), seasons 2031 to 2037. About 60 such worlds were played for it. Real: nflverse, ESPN's college boxes and cfbfastR's rosters (`data/real-world/season_lines.json`, `waiters.json`).

## Cain's answers, 2027-01-01

| Item | Answer |
| --- | --- |
| The head coach's teaching (section 1) | The ten attributes are only for his own coach: "my new coach system was only meant for me, the user player. Never for the coaches in the game" |
| Each skill its own rate (section 2, change 1) | **No**: "No that eliminates QB's that start to fill out, due to young drafting" |
| A pro's snaps beside his own job (change 2) | **Yes** |
| A small shift a position (change 3) | **No** |

The snaps rule was built on 2027-01-02 (PR 1810) after the coach fix. Section 2's first table has all three changes in; "The snaps rule alone" below it says what the one agreed change does by itself.

## 1. Everybody gets too good: the head coach's Player Development

**Decided since.** Cain, 2027-01-01: "my new coach system was only meant for me, the user player. Never for the coaches in the game". So every other coach leaves the ten attributes and the climb goes with them: with nobody's Player Development teaching, twelve seasons hold (the table below), and so did main of 29 December, where head coaches worked the older way. His own attribute keeps its 20 in 100. The smaller size picked below is no longer needed. Built 2027-01-01 (PR 1809): other coaches are back on their own ratings, and the same world plays as before the ten, to the last digit. Measured over 12 seasons on full-size worlds, average rating in January 2026, 2031 and 2038: open, seed 431, NFL 75.2, 73.1, 74.8 and FBS 52.5, 54.4, 54.8; open, seed 451, NFL 75.2, 72.9, 74.1 (January 2037) and FBS 52.5, 54.4, 54.9; standard, seed 421, NFL 75.0, 74.7, 74.2 and FBS 52.5, 54.8, 54.7; standard, seed 651, NFL 75.0, 74.9, 74.5 and FBS 52.9, 54.9, 54.8. With the ten on every coach the NFL stood at 80 and the FBS at 59.5 by then.

Found on main of 31 December (856adfb), in the game as it is. After 12 seasons:

| Average overall | First January | Main, 29 December | Main, 31 December | ... with his teaching off | Standard career, 31 December |
| --- | --- | --- | --- | --- | --- |
| NFL | 75.0 | 74.9 | 80.0 | 74.0 | 74.8 |
| FBS | 52.6 | 54.9 | 59.5 | 54.3 | 55.3 |
| FBS, the best in 100 | 73 | 73 | 82 | 74 | 74 |
| High school | 27.7 | 27.6 | 27.6 | 27.3 | 27.6 |

(The averages of the last four Januaries. The standard career: two worlds.) The NFL was still climbing at the end, 81.1 on the last January. Passers were sacked 7.5 times in 100 dropbacks (real 6.5).

- **Cause.** The ten coach attributes (PR 1760) let the head coach's Player Development multiply all learning by 20 in 100 a point over the level's usual coach (`world/ten/sizes.rs`, `GROWS`). It stacks on what the staff already does. Decision D14 (24 December, "agreed") has the best staffs teach about 20 in 100 more and the worst 20 less. Four or five points over the usual coach now doubles a man's learning.
- **Why it climbs when the average coach is worth nothing extra.** High schoolers' average stays, but the men of good coaches run away from the others: the best high schooler in 100 gains 2 points. Colleges recruit those men, good college coaches push them on, and the NFL drafts from the top of that. Each level picks the winners of the one below.
- **Standard careers don't climb**: a man's own ceiling stops him there.
- **What doesn't help.** Evening out each level's average lesson: NFL still 78.8, FBS 58.6. The same with half the effect at high schools: 77.7 and 56.4.
- **A smaller size.** Two sizes, two worlds each (seeds 421 and 651, each level's average lesson evened out), averages of the last four Januaries:

| A point of Player Development over the usual coach | NFL | FBS | FCS | NFL's last January | One starter, 18 to 20, under a coach of 16 instead of 10 |
| --- | --- | --- | --- | --- | --- |
| 20 in 100 (today) | 80.0 | 59.5 | 53.6 | 81.1, still climbing | 7.4 points better after two years |
| 8 in 100 | 75.9 | 55.7 | 49.9 | 76.5, still climbing | 3.1 |
| **4 in 100** | **74.6** | **54.9** | **49.1** | **75.1** | **1.5** |
| nothing | 74.1 | 54.3 | 48.6 | 74.7 | 0 |
| A standard career (20 in 100) | 74.8 | 55.3 | 50.1 | 74.8 | 4.3 |

- **The pick before his answer: 4 in 100, Open development careers only.** It holds every level, and five points over the usual coach then teach 20 in 100 more, which is D14's own number. 8 in 100 still lifts the NFL by half a point a year at the end.
- **Not proven yet: a long past.** In every open career the NFL first dips (to about 72.5 in 2031) and then comes back, also with the coach's teaching off. At 4 in 100 it still gained 0.3 to 0.4 a year at the end, while colleges had been level for years. It should settle once every pro came up through level colleges, but 12 seasons can't show that. Before a world gets 30 years of Gen 2 past, a small one should be built and read. **Done with the fix (PR 1809):** three small worlds (scale 0.05) with 29 years of past, average rating after 2006, 2014, 2022 and 2024: NFL 66.1, 66.6, 65.8, 65.5 (open, seed 929), 65.8, 66.4, 65.7, 65.6 (open, seed 941) and 64.0, 64.5, 63.7, 64.6 in 2023 (standard, seed 929). FBS stays at 43 to 44 in all three. The climb is gone.
- **What it costs.** Your own Player Development does less. The Headhunter's table (`docs/design/headhunter.md`) promises a starter one point better after two years for each point; at 4 in 100 it is a quarter of a point (`ten_check grow`: college starters 0.24 a point, high school 0.26, young pros 0.07; today 0.95, 1.04 and 0.26).
- Every world named in section 2 was played with the coach's teaching off, so the build should read its levels once with both in.

## 2. Skills drift away from the job

With the coach's teaching off, levels hold, but the skills inside a player don't. Everyday work teaches every skill a job uses at one rate, and each skill's equilibrium sits somewhere else. Twelve seasons on, the average NFL man of a position:

| Skill | First January to last | With the fix |
| --- | --- | --- |
| Quarterbacks' Leg Drive | +13.6 (to 72) | +0.7 |
| Quarterbacks' Ball Carrier Vision | +11.3 | -0.8 |
| Receivers' Leg Drive | +17.8 | +6.9 |
| Tight ends' Elusiveness | +15.7 | +5.1 |
| Running backs' Pass Blocking | -14.4 (to 54) | -5.3 |
| Running backs' Route Running | -7.5 | -1.6 |
| Corners' Disguise | -8.1 | -3.5 |
| Safeties' Ball Tracking | +9.6 | +4.0 |

Three changes were played together on the clean version (the coach's teaching off in both columns):

1. **Each skill its own rate (turned down).** A table, by position, of how much a year of everyday work teaches of each skill. His own plays still decide which skills grow (D17): the table only sets where the usual man of the position settles.
2. **A pro's snaps read beside his own job (agreed).** Today a full season is the same number of snaps for everybody. Real starting backs play about 64 of 100 snaps, tackles on defense 68, edge rushers 70, safeties 98. So a starting back counts as a part-time player and learns less.
3. **A small shift a position (turned down).** Corners and backs learn a little more in a year, safeties and tight ends a little less, so each position's NFL starters stay where the league began.

| | Real | Without | With the three |
| --- | --- | --- | --- |
| NFL skills' distance from a standard career, within a position, points | | 3.4 | 1.1 |
| ... FBS | | 2.2 | 0.7 |
| NFL skills that moved 8 points or more in 12 seasons, of 128 | | 12 | 0 |
| NFL starters' distance from the first January by position, points | | 1.8 | 1.5 |
| NFL average overall | | 74.0 | 74.0 |
| Sacks in 100 dropbacks, NFL | 6.5 | 6.7 | 6.8 |
| Yards a throw, NFL / FBS | 7.2 / 7.4 | 6.7 / 6.8 | 6.8 / 6.9 |
| Yards a carry, NFL / FBS | 4.3 / 5.2 | 4.1 / 5.1 | 4.15 / 5.3 |
| Interceptions in 100 throws, NFL / FBS | 2.3 / 2.5 | 2.6 / 2.95 | 2.5 / 2.8 |
| Corners who start and are with the same club a year later, in 100 | 69 | 63 | 66 |
| ... running backs | 78 | 65 | 70 |
| First-rounders who never start in five years, in 100 | 7.3 | 12.7 | 11.3 |
| First-rounders who start three years or more | 66 | 62 | 64 |
| Undrafted among the starters | 13.3 | 16.5 | 16.1 |

(The last three rows are counted as `tools/gen2/careers.py` counts them; `misses.py`, which reads the first-rounders another way, says 10.5.)

- **What each does.** Played on the main of 29 December, the table alone took the NFL's skill distance from 3.5 to 1.65 points, and the snaps rule on top lifted backs by 0.8 to 1 overall.
- **What is left.** NFL corners still end 2.5 points under the first January, backs 2.4, edge rushers 2.8 (a standard career's: 1.1 under, level, 2.8 under). The first set of shifts raised the edge rushers and tackles too; the pass rush then got 7.7 sacks in 100 dropbacks, so those were taken back. With the shifts turned down, these stay as they are, apart from what the snaps rule gives backs and edge rushers.
- **The build had to watch** that what clubs forecast (`outlook.rs`) reads a man's snaps the same way (it reads starter, rotation or backup, the same for every position, so it needed no change), and that the edge rushers' and tackles' extra lessons don't lift the sacks (they do a little, below).

### The snaps rule alone (built, PR 1810)

NFL only. Nobody publishes real college or high school snaps by position, so those levels keep one full season for everybody. Sixteen full-size open careers of 12 seasons (seeds 421, 431, 451, 651, each on two lucks, with and without the rule), seasons 2031 to 2037:

| | Real | Without | With | Give or take |
| --- | --- | --- | --- | --- |
| NFL average overall, January 2038 | | 74.8 | 74.8 | 0.1 |
| FBS average overall, January 2038 | | 54.9 | 54.9 | 0.0 |
| Backs, the best two fifths | | 74.7 | 75.1 | 0.3 |
| Tight ends | | 81.1 | 81.6 | 0.3 |
| Tackles on defense | | 79.4 | 79.7 | 0.3 |
| Edge rushers | | 76.1 | 76.0 | 0.3 |
| Tackles on offense | | 81.9 | 81.5 | 0.3 |
| Corners | | 75.9 | 75.5 | 0.2 |
| Safeties | | 80.8 | 80.2 | 0.3 |
| Sacks in 100 dropbacks, NFL | 6.5 | 7.0 | 7.4 | 0.2 |
| Starting backs with the same club a year later, in 100 | 78 | 68.5 | 67.0 | 1.7 |
| All starters with the same club a year later | 71.6 | 68.6 | 68.4 | 0.2 |

- **Levels hold**, and every position moves by about half a point or less: the spots that share their snaps gain, the ones who never leave the field give a little back.
- **Sacks go up by about 0.4.** Rushers learn a little more (tackles on defense about 0.5 a skill, edge rushers 0.3), and blockers, who never leave the field, no longer count as more than full-time men (0.3 less). In the match engine, edge rushers 4 points better are worth 1.3 sacks in 100 dropbacks, tackles on defense 1.0, blocking tackles 4 points better 0.6 fewer (`match_check nfl 4000 7`, `AFM_STAR`), so those small moves together explain most of it.
- **Half a sack was there before**: 7.0 without the rule, real 6.5. Yet by January 2038 the pass rushers stand further under their first January than the blockers do, so the cause sits elsewhere. Passers are also too far apart from each other (spread 3.4, real 2.2). Open.
- **Backs don't stay longer.** They are a little better, but clubs let them go as often as before. Another cause, still open.

## 3. Fine as they are

- **Pros who sit** become starters as often as real ones: of men who sat as rookies 20 in 100 start within two years (real 20, standard careers 27).
- **Throwing, carrying and catching by year in the league**, and how much of a season a man repeats the next year, sit near real for most lines.

## 4. Seen on the way

- **Five-star recruits are drafted too rarely**: 38 to 39 in 100, real 62 (a standard career 51). The older men in front of them are too good, so fewer play as freshmen (48 in 100 with 100 snaps, standard 54), and a freshman who sits learns less. PR 1795 works on that cause and moved the men of round one, but not this number.
- **Linebackers, safeties and quarterbacks grow too alike.** How far a man's skills sit from his own average, among the best 64: linebackers 7.8 points in a standard career, 4.0 to 4.4 here; safeties 7.5 and 4.6 to 5.0; quarterbacks 7.7 and 4.8 to 5.5. Corners, backs, edge rushers and tackles hold. Men with the same use end up as the same player.
- **Long snappers** in college end 6 points under the first January, in the NFL 4 to 5 over.
- **Kickers** make 90 in 100 field goals in the NFL (real 85, standard 87).
- **Standard careers' safeties** who start end 3.9 points lower after 12 seasons, edge rushers 2.8.
- **The engine, both kinds of career.** Tight ends catch for half of what real ones do (NFL 15 yards a game, real 26; FBS 13, real 28 to 30). The best pass rusher has 25 sacks (real 19) and the best interceptor 11 to 13 (real 8). Only 3 in 10 of the ten best passers are back there the next year (real 54 in 100).

## Dead ends

- Lifting edge rushers and tackles on defense by the yearly rate: see above.
- Evening out the coaches' average lesson: see section 1.

## For the build

Only the snaps rule got built from this (PR 1810). The whole trial patch is in the project folder at `afm/gen2/finetune/round3/trial-on-main.patch` (switches `SKILL=1`, `SNAPS=1`, `GROWS`, `NORM`; `tune.rs` must never reach main), the tables of all runs beside it.
