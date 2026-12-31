# Gen 2: why the first round is too old, and how the best college men grow

2026-12-30/31, for Cain. Open development careers only. **Nothing in the game changed: the size below is proposed, not confirmed, and waits for his yes or no.** It follows [gen2-fine-tuning-2.md](gen2-fine-tuning-2.md) (its gap on third-year men) and [who-leaves-early.md](who-leaves-early.md) (good juniors already leave, so the choice isn't the cause).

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
| First size | 1.3 | 1.3 | 1 | 0.4 | 0.2 |
| **Second size, proposed** | **1.6** | **1.6** | **1.2** | **0.5** | **0.2** |

For a man whose hours are worth 1.4 times the usual man's: 1.71 times in his first two years, 1.50 in the third, 1.18 in the fourth, 1.07 in the fifth. In football words: extra work makes the most of a raw freshman, and a fifth-year senior has most of what extra work can give.

**D17 (his own plays are the main source of growth) holds.** Which skills grow is still set by what he plays, in games and in practice, and what games teach him never counted his own hours (`training/instruction.rs`, `skill_week`). The hours only speed up what he learns in practice. In his fourth and fifth year his plays decide more than today, because the hours decide less; in his first two the hours decide more.

Ten sizes ran on whole classes first (250,000 boys, three seeds each). Taking the hours down late without giving more early cost the NFL's level and the rookies. A lift by rating (less for the already good) did nearly nothing.

How it's read: four full-size worlds (seeds 421, 431, 451, 651), 12 seasons each from 1 January 2026, college and NFL games on the engine, one luck (501) for all three, today's main of 30 December against both sizes, seasons and drafts 2031 to 2037 (`growth`, then `check` on `juniors`, `young`, `careers`, `misses`).

