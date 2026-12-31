# Which positions NFL clubs draft

2026-12-31, thread "Draft NFL positions like real clubs". Standard careers. Every size here is proposed, not confirmed.

Clubs drafted too few receivers and too many defensive tackles and edge rushers. On the code of 30 December, eight runs of careers played on past 2028 (table below, "Before, many years") took receivers with 9.7 of every 100 picks. Real clubs take 12.7 (`data/real-world/draft_demand.json`).

Nothing counts picks by position. A club takes the best value on its own board, so the shares come from where the board puts each position.

## Two causes

**1. Clubs put their own grades on somebody else's line.** The draft lines the positions up on the services' grades: the 20th tackle and the 20th receiver of a class can then be compared. Each club put its own scouts' grades on that same line. But a club's scouts saw the tests and pay for gifts, so their grades run apart from the services' by position. In the seed 421 world's 2026 class, tackles stood 8.4 board points too high on clubs' boards, safeties 4.0, edge rushers 3.7, receivers and linebackers about 2.1, backs and corners 0.6. Tackles took 15 picks of 100 for 7 of the jobs.

**2. An empty place in April counted as a whole job.** What clubs draft for is each position's share of the places they have to fill. A place a man holds counts by the chance he is gone in a year, about a fifth. A place standing empty on draft morning counted in full, though the free agents who will fill it were on the market. Clubs carry eight receivers into April and had no empty receiver place. At corner they had 0.8 a club. So corners were 14.6% of what clubs drafted for (real 11.4) and receivers 10.3% (real 12.8).

## What was built

1. Each club ranks the men at every position by its own grades and lines its own rankings up at the depths the league drafts to (`scouts.rs`, `board_from`; `DraftScale::lined_up`). Its opinion still decides which men, not how many of a position.
2. The best free agents fill the league's empty places before the draft counts them, if they are at least as good as the middle club's last man there (`league::demand_past`, `pro::demand`). A place one of them fills opens as often as any other.

After the second fix, receivers are 12.1% of what clubs draft for and corners 12.3%.

## Result

**Before, many years.** Picks in 100 over careers played on past 2028, eight runs from seeds 421, 431, 451 and 651, on the code of 30 December (the growth check's own table, classes since 2028):

| | QB | RB | WR | TE | OT | IOL | EDGE | DT | LB | CB | S | Summed gap |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Before | 5.0 | 7.9 | 9.7 | 5.6 | 8.2 | 8.9 | 12.7 | 11.8 | 9.7 | 13.0 | 7.7 | 11.6 |
| Real | 4.8 | 8.8 | 12.7 | 5.8 | 8.3 | 8.4 | 11.0 | 8.3 | 10.1 | 12.2 | 7.9 | |

**Before and after, the same mornings.** The seed 421 world on draft morning of 2026 and 2027, each draft made four times on today's code (31 December) and four times with both changes. Picks in 100, against every real draft of 2000-2025:

| | QB | RB | WR | TE | OT | IOL | EDGE | DT | LB | CB | S | Summed gap |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Before | 4.3 | 8.4 | 10.5 | 5.4 | 10.5 | 10.0 | 10.5 | 8.1 | 11.1 | 11.5 | 8.0 | 14.0 |
| After | 4.0 | 8.4 | 13.4 | 5.5 | 8.1 | 8.7 | 10.5 | 8.9 | 10.2 | 10.7 | 7.8 | 6.0 |
| Real | 5.0 | 9.3 | 13.4 | 6.1 | 8.1 | 8.2 | 11.6 | 8.8 | 10.7 | 10.4 | 6.7 | |

Which position stands too high on clubs' boards differs by class: tackles in these two, defensive tackles and edge rushers in the long runs. The cause is the same, and so is the fix.

**By round** the summed gap went from 31.1 to 16.8 in round one (receivers 4.7 to 12.5 of 100, real 13.4; tackles 19.1 to 11.3, real 12.1), 39.2 to 28.6 in round two and 16.4 to 12.9 in rounds four to seven. Round three went from 26.1 to 32.8. One round of two classes is 64 picks, so a single round's number is mostly the class.

## Tried and left out

- **A higher draft price for receivers.** Round one looked as if it priced them too low. With both causes fixed, today's price gives 12.5 of 100 in round one (real 13.4). At .124 it gives 17.2 and at .136 20.3, so the price stays.
- **Coaches' calls, position value and need.** Each was switched off on the same mornings. None moved the shares by much.

## Open development

Those careers draft on their own grade and prices, so neither cause is in them and their results don't change. One run (seed 431, classes since 2028) gave: QB 4.6, RB 9.2, WR 10.4, TE 5.7, OT 7.7, IOL 9.9, EDGE 10.7, DT 9.7, LB 10.8, CB 12.0, S 9.5. Receivers are short there too, about six a year, with safeties, inside linemen and defensive tackles a little over.

## What's left

- Receivers in Open development careers (above).
- Edge rushers in round one: 21.9 of 100 after (18.4 before, real 16.8), on two classes.
- Corners without a club in April while clubs keep eight receivers: that is the spring market's.
