# Coach standing on seed 557: before and after

The world measure of coach standing (PR 953, standing reads the résumé) and its words by place (PR 1034), Cain's yes of 2026-12-10, 21:09 UTC.

- **The world:** seed 557, scale 0.1, 30 years of history on the engine, read by `carousel_check`.
- **Before:** main d18b87c (2026-12-10), before PR 953. Built in a thread in 3 h 0 min.
- **After:** main 5425cd8 (2026-12-11), with PR 953 and PR 1034. Built on GitHub (Carousel check run 48687904403) in 2 h 33 min.
- **Raw output:** the project folder `afm/coach-standing/` (`seed557-before-d18b87c.txt`, `seed557-after-5425cd8.txt`).

One seed each way, and 69 merges lie between the two runs, so a small move can be noise. The moves below are far past it.

## 1. Standing on the trade's scale (PR 953)

"16+" is the old cut for "One of the best in the game", kept to read against.

| Men in a job now | Before: mean, 16+ | After: mean, 16+ |
| --- | --- | --- |
| NFL head coaches (32) | 18.05, 93.8% | 17.75, 90.6% |
| FBS head coaches (136) | 17.42, 83.8% | 17.02, 72.1% |
| FBS coordinators (266) | 16.48, 64.9% | 15.59, 45.5% |
| FBS position coaches (1,057) | 13.62, 25.9% | 13.34, 15.0% |
| FCS head coaches (130) | 14.68, 27.1% | 13.15, 7.7% |
| D2 and below head coaches (603) | 11.17, 4.3% | 10.55, 0.3% |
| High school head coaches (1,410) | 11.94, 13.7% (max 19.82) | 9.38, 0% (max 13.50) |

- Men in a job at 16 or more: 1,064 before, 498 after. Of them, 90 had never coached above a high school before; none after.
- High school head coaches on the colleges' buzz list (a state title in the last two seasons and 90% wins): 4 at a median 17.4 before, 34 at a median 11.2 after.
- The crowd at the top of FBS and the NFL stays: most head coaches still stand at 16 or more (GAPS, "Standing still crowds the top at FBS and the NFL").

## 2. Whom FBS staffs hire

| FBS on-field hires since 2016 | Before | After | Real |
| --- | --- | --- | --- |
| Straight from a high school job | 1.3% | 0.2% | 0.9-2.1% |
| From an FCS staff | 26.1% | 21.3% | 13-16% |
| Head coaches and coordinators new to coaching | 0.7% (11) | 3.0% (55) | about none |

- From high school: coordinators 16 of 1,389 before, 0 of 1,547 after; position coaches 68 of 4,915 before, 13 of 5,137 after. The fix for Cain's report went past real (GAPS, "FBS staffs almost never hire from high school").
- New to coaching: 6 of today's 136 FBS head coaches and 11 of 266 coordinators had no college or NFL job before this one (1 and 2 before), and each of the 15 the read lists had no coaching job at all. Of the 55 such head coach and coordinator hires since 2016, 56% were Black (36% of 11 before; GAPS, "FBS head coaches and coordinators with no coaching job behind them").
- From FCS: fewer than before, still past real (GAPS, "FBS staffs hire from FCS staffs too often").

## 3. The words by place (PR 1034)

As the trade reads each man (no seat, or an FBS or NFL seat):

| Men in a job now | Best | Highly | Well | Respected | Little known | Unproven |
| --- | --- | --- | --- | --- | --- | --- |
| NFL head coaches (32) | 3 | 21.9% | 28.1% | 31.2% | 6.2% | 3.1% |
| FBS head coaches (136) | 2 | 16.2% | 24.3% | 29.4% | 22.8% | 5.9% |
| FBS and NFL offensive coordinators (166) | 10 | 13.9% | 25.3% | 29.5% | 19.9% | 5.4% |
| FBS and NFL defensive coordinators (164) | 10 | 14.0% | 25.0% | 29.9% | 19.5% | 5.5% |
| FBS position coaches (1,057) | 40 | 16.4% | 24.9% | 29.6% | 20.1% | 5.3% |
| FCS head coaches (130) | 0 | 0% | 0.8% | 6.2% | 27.7% | 65.4% |
| D2 and below head coaches (603) | 0 | 0% | 0.2% | 0.2% | 1.3% | 98.3% |
| High school head coaches (1,410) | 0 | 0% | 0% | 0% | 0% | 100% |

- "One of the best in the game" went to 70 men: the top 5 head coaches, 10 coordinators a side and 5 coaches of each room, plus 5 men outside the field who stand among them (3 offensive and 1 defensive coordinator in other leagues, and an FCS offensive coordinator who was an NFL head coach). None of the 70 coached only high school.
- Below FBS and the NFL, each man's own level reads him (a seat at his level) with the same spread: the best 2.7-12.8% (a small field's handful is at least one), then about 15% highly regarded, 25% well regarded, 23-30% respected, 15-20% little known and 5-13% unproven (the other leagues' small fields read coarser).
- 62 high school head coaches read "One of the best in" their state's high school football (4.4%); the trade reads all 62 as unproven.
- Below FBS the trade's view is mostly "Unproven" (unproven at this level, as real searches say), since the crowded FBS field stands above almost everyone (GAPS, "Standing still crowds the top at FBS and the NFL").
- NFL coordinators read lower than FBS coordinators: 41-44% of them little known to the trade, against 14% of FBS coordinators, since they stand lower on the one scale (mean 14.7 against 15.6; 14.5 and 16.5 before PR 953; GAPS, "NFL coordinators stand below FBS coordinators").

## 4. The carousel moved between the runs

Neither lane changed the firing rules (the hot seat and the boss's patience don't read standing), but PR 953 changes whom every search hires, and the carousel moved:

| FBS head coaches since 1996 | Before | After | Real | Seeds 421, 431, 451 (b745c35) |
| --- | --- | --- | --- | --- |
| A new head coach a season | 18.3% | 22.7% | 17.6% | 19.5-20.6% |
| Median finished run | 4 seasons | 3 seasons | 4 | 3-4 |
| Runs lasting five seasons | 47.0% | 33.8% | 43.3% | 43.1-46.3% |
| Jobs ended by an in-season firing | 15% | 27% | | |
| Jobs ended by leaving for another job | 19% | 23% | | |
| Fired during his second season | 24 | 63 | | |
| Left for another job after one season | 28 | 54 | | |

- The three full worlds on main b745c35 (`docs/trials/worlds-421-431-451.md`; their five-season row is the book's read, head coaches who reach a fifth season) already had the one stored hot seat (#921) and the schedule in the name (#943), and they turned over near real. So the move came after b745c35.
- The changes to staff code after b745c35 and up to the after run: PR 953 (standing, which every search reads), in-state searches (#994), the offer bar's smooth fall (#1017) and the boss's leverage read (#974). Searches that read interest (#1047) merged after the run.
- Not traced (GAPS, "FBS head coaches change jobs too often since 2026-12-10").
