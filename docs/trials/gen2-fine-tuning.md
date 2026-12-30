# Gen 2 fine-tuning: 40 worlds against real careers

2026-12-28/29, for Cain ("Can you run some Gen 2 finetuning tests while i'm gone"). Open development careers only. **Nothing in the game changed: the sizes below wait for his yes or no.**

How it's read: four full-size worlds (seeds 421, 431, 451, 651) on one commit of main (dacfc1a), each played 12 seasons from 1 January 2026 with every college and NFL game on the engine (the Draft check workflow, `growth`, `games` on `college`). Eight worlds as the game is, on two lucks (`luck` 101 and 102), then 32 with sizes changed, four worlds a set. Numbers are the seasons 2031 to 2037. "Luck" is how far a four-world mean moves by luck alone. Real numbers: `data/real-world/playing_time.json`, `career_order.json`, `recruit_stars.json`, `undrafted_breakouts.json`.

## What fits already

| In 100 | Real | Gen 2 |
| --- | --- | --- |
| Pro Bowlers who were undrafted | 6.2 | 5.5 (luck 0.9) |
| Pro Bowls by five-stars / four-stars | about 26 / 29 | 30 / 31 (luck 2) |
| Draft picks who were five-stars / four-stars | 11.5 / 25.7 | 10.8 / 27.5 |
| Starters who start again 1 / 2 / 3 years on | 63 / 52 / 42 | 60 / 53 / 45 |
| Snaps by rookies | 10.8 | 10.1 |

- College men grow the same in every world (FBS +7.0 in three years), and levels stay level through 2037.
- Careers are not too much alike. Counted in snaps, the pick tells less than in real life (year 5: 0.41, real 0.47). So the size that says how much a pro's snaps and work move his growth (`STAKES`) stays.
- How playstyle steers growth (D17) was not touched by any set.

## The misses, the causes and the sizes tried

"Tried together" is the final set, all four picks at once (with `SHARED` at 0.3, which did nothing), on new luck.

| | Real | Today | Tried together | Luck |
| --- | --- | --- | --- | --- |
| Snaps by men of 31 and older | 12.1 | 15.2 | 11.8 | 0.3 |
| ... quarterbacks | 32.2 | 36.6 | 29.9 | 1.2 |
| ... tackles | 15.2 | 26.8 | 19.4 | 1.3 |
| ... guards and centers | 13.6 | 22.4 | 13.7 | 0.7 |
| Snaps by men of 22 and younger | 6.9 | 3.7 | 5.2 | 0.2 |
| Picks three years out of high school | 16 to 20 (2023-26) | 10.5 | 18.3 | about 0.5 |
| Picks aged 22 or younger | 35 (2026), 42 (2013-22) | 26.7 | 35.9 | 0.7 |
| What a year of youth is worth beyond the pick, snaps in 100 | 2.6 ± 0.6 | 1.0 | 1.7 | 0.7 |
| College men who change position group a year, first five seasons / later | 4.4 to 6.3 | 4.7 / 2.7 | 6.4 / 4.1 | 0.1 |

1. **Pros learn at nearly one speed whatever their age.** A regular of 26 or 27 still gained 0.65 a year and one of 30 or 31 lost only 0.14, so old men kept their jobs. D13 says a pro slows until he is about flat by year eight. Tried: a man of 21 learns 15, 30 or 60 in 100 faster and one of 28 or older as much slower (`open_learning.rs`, `pace`). At 30 the men past 31 fall to 10.4 snaps and quarterbacks to 24; at 60 to 6.8 and 16. **15 fits**, and quarterbacks then need no size of their own (on their own they were at 36.6, still gaining at 33).
2. **The best third-year men stay in school.** (Built 2026-12-30 by who each man is, not as a flat push: [who-leaves-early.md](who-leaves-early.md).) Of the third-year men good enough to be drafted about one in four went, of the fifth-year men two in three. Tried on the log-odds of leaving (`early_entry.rs`, `weigh`): +0.6 (17.6 of 100 picks are third-year men, helped by a heavier age weight in the grade) and **+1.5** (18.3 with the grade as it is). A man torn half and half goes 82 times in 100 at +1.5. 12 in 100 who leave go undrafted, 10 today.
   - The other way, a draft grade that likes youth more (`formula.rs`, the age weight +0.5 or +1), was tried in five sets. It drafts young men too high: a year of youth beyond the pick falls to -1.0 and -2.8, and with everything else in place from +1.7 to -1.2. Leave it.
