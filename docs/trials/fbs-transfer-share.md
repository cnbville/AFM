# How many of an FBS roster's men are transfers (2026-12-31)

The question: PR 1723 read transfers at 36% to 37% of FBS rosters, real 27%. Is it so, and why?

## The answer

- **Today's share is at real.** The 36-37% was read in February, when most freshmen aren't on the roster yet, and set beside rosters of fall 2025. Read in September, as real rosters are, the world holds 29% to 30% in 2025 (real 28.1) and 30% in 2026 (real 30.9).
- **The years before 2021 were wrong**: 9% to 12% of a roster, real 3% to 6%. That is fixed.

## Why there were too many before 2021

Until 2021 a transfer into FBS sat out a year. The game knew the rule, but only booked the year on the day he landed. Neither he, his old staff nor a new staff weighed it before he moved. So backups went from one FBS school to another as if they would play at once.

The fix is one question asked before the move, `recruiting::would_sit`, by the rules of the next fall. It holds for the NCAA's old year, a second transfer's year until April 2024 and the college sports law's once it is signed:
- He holds on harder when he would sit, and nobody moves to sit out his last season.
- He reads the room at the new school as a year without a snap, then the seasons he has left.
- A new staff counts the seasons it would get from him, pays less for him, and doesn't fill next fall's opening with him.

How it works: `docs/reference/how-it-works/recruiting.md`, "Sitting out". Sizes proposed, not confirmed. No size was changed after the worlds were read, and the era factor stayed as it was.

## Before and after

Full-size worlds, three years of history before the first fall, stand-in games. Transfers' share of FBS rosters each September 1 in percent, academies left out, walk-ons in, men from another FBS or FCS school only (the real count can't see junior colleges and most of Division II).

| Fall | Real | Before, seed 5009 | Before, 5021 | Now, 5009 | Now, 5021 |
|---|---|---|---|---|---|
| 2017 | 2.8 | 11.7 | 11.7 | 7.1 | 6.6 |
| 2018 | 3.5 | 9.8 | 9.4 | 6.3 | 5.3 |
| 2019 | 4.9 | 8.5 | 9.1 | 5.5 | 5.5 |
| 2020 | 5.6 | 9.5 | 9.3 | 5.8 | 5.4 |
| 2021 | 9.1 | 12.5 | 13.3 | 9.0 | 8.6 |
| 2022 | 12.9 | 13.4 | 13.7 | 12.4 | 11.7 |
| 2023 | 18.7 | 17.7 | 17.2 | 16.3 | 15.2 |
| 2024 | 22.9 | 20.4 | 19.9 | 20.1 | 20.4 |
| 2025 | 28.1 | 28.1 | 29.0 | 30.6 | 31.1 |
| 2026 | 30.9 | 30.1 | 29.7 | 30.0 | 30.8 |
| 2027 | | 30.7 | 31.0 | 32.1 | 31.1 |

A third world on the old code (seed 5039, first fall 2024) stays flat: 29.7% in 2026, 31.9% in 2027 and 2028, 31.2% in 2029.

- 2017 and 2018 still carry the first rosters each world is built with, so they read high. They fall every year until 2020.
- FCS rosters: 15.3% to 16.0% in 2026 (real 15.9%).
- 2023 is 2 to 3 points under real. Second transfers now weigh their year in those falls; in real life many got waivers. The world has none.
- 2025 is 2.5 to 3 points over real.

## What is left

- **Power 4 teams take too many men from the rest of FBS, and the rest of FBS is short.** September 2026: Power 4 34% to 35% (real 29.6%), 13 to 14 men a school from the rest of FBS (real 8.7). The rest of FBS 25% to 26% (real 32.2%): 13 men a school who came down from a power team (real 17) and 5 from FCS (real 8), but about 6 from Division II and below, where real rosters list 1 (a floor). The same before and after this fix.
- **No waivers from 2021 to 2023**, when many second transfers got one.

## How to measure

`transfer_stock new 1.0 3 <seed> 2017 2027` (about 3 hours on a GitHub machine), or on a written world. Real numbers: `data/real-world/transfer_stock.json`. Never compare a February world with a fall roster.
