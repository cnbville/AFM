# The offer bar: a smooth fall in place of the cliff

Thread "Smooth the coach offer bar", 2026-12-10. Lane 3 of the CL7 carousel lanes (`docs/handoff/agreed-not-built.md`, 10b; Cain: "agreed" to the five questions of `docs/trials/cl7-family-moves.md`). Every size here is proposed, not confirmed.

## The cause

An AI coach in a job weighs an offer as one pull (`staff::weigh_offer`): the job, the money, the NFL, his roster, his age, his roots, his family, his seat. A pull of 0.03 or less was a no without a roll; just over it he said yes 35-50% of the time (30-40% for a college head coach). So any small part could end a whole chance at once: 88% of the answers CL7's family pull turned came at the bar, and a family part of -0.004 weighed as much as a 40% chance. A real man near indifference leans; he doesn't jump.

## The fix (`world/staff.rs`)

- `over_bar`: the parts of a move the world doesn't keep (his wife's read of the town, the athletic director across the table, the facilities tour, a friend on the staff) are read as a normal spread around his pull, `OFFER_SPREAD` 0.02, about one part he does weigh (going home is 0.03, his family's pull 0.005-0.04). The chance the move clears the bar, `OFFER_BAR` 0.03, is Φ((pull − 0.03) / 0.02): half at 0.03, about 7% at a pull of 0, under 0.2% at −0.03, nothing at the median step down a search calls (−0.17), about 98% at 0.07.
- His chance of yes is that times his old chance (0.35 + ambition − loyalty + 1.5 × pull, 5-95%, × 0.75 for a college head coach). Every offer now rolls. His school's counter reads the same fall on the same roll.
- The measure's log (`coach_life::note_offer`) reads the same chance, so `family_moves.py`'s "under the bar" count is now always 0: the family's effect comes through the fall.
- Not changed: who a search calls (the next lane, "Searches that read interest"), coordinator firings (after it), the NFL's and high schools' searches.

## What was run

- **`family_check`** on seed 577 (new), scale 0.03, 10 years of history, every game on the stand-in, on main e4a95cd with the fix, twice: once with the old cliff (a temporary switch for the measure only, taken out before the merge; the shipped code is the smooth world's). About 30 minutes each, side by side on 4 cores.
- Read with `tools/coach_life/offer_bar.py 2016 cliff=<dir> smooth=<dir>`. Recorded seasons 2016-2025 unless they say otherwise.

## Results

**Offers to men in jobs, by the pull he read (2016-2025):**

| Pull | Cliff: calls, yes | Smooth: calls, yes |
|---|---|---|
| below −0.10 | 130,763, 0 | 133,740, 0 |
| −0.10 to −0.05 | 34,570, 0 | 35,973, 0 |
| −0.05 to −0.02 | 28,766, 0 | 28,097, 7 |
| −0.02 to 0 | 18,996, 0 | 18,592, 132 (0.7%) |
| 0 to 0.03 | 16,250, 9 (0.1%) | 16,350, 1,071 (6.6%) |
| 0.03 to 0.06 | 7,454, 2,528 (33.9%) | 8,155, 2,027 (24.9%) |
| 0.06 to 0.10 | 4,532, 2,032 (44.8%) | 4,922, 2,120 (43.1%) |
| over 0.10 | 7,397, 4,564 (61.7%) | 7,669, 4,625 (60.3%) |
| all | 248,728, 9,133 (3.7%) | 253,498, 9,982 (3.9%) |

The cliff's 9 yeses in the band under it are pulls a hair over 0.03, which the log writes to four places. Why: the fall gives about 1,200 yeses to men just under the bar and takes about 500 from men just over it; the band under the bar holds more calls, so the yeses rise 9%. Nothing changes far from the bar: 72% of all calls read below −0.05, and those stay no.

**Moves a season, every level:** voluntary moves (left for another job, hired the same cycle) 1,079 with the cliff, 1,190 smooth (+10%); moves after a firing or a gap 1,223 and 1,231. Why: the extra yeses are men near indifference, most of them assistants at every level.

**FBS head coach hires by where the man was** (real 2021-2025: head coach 49%, assistant 37%, NFL 5%, the school's own man 9.2%):

| | Hires | Head coach | Assistant | NFL | Same school |
|---|---|---|---|---|---|
| Cliff | 292 | 28.1% | 52.4% | 3.4% | 16.1% |
| Smooth | 285 | 26.0% | 54.4% | 3.9% | 15.8% |

Unchanged inside the noise (about ±2.6 points). Why: 96% of a head search's calls to sitting head coaches read far under the bar (median −0.17, `docs/trials/sitting-head-coaches.md`), where the fall gives nothing. The gap is who the searches call, the next lane's.

**FBS seasons by how they ended (2016-2025):**

| | Seasons | Ended | Left for another job | Fired or let go |
|---|---|---|---|---|
| Head coach, cliff | 1,360 | 22.3% | 5.6% | 14.0% |
| Head coach, smooth | 1,360 | 21.6% | 5.6% | 13.3% |
| Coordinator, cliff | 2,720 | 57.2% | 17.8% | 38.1% |
| Coordinator, smooth | 2,720 | 58.7% | 18.1% | 39.4% |

FBS coordinators leave on their own as often as before (real about 15% a season of the 40%). Why: their calls too come mostly far under the bar (80-99% of a coordinator search's calls, the same trace). The firings' 1.3-point rise is inside one world's noise; the voluntary share comes with the next lane, then the firings are resized (`docs/trials/coordinator-turnover.md`).

## What it means

- The cliff is gone: a small part moves a man's chance a little (a family part of 0.008 moves it by at most about 6 points of a 40% chance, not all of it), as the lane asked.
- The carousel gains about 10% more voluntary moves, all from men near indifference. The world's two big carousel gaps (sitting head coaches rarely hired, coordinators fired too often) don't move with it: both come from searches that call men a job is a clear step down for. Those are the next two lanes, in that order.

## Same cause elsewhere

- `folk::hiring` (your own offers to coaches) has its own yes line ("yes over 0.05-0.15"), read on your offer's terms, not this bar.
- A man deciding whether to follow a new head coach reads a share with no bar (`staff::bring_his_staff`).
- The pay counter reads the same fall on the same roll (`pay::auction`).
