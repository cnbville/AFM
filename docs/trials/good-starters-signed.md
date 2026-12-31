# Good NFL starters who sat unsigned until May

2026-12-30, thread "Sign good NFL starters before the draft". Every size here is proposed, not confirmed.

A third to a half of the good starters on expiring deals had no club on draft day. Real starters sign within days of free agency opening.

## The real number

These are men whose deal ran out, who reached the market and had played 60% or more of the snaps (`data/real-world/nfl_free_agents.json`): 64% have a deal a week in, 74% after two weeks, 78% by the draft, 83% by June 1 and 90% by opening day. Of the men paid 2% of the cap or more, 95% have one by the draft.

Men who re-sign with their own club before the league year are left out, in AFM too. That makes AFM's old number worse than "a third to a half": in spring 2026 only 25% of the starters who reached the market had a deal by the draft, and 9 to 13% in later years.

## Three causes

**1. A deal cost too much in its first year.** A real deal pays most of its first-year cash as a bonus. The bonus counts evenly over the deal, so a deal worth 3 to 5% of the cap a year counts half of that in year one (`data/real-world/nfl_deal_shape.json`). AFM's counted 74%. Clubs were out of room after one or two signings, and 24 to 26 of 32 clubs had no room for a good starter in March.

**2. Clubs made room only after the draft.** Real clubs restructure in March to pay a starter. AFM's AI clubs did it for a starter only from the draft on.

**3. Men ask a price nobody pays.** With room fixed, 28 to 30 of 32 clubs say no because of the price. The ask falls 1% a market day, so it takes until May or June to meet the market. The thread "Stop old backups winning jobs back" owns this one and builds on this change.

## What was built (PR 1739)

1. A deal pays its first year mostly as bonus, and the salary rises after it (`money::Terms::spread_first_year`). AI clubs, a man's own club, your staff's offers and agents' asks all use it.
2. AI clubs restructure for a starter from the first day of talks (`late::stretches`). They keep the draft class's money apart.
3. Before a long deal a club reads next year's books (`market::next_year_left`), so cheap first years can't pile up in later ones.
4. `signing_check` measures all of it: who signs when, why not, what deals count, the books and first-round quarterbacks.

## Result

Seeds 421 and 651, eight springs each (2026 to 2033), NFL games on the engine. "Before" is the same seeds without the change. All shares are of the men who reached the market.

**Signed by the draft**

| | Real | Standard before | Standard after | Gen 2 before | Gen 2 after |
| --- | --- | --- | --- | --- | --- |
| Paid 2% of the cap or more | 95% | 39% | 83% | 43% | 83% |
| Graded 85 or better | | 36% | 59% | 36% | 61% |
| Graded 80 or better | | 23% | 45% | 30% | 54% |
| Played 80% of the snaps | 87% | 14% | 29% | 21% | 43% |
| Played 60% of the snaps | 78% | 12% | 27% | 20% | 40% |

**Starters with 60% of the snaps through the spring (standard)**

| | Real | Before | After |
| --- | --- | --- | --- |
| A week in | 64% | 11% | 19% |
| Two weeks | 74% | 12% | 24% |
| The draft | 78% | 12% | 27% |
| June 1 | 83% | 38% | 34% |
| Opening day | 90% | 83% | 75% |

**What a new deal counts in year one, as a share of its yearly price (standard, 2027 on)**

| Yearly price, share of the cap | Real | Before | After |
| --- | --- | --- | --- |
| 1 to 3% | 0.59 to 0.75 | 0.76 | 0.70 |
| 3 to 5% | 0.50 | 0.59 | 0.48 |
| 5 to 8% | 0.44 | 0.47 | 0.39 |
| 8% or more | 0.39 | 0.38 | 0.30 |

**The books, the middle club, share of the cap (standard)**

| | Before 2026 | Before 2033 | After 2026 | After 2033 |
| --- | --- | --- | --- | --- |
| Free when the league year opens | 16 | 13 | 16 | 14 |
| Free on draft day | 9 | 7 | 8 | 6 |
| Next year's room, draft day | 30 | 18 | 22 | 15 |
| Yearly prices of all its deals, opening day | 112 | 106 | 112 | 103 |
| Owed to men who left, opening day | 14 | 17 | 14 | 22 |

Pay doesn't spiral. The money owed to men who left goes to 20 to 24% of the cap from 2028 on, where it was 17 to 21%.

**First-round quarterbacks.** This change doesn't lower them: 3.6 a year (3.4 before, real 3.0), which is within chance for 16 drafts. The guess was half right. Clubs whose passer had left took fewer, 1.4 a year (1.8 before). Clubs that still had theirs took more, 2.1 (1.6 before).

**Gen 2's first round isn't readable here.** These runs play college games on the quick stand-in, and Gen 2 drafts on what a college player shows in games.

**A bug found on the way, fixed.** In both Gen 2 worlds a new expansion club started its first year with room worth 2.6 to 2.8 times the cap, before this change too. When a season's books closed, the unused room of every club was written down, also of a club that had been awarded but wasn't playing yet. So it brought along the caps of two seasons it never played. Now only clubs that play the season close their books (`pro::black_monday`).

