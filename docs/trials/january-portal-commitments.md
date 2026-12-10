# The January portal and the class's commitments, measured (PRs 848 and 852)

2026-12-10, thread "Measure the January portal fixes" (Cain's cost yes, 2026-12-09). A measure only: nothing here changes the game. The proposals at the end are proposed, not confirmed.

## The two fixes

- **PR 848: the January portal ate the class's places.** Lane J15's measure (seed 401, scale 0.05) found that on February's signing day about 100 of 138 FBS classes were over their places, and three in four of their unsigned commitments signed elsewhere. The cause: the portal's room for transfers counted the roster and the signees, not the unsigned commitments (`recruiting::counted_rosters`), so January's transfers took the places the commitments held. The fix counts them (`counts::commit_place`).
- **PR 852: an AI staff can drop a commitment for a transfer.** When a full AI program lands a transfer who would start at a spot (or rotate, a quarter as often), it can tell its weakest commitment there that there is no place (`portal_room`, `Held::pushes`). Its sizes are Claude's picks, proposed, not confirmed.

## How it was run

- **The tool.** `sign_check 1.0 3 521` (`crates/afm-tools/src/bin/sign_check.rs`) on main `010bc3c` (2026-12-09): a full-size world with 3 recorded years of history after the 12 spin-up years every world plays, every game on the stand-in, then played on from the morning after the 2026 Super Bowl to the day after the 2027 signing day. On the mornings of the early signing day (Wednesday 2 December 2026) and signing day (Wednesday 3 February 2027) it reads every FBS class against the board's places (`counts::places_left`), and the next day where each of the morning's commitments signed.
- **What this lane added to it** (read-only): of the commitments that signed elsewhere, the ones that flipped and the ones told there was no place; the played-on cycle's pushes, followed day by day, by level, with the kids' stars and where they were at the end; and the portal's records for every cycle the world holds (entrants, landings at each level from any origin, the January window's landings).
- **Two arms on one seed.** "After" is main as it is. "Before" is the same build with both fixes switched off by a temporary switch on this lane's branch, removed before the merge: the portal's room without the unsigned commitments and no push. Nothing else differs. The two worlds part in the spin-up's second year (2012), so every program's class differs and only totals compare.
- **Full size, not 0.05 as in J15.** The services' star tiers scale with the world (250,000 × scale), and the push reads stars, so only a full-size world has real classes.
- **Cost.** Seed 521 is new. Each arm ran on its own GitHub machine ([run 48433870747](https://github.com/cnbville/AFM/actions/runs/48433870747)): a 25 and a 31 minute compile, then 1 h 45 min and 2 h 22 min for the world, about 5.8 GB at peak each. A first try in the thread's container, both arms side by side, was lost when the container restarted after 2 h 26 min. The by-hand Sign check workflow (`.github/workflows/sign-check.yml`) runs it again.

## What it found

### 1. Signing day: PR 848 keeps most commitments

| FBS, 3 February 2027 | Before | After (main) |
|---|---|---|
| Classes over their places that morning | 131 of 138, by 592 | 79, by 151 |
| Places left on the boards | 0 | 12 |
| Scholarship commitments still unsigned | 594 | 500 |
| Signed with their school | 77 | 410 |
| Lost: signed elsewhere or left unsigned | 515 (87%) | 90 (18%) |
| of them told there was no place and signed elsewhere | 352 | 71 |
| of them flipped to another school | 0 | 4 |

- **Why it changed.** Before, the January window's transfers took every place the commitments held: no board had a place left, so the signing stage seated 77 and the coordinators told the rest. After, the portal's room counts them, so 410 sign where they committed.
- **Every level.** In the played-on cycle, commitments told there was no place at any level fell from 5,805 to 1,955, and in the two cycles before from 5,374 and 4,681 to 2,561 and 1,626.
- **Why 79 classes are still over.** From the code, not traced program by program: before the window the board sizes a class on the January leavers it expects (`RosterRead::today`, `portal_ahead`, the era's flow). A program that loses fewer than expected is over once the window closes. With no grayshirt (`GAPS.md`, "A class over its places: what lane J16 left", item 1), telling him is the staff's only answer.
- **Real.** No real count of commitments told there was no place, or of flips on signing day, was found.

### 2. The early signing day is unchanged

- 4,058 and 3,958 commitments that morning (before, after); 5 and 7 classes over their places, by 6 and 7.
- 3,411 and 3,377 signed with their school; 56 and 38 signed elsewhere, all but one by a flip; 616 and 568 left for February.
- Why: both fixes act from January. The arms differ here only because their worlds parted in the spin-up.

### 3. The class against real

- **The class of 2027 after signing day:** 3,983 signees, 28.9 a program, median 29, 18 to 41 (after); 3,704, 26.8, median 28, 8 to 46 (before).
- **Real:** the class of 2026 was 3,491 on the same 138 programs, 25.3 a program, median 23 (247Sports through sportsdataverse, `docs/research/fbs-classes-and-portal-real.md`, section 1). Real classes rose 6% from 2025 to 2026; the real class of 2027 has not signed.
- **So** the world's class is 14% over the latest real class, and a typical program signs 6 more (29 against 23). PR 848 adds about 280 to the class: the commitments that used to lose their place in February.
- **February's share.** 447 FBS signees signed in February (11%) after, 82 (2%) before. No real share was read.
- The class count drops a junior college signee the day he enrolls in January (`GAPS.md`), so the world's class is a little bigger than this count.

### 4. The cost: fewer transfers land in FBS

FBS landings from any origin, the cycle labelled by the season just played:

| Cycle (label) | Before | After (main) | Real |
|---|---|---|---|
| 2024 (two windows): all origins | 1,970 | 1,830 | 2,801 |
| 2024: from FBS | 1,288 | 1,199 | 2,340 |
| 2025 (one January window): all origins | 1,724 | 1,393 | 3,066 |
| 2025: from FBS | 963 | 794 | 2,366 |
| 2025: a program | 12.5 | 10.1 | 22.2 |
| 2025: programs landing 20 or more | 23 | 26 | 39 |
| 2026: the January window, to 4 February | 1,176 | 636 | not yet |

Real: rosters read from cfbfastR-data and ESPN's count of programs with 20 or more (`docs/research/fbs-classes-and-portal-real.md`, sections 3 and 6).

- **Entrants barely move.** FBS entrants 5,313 and 5,046 in label 2024 (real more than 4,900 players, more than 3,400 on scholarship) and 3,519 and 3,600 in label 2025 (real more than 3,200 on scholarship; about 4,000 players, reported only). Of label 2025's FBS entrants, 64% found a school anywhere before and 55% after.
- **Why landings fell.** The places PR 848 gives back to the commitments come out of the January window. In the two-window cycles the cost is small, since the April window comes after the class has signed. In the one-window cycles the game plays now (from January 2026), January's FBS landings fall by 46%. FCS landings fall too (label 2025: 935 to 622).
- **The root.** The class plan fills every open place with high schoolers (`GAPS.md`, "FBS signees run above real"; `recruiting.rs`, `class_plan`). PR 848 made the January room honour that plan, so the plan now decides how many transfers land. The world signs more high schoolers than real (section 3) and lands less than half of real's transfers.

### 5. The pushes (PR 852)

- **How many.** 182 in the played-on cycle (145 and 121 in the two before): 133 at FCS schools, 33 at Power 4 schools, 16 in the Group of 5. 24 in December, 154 in January, 4 in February.
- **Who.** Every pushed kid was unrated (145) or a two-star (37).
- **Where.** 53 schools. The most at one: Mercer 14, Fordham 11, Mississippi Valley State 11, Cornell 10, Robert Morris 10, Dayton 9, East Texas A&M 9, Towson 8 (all FCS), then Iowa State 7 and Oklahoma State 6.
- **What became of them, the day after signing day.** 24 had signed elsewhere (16 at junior college, 4 in Division II, 2 at FCS schools, 1 NAIA, 1 Division III), 123 were still looking, 35 had left football (signing day's rule for a senior nobody signed who isn't in the late market), none went back to the school that pushed him.
- **Why mostly FCS.** The push reads a commitment's stars against the mean of his class at that school (`Held::pushes`: at least half a star below). Most commitments below FBS are unrated, so in an FCS class with a few two-stars every unrated kid reads as its weakest by up to two stars, and that also doubles the chance. January also brings FBS players down into FCS starting jobs.
- **Against PR 852's own premise** (real staffs push a few a cycle at portal-heavy programs, never most of a class): it holds at FBS, 49 in the cycle with no school above 7. It fails at FCS, where Mercer's 14 is over half a class (FCS classes in the world are about 25: 3,217 signees on 128 programs). No real count of pushes was found.
- An Ivy League school (Cornell) and a Pioneer League school (Dayton), which give no athletic aid, push like any other FCS program.

## What it means

- PR 848 does what it was built for: a class keeps its commitments through January, and February's losses fall from 87% to 18%.
- Its cost is transfers. The class plan, not the portal, now decides how many land, and it plans for high schoolers first: classes 14% over real, landings 45% of real in the first one-window cycle (56% before).
- PR 852's pushes are a few at FBS, but at FCS they land on unrated kids by the dozen, because unrated reads as the weakest.

## Proposals for Cain (both agreed 2026-12-10)

1. **The class plan holds places for the January window.** Each staff plans the transfers it will take, by its program and its coach's lean, as real staffs do before December, and signs high schoolers into the rest. Real 2026: classes of 23 (median) and about 22 transfers a program; the world: 29 and 10. This is item 4 of the research's proposals (2026-12-01), re-read with this measure. Agreed by Cain 2026-12-10 with his condition: "as long as its not forcing them to skip on players good enough to then later on sign worse/equal players fine". So a place is held only when the staff expects a transfer there who is better than the best high schooler it could sign for that place now, and a high schooler as good or better gets the place. A staff can still end up worse off when January comes up short, as real staffs do, but never by plan. Built the same day (`class_plan`, `ClassPlan::jan`, `place_open`, `jan_worth`; `docs/reference/how-it-works/recruiting.md`, "The January room"); not measured yet, measured on a full-size world after the build (Sign check, needs Cain's cost yes).
2. **The push picks the kid by the staff's own read, not his stars.** Today the staff takes the commitment with the fewest stars at the transfer's spot, and only if he sits half a star or more below his class's mean; its own read of each kid (`Held::of`, his level through the head coach's eye) only breaks ties. After: the commitment the staff reads lowest at that spot, and only when his read sits well below the rest of the class (size proposed, not confirmed), so an unrated FCS kid is not the weakest by default. Agreed by Cain 2026-12-10 ("yes agreed"), after an example in the thread.

## Gaps noticed

Logic:
- **The class plan decides the transfers** (medium, in `GAPS.md`'s "FBS signees run above real", updated): proposal 1 (agreed 2026-12-10).
- **A push reads stars where most commitments are unrated** (medium, `GAPS.md`, replacing "not measured on a world"): proposal 2 (agreed 2026-12-10).
- **A class over its places after the window can only tell the kid** (medium, `GAPS.md`, J16's item 1, no grayshirt; item 5 now measured): 79 FBS classes over by 151 on signing day.
- **Schools without athletic aid push and land transfers like any FCS program** (low, new): Cornell 10, Dayton 9. Whether real Ivy and Pioneer League admissions take transfers this way was not checked.

## Raw output

Both arms' full output is in the run's job logs (the artifacts do not download into a thread container; `gh api repos/cnbville/AFM/actions/jobs/<id>/logs` does): after, job 148767365178; before, job 148767365681.
