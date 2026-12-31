# Middling starters signed by the draft

2026-12-31, thread "Sign middling NFL starters by the draft". In a standard career's second spring only 45 of 100 starters on the market had a club by the draft (real 78). The men who waited were middling ones, graded in the 70s. Every size here is proposed, not confirmed. Open development (Gen 2) careers play exactly as before.

"Starters" are men whose deal ran out, who reached the market and had played 60% or more of the snaps. The real numbers are in `data/real-world/nfl_free_agents.json`.

## The cause

**One price table served every position.** What a man costs came from his rank at his position, read off one pay ladder. That ladder was the edge rushers'. Real pay falls much faster at some positions. This is what the middle starter earns, as a share of the five best paid (`data/real-world/nfl_pay_ladders.json`, veteran deals of 2022 to 2025):

| | QB | RB | WR | TE | OT | IOL | EDGE | DT | LB | CB | S |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Real | 0.56 | 0.37 | 0.13 | 0.47 | 0.35 | 0.18 | 0.31 | 0.38 | 0.25 | 0.31 | 0.20 |
| AFM before | 0.60 | 0.36 | 0.36 | 0.36 | 0.36 | 0.36 | 0.36 | 0.36 | 0.36 | 0.36 | 0.36 |

So the 48th best receiver cost almost three times his real price, and a middling guard or safety about twice. Clubs paid that to the first few in the first three days. Then their room was gone and the rest waited. The clubs' total was right and its shape was wrong:

| Veterans a club, by yearly price | Real 2022-25 | AFM before, draft day 2027 | AFM after |
| --- | --- | --- | --- |
| Under 0.45% of the cap | 18.5 | 25.0 | 27.6 |
| 0.45 to 1% | 10.8 | 3.8 | 7.9 |
| 1 to 2% | 5.8 | 3.9 | 3.8 |
| 2 to 8% | 9.6 | 12.0 | 10.4 |
| 8% or more | 2.5 | 1.9 | 1.9 |

(Real counts everyone on the books in the season, AFM the men on the books on draft day.)

**Why the second spring was worse.** Three days into free agency a middling man had 0.3 clubs where he would start and that could still pay him (2.5 on the first day). In 2027 more of them were short of next year's room too: the deals of 2026 were on those books by then.

**A smaller cause: every offer was read too dear.** Until the first game only a club's 51 biggest cap hits count, so a new man pushes the 51st off. Clubs read the whole hit. They also counted a minimum deal for the place he fills next year, beside his own. That is about a third of a lower starter's price. And a club whose books for next year were full couldn't offer even one year.

## What was built

Standard careers only.

1. **Each position has its own pay ladder** (`market.rs`, `going_share`, `rank_pay`). The top of each market and the grade scale are as they were. Only the price under the top five changes. Kickers, punters and snappers keep the old one.
2. **An offer costs what it adds to the books** (`pushed_off`, `place_kept`), and a one-year deal needs nothing of next year's.

## The springs replayed

The same worlds from the tag window's morning on, before and after. Starters with a club, of 100:

| | Real | 421, 2026 | 431, 2026 | 421, 2027 | 431, 2027 |
| --- | --- | --- | --- | --- | --- |
| A week in | 64 | 53 to 63 | 62 to 83 | 38 to 67 | 41 to 61 |
| Two weeks | 74 | 68 to 79 | 67 to 85 | 39 to 73 | 50 to 63 |
| The draft | 78 | 68 to 81 | 67 to 85 | 39 to 73 | 52 to 63 |

Men graded 72 to 80 by the draft: 57 to 85, 55 to 82, 36 to 73 and 26 to 50. The price tables do most of it: on the 421 spring of 2027 they alone give 68, with the offers' cost 73. Counting a regular's job (a third corner, a second back) like a starting one, and a one-year offer from a club with full books, added nothing past that and were left out.

A Gen 2 spring from the same morning comes out line for line as before.

## Whole years

World 431 played on day by day from 1 January 2026 to opening day 2027, NFL games on the engine, before and after:

| | Real | 2026 | 2027 |
| --- | --- | --- | --- |
| Starters signed a week in, of 100 | 64 | 62 to 83 | 41 to 69 |
| By the draft | 78 | 67 to 85 | 52 to 80 |
| By opening day | 90 | 96 to 100 | 84 to 98 |
| Graded 72 to 80, by the draft | | 55 to 84 | 26 to 74 |
| Graded 80 or more, by the draft | | 100 to 100 | 100 to 100 |
| What starters got, of the price their grade asks | | 94% to 103% | 86% to 96% |
| A club's yearly prices on opening day, of the cap | about 112% | 113% to 104% | 113% to 110% |
| Dead money on opening day, of the cap (middle club) | | 12% to 12% | 15% to 11% |
| Restructures | | 241 to 177 | 293 to 137 |
| Lower starters let go for the room (cap and plan cuts) | | 101 to 119 | 97 to 110 |
| First-round quarterbacks | | | 4 to 4 |

So the second spring no longer falls behind the first by much, and nobody pays for it: the stars sign as fast, the top five at each position earn what they did, and clubs carry no more dead money. They need half as many restructures, because they no longer overpay the middle.

## Four springs on two more worlds

Worlds 421 and 651 played on to opening day 2029 with the fix, NFL games on the engine. Beside them the same worlds without it (NFL games on the stand-in). Men graded 72 to 80 with a club by the draft, of 100:

| | 2026 | 2027 | 2028 | 2029 |
| --- | --- | --- | --- | --- |
| 421 | 61 to 85 | 41 to 78 | 15 to 82 | 16 to 64 |
| 651 | 71 to 81 | 37 to 86 | 17 to 82 | 9 to 76 |

Without the fix it kept getting worse: 4 of 100 in 2031. With it the market clears every spring. Starters (60% of the snaps) by the draft: 81, 80, 89 and 66 in 421, 87, 85, 75 and 74 in 651 (real 78). Every starter graded 80 or more had a club by the draft.

First-round quarterbacks: 2.8 a year with the fix, 3.6 without. Clubs' yearly prices on opening day stay at 101 to 114% of the cap and dead money at 10 to 15%, so nothing builds up.

**Not measured:** points a game with the fix. The runs hit GitHub's time limit in the last season, before that line prints.

## What's left

- **Clubs keep too many of their own starters before the market opens**: 53 to 67 of 100 here, about 37 in real life (medium). It was so before this fix.
- **Too few men in the 0.45 to 2% band**: 10 to 12 veterans a club, real 16.6 (low to medium). The middle filled up from 7.7. The rest are on minimum deals.
- **Nearly every starter has a club by opening day**: 98 to 100 of 100, real 90 (low). Real life has men who are hurt, hold out for money or stop.
- **Open development careers** still price every position on one ladder (medium; they have their own entry).
- **A tougher count of an extension's first year** (pull request 1757, merged 2026-12-31) moves clubs' room in spring. Measured on top of this change over eight springs: every man graded 80 or better still signs by the draft, 72 to 80 goes from 81 to 76% (seed 421) and 88 to 86% (651). `docs/trials/good-starters-signed.md`, last section.
