# Gen 2: why the first round is too old, and how the best college men grow

2026-12-30/31, for Cain. Open development careers only. **Built on 31 December (PR 1795) on the coordinator's pick under Cain's night proxy: the size is proposed, not confirmed. The numbers of the built game are in "Built" at the end.** It follows [gen2-fine-tuning-2.md](gen2-fine-tuning-2.md) (its gap on third-year men) and [who-leaves-early.md](who-leaves-early.md) (good juniors already leave, so the choice isn't the cause).

## The cause

A player's own extra work (the film at night, the work after practice) counts at full size in every college year, while what fades is the same flat 2.5 points for everybody. So the edge of the men who work most is paid again each year and never closes. The best men work 1.35 to 1.45 times what the usual man does, and in years three to five they still gain about a point a year more than their class. The best fourth- and fifth-year men end up well past the best third-year men, and older men fill round one.

It was tested by switching own hours off at college on whole classes: the best men's gain from year three to four fell from 2.9 to about 2 points, a standard career's. But late risers went with it. So the hours have to move, not go.

Average men were never the problem: they gain what they should every year.

## What real life says

Real ratings by year don't exist, so real growth is read from who is best at which age (`data/real-world/best_by_year.json`: 453 first-team All-Americans 2016-2025, 276 first-rounders 2018-2026, the drafts' rounds).

| In 100, by years out of high school | Two or fewer | Three | Four | Five or more |
| --- | --- | --- | --- | --- |
| All-Americans | 11.5 | 35.1 | 30.7 | 22.7 |
| First round | 0 | 56.9 | 30.4 | 12.7 |
| First round since 2023 | 0 | 58.7 | 26.2 | 15.1 |
| Rounds one and two | 0 | 47.1 | 34.6 | 18.3 |

Third-year men in the first round by position: safety 75, tight end 75, receiver 70, tackle 67, back 62, corner 59, edge 55, quarterback 50, linebacker 50, defensive tackle 48, inside line 45. Tight end and safety are 8 men each, back 13.

## What was tried

One rule was moved: how much his own hours count, by college year. It is a power on what the hours are worth against the usual man's (`training/hours.rs`, `worth`), so the usual man learns what he did before in every year and every level's average stays. High school and the NFL are untouched.

| College year | 1 | 2 | 3 | 4 | 5 |
| --- | --- | --- | --- | --- | --- |
| Today | 1 | 1 | 1 | 1 | 1 |
| First size | 1.3 | 1 | 0.4 | 0.2 | 0.2 |
| **Second size, proposed** | **1.6** | **1.2** | **0.5** | **0.2** | **0.2** |

For a man whose hours are worth 1.4 times the usual man's: 1.71 times in his first year, 1.50 in the second, 1.18 in the third, 1.07 after it. In football words: extra work makes the most of a raw freshman, and an upperclassman has most of what extra work can give.

**D17 (his own plays are the main source of growth) holds.** Which skills grow is still set by what he plays, in games and in practice, and what games teach him never counted his own hours (`training/instruction.rs`, `skill_week`). The hours only speed up what he learns in practice. From his third year on his plays decide more than today, because the hours decide less; in his first two the hours decide more.

Ten sizes ran on whole classes first (250,000 boys, three seeds each). Taking the hours down late without giving more early cost the NFL's level and the rookies. A lift by rating (less for the already good) did nearly nothing.

How it's read: four full-size worlds (seeds 421, 431, 451, 651), 12 seasons each from 1 January 2026, college and NFL games on the engine, one luck (501) for all three, today's main of 30 December against both sizes, seasons and drafts 2031 to 2037 (`growth`, then `check` on `juniors`, `young`, `careers`, `misses`).

## What it does

Averages of the four worlds. Real is in the last column.

