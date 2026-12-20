# Recruit negotiation: where your offer stands, and a commit you talk your way to

2026-12-19, from Cain's thread "Check instant commits in recruiting". Cain agreed to all ten items ("yes"). Every size below is Claude's pick, proposed, not confirmed. Built in thread "Let recruits negotiate a commit live".

## Cain's words

- "If I offer him 150K and the next school offers him 50K, it should know that I'm above the others."
- Offering less than his commit number "shouldn't close the conversation". He should be honest: "I was actually not intending to instantly commit, but... if you can make sure that I'm financially okay, I would be interested in instant committing." A gradual, natural move toward a commit.
- "If I decide not to go over like 200 or 250, it shouldn't give me then a negative point." He should "still see me as someone that's far, far, far ahead".
- "If a player has no offers, and I offer him below... it should still give me that positive amount since I'm the only one. It's only disrespectful if I'm far below, if he has other offers that are higher... I don't want to be unfairly penalized."
- A meter "that is kind of showing their lenience", that "doesn't show too much", so he can add money "so it doesn't go to waste".

## The root cause

Three places judged a recruit's offer, each on its own rule:

- A talk offer (`folk/persona/deals.rs`, `recruit`) read the HS appeal against `cal.offers` only, and every yes from a family or a handler became a wait of 3 or 5 days (`takes_time`), however far ahead you were.
- Asking him to commit (`talk/recruit.rs`, `willing`) was a flat check of the on-the-spot bar (`college::commit_ready`) with one line, "he wants to see his other schools through".
- The race's own read (`college::race_at`, `hs_meter`) knew where you stood but no talk read it. A sole offer's lead was a flat 0.06 (`HS_ALONE`), so no money ever moved it: a one-offer kid with a bar above 0.06 could never commit on the spot. A transfer's talk offer read the high school appeal, not the portal's race.

The fix is one read (`world/front_office/offer_read.rs`) that every place goes through: the talk offer, the ask to commit, the meter in the talk, the confirm card and the files.

## The ten items, as built

