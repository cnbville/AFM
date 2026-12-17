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