**NFL points a game.** Three more runs on main with this change (seeds 421, 431 and 451, `qb_check`, eight drafts and seven seasons each, 2026 to 2032) give 23.4 points a team game: 22.7, 24.2 and 23.3 (real 22.5). The last report had 24.7 on the same seeds over twelve seasons, before this change. Other engine work landed in between, so the drop isn't this change's doing. What it shows is that scoring didn't go up. The first round had 3.6 quarterbacks a year in these runs too (22, 37 and 27 in eight drafts each; 3.8 in the last report, real 3.0).

## What's left

- **Asking prices.** Starters below the top still wait. The other thread's trial, on top of this change, has 58 to 71% of the starters signed by the draft in spring 2026 on seeds 421 and 431.
- **Middling men in August.** Fewer men graded 72 to 80 have a club on opening day, 62% of those who reach the market (79% before). Clubs spend more on good men in spring. That is the likely reason, but it isn't traced.
- **Extensions.** Built 2026-12-31, see the next section.
- **The biggest deals** (8% of the cap or more) now count 0.30 of their yearly price in year one (real 0.39).

## Big extensions count like real ones (2026-12-31, PR 1757)

Every size here is proposed, not confirmed.

**The first number was read wrong.** The "0.52 to 0.57 against real 0.33" above set AFM's second year beside real life's first. An AFM extension was read from its first year of new money, a real one from the year it is signed. Read alike, year one was close, and years three and four carried 15 to 20% too much.

**The cause.** The bonus was paid the day an extension was signed, but the cap counted it only from the next league year. This year's old salary stayed whole. So the year of the signature carried nothing new, and the later years carried it all.

**What was built**

1. The bonus counts from the day it is signed, over at most five league years. This year's old salary above about the minimum turns into bonus with it (`money::extend`).
2. A club needs room this year for what the extension adds. It restructures for a starter when it lacks it.
3. Clubs stopped paying extensions up front after 2017, as real ones did.
4. An option bonus from 2021 on. A club short of room pays a starter it can't replace less now and turns most of next year's salary into a bonus next spring. 43% of 205 real big extensions since 2021 have one.
5. A club reads next year's books as it will run them, with the restructures it does every spring (`market::spring_savings`). With points 1 to 3 alone clubs signed about half as many big extensions, because they read next year as if every deal stayed as written.

**Share of its yearly price an extension counts, years one to four from the signature.** Eight springs, seeds 421 and 651, standard careers, games on the stand-in. "Before" is from the day before the change, on the same worlds.

| Extensions | Real 2021-26 | Real, as written (2026, no option bonus) | Before | After |
| --- | --- | --- | --- | --- |
| Off a rookie deal, 3% of the cap or more | 0.30 0.49 0.74 0.89 | 0.32 0.78 0.92 1.07 | not split | 0.38 0.73 0.97 1.04 |
| Veterans, 3% or more | 0.66 0.71 0.85 0.86 | 0.58 1.15 1.19 1.13 | not split | 0.71 1.08 1.17 1.17 |
| 3 to 5% | 0.51 0.63 0.82 0.94 | | 0.47 0.73 1.19 1.15 | 0.61 0.98 1.10 1.08 |
| 5 to 8% | 0.39 0.56 0.84 0.89 | | 0.42 0.64 1.18 1.13 | 0.54 0.92 1.07 1.07 |
| 8% or more | 0.38 0.51 0.67 0.85 | | 0.38 0.59 1.16 1.15 | 0.48 0.80 1.05 1.09 |

AFM's rows are the deals as written. The real ones from 2021 to 2025 also hold the restructures that came later, which move money out of years two and three. So the second column of real numbers is the like-for-like one, and AFM's deals follow it. Year one is still 0.06 (rookie deals) to 0.13 (veterans) high. The bill now comes from the first year on, not two years later.

**The books over the same eight springs, on main without and with the change** (runs 52920611903, 52920614938 and 52920606806, 52920608846). The middle club on opening day, share of the cap, average of the eight springs:

| | Seed 421 without | With | Seed 651 without | With |
| --- | --- | --- | --- | --- |
| Big extensions a year, 3% or more (real about 45) | 41.5 | 39.5 | 48.5 | 45.6 |
| Room | 3.6 | 3.8 | 4.8 | 4.4 |
| Next year's room | 10.9 | 7.8 | 11.6 | 9.4 |
| Owed to men who left | 14.1 | 15.1 | 12.8 | 12.9 |
| The same, first and last spring | 15, 21 | 15, 20 | 12, 17 | 12, 17 |
| Yearly prices of all its deals | 108.9 | 109.0 | 108.2 | 109.0 |
| Restructures a year, all clubs | 191 | 220 | 176 | 190 |
| Graded 80 or better, kept by their club | 73% | 74% | 76% | 73% |

So cap use and dead money stay steady. Every man graded 80 or better who reaches the market still signs by the draft. Next year's room is 2 to 3 points lower, because the bonus is on the books a year sooner.

**Gen 2 careers sign fewer.** On seed 421 (one world) they sign 20 big extensions a year, about 39 before. Their clubs have 2% of the cap free on opening day, half of what standard clubs have, and dead money of 25% (23% before). They keep as many of their stars (60% of those graded 80 or better, 59% before), mostly on new deals when the old one ends. The likely reason is that Gen 2 still prices every position on the edge rushers' pay scale (`docs/trials/middling-starters.md`), so the middle of a roster eats the room: standard clubs signed half as many too until that was fixed. It isn't traced in Gen 2 itself.
