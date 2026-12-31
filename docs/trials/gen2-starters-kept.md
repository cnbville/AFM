# Open careers: NFL clubs keep their starters

2026-12-31, by Claude under Cain's proxy. Every size here is the standard careers' own and **proposed, not confirmed**.

## The question
In an open (Gen 2) career NFL clubs kept 66 of 100 starters from one season to the next. Real clubs keep 72 (`docs/trials/gen2-fine-tuning-2.md`). A starter is a man on the field for half of his side's snaps or more. Kept means he is with the same club next season.

## Where the gap is
Four worlds before the change (seeds 421, 431, 451, 651; seasons 2031 to 2037), kept in 100:

| Age | Open career | Real |
|---|---|---|
| to 26 | 80.5 | 80.7 |
| 27 to 29 | 64.6 | 66.7 |
| 30 to 32 | 38.9 | 54.7 |
| 33 and up | 26.8 | 52.3 |

Young starters stay as they really do. Almost all of the gap is men of 30 and older.

## Where real starters go
7,603 starters of 2013 to 2024 (nflverse snap counts beside Over The Cap's contracts), in 100 at each age:

| | to 26 | 27-29 | 30-32 | 33+ |
|---|---|---|---|---|
| under contract, stays | 69.6 | 51.3 | 41.0 | 30.7 |
| deal up, stays | 11.2 | 15.3 | 13.7 | 21.6 |
| deal up, another club | 10.0 | 17.1 | 16.1 | 15.0 |
| deal up, no snap next year | 1.1 | 2.3 | 6.5 | 13.8 |
| cut, another club | 2.5 | 6.7 | 10.4 | 6.4 |
| cut, no snap next year | 1.8 | 3.7 | 7.5 | 8.1 |
| traded | 2.9 | 2.7 | 3.7 | 2.7 |

## Where the open careers' starters went
`keep_check` plays a world through its springs and follows every starter. Two worlds, springs of 2025 to 2029, in 100:

| | to 26 | 27-29 | 30-32 | 33+ |
|---|---|---|---|---|
| kept, seed 421 / 431 | 83 / 85 | 65 / 67 | 47 / 43 | 28 / 34 |
| deal up | 23 / 22 | 36 / 36 | 61 / 63 | 88 / 87 |
| retired | 1 / 1 | 4 / 4 | 15 / 15 | 28 / 30 |
| cut | 2 / 1 | 10 / 9 | 7 / 9 | 3 / 1 |
| deal up, another club | 7 / 4 | 11 / 10 | 22 / 24 | 36 / 31 |

Men of 30 and older reached the end of a deal and either left for another club or retired.

## The causes
Three rules had already been put right in standard careers (PRs 1729 and 1747). Open careers were left on the old ones.

1. **His own club took his years off his price twice.** The going rate already falls with age. The club then took the years off again. So it bid too little for a man of 30 or more, he found more elsewhere, or it cut him.
2. **He retired by his rating.** A man of 30 or more thought about stopping when his rating fell under a line, whether he still started or not. Real men stop when the job is gone.
3. **He asked for a price nobody paid.** This moved who was kept very little. It left good men without a club in the spring.

The same spring (2029) played again with each rule changed, kept in 100 (seed 421 / 431; about 130 men of 30 to 32 and 35 of 33 and up a world, so single numbers move by luck):

| | all | 30-32 | 33+ |
|---|---|---|---|
| as it was | 69 / 65 | 48 / 44 | 30 / 33 |
| years taken off once | 73 / 69 | 60 / 56 | 55 / 47 |
| asks what clubs pay | 69 / 65 | 50 / 46 | 33 / 33 |
| both | 72 / 68 | 57 / 57 | 55 / 47 |
| both, and retires by his place | 74 / 68 | 61 / 57 | 64 / 53 |
| real | 72 | 55 | 52 |

## The fix
Nothing new was built. An open career now runs the standard careers' three rules:
- `market::worth_clean`: an older man's years count once.
- `market::agent_read`, `market_day`, `resign_talks`: his agent asks what the other clubs would pay.
- `pro::goes_on`: he walks away by his place in the league. In an open career quarterbacks do too. A standard career's quarterback still goes by his rating, as before.

A standard career doesn't change: one spring with NFL games on the old and the new build gave the same 703 starters, line for line.

## Full worlds

Four full worlds are playing; their read comes before this merges.