| | Today | First size | **Proposed** | Real |
| --- | --- | --- | --- | --- |
| Third-year men, in 100 first-rounders | 33.3 | 40.0 | **41.3** | 57 to 59 |
| - world by world | 35.9, 37.4, 30.5, 29.6 | 36.9, 41.5, 40.2, 41.5 | 39.5, 41.3, 41.1, 43.5 | |
| - picks 1 to 16 | 38.3 | 43.9 | 45.5 | |
| - picks 33 to 64 | 23.8 | 28.2 | 28.5 | 35 |
| - whole draft | 15.2 | 17.6 | 17.7 | 16 to 20 |
| Men of five years or more, in 100 first-rounders | 32.9 | 24.6 | 25.1 | 13 to 15 |
| The season's best 46 men (as many as the All-America teams name), in their third year, in 100 | 22.0 | 28.3 | 30.2 | 35.1 |
| The same, in their fifth year or later | 41.9 | 30.2 | 28.3 | 22.7 |
| The best 15 at a position gain from year three to four | 3.0 | 2.4 | 2.4 | 2.3 in standard careers |
| The same from year four to five | 2.5 | 1.9 | 1.8 | 2.0 in standard careers |

The watch list:

| | Today | First size | **Proposed** | Real |
| --- | --- | --- | --- | --- |
| Rookies of rounds one to three under the weakest starters (the lowest quarter), points | 2.4 | 2.8 | 2.2 | |
| Drafted rookies as good as those starters, men a class | 44 | 40 | 43 | |
| First-rounders who never start in five years, in 100 | 15.3 | 15.9 | 16.4 | 6.6 |
| Picks with two stars or fewer, drafts 2030 on, in 100 | 10.9 | 9.6 | 12.2 | 14 to 15 |
| Undrafted men, in 100 NFL starters | 15.6 | 14.8 | 14.2 | 13.3 |
| Third-year men with a first-round grade who leave, in 100 | 85.5 | 91.8 | 88.4 | |
| Snaps by men of 22 or younger, in 100 in the NFL | 4.4 | 5.6 | 5.8 | 6.9 |
| NFL, average overall | 74.8 | 73.7 | 74.3 | 75.2 in standard careers |
| FBS, average overall | 54.8 | 54.7 | 54.8 | 55.0 in standard careers |
| Points a team game, NFL | 23.5 | 23.6 | 24.0 | 22.5 |
| Points a team game, FBS | 28.2 | 28.5 | 28.2 | 27.6 |

Read plainly:

- The growth itself is fixed: the best men now gain what they do in a standard career, and the ages of the season's best players are close to the real All-Americans'.
- The first round gets about eight more third-year men in 100 and stops there. Standard careers, whose growth was never too steep, sit at 40 too. So the rest is not growth.
- The first size cost a full point of the NFL's level, weaker rookies and late risers. The proposed one doesn't: late risers go up. The NFL is half a point lower.
- Points a game move less than one world differs from the next.
- First-rounders who never start didn't move. That is the clubs' side (PR 1744, not in these worlds).

By position, third-year men in 100 first-rounders (a position is 7 to 60 men a world, so single positions swing):

| | QB | RB | WR | TE | OT | IOL | EDGE | DT | LB | CB | S |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Today | 16 | 26 | 11 | 47 | 45 | 51 | 41 | 45 | 35 | 40 | 18 |
| Proposed | 20 | 56 | 26 | 51 | 51 | 55 | 43 | 60 | 37 | 44 | 31 |
| Real | 50 | 62 | 70 | 75 | 67 | 45 | 55 | 48 | 50 | 59 | 75 |

## Proposed, not confirmed

**In Open development careers, a man's own extra work counts more in his first college years and less from his third on: 1.6, 1.2, 0.5, 0.2, 0.2 by college year.** (The first version of this report named the years one too early: the code counts a man's age while the year plays, 19 for a true freshman. The worlds and their numbers are the same.) Two attempts were made, as agreed, and this is the better one.

The code of both trials is kept as a patch in the project folder (`afm/gen2/finetune/juniors/trial.patch`: one function, `own_on` in `training/hours.rs`, read where practice, second spots and the forecast use his hours). Those worlds ran before PR 1744 came in, so the build played them once more: "Built", below.

## Gaps