1. **The meter.** Your staff reads your lead over his best other school in four bands: "Well short: X is well ahead for him" (behind by 0.03 or more, `WELL_SHORT`), "In the mix, behind X", "Close: it's between you and X" (level to 0.025 ahead), "Clearly ahead of the others" (0.025 or more, `CLEAR`). A sole offer reads clearly ahead. At his number it reads "There: he'd commit to you today". The bar beside it fills from his bar behind to his bar ahead, full only when he'd commit. The staff's read is a notch off at times (a weekly draw, sd 0.006 of the race's points, `READ_NOISE`), and the notch moves only the words and the bar, never his answer. It sits on the talk's right column ("Where your offer stands") and on the confirm card, and the recruit and transfer files' meter reads the same.
2. **A same-day yes.** An offer that meets his on-the-spot number (his bar, `hs_bar` or the portal's `bar`) is a yes the same day, family or not, and he commits to you once you confirm it (if your class has his place). An offer ahead but short of it is a yes that his family weighs over its days, as before.
3. **A raise replaces the first number.** A new offer while his family decides replaces the one they hold, keeps its answer day, and the confirm card says so. An offer weighed in a talk and not confirmed no longer wipes the one they hold.
4. **A rival moves.** Each day while they decide, if his best other school's lead over you grows by 0.01 or more (`RIVAL_MOVE`), his family calls once before the answer day: who came back stronger, the day the answer still comes and your staff's read now.
5. **The gradual flow.** Ahead of the others but short of his number, he says plainly he wasn't planning to commit yet, that what you've put in front of him sounds good, and what would get him there, cheapest first: an official visit he hasn't taken ("They want to see the campus first"), a real chance to play early when playing time matters to him and you haven't promised it, then money only when money is what's missing ("If you can make sure he's financially okay, about $X a year, he'd commit to you"), the smallest figure that gets there, rounded up to $5,000 under $100,000 and to $25,000 above (`commit_path`). How much he says reads his openness and the talk: a closed kid names the first thing, an open one adds the figure; each time you ask he says a little more (`Open.path_told`). He never names a number below his own. When nothing you could add would settle it today, he says he wants to hear the other school out first. What he names (a real role, his figure) goes on the table as his counter, so "okay, we'll do it" is an offer of it. Meeting it commits him the same day. Ending the talk short of it ends warmly: "He's grateful: your offer is ahead of the others for him. He isn't committing today, and the door is open."
6. **No cost.** Stopping short of his number costs no trust, mood or standing: an offer his family weighs lands as glad, not a let-down, and asking him to commit again costs no patience. The lead you built stays in the race.
7. **The limits.** A lowball stays as before: only with another offer on the table, when he cares about money, at under half the best other school's money, and still behind. A sole offer is never a lowball. The rest of your school counts, since the lowball reads only after the race's appeal.
8. **Plain reasons.** "He wants to see his other schools through" is gone. He says what it is: the campus, his role, the money, or the school still ahead of you.
9. **Transfers.** The same read on the portal's race and bar (`portal::bar`, `ALONE` 0.08 with nobody else after him, at the money a school of your level usually offers him since gap 1), the same meter, words and flow; a transfer's role give becomes your portal promise of a role.
10. **A bare ask to commit.** With no offer out he says he'd need your offer first, and what would get him there on one.

## The measure

`crates/afm-game/src/live_talk/persona/offer_flow_tests.rs`, `his_number_is_a_same_day_yes_and_a_sole_offer_is_never_a_lowball`, on the small test world's open seniors: every talk offer at or over his number is a yes the same day with no wait (all of them), and no sole offer below his market is a lowball (none of them). The real-model replay (`replay_tests.rs`, facet `commit_work`: an offer ahead short of his number, the ask to commit, what it would take, his number) played twice on 2026-12-19: he said honestly he wasn't ready, named the official visit, a real chance to play and his figure, and committed on his number. The first replays found two faults, both fixed: a yes to the figure he named did nothing (it wasn't on the table), and the confirm said "he'll get back to you" after he had committed.

## The gaps (2026-12-20)

Cain: "fix the gaps" (2026-12-19). Four gaps the build left, fixed at their cause. Sizes proposed, not confirmed.

1. **A transfer nobody else is after reads your money.** Cause: with no other school in his race the lead was the fixed `portal::ALONE`, in the read and in the desk's commit check, so no money moved it. Now his wait is read as a recruit's is: your place in his race at what a school of your level usually offers a man like him in the portal (`recruiting::portal_usual`), less the campus visit he took with you (`recruiting::portal_wait`). At the usual money the lead is the old `ALONE`; more money leads by more and enough commits him. `portal::check` and `ready` read the one `offer_read::read`. A sole offer is still never a lowball (a lowball needs a rival's money).
2. **His family's offer is on the path.** Cause: `commit_path` tried a visit, a role and money, never a family give. Now, after the role and before money, it tries an offer for a brother or cousin the world keeps as family who is good enough for an offer at your level (`deals::family_to_offer`: an offer from a school at your level or above, or three stars at FBS and two below). He names him, a yes to it puts the offer on the table, and your confirm offers him. Time away is not on a recruit's path: it is leave from your team, and he isn't on it yet. The world keeps family ties only between brothers on one roster, so a high school recruit rarely has one (raised with Cain).
3. **The path knows your budget.** Cause: the path looked for his number up to his position's top and never read your budget, so the confirm then failed on the budget line. Now it looks inside the room you have for him (`college::money_room`); a number past it is named as his and marked past it, never put on the table, and your staff's note says so.
4. **No visit between you once he commits.** Cause: the commit line said only that he'd commit today, while the talk had him say earlier "they want to see the campus first" (or an official visit was set), so the voice had him commit "after the visit". Now the line says no visit or more time stands between you, or that he commits now and not after his official visit (`talk/recruit.rs`, `commit_words`).

Tests: `crates/afm-engine/src/tests/portal_recruiting.rs`, `a_transfer_nobody_else_wants_weighs_your_money_against_waiting`; `offer_flow_tests.rs`, `a_brothers_offer_is_on_his_path_before_money`, `a_number_past_your_budget_is_named_but_not_on_the_table`, and gap 4 in `his_number_in_a_talk_commits_him_on_your_confirm`.
