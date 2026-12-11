# FBS classes lean on 2-stars: the trace

2026-12-10/11, thread "Trace why FBS classes lean on 2-stars" (Cain's yes 2026-12-10). The gap: on the seed 411 world, 57% of FBS scholarship signees were 2-stars or unrated against real's 16% (`docs/trials/national-reach-seed411.md`, "By stars"; `GAPS.md`). One cause is fixed here, as Cain worded S5. What is left has causes of its own, listed at the end. Sizes are proposed, not confirmed.

## The answer

- **The cause: S5's speed floors filled the 3- and 4-star tiers with fast kids the services don't rate.** The floors give the fastest 1 in 100 timed kids at each position in a class at least 3 stars, and the fastest 1 in 1,000 at least 4 (`times::speed_floors`, `recruiting::service_stars_floored`). The code lifted every such kid, unrated ones too. To hold each tier's size, the tier's lowest-ranked kids without a floor then stepped down a tier. In the class of 2027 the floors gave 1,464 of the 2,599 3-stars and 211 of the 257 4-stars. The kids they pushed down were the services' own prospects.
- **FBS staffs read past the label.** Their boards read film and their staff's eye, so they signed the prospects, now labelled 2-stars, and left most of the lifted fast kids to the Group of 5 and below.
- **Cain's words for S5 (2026-10-26):** "a 2-star whose timed mix is the fastest 1 in 100 at his position becomes a 3 or 4-star, and the fastest 1 in 1,000 becomes a 4-star". The floors were meant for kids the services already rate.
- **The fix:** a floor lifts only a kid the services already rate (2 stars or more on their own score). A fast kid they don't rate stays unrated until his offers or S7's burner offers bring him onto the lists, as a real list follows offers.
- **What it moves:** played on the same world, with the boards, the lists staffs see and the money reading the new labels, the class of 2027's FBS scholarship signees are 32% 2-stars or fewer, down from 49% (real 16%). The 3-stars sign an FBS scholarship 81% of the time (57% before) and the 4-stars 93% (79%).
- **What is left** (32% against 16%) has two causes of its own, each worth about eight points: 3- and 4-stars with FBS offers who never sign at FBS (295 in the class of 2027, at a junior college or nowhere), and FBS classes still about three a program over real. Neither is fixed here. Apart from the mix, the 4-star floor still makes most 4-stars (Cain's question below).

## How it was read

- **No new world.** The National reach check's read mode loads the seed 411 world kept from run 48409143324 (full size, built on main `df71c5a`), plays it on one year to 15 February 2027 on the branch's code and writes the measure's rows (about 17 minutes on one GitHub machine, after a 40-minute build).
- **A capture for the read,** behind the `debug` feature, so the game never runs it: each class's last star rating, with every kid's rank, score, offer-sheet part, film, projection, visibility and floor, the stars given and the stars the score alone gives (`debug::keep_star_ratings`, `star_rating`; `national_check read` writes `stars_<year>.csv`).
- **Two runs on the same world:** 48648847619 with the floors as built (main `91ecac3`) and 48669945011 with the fix. The class of 2027's last rating was on 2 December 2026, with quotas of 37 five-stars, 257 four-stars, 2,599 three-stars and 3,490 two-stars (this class drew a low standard: the services' base is 46, 301 and 2,800, minor bug 102).
- **Labels alone:** a reader re-rates the class from the same score order under other floor rules, so the labels change and the signings stay the world's, and joins each kid to where he signed. The reader and both runs' rows are in the project folder at `afm/national-reach/two-stars-trace/`.

## What the floors did (class of 2027, floors as built)

Stars given against the stars the services' score alone gives, regular positions:

| Given \ score alone | 5 | 4 | 3 | 2 | Unrated |
|---|---|---|---|---|---|
| 5 | 37 | | | | |
| 4 | | 46 | 106 | 49 | 56 |
| 3 | | 211 | 924 | 578 | 886 |
| 2 | | | 1,569 | 1,921 | |
| Unrated | | | | 942 | 12,206 |

- 2,129 seniors had the 3-star floor and 235 the 4-star floor. The floors lifted 1,675 kids: 942 the services didn't rate, 627 2-stars and 106 3-stars.
- To make room, 211 of the score's 4-stars became 3-stars, 1,569 of its 3-stars became 2-stars and 942 of its 2-stars went unrated.
- By position, the floors gave 29 of 33 4-star tackles, 24 of 25 interior linemen, 14 of 15 quarterbacks and 31 of 39 receivers; among 3-stars, 198 of 260 interior linemen and 221 of 332 tackles.

The kids lifted and the kids pushed down (film and projection are the services' reads; overall and ceiling are true):

| | Kids | Film | Projection | True overall | True ceiling | Signed an FBS scholarship |
|---|---|---|---|---|---|---|
| Lifted by a floor | 1,675 | 40.6 | 54.6 | 39.3 | 55.1 | 39% |
| Pushed down by one | 2,722 | 46.1 | 68.1 | 44.2 | 61.7 | 50% |

The tiers as given:

| | By a floor | Signed FBS | By the score | Signed FBS |
|---|---|---|---|---|
| 4-stars (257) | 211 (82%) | 75% | 46 | 96% |
| 3-stars (2,599) | 1,464 (56%) | 34% | 1,135 | 87% |

## The fix, measured

FBS scholarship signees of the class of 2027, regular positions:

| | Signees | 5-stars | 4-stars | 3-stars | 2-stars or fewer |
|---|---|---|---|---|---|
| Floors as built (run 48648847619) | 3,394 | 1% | 6% | 44% | 49% |
| No floors, labels alone | 3,394 | 1% | 7% | 60% | 32% |
| The fix, labels alone | 3,394 | 1% | 7% | 61% | 31% |
| The fix, played (run 48669945011) | 3,505 | 1% | 7% | 60% | 32% |
| Real, classes 2021-2025 | 12,460 placed | 1% | 11% | 72% | 16% |

- Played with the fix, the floors lift 682 kids, all of them already rated: 591 2-stars and 91 3-stars. They sign an FBS scholarship 75% of the time (39% of the kids lifted before), the 143 4-stars by a floor 92% and the 539 3-stars by a floor 71%.
- The 3-stars sign an FBS scholarship 81% of the time (57% with the floors as built), the 4-stars 93% (79%).
- Kids with the median FBS signee's ceiling or better who read as 2 stars or fewer fell from 4,068 to 2,987: fewer real prospects hide at 2 stars.
- The played class is 3,541 FBS scholarship signees (median 26 a program) against 3,428 (25) with the floors as built. Each run replays a year of a living world, so part of any difference is the world's own path.

## What is left

1. **3- and 4-stars with FBS offers who never sign at FBS.** Played with the fix, 82% of the class of 2027's 2,856 3- and 4-stars signed an FBS scholarship. 236 signed at a junior college on signing day and 59 signed nowhere. None of them ever committed, though 72% and 80% of them held an FBS offer (the junior college ones also held 2.6 junior college offers each, which reads like the academic line). Had those 295 signed at FBS in place of as many low signees, the 32% would be about 24%. Not traced: the rows carry no grades, and nothing here says why a kid with two FBS offers signs nowhere. With the floors as built it was worse (241 and 190 of the services' own 3-stars).
2. **The 4-star floor still makes most 4-stars.** As Cain worded it, the fastest 1 in 1,000 at each position is owed 4 stars. That is about 235 kids a class against a tier of 257 to 372, so even among rated kids the floor gives 143 of the class of 2027's 257 4-stars (56%) with the fix played, and as many of the services' own 4-stars step down to 3. It doesn't move the FBS mix (32% either way, labels alone), but it decides who the 4-stars are. Cain's question below.
3. **FBS classes still run about three a program over real.** The first read's class of 2027 was 3,889 FBS scholarship signees (median 28 a program, on main `df71c5a`); the re-reads' are 3,428 (median 25) with the floors as built and 3,541 (median 26) with the fix, on main `91ecac3`, which carries the January room (PR 986). Real's class of 2026 was 3,491 on 138 programs, median 23, with junior college signees, which the world's count leaves out (`docs/research/fbs-classes-and-portal-real.md`). The extra places go mostly to 2-stars: three fewer a program, cut from the lowest-rated, would take the 32% to about 23% (rough, the rest of the class held). This is `GAPS.md`'s "FBS signees run above real"; the January room's own after-measure waits on a Sign check run. On the labels as built, the January room's smaller class took the 2-star share from 54% to 49%.
4. **This class's 4-star tier is small.** The services' standard drew 257 4-stars for the class of 2027 against real's 315 to 372 in 2023-2025, so the world's 4-star share at FBS (7%) reads under real's 11% in this class. That is minor bug 102's real wander, not a fault.

## Systems the cause touches

The stars are read across the game, so every reader saw the floors' labels. None needs a change: each now reads labels that follow the services' own ranking.

- **Recruiting:** each staff's board adds half a film spread a star above 2 (`STAR_EVAL`), staffs see every 4- and 5-star nationally and every 3-star in the states their men work (`recruiting.rs`); the class plans and the services' class rankings, which the athletic directors read.
- **Money:** NIL bids and floors by stars (`nil_bid.rs`).
- **The portal:** an AI staff's push of a commitment reads stars against the class (`portal_room.rs`).
- **Ground and national recruiting:** a public kid is a 3-star or better or one with an offer; leads, finds, campaign goals and the staff's beats (`world/ground/`).
- **Talks and the press:** a recruit's ranking claims, the pitch, the alumni index and the developer record's "came in as three stars or fewer" (`folk/claims/`, `pitch.rs`, `developer.rs`), storylines and fame (`storylines/detect/`, `fame.rs`).
- **Measures:** stars against the draft, the class re-rank (DL10), and the national reach read (NR15, DL6). The floors may also be one reason the world's drafted 2-stars and unrated sit under real (17% against 24%, `GAPS.md`, "Stars against the draft"), since they put fast late bloomers at 3 stars; not measured here.

## For Cain

The 4-star floor's size (S5, on your review list since 2026-10-26).

My proposal:
- The fix as you worded S5 is built: only rated kids are lifted.
- The 1 in 1,000 floor still owes 4 stars to about 235 kids a class against a 4-star tier of 257 to 372, so speed picks 56% of the class of 2027's 4-stars, and as many of the services' own 4-stars step down. Real 4-star lists are led by film and offers; speed lifts a kid within them.
- Owing the fastest 1 in 1,000 3 stars, not 4, leaves the 4-stars to the services' own ranking, where a kid's tested gifts already count (`SERVICE_GIFT`), and leaves the FBS mix where it is (32% 2-stars or fewer either way, labels alone).

1 question:
1. Should the fastest 1 in 1,000 at a position be owed 3 stars instead of 4? My pick: yes.

## Gaps noticed

- Logic: 3- and 4-stars with FBS offers who never sign at FBS (medium), item 1 above, in `GAPS.md`.
- Logic: the 4-star floor's size (low-medium), item 2 above, in `GAPS.md` until Cain answers.
