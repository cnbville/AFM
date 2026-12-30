# What recruits weigh besides money (2026-12-17)

Thread "Balance what recruits weigh besides money" (trace, Cain's answers the same day). Money is out of scope: the NIL thread owns it (`GAPS.md`, "Money's pull ignores what the money means to his family").

## What Cain saw

A recruit rated his school "weak" on its people though his position coach, Jackson, had 2 players drafted in 5 years, one in the first round. Close to home seemed to decide too often.

## The root cause

The development reason averages two school grades that are ranks inside the division (55 to 99 for every FBS school, `staff::update_programs`), the pro pipeline and the head coach's standing, plus the program's record with low-rated picks at his group (`recruiting::utility_fit`, `six_parts`; `developer::pull`). So between a top and a middle Power 4 school it moves about 0.02 of appeal (weight about 0.22), a third of his own feel for a campus (0.07). Home stacks three pulls: distance by his wants (about 0.09 between 60 and 500 miles), a stay-home lean of 0 to 0.40 outside his wants (`World::draw_home_ties`) and a childhood team at 0.18 that every boy has (`CHILDHOOD_LEAN`), times his home weight. Home outweighs coaching about 7 to 1 for a typical three-star and 3.5 to 1 for a blue chip. Arithmetic from the code, not measured on a world.

The position coach he would play for is never read by the decision. The file's grade of him (`claims::program`, `position_coach`) counts every pick he ever coached at the group the same, plus 0.03 a season in the job.

The world's distances sit at real all the same (`docs/trials/national-reach-seed411.md`: 64% of FBS signees from out of state, real 66%; median 260 miles, real 295): home was sized against flat rivals.

Real: in On3's 2022 survey of 85 top-200 prospects, 71 put coaching and NFL development first; distance was last of seven.

## Agreed (Cain, 2026-12-17)

1. **The room he joins counts in development.** His position coach at his spot and his side's coordinator, each on his own record (picks weighted by round, 3 a first-rounder, 2 a second or third, 1 later; and how his players grew), read against the typical man in that job at that level. A strong one lets a weak one off the hook: the better of the two counts 0.6, the other 0.4 (Cain: "agreed for now, we'll tune if not sufficient"). Example: at a school with great defensive line and back coaches and spotty linebackers, a defensive back reads it as a plus, a linebacker as a minus. The alumni index keeps each pick's head coach and position coach only (`claims::alumni`, `Alum`); the coordinator needs adding.
2. **Real gaps, not ranks.** The pipeline as picks a year weighted by round and the head coach's record, each against the level's typical program, so 12 picks against 3 reads as a big gap and 4 against 3 a small one. Cain's guard: big, but never game-breaking. The top schools must not hoard talent: five-stars spread over about 15 to 17 schools a year and the top classes keep their real share of blue chips.
3. **Home's hidden pulls follow how much he cares about home.** The stay-home lean and the childhood team scale with his home want, so a kid who puts home last carries little of either.
4. **One world measure after 1 to 3.** A full-size world on the National reach check workflow (about 5 hours on GitHub, cost agreed), home's sizes refit so out-of-state shares, miles, blue chips' home-state share (41%) and item 2's guard hold.
5. **The file grades a coach on his record.** Picks weighted by round, the last 10 drafts, per season he coached that spot; the coordinator's line the same rule, so the file shows what the decision reads. Jackson (2 picks in 5 seasons, one a first-rounder) reads about 0.8 a season against a 20-year man with 6 late picks at 0.6.
6. **Home on the screen shows all of home.** Distance, the stay-home lean and the childhood team, with a short line naming his reasons. Cain: "as long as it doesn't overload the screen with text".

Sizes not named above are proposed, not confirmed.

## Lanes

| Lane | Items | After |
|---|---|---|
| RW1 | 1 (the room he joins, coordinators in the alumni index) | Nothing |
| RW2 | 2 (real gaps, not ranks) | Nothing |
| RW3 | 3 (home's hidden pulls) | Nothing |
| RW4 | 4 (the world measure and home's refit) | RW1-RW3 |
| RW5 | 5 (the file's grade) | RW1 (same read) |
| RW6 | 6 (Home on the screen) | RW3 |

## RW1 built (2026-12-17)

`world/room_read.rs`; how it works in `docs/reference/how-it-works/recruiting.md`, "The room he joins". What the build picked (proposed, not confirmed, until RW4 measures it):

- **How much the room moves.** The best rooms add 0.25 to the development part and the worst take 0.25 off it, on its 0-to-1 scale (`ROOM_READ`, the developer record's size). With a typical development weight of 0.22 that is about 0.055 of appeal either way, under one feel spread (0.07).
- **Read against whom.** Each man against the men holding the same seat at the same level today, in their spread: 2 spreads above or below is the end of the scale (`SCALE_SDS`). Picks and growth count half each; where nobody at a level is drafted, growth alone.
- **A man with few seasons** reads toward his level's typical man, as if he had 2 typical seasons behind him (`PRIOR_SEASONS`). His record travels with him: picks and seasons at any college.
- **An empty seat** reads as typical. A specialist reads no room.
- **Who reads it.** Every recruit and every transfer (the developer record is recruits only). Your staff's case and the screens' reasons read the same development.
- **When.** Every program the day after each draft; one program whenever a man joins or leaves its staff.
- **Coordinators in the pick index** come from the coaches' stints, not a new field on each player, so a world built before this lane reads its coordinators' records at once.

The same reasons feed the portal (`portal_reasons`), your staff's case (`folk/case.rs`), the pitch's tiers in talks and the race page: each lane checks them.

## RW2 built (2026-12-18)

`world/dev_gap.rs`; how it works in `docs/reference/how-it-works/recruiting.md`, "The pipeline and the head coach as gaps". The root cause: the two grades are ranks inside the division (`staff::update_programs` spreads every division 55 to 99 by order), so a gap's size never reached the recruit, and where nobody is drafted the ranks spread schools by the order they were listed. What the build picked (proposed, not confirmed, until RW4 measures it):

- **The pipeline**: the pro pipeline grade's own raw read (round-weighted picks of the last four drafts, a new head coach's own counting half, the trophy hall's lift) as picks a year. **The head coach**: his standing as his school's level reads his résumé, the same input the coaches' grade ranked. Half each.
- **Read against whom.** Each program against its level's mean, in the level's spread; 2 spreads either way is the end of the scale (as the room he joins reads its men). 12 picks a year against a typical 3 is most of the scale, 4 against 3 a sliver. Past the end the very top schools read alike, so piling up picks pulls no further ahead (no hoarding).
- **How much it moves.** The typical program reads 0.77 (where the ranks put the middle), the end of the scale 0.4 either way (the ranks' half range was 0.22). Between the top and the typical program that is about one spread of a recruit's own feel for a campus at a typical development weight.
- **When.** After each season's grades, the day after each draft, the whole level when a college head coach comes or goes, and once on loading an older file.
- **What stays.** The grades still rank and still show on the screens; only the decision's development part reads the gaps (recruits, transfers, your staff's case, the help's "why he chose").

**The guard, measured** (`dev_gap_check play` on the seed 421 world, played on the stand-in to the day after the February 2027 signing day; one run an arm, so a school or two either way is noise):

| | Ranks (before) | Gaps at 0.22 | Gaps at 0.4 (built) | Real, 2018-2026 |
|---|---|---|---|---|
| Schools with a five-star, class of 2027 | 22 | 24 | 26 | 13-25 (recent 15-21) |
| Top 10 classes' share of the blue chips | 40.5% | 41.5% | 41.0% | 34-45% |
| Top 25 classes' share | 73.0% | 71.4% | 69.6% | 60-78% |
| The biggest class's blue chips | Penn State 29 | Penn State 28 | Penn State 29 | 14-25 |

Real from 247Sports' classes in `data/real-world/college_recruiting_classes.csv`. The bigger gap concentrates nothing: the world spreads five-stars a little wider than Cain's 15 to 17 in every arm, and one program over the real top class in every arm, before this lane too.

## RW3 built (2026-12-18)

`recruiting::home_ties`; how it works in `docs/reference/how-it-works/recruiting.md`, "Home ties". The root cause: the stay-home lean and the childhood team were added at full size for every boy, read only through how much home still pulls him as offers come in (`home_weight`), never through how much home matters to him. What the build picked under Cain's night proxy (proposed, not confirmed, until RW4 measures it):

- **What scales them.** His decider's home want, the same want distance reads, with a family crisis's +0.15, over the typical decider's (0.152). The lean and the team are drawn as before (`World::draw_home_ties`); only what he carries of them changes.
- **The curve.** Linear, as distance is: home last (about 0.05) carries a third, home first (0.25 and up) about 1.6 times or more. No cap: a family that wants him close and is rooted at home really does keep him there.
- **The class as a whole.** The typical want is the class's mean, so the class carries the same ties on average and RW4 refits from today's shares. A rooted family (a parent deciding) leans both ways, so the in-state pull may rise a little; RW4 reads it.
- **Transfers** read their own want the same way (their own wants average 0.127, so 0.83 of today's ties).
- **Your coordinator's map** reads the typical kid's lean as he carries it (`ground/staff/pull.rs`).
- **Screens.** The ties still sit in "the rest" of the reasons; RW6 puts them on the screen.

## RW4 built (2026-12-29)

`recruiting::closeness`, `drive`, `staff_time`, `TRANSFER_HOME`, `lives_near`, `miles_to_campus`; `ground::staff::pull::near_pull`; how it works in `docs/reference/how-it-works/recruiting.md`, "How far does distance matter?". Measured with `distance_check` and `tools/national/distance.py` against `data/real-world/distance_pull.json`. The agreed weights stand: RW3's stay-home lean and childhood team keep their sizes for recruits. Every size below is proposed, not confirmed.

**The root causes**

1. **The miles ran out.** Closeness was the drive alone, 1 / (1 + (miles/300)²): 0.08 at 1,000 miles and 0.02 at 2,000, so the last 1,500 miles cost a school nothing. Now half of it is the drive and half falls with every mile to 2,200.
2. **The state line paid whatever the miles.** A staff gave a kid 1.4 of its time inside its state and 0.85 outside. Lane P3 made the coaches' bond four times as big (2026-11-26) and the step grew with it to 0.30 of appeal, twice the whole pull of the miles, and unlike the rest of home it never faded for a star with offers everywhere. Now the time follows the miles, 0.6 + 0.65 × closeness, and the school's own state adds 0.2.
3. **The maps left it out.** A staff's map read an area across the country as nearly as winnable as one 600 miles off; it now reads the time its men would have for a kid there.
4. **Transfers** carried a recruit's miles and all of his ties. Real ones fall off with every mile and care less about the state: miles × 2, ties × 0.6.
5. **The middle of his state** stood in for his town in the visits, the flip to a school near home, junior days and four screens. All read his town now.

**Before, now and real**, two full-size worlds each played a whole class and window on both codes (academies left out). The pulls are log odds with each school's size taken out; the miles are against a school 500 to 700 miles away.

| | seed 421 before | now | seed 661 before | now | real |
|---|---|---|---|---|---|
| Signees: his own state's pull | 1.31 | 1.11 | 1.37 | 1.15 | 1.00 |
| 950 to 1,300 / 1,300 to 1,800 / over 1,800 miles | -.60 -.57 -.62 | -.46 -.75 -1.04 | -.47 -.85 -.68 | -.54 -1.04 -.97 | -.64 -1.11 -1.24 |
| Signees in their own state | 34.1% | 31.9% | 36.7% | 35.1% | 34.3% |
| Signees from over 1,000 miles | 14.6% | 14.3% | 14.1% | 12.6% | 12.2% |
| 4 and 5 stars: his own state's pull | 2.11 | 1.27 | 2.78 | 1.48 | 1.26 |
| 4-stars in their own state | 45.4% | 37.7% | 52.3% | 41.1% | 39% |
| 5-stars in their own state | 52% | 46% | 76% | 71% | 40% |
| Transfers: his own state's pull | 1.29 | 0.84 | 1.34 | 0.86 | 0.82 |
| 950 to 1,300 / 1,300 to 1,800 / over 1,800 miles | -.20 -.18 -.21 | -.32 -.64 -.72 | -.06 -.09 -.20 | -.38 -.61 -.83 | -.41 -.74 -.89 |
| Transfers from over 1,000 miles | 25.7% | 23.4% | 26.0% | 20.9% | 21.5% |
| Signees / transfers | 2,561 / 2,382 | 2,549 / 2,435 | 3,654 / 2,338 | 3,653 / 2,454 | |
| Schools with a 5-star | 21 | 23 | 22 | 20 | 15 to 17 |
| Blue chips at the top 10 / 25 schools | .39 / .68 | .38 / .67 | .45 / .76 | .41 / .74 | |

- **A third world, seed 5003, built fresh for this read** (before, now, real): his own state's pull on signees 1.46, 1.18, 1.00, on 4 and 5 stars 2.25, 0.88, 1.26 and on transfers 1.35, 0.86, 0.82; past 950, 1,300 and 1,800 miles signees -.61 -.63 -.58, now -.86 -1.31 -1.71, transfers -.14 .00 .09, now -.51 -.76 -.88; 38.4% then 36.9% of signees in their own state (a short history, so its first classes stay local). 2,914 signees and 2,302 transfers (2,934 and 2,405 before), the top 10 schools 43% of the blue chips (41%).
- 5-stars are 34 to 50 kids a class, so one class moves by 7 to 8 points on luck alone. Seed 661's class had half its recruiting year behind it on the old code when the measure began.
- **The 45% in-state read** that sent this lane out came from worlds with three years of history, whose first classes sign 57% to 64% in their own state before any staff has worked away from home. A settled world already sat at 34% to 37%. What was wrong was the shape: too much for the state line and the stars, too little for the miles.
- **Not touched, read beside it:** too few signees from within 50 miles of campus (7% to 8%, real 12%); the state line a little weak at Power 4 schools (0.80 to 0.99, real 1.16) and strong at the Group of 5 (1.33 to 1.41, real 0.88), whose signees mostly hold one FBS offer; fewer Californians than real (6.8% of signees, real 9.5%).

## RW5 built (2026-12-19)

`claims/program.rs` (`position_coach`, `coordinator`, `seat_record`, the new point `Kind::Coordinator`), `world/room_read.rs` (`drafted`, `file_read`, `picks_read`); how it works in `docs/reference/how-it-works/recruiting.md`, "The file's coach grade". The root cause: the file graded the position coach on a flat count of every pick he ever coached at the spot plus a little a season, so a first-rounder and a seventh-rounder counted the same and a 20-year man piled up points; the coordinator had no line. Built under Cain's night proxy. What the build picked (proposed, not confirmed):

- **The same read as the decision.** Each man's round-weighted picks from his seat in the last ten drafts per season he held it, shrunk toward typical by RW1's 2 seasons and read against the level's holders today (2 spreads the end of the scale): RW1's own records, so the file can't drift from what the recruit weighs.
- **Picks only.** The file grades the picks half; the growth half stays in the decision, since the line names picks and a grade that moved on something the line doesn't show would read as wrong.
- **What the line shows.** Men drafted from the seat in those drafts, his seasons in it and the best of them, in digits; "new to the job" before his first season. The talks keep his lifetime picks and years for their words.
- **The coordinator's line** sits in the people group beside the position coach's, graded against the coordinator at his other top schools. None for a specialist. It is the catalogue's last kind so saved picks keep their places.
- **Its own talk words** when the line bank has none for it (no bank parts written; the plain words name his side and his drafted men).

## RW6 built (2026-12-19)

`lane_find/race.rs`, `home_words`, `home_score`; how it works in `docs/reference/how-it-works/recruiting.md`, "Home on the race page". A UI lane: nothing in the engine changed. What the build picked under Cain's night proxy (proposed, not confirmed):

- **One reason for all of home.** "Close to home" on the race page's "What he weighs" now carries distance, his state and the team he grew up with, in one short line ("112 miles from home, in his state, grew up a fan"). No new row, no new block of text: the reason that was only miles says all of home.
- **Its score.** The miles' closeness at 0.32, his state at 0.30 and the childhood team at 0.38, the typical sizes of the three pulls (0.152, 0.14, 0.18) as shares of their sum. His own stay-home lean is hidden and not shown; his home want is already the reason's weight, the same want RW3 scales both ties by.
- **No double count.** "His ties and feel" drops "in-state" and "grew up a fan"; a brother, visits, a commitment and his school's pipeline stay there.
- **The team he grew up with** shows only once your staff has talked with him, as before.
- **Not done:** the transfer's "Where you stand" reads the engine's seven reasons, where his state and team sit under "Ties and the staffs' work". Moving them takes the engine's split (`six_parts`); raised to Cain.
