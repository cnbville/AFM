# The room at his spot, read against him

2026-12-18/19, thread "Review Codex's recruit reasons audit". Cain agreed to all 12 items on 2026-12-19 ("agree to all"). Sizes are proposed, not confirmed, until measured.

## Cain's case

A 5-star, far better than every man at his position, was promised a start. He still called the school weak at playing time because the room was full. Cain: a confident 5-star "should feel no pressure", a promise of a start "shouldn't create my school as weak", and "the second he goes to a weaker school, it should be upgraded".

## The root cause

The game reads "the room at his spot" three ways, and they disagree:

1. **The fact sheet** (`world/folk/claims/program.rs`, `room`): it counts the men staying against three times the starting spots ("counts and classes only, never a rating") and grades the result against his other schools (`Tier::grade`). With 8 receivers staying for 3 spots the room reads 0.11, "crowded", and grades weak. The same number drives:
   - the pitch's reaction (`pitch::truth`, Doubted) and his words ("weak next to his list");
   - belief in a start or role promise (`pledge::likely`: a start is 0.35 + 0.65 × room, so 0.42, under `BELIEVES` 0.6);
   - the honesty checks (`pitch::place_shut`, `unbacked`);
   - AI staffs' promise picks (`ai_promise`).
2. **The school-wide playing-time grade** (`staff::open_spots`): every position, against the level's typical starter, ranked within the division. It drives the early race (`recruiting::utility_fit`), the race page (`appeal_parts`), the family-pressure check and the staff case (`case::backing`).
3. **Signing day and the portal ranking** (`RosterView::fit`, `ahead_of_recruit`): the men who will still be better than him in two years. This is relative to him, which is the right direction, but it reads hidden overalls.

A quarterback's rivals (`RosterView::qb_rivals` and the fact sheet's `qb_rivals`) count stars alone, not against his own stars. In the portal, the planned role (`portal_place`) reads the right thing: his public play against the starter's.

## What was agreed (2026-12-19)

