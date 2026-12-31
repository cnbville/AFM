# Open careers: NFL clubs keep their starters

2026-12-31, by Claude under Cain's proxy. Every size here is the standard careers' own and **proposed, not confirmed**.

**In short:** NFL clubs in open careers now keep 68.4 of 100 starters a season, 66.1 before, real 71.6. The gap was men of 30 and older, and they are close to real now: 30 to 32 went from 39 to 53 (real 55), 33 and up from 27 to 46 (real 52). The cause was a club taking an older man's years off his price twice. What is left of the gap is young starters who change clubs after three seasons. Standard careers don't change.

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
Nothing new was built. An open career now runs two of the standard careers' three rules:
- `market::worth_clean`: an older man's years count once.
- `market::agent_read`, `market_day`, `resign_talks`: his agent asks what the other clubs would pay.

Retirement stays as it was. It was tried first and taken out again, see below.

A standard career doesn't change: one spring with NFL games on the old and the new build gave the same 703 starters, line for line.

## Full worlds
Four worlds each (seeds 421, 431, 451, 651, luck 203, twelve drafts, college and NFL games played), read over 2031 to 2037. "First try" is all three rules, "built" is the two that stayed.

| Kept with the same club, in 100 | Real | Before | First try | Built |
|---|---|---|---|---|
| All starters | 71.6 | 66.1 | 68.3 | **68.4** |
| ... to 26 | 80.7 | 80.5 | 78.3 | 78.7 |
| ... 27 to 29 | 66.7 | 64.5 | 64.8 | 64.5 |
| ... 30 to 32 | 54.7 | 38.9 | 55.9 | **53.3** |
| ... 33 and up | 52.3 | 26.8 | 48.0 | **45.8** |
| With another club instead | 21.5 | 26.2 | 25.8 | 24.0 |
| With no club | 7.0 | 7.7 | 6.0 | 7.6 |

The four built worlds gave 68.3, 68.8, 68.3 and 68.2, so the gain is not luck.

By position, real / before / built: QB 75 / 64 / 69, RB 78 / 65 / 67, WR 70 / 74 / 75, TE 78 / 65 / 73, OT 77 / 65 / 68, IOL 68 / 69 / 70, front seven 73 / 64 / 66, CB 69 / 64 / 64, S 67 / 66 / 67.

**Why retirement stays as it was.** The first try kept the most old men, but put too many of them on the field. Snaps by men of 31 and older, in 100:

| | Real | Before | First try | Built |
|---|---|---|---|---|
| QB | 32.3 | 31.5 | 29.3 | 29.5 |
| RB | 4.9 | 3.2 | 6.5 | 4.1 |
| WR | 8.6 | 8.0 | 11.8 | 9.0 |
| TE | 13.4 | 11.3 | 14.5 | 12.5 |
| OT | 15.3 | 14.0 | 15.2 | 15.3 |
| IOL | 13.8 | 15.0 | 16.2 | 16.2 |
| EDGE | 11.9 | 12.7 | 18.0 | 12.9 |
| DT | 12.6 | 12.1 | 14.9 | 12.7 |
| LB | 11.3 | 10.9 | 15.7 | 12.7 |
| CB | 7.2 | 7.7 | 12.6 | 9.5 |
| S | 11.0 | 9.9 | 15.0 | 11.5 |

At edge, linebacker, corner, safety and receiver a man past 31 is too good beside a man of 26 to 28. Early retirement hides that. The learning and fading there has to be right first; then he can retire by his job.

What else moved, real / before / built:
- NFL points a game 22.5 / 23.3 / 22.6. The average NFL man stays at 75 overall.
- First-rounders who never start, in 100: 7.3 / 10.9 / 11.9 (896 men, so about 1 either way is luck).
- Undrafted men among the starters, in 100: 13.3 / 15.5 / 16.3.
- First-rounders drafted at a place that is already filled, in 100: 21.7 / 25.9 / 29.9. This got worse: a club that keeps its veteran still drafts over him.

## What is left
- **Young starters change clubs too often after three seasons.** 78 of 100 are kept from year three to four, real 86. It was 81 before.
- **Men past 31 are too good at five positions**, see above. Until that is right, a man of 33 and up still ends without a club a little too often (29 of 100, real 24).
- **Round one at filled places**, 30 of 100, real 22.
- **Corners past 31** play 9.5 of 100 snaps, real 7.2, and the inside line 16.2, real 13.8.
- **Open careers still have one pay scale for every man at a position.** #1780 changed that for standard careers only.

## Runs
- Before: the built runs of `gen2-fine-tuning-2.md` (52814451470, 52814454869, 52814458601, 52814461815), read by 52865211506.
- First try: 52895202411, 52895204384, 52895206482, 52895208438, read by 52976343142.
- Built: 52940101296, 52940103957, 52940106766, 52940109448, read by 52990430265.
- The "before" worlds are a few merges older than the others (#1740, #1742 and #1743 came in between). All of them were played before today's later merges, among them #1757 (big extensions), #1795 (juniors) and #1782 (who lasts).
