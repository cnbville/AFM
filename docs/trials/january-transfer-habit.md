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

## Measured together, and why too few men left (2026-12-24)

Thread "Let more players leave Power 4 rosters" (final college pass, piece 13). The held places (PR 1468), the class plans around leaving starters (PR 1415) and recruits choosing by the room (PR 1420) were measured together on seed 421, then again with the fixes below. Both runs play the same 1 September 2026 rosters to 1 September 2027 on stand-in games (`roster_flow`; the fixed run starts again from a 1 January copy of the first). Real is ESPN's rosters (`data/real-world/roster_flow.json`, `scripts/roster_flow.py`).

**The real target was too high.** The 26.1 high school signees above are the class of 2026, the last one signed for bigger rosters. The classes of 2027 stand at about 21 a Power 4 school.

**Why too few men left**

1. **Seniors always came back.** From 2026-27 every Division I man has five seasons in five years, but the game asked only the men with the 2020 COVID year whether they wanted one more. Every other senior stayed. Now each decides (`world/extra_year.rs`).
2. **A transfer had to play like a starter.** The bar was the weakest quarter of a division's starters, for depth too. 83% of FCS entrants and 14% of Power 4's had no Division I staff after them, so they dropped out of Division I or came back. Now the bar is the depth of schools like it (`DepthBars`).
3. **No staff compared the men in the portal.** Whoever cleared the bar and decided first took the place. Division II standouts, first in line on raw play, took places from Power 4 and FBS backups. Now a level's staffs hold out for the best men their places can take (`market_cuts`).
4. **A man with nothing on his mind skipped part of his decision** (found by PR 1533): his level's average and the pull from other schools (`stay_read::raw`). Few men, now read like anyone.

**Men a school, September 2026 to September 2027**

| | Back | At another school | Gone | New men | from Power 4 | rest of FBS | FCS | below | high school |
|---|---|---|---|---|---|---|---|---|---|
| Power 4, before | 69.3 | 22.1 | 23.1 | 40.9 | 6.8 | 7.1 | 2.8 | 4.1 | 17.6 |
| Power 4, now | 66.7 | 22.0 | 25.8 | 42.6 | 8.1 | 7.4 | 2.2 | 3.2 | 18.8 |
| Real 2026 | | | | about 50 | 12.6 | 7.6 | 3.2 | 0.2 | 26.1 (2027 about 21) |
| Rest of FBS, before | 68.1 | 22.4 | 22.9 | 39.6 | 7.8 | 7.4 | 2.4 | 1.1 | 18.1 |
| Rest of FBS, now | 64.7 | 22.4 | 26.3 | 42.3 | 7.3 | 6.5 | 1.7 | 4.7 | 19.1 |
| Real 2026 | | | | | 8.1 | 6.1 | 6.1 | 0.5 | 25.0 |
| FCS, before | 80.7 | 13.5 | 17.6 | 27.8 | 1.7 | 1.5 | 0.4 | 2.5 | 16.7 |
| FCS, now | 77.1 | 13.1 | 21.5 | 31.2 | 2.0 | 2.4 | 1.0 | 1.7 | 18.1 |
| Real 2026 | | | | | 1.0 | 2.1 | 2.7 | 0.4 | 25.9 est. |

- **Rosters shrink by 5 this year**, as the men exempt from the 105 limit leave (114.5 to 109.2 at Power 4), so five leavers a school are not replaced. In the year after, which only the run before the fixes played, Power 4 schools took 45.7.
- **Fourth-year men now go at the real rate**: on no Division I roster a year later, 27% at Power 4 (19% before the second build, real 29%) and 31% at the rest of FBS (real 34%).
- **Power 4 starters who enter** land at another Power 4 school 72% of the time (real about nine in ten), backups 30% (20% before staffs compared the men).
- **February's signing day**: of 299 FBS commitments the evening before, 11 signed elsewhere because there was no place. PR 1487 saw 173 of 395 on a small world.

**Not at real yet**: second- and third-year men at Power 4 leave less (32% and 33%; real 37% and 45%).

**One flow went the wrong way.** The rest of FBS now takes 4.7 men from Division II and below (1.1 before, real 0.5) and only 1.7 from FCS (real 6.1). The likely cause is that too few good FCS men enter: 1.9 starters a school. In real life about 5 men a school move up to FBS a year. The pull of a bigger stage (`stay_read::weighed`, `elsewhere`) reads FBS starters only, so an FCS standout never feels it, and the staffs fill those places with the next best men. Not fixed here.

Sizes (what each role says about a fifth season, 1.3 calls for every place) are Claude's picks: proposed, not confirmed.
