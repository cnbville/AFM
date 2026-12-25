# FBS head coaches' careers

Thread "Give FBS head coaches real career paths", 2026-12-25. Three open findings from the college pass, one lane: FBS head coaches change jobs too often, their hires come from assistants instead of head coaches, and some had no coaching job behind them. Every size here is proposed, not confirmed.

## Real life

From `data/real-world/coach_firings.json` (392 FBS head coaching changes, 2010-2025), `coach_moves.json` (131 hires, 2021-2025) and Wikipedia's conference standings for every FBS team's record in those seasons.

- 24.75 FBS head jobs change hands a season: 13.3 forced out, 6.1 to another FBS head job, the rest resigned, retired, to an assistant's job or to the NFL.
- A head coach leaves for another FBS head job after 2.8% of first seasons and 5.2% of later ones.
- What decides it is his record in the job he holds:

| His record that season | Group school, first season | Later season | Power school, first season | Later season |
|---|---|---|---|---|
| .750 and up | 3 of 13 (23%) | 21 of 73 (29%) | 0 of 14 | 5 of 98 (5%) |
| .650 to .749 | 1 of 19 (5%) | 6 of 46 (13%) | 0 of 15 | 4 of 55 (7%) |
| .500 to .649 | 2 of 44 (5%) | 8 of 140 (6%) | 0 of 30 | 4 of 129 (3%) |
| Under .500 | 1 of 111 (1%) | 2 of 251 (1%) | 2 of 72 (3%) | 2 of 195 (1%) |

A first-season man moves about as often as a settled man with the same record, a little less with a good one. He moves less often overall because most first seasons are losing ones (111 of 187 at group schools). Nobody hires him in December off what he did before he took the job.

## The cause

A search weighs a coach's standing and what he has done lately: 10 points for a season's worth of wins above what his roster should have won last season, 4 for the season before (`Coach::hiring_buzz_seen`), and 6 more for each of the last three (`staff::hotness`). It read those seasons whatever the job they were made in and however long ago. Two things followed.

- **A head coach was sold twice for the same season.** The year that made a man a head coach in December still stood in his heat the next December, beside his first season in the new job, and it stood in his standing as well. Men in their first season were 53% to 62% of the sitting head coaches a search called and half or more of those it hired.
- **Old results never aged.** A man out of coaching kept his last three seasons as if they were the last three. One man who had last been a head coach in another league was hired in most replays of the 2025 winter off results from years before; none of the 131 real hires of 2021 to 2025 came that way.

Too many head coaches moved, so an earlier fix cut every college head coach's yes to three quarters (minor bug 124). That hid the cause and hit the wrong men: the settled winners real programs hire turned down real steps up.

The other two findings were gone or nearly gone on main before this lane, through the carousel's work since 11 December: nobody hired as an FBS head coach or coordinator from 2016 to 2026 on this world was new to coaching, and a winter opens as many FBS head jobs as real ones. This lane checked both and changed what was left, who gets the call and who says yes.

## The fix

- `staff::lately`: his results as a search counts them. Only the seasons made in the job he holds; the ones before are in his standing. A man between jobs shows them where they fall, so a year out his last season counts as the one before, and three years out nothing is left. The hiring buzz, hotness and the names in the rumors about an open head job (`storylines/detect/daily.rs`, `candidates`) read it.
- `weigh_offer_at`: the flat × 0.75 on a college head coach's yes is gone. He weighs a bigger program on the pull and his makeup, as every coach does.

No new size came in and one went out.

## What was run

- The full-size summer world of seed 661 (scale 1, 30 years of history on the code of 19 December, so its past doesn't count here), every game on the stand-in, played to 20 November 2025 and through the winter, then on to the winter of 2026.
- The same 28 days, 20 November to 18 December, replayed on other luck (`AFM_LUCK`), when most head jobs are filled. The winter of 2025 opens with 132 FBS head coaches, 49 of them in their first season; that of 2026 with 137, 25 of them in their first.
- Today's code: the winter of 2025 four times, the winter of 2026 once. The fix: the winter of 2025 six times (once to March), the winter of 2026 so far once.

## Results

| | Real 2010-2025 | Before, 2025 | Fixed, 2025 | Before, 2026 | Fixed, 2026 |
|---|---|---|---|---|---|
| FBS head jobs filled to 18 December | 24.75 a season in all | 21 | 21 | 25 to March | 25 |
| First-season men who left for another FBS head job | 2.8% | 5.1% (10 of 196) | 3.1% (9 of 294) | 3 of 25 | 4 of 25 |
| Settled men who did | 5.2% | 1.8% (6 of 332) | 2.4% (12 of 498) | 3 of 101 | 4 of 112 |
| Hired as FBS head coach or coordinator with no coaching job behind them | none | none | none | none | none |

- **Off the same record they now move at the real rates.** At group schools settled men who won three quarters of their games left 31% of the time in the 2025 winter (real 29%); under .500 nobody did (1%). The settled share stays under the real one because this world has few settled winners: the old code's turnover left 49 of 132 head coaches in their first season.
- **The total is at real.** A winter opens and fills 21 to 25 FBS head jobs (real 24.75); the 27% more of the 2016 to 2024 seasons is the history's own code.
- **Colleges below the FBS** (no flat cut any more either): 5.4% of FCS head coaches left for another job in the 2025 winter (6.2% before, real 5.3%), 3.1% in Division II (1.9%, real 6.9%), none in Division III and the NAIA (0.8% and none, real 3.6% and 5.6%).

## Who else reads it

The same read of a coach's last seasons is behind his price and place in the market (`staff/pay.rs`), the hotter names your boss can hire (`hotter_names`), the answers to your applications (`front_office/answers.rs`), the promise that a coach stays (`folk/ai_promise.rs`, `folk/parts/catalogue.rs`), your own candidacy, and NFL and high school searches. They change with it, for the same men and the same reason. A recruit's read of a head coach's record (`fortunes.rs`) already knew where it was made and is unchanged.

## Left

- Group schools seldom hire another group school's head coach (2% to 5% of their hires, real 17%).
- A unit's numbers (`stat_buzz`) still follow a coordinator into his new job at half strength for a year.

## Measure it again

`carousel_check world <world file> 135 2016 2024 eve.afmworld` from a summer world, then `AFM_LUCK=1 carousel_check world eve.afmworld 28 2025 2025`, about 3 minutes a replay on 4 cores.