1. **The best third-year men are drafted too late, in both kinds of career (high).** Of the third-year men who are truly good enough for the draft, clubs take 27 in 100 today and 24 with the proposed size; of the fifth-year ones 65 and 66. A young man has fewer snaps and a shorter record, so the grade puts him lower than he is. This is what holds the first round at 41. Giving youth more weight in the grade was tried before and didn't work: it has to come from what a scout can see in a man with one full season.
2. **Receivers, safeties and quarterbacks are still the oldest first-rounders (medium).** 26, 31 and 20 third-year men in 100 against 70, 75 and 50. Read them again once gap 1 is done.

## Built

2026-12-31, PR 1795: one table, `PAYS` in `training/hours.rs`; every size at 1 takes it back. Practice, the forecasts and his page read it. Eight new full-size worlds (seeds 421, 431, 451, 651, 12 seasons, college and NFL games on the engine, luck 501), four on that day's main with PR 1744 in it and four with the build; seasons and drafts 2031 to 2037. `check` on `juniors`, `misses`, `careers` and `young`.

| | Main | **Built** | Real |
| --- | --- | --- | --- |
| Third-year men, in 100 first-rounders | 38.0 | **41.2** | 57 to 59 |
| - world by world | 38.3, 39.9, 38.1, 35.6 | 38.6, 49.6, 38.4, 38.4 | |
| - picks 1 to 16 | 41.6 | 46.8 | |
| - picks 33 to 64 | 23.9 | 27.9 | 35 |
| - whole draft | 15.4 | 17.4 | 16 to 20 |
| Men of five years or more, in 100 first-rounders | 30.0 | 25.0 | 13 to 15 |
| The season's best 46 men, in their third year, in 100 | 20.7 | 29.7 | 35.1 |
| The same, in their fifth year or later | 42.6 | 27.4 | 22.7 |
| The best 15 at a position gain from year three to four | 3.1 | 2.4 | 2.3 in standard careers |
| The same from year four to five | 2.5 | 1.8 | 2.0 in standard careers |
| Third-year men with a first-round grade who leave, in 100 | 91.1 | 90.1 | |
| Picks of 22 or younger, in 100 | 32.7 | 35.4 | 42 to 44 |
| Snaps by men of 22 or younger, in 100 in the NFL | 5.3 | 6.4 | 6.9 |
| Undrafted men, in 100 NFL starters | 16.2 | 13.2 | 13.1 |
| Picks with two stars or fewer, in 100 | 12.1 | 12.9 | 14 to 15 |
| First-rounders who never start in five years, in 100 | 9.6 | 9.7 | 6.6 |
| Drafted rookies as good as the weakest quarter of starters, men a class | 51 | 47 | |
| NFL, average overall | 74.5 | 73.9 | 75.2 in standard careers |
| FBS, average overall | 54.7 | 54.7 | 55.0 in standard careers |
| Points a team game, NFL | 22.9 | 22.7 | 22.5 |
| Points a team game, FBS | 27.9 | 27.9 | 27.6 |

Read plainly:

- **The growth is fixed, as in the trial.** The best men gain what they do in a standard career, and the season's best are near the real All-Americans' ages.
- **The first round gained less than the trial said: 3 in 100, not 8.** The build lands where the trial did (41), but main had come up from 33 to 38 by itself. All four worlds went up, one of them by 10 and two by hardly anything, so one world's first round doesn't show it.
- The NFL gets younger and closer to real: more snaps for men of 22 or younger in every world, and undrafted starters at the real share.
- **What it costs:** the NFL is 0.6 of a point lower and four fewer rookies a class are as good as the weakest starters. The starters came down too, so against them a rookie is 0.2 of a point weaker. Points a game don't move.
- What is left of the first round isn't growth. It is gap 1: of the third-year men good enough for the draft, clubs take 26 in 100 (25 on main), of the fifth-year ones 67 (64).

By position, third-year men in 100 first-rounders (small groups, single positions swing):

| | QB | RB | WR | TE | OT | IOL | EDGE | DT | LB | CB | S |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Main | 19 | 57 | 18 | 29 | 41 | 65 | 39 | 45 | 30 | 44 | 32 |
| Built | 19 | 46 | 24 | 58 | 40 | 58 | 42 | 49 | 43 | 50 | 40 |
| Real | 50 | 62 | 70 | 75 | 67 | 45 | 55 | 48 | 50 | 59 | 75 |