3. **Linemen fade too late.** Their decline starts 1.5 years after the usual age. Tried 0.5, -0.5, **-1.5** and -2 (`development.rs`, `decline_onset`; standard careers use 0.5 since PR 1717). At -0.5 beside the first pick, tackles stay at 21.4 and the inside at 17.1.
4. **Position changes dry up in college after five seasons.** A staff moves a man when another spot reads 0.015 better. Tried 0.007 (5.4 / 3.4), **0.003** (6.4 / 4.1) and 0 (7.2 / 4.6) (`season.rs`, `reconsider_positions`).

## What no size fixed

- **Undrafted starters**: 15.8 of 100 (real 13.3), most at safety (25, real 17), tight end (19, real 10) and quarterback (15, real 4). With the picks it goes to 16.8, a point worse. How far undrafted men start behind (5 to 8 points) and how long until they have shown it (900 to 2,000 snaps) move nothing. How much of the grade's mistake all clubs share (1.0 to 0.6 and 0.3) moves nothing either.
- **First-rounders who never start in five years**: 18 of 100 (real 7), 18.4 with the picks.
- Same cause for both: the draft grade misses good men. Of the best third of a class at his position by true rating, about 8 in 100 go undrafted (standard careers 3 to 4), 12 at safety and quarterback.
- **Young receivers and safeties**: 24 to 26 of 100 picks at the two spots are 22 or younger (real 49 to 53), whatever is tried. Few third-year men there are good enough: 12 to 16 of 100 of the best at the spot, 27 at running back.
- **Edge rushers and tackles inside past 31** play 10 of 100 snaps with the picks (real 13.4), 11.5 today.
- **The pick tells less of year 5** with the picks (0.36, today 0.41, real 0.47): younger picks are harder to read.
- On the engine's side, not Gen 2's: 675 men a season play half their side's snaps (real 632), most of the extra at safety (81, real 67), tackle (71, real 61) and receiver (84, real 75). Standard careers have it too.

## For the build

The switches are off main; the patch that holds them is in the project folder at `afm/gen2/finetune/trial-sizes.patch`. Main has moved since (first-round quarterbacks, lifting at every position), so read the picks once on the day's main: four worlds, then `careers` and `young` in the Draft check workflow (`tools/gen2/careers.py`, `order.py`, `young.py`).

Runs: today 52326506655, 52326511089, 52326514930, 52326518425, 52326522159, 52326527608, 52326531354, 52326535072; the final set 52427835387, 52427856053, 52427873555, 52427890766.

## The position switch size built by itself (2026-12-30)

Cain said yes to item 4: a college staff in an Open career moves a man when the new spot fits him 0.003 better, not 0.015 (`world/season.rs`, `OPEN_MOVE_MARGIN`). One thing round one didn't see: the bar for moving a man back was three times the margin, so it fell too, and 8.3 of 100 moves were undone the next fall (1.6 before). It stays where it was (`athlete.rs`, `BACK`).

Checked on the four worlds, 12 seasons, college and NFL games played, main at 8d1b707 before and the change after, both on luck 301 (Draft check runs 52646286971 to 52646313650, read by 52686877323).

| College men who change position group a year, in 100, all levels | Real | Before | After |
| --- | --- | --- | --- |
| First five falls | 4.4 to 6.3 | 4.3 | 5.8 |
| Later falls | 4.4 to 6.3 | 2.6 | 3.2 |
| Moves undone the next fall | not known | 1.6 | 1.5 |
| FBS men not at the spot they came with | not known | 11 | 14 |

It gives less than round one showed (4.1 later), which counted the undone moves and ran with the other three sizes. The later falls are still short of real. A staff weighs how a man fits each spot and how full each room is, never who is ahead of him (`athlete.rs`, `settle_room`); that this is what is left has not been tested.
