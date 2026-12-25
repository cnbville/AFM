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

A first-season man is judged on that season like anyone else, and most first seasons are losing ones (111 of 187 at group schools). Nobody hires him in December off what he did before he took the job. And he seldom goes even when he wins: of 135 first-season men at .500 or better 6 left, where the settled men's rates would give 11.5 (over every record 9 of 318, where they would give 13).

## The causes

A search weighs a coach's standing and what he has done lately: 10 points for a season's worth of wins above what his roster should have won last season, 4 for the season before (`Coach::hiring_buzz_seen`), and 6 more for each of the last three (`staff::hotness`). It read those seasons whatever the job they were made in and however long ago. Two things followed.

- **A head coach was sold twice for the same season.** The year that made a man a head coach in December still stood in his heat the next December, beside his first season in the new job, and it stood in his standing as well. Men in their first season were 53% to 62% of the sitting head coaches a search called and half or more of those it hired.
- **Old results never aged.** A man out of coaching kept his last three seasons as if they were the last three. One man who had last been a head coach in another league was hired in most replays of the 2025 winter off results from years before; none of the 131 real hires of 2021 to 2025 came that way.

The second cause: **nothing held a man in his first year.** He has just signed a class, hired a staff and given both his word, the price of getting him out of his deal is usually at its highest that year, and everyone who runs a search knows it. The game had none of that. A new head coach even stood out: he was the best man on the market a year ago, so his standing is high, and his answer counted only the years a man has been settled.

Too many head coaches moved, so an earlier fix cut every college head coach's yes to three quarters (minor bug 124). That hid the cause and hit the wrong men: the settled winners real programs hire turned down real steps up.

The other two findings were gone or nearly gone on main before this lane, through the carousel's work since 11 December: nobody hired as an FBS head coach or coordinator from 2016 to 2026 on this world was new to coaching, and a winter opens as many FBS head jobs as real ones. This lane checked both and changed what was left, who gets the call and who says yes.

## The fix

- `staff::lately`: his results as a search counts them. Only the seasons made in the job he holds; the ones before are in his standing. A man between jobs shows them where they fall, so a year out his last season counts as the one before, and three years out nothing is left. The hiring buzz, hotness and the names in the rumors about an open head job (`storylines/detect/daily.rs`, `candidates`) read it.
- `weigh_offer_at`: the flat × 0.75 on a college head coach's yes is gone. He weighs a bigger program on the pull and his makeup, as every coach does.
- `FIRST_YEAR` in `pull_parts`: a head coach who has coached one season or none in the chair weighs another job 0.1 lower, as much as the step from a position coach to a head coach adds. A search reads the same part, so it seldom calls him. A big enough step and raise still move him, and his ambition and loyalty weigh in as always. High school head coaches aren't in it: their road up goes through college staffs.

One new size came in (0.1, proposed, not confirmed) and one went out.

## What was run

- The full-size summer world of seed 661 (scale 1, 30 years of history on the code of 19 December, so its past doesn't count here), every game on the stand-in, played to 20 November 2025 and through the winter, then on to the winter of 2026.
- The same 28 days, 20 November to 18 December, replayed on other luck (`AFM_LUCK`), when most head jobs are filled. The winter of 2025 opens with 132 FBS head coaches, 49 of them in their first season; that of 2026 with 137, 25 of them in their first.
- Three versions: before; the results dated to the job and the flat cut gone; the same with the first year.
- Twice the winter of 2026: once with the coaches the old code hired in 2025, once with those the new code hired.

## Results

Moves from one FBS head job to another, a winter. The first number adds up the chances behind every offer made, which carries less luck than counting; the men who went are in brackets. The last column gives each winter's men the real rates above, off their own records.

| | Before | Results dated to the job | With the first year too | Real men with the same records |
|---|---|---|---|---|
| First-season men, winter 2025 (49 men) | 2.5 (10 of 196) | 1.3 (10 of 343) | 0.7 (0 of 49) | 1.5 |
| Settled men, winter 2025 (83) | 1.2 (6 of 332) | 2.1 (14 of 581) | 2.1 (2 of 83) | 4.8 |
| First-season men, winter 2026 (25) | 5.1 (3 of 25) | 3.9 (14 of 100) | 1.0 (2 of 50) | 0.4 |
| Settled men, winter 2026 (112) | 4.0 (3 of 101) | 3.3 (19 of 448) | 3.4 (11 of 224) | 7.1 |
| First-season men, winter 2026, hired by the new code (22) | | 0.9 (1 of 44) | 0.8 (1 of 44) | 0.3 |
| Settled men, the same winter (115) | | 5.6 (10 of 230) | 4.8 (11 of 230) | 7.2 |

- **First-season men stay.** Over the three winters both halves together move 2.5 of them, real men with their records 2.2. On the new code's own coaches 1 of 44 left (2.3%, real 2.8%).
- **Settled men go up from the smaller schools as real ones do.** At group schools 2.5 went in the winter of 2025 and 4.7 in 2026, where the real rates give their records 3.0 and 5.0; those who won three quarters of their games leave 25% to 30% of the time (real 29%), and under .500 nobody does (1%). With both halves 4.8% of all settled men left in 2026 (22 of 454, real 5.2%). What is missing against the last column sits at the power schools, whose settled men almost never leave for another one.
- **The total is at real.** A winter opens and fills 19 to 28 FBS head jobs by 18 December (real 24.75 a season in all); 6 to 6.5 of them in 2026 go to a sitting FBS head coach (real 6.1). The 27% more openings of the 2016 to 2024 seasons is the history's own code.
- **Who gets the jobs** in 2026: sitting FBS head coaches 23% to 27% (real 25%), head coaches of every kind 45% to 50% (real 49%), the school's own coordinator 21% (real 9%).
- **Nobody new to coaching** became an FBS head coach or coordinator in any run.
- **Colleges below the FBS**: 5.4% of FCS head coaches left for another job in the 2025 winter with the results dated to the job (6.2% before, real 5.3%), 3.1% in Division II (1.9%, real 6.9%), none in Division III and the NAIA (0.8% and none, real 3.6% and 5.6%). The first year took none away: the FBS searches that no longer call a first-year man call an FCS head coach instead.

## Who else reads it

The same read of a coach's last seasons is behind his price and place in the market (`staff/pay.rs`), the hotter names your boss can hire (`hotter_names`), the answers to your applications (`front_office/answers.rs`), the promise that a coach stays (`folk/ai_promise.rs`, `folk/parts/catalogue.rs`), your own candidacy, and NFL and high school searches. They change with it, for the same men and the same reason. A recruit's read of a head coach's record (`fortunes.rs`) already knew where it was made and is unchanged.

## Left

- A settled head coach at a power school almost never leaves for another one: none in most replays, where the real rates give 1.5 to 2 a winter.
- A school's own coordinator gets the head job twice as often as in real life (16% to 21%, real 9%).
- A unit's numbers (`stat_buzz`) still follow a coordinator into his new job at half strength for a year.

## Measure it again

`carousel_check world <world file> 135 2016 2024 eve.afmworld` from a summer world, then `AFM_LUCK=1 carousel_check world eve.afmworld 28 2025 2025`, about 3 minutes a replay on 4 cores.
