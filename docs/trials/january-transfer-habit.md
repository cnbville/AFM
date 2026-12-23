# January places held for transfers, measured

2026-12-23, thread "Hold January places for transfers" (recruiting gap 3 of 2026-12-22; Cain's yes the same day). How it works: `docs/reference/how-it-works/recruiting.md`, "The January room".

## The gap

High schoolers took a class's places first and transfers got what was left. Three causes:

1. **No habit.** A staff kept January places only for the men it expected to lose to the portal. Real head coaches plan a share of every class for it, and they differ a lot.
2. **No total.** Places were kept by position only. When the other positions filled the class, the kept places were gone too.
3. **A low bar.** Nearly any recruit could take a kept place. He was read at his average over four seasons, against the foot of the depth chart. The replay week by week showed it: a Power 4 school had 34.6 places, meant to hold 14.7, and recruits had taken 29.5 of them by late August. Asking for a starter's level still let 24.2 go. A held place now waits for the man the portal really brings schools like it, and recruits take 21.1 places by December's signing day.

## How it was run

- The full-size world of seed 421 (published 2026-12-10), played on with stand-in games to 28 May 2026, then twice from that day to 28 July 2027 on one build: the new plans (`starter_moves <world> plan`) and the plans as they were (`habitoff`).
- "Real" is 2026, counted off ESPN's rosters and 247Sports' commitments (`data/real-world/transfer_habits.json`). FCS signees are an estimate.
- Both ran before main's all-year commitment switches (PR 1419) and the class plans' spring roles came in; neither was measured with this.
- One recruiting year. The classes of the years after are not measured.

## New men on scholarship, class of 2027, a program

| | Transfers: before | after | real | High school signees: before | after | real | From the portal: before | after | real |
|---|---|---|---|---|---|---|---|---|---|
| Power 4 | 8.4 | **21.7** | 23.6 | 31.7 | **19.4** | 26.1 | 16% | **49%** | 46% |
| Rest of FBS | 8.4 | **21.3** | 20.8 | 35.2 | **22.0** | 25.0 | 15% | **47%** | 44% |
| FCS | 3.0 | **6.6** | 8.4 | 21.8 | **18.3** | 25.9 | 10% | **22%** | 23% |

By head coach:

| | Transfers: before | after | real (2025-26) |
|---|---|---|---|
| Power 4, the coach stayed | 2.6 | 16.4 | 19.3 |
| Power 4, a new coach | 29.1 | 42.2 | 34.1 |
| Rest of FBS, the coach stayed | 1.1 | 14.3 | 18.2 |
| Rest of FBS, a new coach | 26.6 | 42.9 | 27.5 |

How far programs part at the Power 4 (10th, 25th, 50th, 75th and 90th percentile of transfers): 11, 14, 18, 23, 44, against 13, 17, 21, 30, 38 in real life. Before: 0, 0, 3, 7, 30.

Rosters stay at their limit (105.4 of 105.0 at the Power 4 in July, 106.1 before), and the Power 4 two-deep is 0.9 points better (61.9 to 62.7), since the men who came can play now.

## Why the numbers read as they do

- **Transfers are near real because the places are still open when the window opens.** On 1 January a Power 4 school has 20.4 places left and holds 16.7 of them. At staying coaches 14.5 transfers came in the window's first week, 2.2 before.
- **High school signees fall under real.** The share from the portal is right, but the whole class is small: 41 new men a year at a Power 4 school, 50 in real life. It was 40 before, so this did not come from the held places: too few men leave Power 4 rosters in a year. Before, high schoolers alone filled the gap and hid it.
- **New coaches take too many.** 45 to 51 men a school are in the portal when the window opens after a coaching change, so there are more places to fill than in real life. They already took 27 to 29 before.
- **FCS is a little short.** Its share from the portal is at real, but its whole class is 25 men against 34. Half of its programs took four transfers or fewer.

## What is Claude's pick

The sizes with no source: how much each part of a head coach's makeup says about his habit, how far along a recruit is by his first fall (0.3 of the way to his ceiling), and that a held place waits for the middle transfer of the level (eight or more at the position). All proposed, not confirmed. None was tuned to reach the numbers above.
