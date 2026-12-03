# The seed 321 world played 10 seasons on (realism audit item 25)

Read-only. Nothing was fixed; each finding has its likely cause and waits for Cain's yes or no.
Asked 2026-11-24 ("agreed"), run 2026-11-24/25, read 2026-11-25/26.

## What was run

- The published seed 321 world (1 January 2026), played to 1 January 2036 with the world log on and every level's games on the match engine: `afm_future` (the game's own play-on, `World::play_on_to`), in two jobs (3 h 11 min and 2 h 33 min), then the book job. Workflows `future-run.yml` (play and book) and `future-read.yml` (reads a book into the repo).
- The book is on the worlds page as the prerelease `future-seed321-20261125-7071c19` (book only, no world file).
- **Which main:** `7071c19` (PR #628), the audit's own engine (`2930ba6`) plus the play-on tool. It does **not** hold the audit lanes that came after: program fortunes P1 (#634), FBS rushing (#641), the NIL split and market refit (#649, #654, #658), the blitz lane (#659). So this read is how the audit-time world drifts, not how today's main drifts.
- The world file was built before the NIL scheme's later items, so the first future year (2026) has one step in the NIL and revenue-share numbers; the years after it are the trend.
- The reader's "against real" checks were built for 2026 and do not age, so every drift below is read from the book's own year series (`read-*.txt` beside this file).

## What holds (no drift)

| Read | 2021-25 or 2025 | 2031-35 or 2035 | Real |
|---|---|---|---|
| NFL starters' mean overall (8+ starts) | 80.8-81.2 | 80.9-81.2 | n/a (kept) |
| Round 1 draftees' overall in their first season | 78.6-81.9 | 79.1-81.4 | n/a |
| FBS program strength, mean (spread) | 61.8 (54.4 to 73.0) | 62.4 (53.9 to 72.3) | n/a |
| FCS program strength, mean | 56.4 | 56.4 | n/a |
| FBS points a team game | 28.7 | 28.8 | 27.0 |
| FBS yards a carry | 5.77 | 5.84 | 5.12 (item 1's fix is not in this run) |
| FBS completion rate | 60.4% | 60.4% | 60.6% |
| High school points a team game | 20.5 | 20.6 | 26.0 (a known gap) |
| Prestige, median of all schools | 0.272 (2025) | 0.269 (2034) | n/a |
| Prestige, top tenth / bottom tenth | 0.416 / 0.169 | 0.403 / 0.173 | n/a |
| Conference strength | flat, +0.1 a year | | n/a |
| Colleges with a draft pick | 119 | 98 | 97 (comes to real) |

The audit's "no rating drift" holds for ten more seasons. Every age band of NFL players gains and loses at the same yearly rates in 2032-35 as in 2022-25 (age 25 +0.53 against +0.45, age 30 -0.68 against -0.69). The all-player means in the log rows fall (FBS 63.4 to 55.1, NFL 73.0 to 70.3), but that is the log's coverage (older seasons keep only players who lasted), not the players: FBS history rows go from 3,800 to 14,400 a year.

## What drifts

1. **The NFL cap outruns the money** (`future_cap`, 8% a year and a 14% media-deal jump in 2030, is about 10.9% a year; revenue grows 6.0%).
   - League revenue 26.0 billion (2026) to 41.3 billion (2034); per club 812 to 1,291 million (+59%).
   - Club costs 611 to 1,105 million (+81%). Players' share of club revenue 43.7% to 55.5%; costs 75% to 86% of revenue.
   - Real: the cap is about 48% of league revenue and follows it. The reader's own check already reads 52.5 against 44.
   - Revenue's own growth is near real (real 2014-24 about 7.2% a year, the world 6.0%).
2. **NFL offense creeps up.** Points a team game 24.1 (2025) to 26.7 (2035), a rise of about 0.25 a year (real 22.5). Passing yards an attempt 7.34 to 7.64 (real 7.05). The FBS passing leader 4,680 to about 5,300 yards (real 4,191). Starters are flat. Measured 2026-11-26 (`nfl-scoring-creep.md`): it is the running game (yards a carry 4.52 to 4.91), not passing, calls or coaches; ratings explain a quarter; the rest is not located.
3. **FBS portal entrants fall, signees swell.** Entrants 3,330 (2026) to 2,450 (2034), -26%; FBS signees 3,290 to 3,860 (real about 2,900). **Traced 2026-11-26 (thread "Fix falling FBS portal entries"): the pool shrinks, the rate does not. Corrected 2026-12-01: real fell in 2026 too, but the world's level is under real in both cycles; the real counts were read from their pages on 2026-12-02; see "Finding 3 traced" below.**
4. **FBS champions concentrate over the decade.** Different FBS champions in 15 years 12 (2022) to 6 (2034) (real 7 to 9). 2026-2035: Miami (FL) 4 national titles and 7 ACC titles, Hawaii 6 Mountain West titles, Maryland 5 Big Ten titles. The most titles by one school stays at 4 or 5 (real 4 to 6). Unbeaten FBS teams 0.4 a year in 2021-35 (real 0.6; the 2035 row reads 1.0 on a partial year).
5. **NIL (pre-item-14 code).**
   - FBS collectives' budgets, mean per school: 7.9 million (2025), 16.5 (2026, the first year of the new scheme), then 16.0, 16.7, 17.3, 18.5, 19.6, 20.4, 21.2, 22.0, 22.8 (2035): +3.7% a year after the step. School revenue grew 3.9% a year, the revenue-share cap 4% a year, the third-party pot 5%.
   - FBS booster money falls 5.6% (7.84 to 7.40 million a collective) while revenue grows. In 2035, 121 of 141 FBS collectives are "Steady", 19 "Growing", 1 "Falling": the trend field barely moves.
   - Power 4 starters' NIL bands in 2035 against real: under $10k 20.8% (real 66.5%); $10k-50k 2.8% (16.1%); $50k-100k 3.4% (7.4%); $100k-500k 48.3% (9.1%); $500k-1M 15.0% (0.6%); $1M and over 9.7% (0.3%). Same shape as the audit's 2026 read: 24% under $10k, 44% of SEC and Big Ten at $100k or more. The skew did not grow, and did not shrink.
   - Median by position in 2035: QB $1.68M, EDGE $0.82M, DT $0.79M, OT $0.75M, WR $0.62M, K $0.09M, LS $0.08M. The top 50 earners are mostly quarterbacks, led by $12.1M.
6. **The House cap.** Largest revenue share paid to a player in the latest season 28.1 million (real cap 20.5 in 2025-26). The cap itself is coded at $21.58M in 2026-27, +4% a year (`ncaa.rs`, `revenue_cap`), so about $29M by 2034. That is what the real settlement says for its first three years; the real cap is then reset from revenue (22% of the Power 4's average), which this world does not model. Here school revenue grows 3.9% a year, so the two stay together and nothing breaks.
7. **College money.** Revenue per school 2025 to 2034 (million): SEC and Big Ten 178 to 251 (+3.9% a year), ACC and Big 12 111 to 160, Group of 5 57 to 80, FCS 21 to 29, Division II 9.5 to 12.9, Division III 2.3 to 3.2. Every tier spends what it earns (cost within 1% of revenue each year), so no program ever runs a surplus or a deficit. Real Power 4 revenue grows faster (media deals), about 6% to 8%.

## Finding 3 traced: FBS portal entrants (2026-11-26)

Read from the same book (`future-seed321-20261125-7071c19`) and the Jan 2026 world's own book, with `future-read.yml` (its new `start_tag` input reads both; raw text in `future-run-seed321-raw/read-5-portal.txt`). Nothing was built: it is not a bug.

**What fell is the pool, not the rate.**

| FBS college players | 1 Jan 2026 (start) | 1 Jan 2036 (end) |
|---|---|---|
| Players a program (min to max) | 130.0 (96 to 151) | 104.0 (87 to 115) |
| Players in all | 17,676 | 14,346 |
| Backups (walk-ons among them) | 7,958 (37.8%) | 5,137 (1.3%) |
| Redshirts / rotation / starters | 4,126 / 1,823 / 3,769 | 3,676 / 1,562 / 3,971 |
| Walk-ons, all roles | about 4,100 (23%) | about 480 (3%) |

- At the start the rosters sit at 130 because the House settlement's designated walk-ons (2024-25 and the 2025 class) stand outside the 105 limit (`recruiting::takes_a_place`; the squad check already counts 26 of them in February 2026). They age out by about 2029, and nothing replaces them: under the House limit a walk-on takes a place like anyone.
- Each role's yearly entry rate is the same before and after. Entrants a role's players that Jan: backups 25.3% (2010 of 7,958, label 2025) then about 23.7% (1,217 of 5,137, label 2034); redshirts 21.5% then 22.8%; rotation 8.5% then 10.8%; starters 4.5% then 5.6%. All roles together 18.2% then 17.1%.
- So entrants follow the stock: 3,327 (label 2026), 2,887, 2,710, 2,573, 2,506, 2,389, 2,609, 2,491, 2,448. It falls for the five years the designated walk-ons take to leave and is flat from 2030 (2,389 to 2,609, no trend). Backup entrants carry it: 2,202 (2026) to about 1,260; redshirts rise from 684 to about 860 as the freshmen share grows; starters and rotation are flat. Cuts (184 to 114-300), "not in the plans" (538 to about 330) and "playing time" (1,671 to about 1,150) fall with the pool; coaching-change entries hold (about 650). By school: Power 4 2,060 to 1,457 (-29%), Group of 5 1,267 to about 950 (-25%).

**Against real (corrected 2026-12-01; real counts read from the pages 2026-12-02).** The first version of this section said real fell to "about 3,000" in "the Jan 2026 window" against 4,201 in "the Jan 2025 window", and that the world was at real in 2026. That was wrong in three ways:

- 4,201 is the whole 2025 cycle. That cycle had two windows, 9 to 28 December 2024 and 16 to 25 April 2025 (ESPN). The single window of 2 to 16 January starts in 2026.
- "About 3,000" was a count taken while the 2026 window was still open.
- The counts it was set against leave walk-ons out. The world's count has them in (`recruiting_log.portal` keeps every entry; walk-ons were 23% of FBS rosters on 1 Jan 2026).

What the pages say. Read on 2026-12-02 from ESPN's and Front Office Sports' own pages, once the cloud environment allowed the two sites. Each ESPN figure is "more than", so a floor. Two figures in the table are still only reported and are marked: On3 refuses automated readers, and the CBS Sports page is not at the address the search gave.

| Real cycle (the world's label) | Real, all players | Real, scholarship players | World, all players |
|---|---|---|---|
| 2025: 9 to 28 December 2024 and 16 to 25 April 2025 (label 2024) | FBS more than 4,900, FCS more than 3,200 (ESPN) | FBS more than 3,400 (ESPN) | FBS 3,213, FCS 3,070 |
| 2026: 2 to 16 January 2026 (label 2025) | Division I more than 6,700 (ESPN); FBS nearly 4,000 (On3, reported) | FBS more than 3,200 (ESPN); just shy of 3,300 (CBS Sports, reported) | FBS 3,223, FCS 3,038 |

- **Real fell between the two cycles; the world did not.** Division I together, on ESPN's counts, went from more than 8,100 to more than 6,700, about 17% down. NCAA president Charlie Baker's 23% for FBS was said on 13 January with the window open until the 16th, when the portal had "just over 3,000 entrants" (Front Office Sports, 2026-01-14), so it is not a final count; a later NCAA read of roughly 18% is still only reported. It is the first cycle with one window in place of two, the House roster limit and paid rosters. The world reads 3,213 then 3,223 (Division I 6,283 then 6,261). So "real keeps rising" in finding 3 was out of date, and so was "the world is at real".
- **The real fall is mostly players without a scholarship.** FBS scholarship entries hardly moved: more than 3,400, then more than 3,200. So about 1,500 of the 4,900 were not on scholarship, and about 700 to 800 of the reported 4,000. On3's 4,201 is On3's own count, and the page that quotes it does not say whom it counts. It sits between ESPN's two, so it was never the scholarship count the first correction took it for, and the "21% down on scholarship" that stood here was wrong.
- **Like for like the world's FBS level is low in both cycles.** At least 34% under in 2025 (3,213 against more than 4,900, read). In 2026 Division I reads 7% under (6,261 against more than 6,700, read) after 22% under in 2025 (6,283 against more than 8,100); FBS alone is about 19% under if On3's nearly 4,000 holds. FCS reads 4% under in 2025, so the shortfall is FBS. Audit item 20 read 16% under (3,097 on its own book against Hudl's 3,681, which counts only the entrants Hudl tracked), so the gap is about twice the audit's read.
- **The 3,223 against 3,300 that looked like a match** set the world's all-player count against a scholarship-only count. The world's scholarship-only count is lower, and the book can't give it: a portal row keeps no scholarship flag.
- **The world's fall comes later** (label 2027 to 2030) and has its own cause, the designated walk-ons leaving. Real's fall between 2025 and 2026 is mostly the same kind of player, in one year; whether that is the walk-on pool shrinking, the lost spring window or both, the pages don't say. No real count after the 2026 cycle exists yet, so nothing says whether real falls again as its own designated players run out.

**Cain's answers, 2026-12-01 ("agree on all"), given before the correction above:**

1. Entry rates: each role's yearly portal-entry chance stays as it is. The fall is the pool, so no rate is changed to undo it.
2. Real target: the world is measured against the real counts of the 2025 and 2026 cycles in place of Hudl's 3,681. Done 2026-12-02: the counts above are read from the pages, the reader's panel (`C40.entrants`) carries them, and two checks read the world against them (`C40.fbs_entrants_2025`, FBS in the 2025 cycle; `C40.d1_entrants_2026`, Division I in the January 2026 window).
3. Signees: a research lane of its own on real 2025 and 2026 class sizes and walk-ons a roster, then the gap sized. No world run.
4. Refit later: the level after the designated walk-ons are gone (label 2030 on) is retuned only once real 2027 counts exist, and read on the future re-run already queued.

Answers 1 and 4 were given on "the world is at real in 2026", which was wrong. Proposed, not confirmed: they still hold for what they cover (no rate is changed to undo the fall; the level from 2030 waits for real 2027 counts), and the level of the 2025 and 2026 cycles is audit item 20's (agreed 2026-11-24, its own lane), which needs the like-for-like real counts first.

**Signees.** 4,485 (2024), 3,935 (2025), 3,288 (2026), then 3,664 to 3,950 and 3,863 (2034). The 2026 dip is the trim year (a class sized to holes on rosters of 130 over a limit of 105); the rise since is a return to about 3,800, which is not above 2025. It is above real: 28 a program against 2,913 a class in the real data (classes 2022 to 2026, so mostly before the House limit), with walk-ons at 3% of rosters (the earlier squad measure put real at 7.6 a roster) and fewer transfers landing in FBS (957 for 2025, then 600 to 860). The class plan fills every open place under the House limit with scholarship signees before walk-ons (`class_plan`, `plan.slots`, `plan.walk_on_room`). Not changed: there are no real House-era class counts yet to size it against.

Added 2026-12-01, for the signees lane. The log's year is the football year (it rolls over the day after the Super Bowl), so its signing days are that December and the next February: 2024 is the class of 2025, the first to play under the House limit. The same series further back (`read-4-check-year-series.txt`, `C37.fbs_signees`): 2,827 (2018), 2,789, 2,823, 1,867 (2021), 2,414, 3,130 (2023), then 4,485. So the world was near real before the House limit (real 2,913; two low years in 2021 and 2022) and jumped by 43% with the first class under it, which points at the class plan. The audit read 2,944 a year, at real, because the check averages five years (2020 to 2024 on its book) across the two low years and the jump.

**Sources for the real figures.** Read from the page on 2026-12-02, all ESPN pieces by Max Olson: [first week of the December 2024 window](https://www.espn.com/college-football/story/_/id/42939964/college-football-transfer-portal-week-1-takeaways) (2024-12-13), [more than 3,400 FBS scholarship players](https://www.espn.com/college-football/story/_/id/45112485/college-football-transfer-portal-final-ranking-100-best) (2025-05-14), [the 2024-25 window dates and April's 1,100](https://www.espn.com/college-football/story/_/id/46296718/ncaa-eliminates-spring-transfer-portal-window-football) (2025-09-17), [more than 4,900 FBS and 3,200 FCS players](https://www.espn.com/college-football/story/_/id/46524004/ncaa-adopts-jan-2-16-transfer-portal-window-fbs-fcs-26) (2025-10-07, and [again](https://www.espn.com/college-football/story/_/id/46545831/college-football-single-transfer-portal-january-faq) on 2025-10-10), [more than 6,700 Division I players](https://www.espn.com/college-football/story/_/id/47624150/2026-college-football-transfer-portal-trends-prices-qbs) (2026-01-17), [more than 3,200 FBS scholarship players in January 2026](https://www.espn.com/college-football/story/_/id/47909332/best-college-football-transfer-portal-addition-top-25-teams) (2026-02-17); and [Front Office Sports on Baker's 23% and On3's 4,201](https://frontofficesports.com/article/college-football-transfers-down-23-after-schools-started-paying-players/) (2026-01-14). [Wikipedia, NCAA transfer portal](https://en.wikipedia.org/wiki/NCAA_transfer_portal) was read on 2026-12-01 (the windows only; it gives no counts). Reported through search summaries, not read: [On3 on nearly 4,000 FBS players](https://www.on3.com/news/college-football-transfer-portal-winners-lsu-indiana-more/) (the site answers automated readers with a block page), [CBS Sports on just shy of 3,300 scholarship players](https://picks-s1.cbssports.com/college-football/news/2026-college-football-transfer-portal-winners-losers/) (no page at this address), [HoopsHQ on the NCAA's 18%](https://www.hoopshq.com/ncaa/transfer-portal-cooling-down-march-2026) and [Fifth Quarter](https://fifthquarter.net/article/the-price-of-stability-why-the-portal-finally-cooled-off) (sites not allowed from the cloud environment). The figures and what each counts are in `data/real-world/rates.json`, `portal_entrants.fbs_cycles_2025_2026`.

## Gaps added to `GAPS.md`

Engine: NFL offense creeps up. Logic: the NFL cap outruns the money; FBS portal entrants fall and signees swell; FBS champions concentrate; collectives' booster money shrinks. Tools: panel text prints headings and no rows. The old entry "Nothing is measured past 2026" is replaced by one that points here.

## What it cannot say

- NIL here is the code before the NIL lanes (#649, #654, #658), so it says nothing about whether those fixed the spread. Run it again on a world rebuilt on a later main.
- The log's per-player rows are thinned for older seasons, so a drift in players' ratings is read from starters' seasons and program strength, which are complete.
- FBS strength and NFL starters sit inside the game's own scale; a drift of one point a decade would be inside the year-to-year noise (about 0.2 for NFL starters).
