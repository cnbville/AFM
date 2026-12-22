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
| RR1 | 1, 2, 3, 4, 6: one public room read at his spot, used by the fact sheet, promises, honesty checks and AI promises | Nothing | Unit tests: the far-better 5-star in a full room reads open and believes a start |
| RR2 | 5, 7, 8: the decision reads the same room (early race, race page, staff case, signing day, portal ranking), with competitiveness | RR1 | RW4's world run (results change) |
| RR3 | 9, 10, 11: the three small fixes. Built 2026-12-22 ("RR3 built" below) | Nothing | Tests |
| RR4 | 12: Codex A4-A8 | RR1-RR3 | Tests |

## RR3 built (2026-12-22)

- **Item 9.** The doubt lived in the talk (`portal::promise_usage` multiplied it on after), and the ranking read the promise again without it. The term is now one of the parts of his belief (`dialogue::transfer_parts`), read by the talk, his race and his decision alike, the way a high school recruit's is (`pledge::make_usage`): a promise loses belief once it looks less than 0.7 likely (`FAR_FETCHED`).
- **Item 10.** `recruiting::chosen_for_him`: his offers are kept with their terms as they stood (`Stood`), and his school is his family's choice when his own wants put another offer more than 0.06 ahead (`STEERED_GAP`, the size it had) while his family's put this one first.
  - Both read the same money, room, relationship and standing.
  - The hold of a commitment counts for neither: it is his family's word.
  - A school both would now put first, because rooms moved while offers went out, is nobody's pressure.
- **Item 11.** `portal_day` closes his portal entry after his schools are ranked, not before, so the 0.8 a coaching-change entrant puts on the people holds on the day he chooses.
- **Tests.** `a_usage_promise_keeps_its_doubt_in_his_race`, `why_he_left_still_counts_on_his_decision_day`, `a_family_steers_him_only_past_his_own_choice`.
- **Counted** (seed 733, scale 0.01 and 0.02, stand-in games, both rules on the same signings where a family decides). The old check called 12% of them his family's choice in the classes of 2013-18 and 17% in 2023-24; the new one 0.6% and 1.1%. In 2023-24 his own wants put another real offer 0.06 ahead in 61 of 2,622 signings, against the 436 the old check flagged, so most of the old flags were the money, room and relationships it left out.
- **What follows.** Far fewer second-year men carry the push to leave (`STEERED_PUSH`), so a few less enter the portal; the size is read in RW4's world run. Families overrule a kid seldom because their wants are drawn close to his (`background.rs`, `generate_family`); how often real families do has no number in the repo.