1. The talk's room point reads the men ahead of him, not the headcount. Each man who stays is read as the public sees him (his play if he has played, his stars and ranking if not; `nil_bid::market_read`, as the portal reads entrants), against the recruit's own stars, ranking and film. "8 receivers, none near you" reads open, and a weaker room grades better.
2. A start or role promise is believed from that same read.
3. The honesty check and "a promise you can't back" read it too.
4. AI staffs choose their promises from it.
5. The early race, the race page and the staff case read his position's room in place of the school-wide grade. The grade stays only on the school's grades screen.
6. A quarterback's rivals count by how close they are to him, not by their stars alone.
7. His competitiveness shades the read a little: a confident kid shrugs off a close rival, an unsure one fears him.
8. Signing day and the portal ranking read the public room, not hidden ratings (Codex B2).
9. A portal usage promise keeps its own doubt in the ranking (Codex A2: `dialogue::transfer_parts` reads `kind.min(1)`).
10. The family-pressure check compares the real offers (money, room, bond) and swaps only whose wants count (Codex A1: every school was given $100,000 and board standing 0.5).
11. The reason a transfer left survives to decision day (Codex A3).
12. Codex A4 to A8 (the staff file's evidence, the advice and the loss messages): one lane later, after these.

The Codex review is `Codex review for claw.md` at the repo root (commit fb280cf). Its part C (personal motives) is a design round of its own, not agreed here.

## Lanes

| Lane | Items | After | Measure |
|---|---|---|---|
| RR1 (built) | 1, 2, 3, 4, 6: one public room read at his spot, used by the fact sheet, promises, honesty checks and AI promises | Nothing | Unit tests: the far-better 5-star in a full room reads open and believes a start |
| RR2 (built) | 5, 7, 8: the decision reads the same room (early race, race page, staff case, signing day, portal ranking), with competitiveness | RR1 | RW4's world run (results change) |
| RR3 | 9, 10, 11: the three small fixes. Built 2026-12-22 ("RR3 built" below) | Nothing | Tests |
| RR4 | 12: Codex A4-A8 | RR1-RR3 | Tests |

## RR1, built 2026-12-22

One read of the room at his spot, `world/spot_room.rs`; how it works in `docs/reference/how-it-works/recruiting.md`, "The room at his spot, read against him". Items 1, 2, 3, 4 and 6.

Cain's case now: a far better five-star in a room with 8 receivers staying has nobody ahead of him. The room reads open, a promised start is believed and holds up to the honesty check, and the point is never weak next to an emptier school (`tests/spot_room.rs`).

**Claude's picks** (proposed, not confirmed):

- **One scale for a boy and a man.** The spec names `nil_bid::market_read`, which reads only men who have played in college. A recruit has film, so his film gets the lift men of his stars added in their first college season. The world reads that from its own freshmen after each draft.
- **A chance, not a yes or no.** Two public reads miss, so an even man counts half (`SHARP`, 3.8 points: how far a season strays from both reads on the first world).
- **A start needs fewer men ahead than starting places; a real role fewer than the two-deep**, one at quarterback.
- **A clear way is never a weak point.** Grades are ranks, so a far better kid could still have graded a full room under three empty ones. With at least 8 chances in 10 to start, the point is strong or better (`CLEAR`).
- **Between clear and shut nobody can prove it.** "You won't start here as a freshman" is true when the room is shut to him and a lie when it is clear. With men about his level ahead it is your judgement, which he weighs by his trust (`pitch::place`). Before, one man fewer than the starting places made it a lie.
- **A man in the portal counts as leaving**, as signing day already read him.
- **Quarterbacks' rivals changed on signing day too**, not only on the fact sheet: item 6 names both, and two reads of one thing is the fault this lane fixes. So quarterbacks' signing results move a little in a world.

**Measured** on small worlds (seed 733, scale 0.05, 3 years, stand-in games), one before and three after as the sizes were set:

- *The sizes.* FBS men's first college season shows about what their last high school film did (-1.2 with no stars to 0.6 at four stars, spread 4.7). A year adds 3.1 after the first season and 2.0 after the second, spread 5. The first guesses (a lift of 2 to 4.5, a year worth 1) were replaced with these.
- *The rooms* a class reads at every FBS school, on the final code (this small class has 12 four-stars and one five-star, so read the top two rows as a direction):

| Stars | Men staying | Ahead of him | Odds of a start | Clear | Shut |
|---|---|---|---|---|---|
| 5 | 6.5 | 0.2 | 0.91 | 86% | 1% |
| 4 | 6.1 | 1.8 | 0.48 | 32% | 44% |
| 3 | 6.1 | 2.5 | 0.36 | 22% | 60% |
| 2 | 6.2 | 3.5 | 0.21 | 11% | 76% |

  The headcount gave all four the same room (0.27 to 0.30 of 1).
- *The level.* The second world showed small-college rooms reading up to 7 points weak against a recruit's film, because only the men's play was discounted for its level. Both are now read at the room's own level, with a step only for a man who played his last season somewhere else.
- *AI staffs' playing-time promises to recruits* read about the same: 2,440 made before, 2,571 after, believed at 0.73 when said (0.69 before). The portal's size didn't move.
- Blue-chip quarterbacks are too few at this scale (2 to 8 a world) to read stacking. RW4's full-size run reads it.

RR2 built on it (below).

## RR2, built 2026-12-23

His choice reads the room he talks about: `spot_room::open`, read by every recruit's and transfer's appeal; how it works in `docs/reference/how-it-works/recruiting.md`, "His choice reads the same room". Items 5, 7 and 8.

- **Item 5.** The school-wide playing-time grade is gone from his choice. The early race (`utility_fit`), the race page (`six_parts`), the staff's case (`case::backing`), the family-pressure check, a college starter's place elsewhere (`place_appeal`) and your staff's read of why he chose (`lane_help::program_reads`) read the room at his spot as he reads it. The grade stays on the school's grades screen.
- **Item 7.** His competitiveness moves his own read of himself against the room by up to 1.5 points either way (`spot_room::sure`, `felt`).
- **Item 8.** Signing day and the portal read the public room of every program at once (`RosterView::read_public`), with each commitment joining as he commits. No man's overall is read there any more. The portal used to set the room's hidden overalls against the entrant's play.

**Claude's picks** (proposed, not confirmed):

- **Over his first seasons, not only next fall.** A choice weighs years: each man counts by his chance of being ahead times the share of the recruit's first three seasons he will still be there (a transfer: his own seasons left). A senior ahead is one season in his way. The old signing-day read did this too (men within two seasons of him), and a quarterback's rivals already did.
- **One number for words and choice.** The fact sheet's room point now has the same size as the choice's term, so a room he calls weak is a room that pulls him less. Its words (clear, open, shut; how many ahead) still read next fall.
- **On the grade's scale.** In his choice the room sits where the grade sat, on the grades' 55 to 99 (`Room::as_grade`), so the playing-time term keeps its size beside every other term. On the room's own 0 to 1 it would have spread twice as wide as the grade and moved the staff's talk read: the talk projection test (`recruit_case`, "close is close") fell from 37.5% to 26% with it, under its 30% floor.
- **Sureness is his own read only.** What you could back, the honesty checks, his belief in a promise and AI staffs' promises keep the public read, so a cocky kid doesn't make a promise true.
- **Who stays.** A man counts when he still has a season the fall the recruit arrives. RR1 read "not out of seasons after the next one", so from 2 January every rising senior read as gone. Fixed in `spot_room::left_at` for every reader.
- **A transfer reads at the school's level.** A man at another school is read as he'd show at the school he weighs (`read_for`), as its men are.
- **The two room terms stay.** His appeal's playing-time term (now the room) and signing day's own room term (`Room::worth`: 1 when he starts, 0 when he plays but doesn't start, -1 when he doesn't play) keep their old weights. Both now read the room, so the room counts for more in a choice than the school-wide grade did. RW4's world run sizes it.
- **The NIL bids keep the staff's own eye.** A school's top bid reads the chance he plays from its own men's ratings: a staff knows its roster. Only the recruit's read changed.

**Not measured yet.** Results change for every recruit. The world measure is RW4's full-size run, with RR4. On the unit tests: a far better five-star reads a full room of weaker men above 0.85, three better men shut an emptier room under 0.6, and the same two better men read clearly more open when they are in their last season.

## RR3 built (2026-12-22)

- **Item 9.** The doubt lived in the talk (`portal::promise_usage` multiplied it on after), and the ranking read the promise again without it. The term is now one of the parts of his belief (`dialogue::transfer_parts`), read by the talk, his race and his decision alike, the way a high school recruit's is (`pledge::make_usage`): a promise loses belief once it looks less than 0.7 likely (`FAR_FETCHED`).
- **Item 10.** `recruiting::chosen_for_him`: his offers are kept with their terms as they stood (`Stood`), and his school is his family's choice when his own wants put another offer more than 0.06 ahead (`STEERED_GAP`, the size it had) while his family's put this one first.
  - Both read the same money, room, relationship and standing.
  - The hold of a commitment counts for neither: it is his family's word.
  - A school both would now put first, because rooms moved while offers went out, is nobody's pressure.
- **Item 11.** `portal_day` closes his portal entry after his schools are ranked, not before, so the 0.8 a coaching-change entrant puts on the people holds on the day he chooses.
- **Tests.** `a_usage_promise_keeps_its_doubt_in_his_race`, `why_he_left_still_counts_on_his_decision_day`, `a_family_steers_him_only_past_his_own_choice`.
- **Counted** (seed 733, scale 0.01 and 0.02, stand-in games, both rules on the same signings where a family decides). The old check called 12% of them his family's choice in the classes of 2013-18 and 17% in 2023-24; the new one 0.6% and 1.1%. In 2023-24 his own wants put another real offer 0.06 ahead in 61 of 2,622 signings, against the 436 the old check flagged, so most of the old flags were the money, room and relationships it left out.
- **What follows.** Far fewer second-year men carry the push to leave (`STEERED_PUSH`), so a few less enter the portal; the size is read in RW4's world run. Families overruled a kid seldom because their wants were drawn close to his (`background.rs`, `generate_family`). Fixed 2026-12-23: a family has wishes of its own (`world/family_say.rs`; `docs/reference/how-it-works/recruiting.md`, "Who decides").
