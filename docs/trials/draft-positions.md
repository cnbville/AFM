# Which positions NFL clubs draft

2026-12-31, thread "Draft NFL positions like real clubs". Standard careers. Every size here is proposed, not confirmed.

Clubs drafted too few receivers and too many defensive tackles and edge rushers. On the code of 30 December, eight runs of careers played on past 2028 (table below, "Before, many years") took receivers with 9.7 of every 100 picks. Real clubs take 12.7 (`data/real-world/draft_demand.json`).

Nothing counts picks by position. A club takes the best value on its own board, so the shares come from where the board puts each position.

## Two causes

**1. Clubs put their own grades on somebody else's line.** The draft lines the positions up on the services' grades: the 20th tackle and the 20th receiver of a class can then be compared. Each club put its own scouts' grades on that same line. But a club's scouts saw the tests and pay for gifts, so their grades run apart from the services' by position. In the seed 421 world's 2026 class, tackles stood 8.4 board points too high on clubs' boards, safeties 4.0, edge rushers 3.7, receivers and linebackers about 2.1, backs and corners 0.6. Tackles took 15 picks of 100 for 7 of the jobs.

**2. An empty place in April counted as a whole job.** What clubs draft for is each position's share of the places they have to fill. A place a man holds counts by the chance he is gone in a year, about a fifth. A place standing empty on draft morning counted in full, though the free agents who will fill it were on the market. Clubs carry eight receivers into April and had no empty receiver place. At corner they had 0.8 a club. So corners were 14.6% of what clubs drafted for (real 11.4) and receivers 10.3% (real 12.8).

## What was built

1. Each club ranks the men at every position by its own grades and lines its own rankings up at the depths the league drafts to (`scouts.rs`, `board_from`; `DraftScale::lined_up`). Its opinion still decides which men, not how many of a position.
2. The best free agents fill the league's empty places before the draft counts them, if they are at least as good as the last man there at the middle club of those deep enough to have one (`league::demand_past`, `pro::demand`). A place one of them fills opens as often as any other.

After the second fix, receivers are 12.1% of what clubs draft for and corners 12.3%.

## Result

**Before, many years.** Picks in 100 over careers played on past 2028, eight runs from seeds 421, 431, 451 and 651, on the code of 30 December (the growth check's own table, classes since 2028):

| | QB | RB | WR | TE | OT | IOL | EDGE | DT | LB | CB | S | Summed gap |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Before | 5.0 | 7.9 | 9.7 | 5.6 | 8.2 | 8.9 | 12.7 | 11.8 | 9.7 | 13.0 | 7.7 | 11.6 |
| Real | 4.8 | 8.8 | 12.7 | 5.8 | 8.3 | 8.4 | 11.0 | 8.3 | 10.1 | 12.2 | 7.9 | |

**Before and after, the same mornings.** Four draft mornings (seed 421 in 2026, 2027 and 2028, seed 431 in 2026), each draft made four times on today's code (31 December) and four times with both changes. Picks in 100, against every real draft of 2000-2025:

| | QB | RB | WR | TE | OT | IOL | EDGE | DT | LB | CB | S |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Before | 4.9 | 8.4 | 10.4 | 6.0 | 9.8 | 10.0 | 11.9 | 9.3 | 10.1 | 10.2 | 7.2 |
| After | 4.3 | 7.6 | 12.6 | 5.5 | 7.7 | 8.9 | 11.3 | 9.9 | 10.5 | 10.4 | 7.7 |
| Real | 5.0 | 9.3 | 13.4 | 6.1 | 8.1 | 8.2 | 11.6 | 8.8 | 10.7 | 10.4 | 6.7 |

- **Receivers** went from 10.5 to 13.4, 9.8 to 13.4 and 10.6 to 10.2 (seed 421's first two classes, its third, seed 431's). The last one didn't move: one class of 257 swings by about two picks in 100 at a position on its own.
- **The summed gap to real** went from 14.0 to 6.0 points on seed 421's first two classes, 15.4 to 11.4 on its third and 14.0 to 13.8 on seed 431's.
- **Which position stood too high differs by class**: tackles in seed 421's first two, edge rushers and defensive tackles in the others and in the long runs. That is what a club's own grades on the services' line do.
- **What clubs draft for** is at real in both worlds: receivers 10.3 to 10.5 before and 12.1 to 12.8 after (real 12.8), corners 12.1 to 14.6 before and 11.6 to 12.3 after (11.4).

The long run hasn't been played again on the new code. The four classes are the evidence.

## Tried and left out

- **A higher draft price for receivers.** Round one looked as if it priced them too low. With both causes fixed, today's price gives 12.5 of 100 in round one on seed 421's first two classes (real 13.4). At .124 it gives 17.2 and at .136 20.3, so the price stays.
- **Coaches' calls, position value and need.** Each was switched off on the same mornings. None moved the shares over the whole draft by much.
- **Empty backup places in the late rounds.** The late rounds' need reads an empty backup place as the biggest hole there is, as the demand did. Reading it by the free agent who would fill it changed no round by more than 0.3 of 100 on the four mornings, so it was left out.

## Open development

Those careers draft on their own grade and prices, so neither cause is in them and their results don't change. One run (seed 431, classes since 2028) gave: QB 4.6, RB 9.2, WR 10.4, TE 5.7, OT 7.7, IOL 9.9, EDGE 10.7, DT 9.7, LB 10.8, CB 12.0, S 9.5. Receivers are short there too, about six a year, with safeties, inside linemen and defensive tackles a little over.

## What's left

- **Edge rushers in round one**: 23 of 100 picks after, 20 before (real 17), on four classes. Without what a position is worth on draft day they are 14, so that price, set from real first rounds before each club had its own line, now lifts them too far. Four classes are too few to size it on.
- **Receivers in Open development careers** (above).
- **Tackles in rounds one and two**: round one takes 9.6 of 100 (real 12.1), round two 14.5 (real 8.2).
- **Corners without a club in April** while clubs keep eight receivers: that is the spring market's.
