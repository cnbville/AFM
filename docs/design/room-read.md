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
| RR2 | 5, 7, 8: the decision reads the same room (early race, race page, staff case, signing day, portal ranking), with competitiveness | RR1 | RW4's world run (results change) |
| RR3 | 9, 10, 11: the three small fixes | Nothing | Tests |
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

MEASURE

RR2 can start: the early race, the race page, the staff's case, signing day and the portal ranking still read the older two.
