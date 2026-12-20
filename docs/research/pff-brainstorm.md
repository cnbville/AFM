# What PFF data could do for AFM, and what its terms allow

Brainstorm, 2026-12-20 (thread "Brainstorm what PFF data could do for AFM"). Research only: nothing here changes the engine or a design spec. Every item is proposed, not confirmed.

Cain asked whether "it makes the existing layers more accurate" undersold PFF, since two months of tuning have stalled again and again for lack of real college targets. On the data, yes, it undersold it. On what AFM may do with the data, PFF's own terms close most of the door. Both halves are below.

## 1. The short answer

- **The data is the missing piece.** Most stalled engine work hits the same wall: per-man charting (pressures by blocker, coverage by defender, missed tackles, alignment) and anything at all below the NFL. Free files (nflverse with FTN charting, Next Gen Stats, PFR, cfbfastR, CFBD) cover the NFL's plays and college scores and play-by-play, but no free file charts college pressures, college coverage, or blocking by man at any level. PFF charts every FBS game that way, back to 2014. Section 3 lists 18 things it would unlock.
- **The terms forbid AFM's way of working.** PFF's Terms of Use were rewritten on 12 October 2026 (read in full at pff.com/terms on 2026-12-20 through the browser on Cain's Mac, since pff.com is blocked from cloud threads). Under any consumer plan, PFF Pro included, the data is for Cain's private use on devices only he controls. Averages and other numbers worked out from it count as PFF's data too. They may not go into a public code repository, a shared app, or a cloud AI such as Claude. AFM's repository is public, its app is downloaded from public GitHub releases, and Claude in cloud threads does the tuning. Section 2 has the clauses.
- **So, as AFM works today, PFF Pro would let Cain look at the numbers himself, and nothing more.** The paths that do work are in section 4: ask PFF for a written license, use the Big Data Bowl's PFF slice (licensed for non-commercial use), and keep working from free sources.

## 2. What the terms say (pff.com/terms, last updated 12 October 2026)

Paraphrased, with the section numbers:

- **Personal use only (opening section, 1.2, 1.5(a)).** A consumer subscription is strictly for your own personal, non-commercial use. PFF says it offers no commercial or editorial license through any consumer plan.
- **No sharing, no derivative works (1.2, 1.5(b), 1.5(e), 1.5(f)).** You may not reproduce, make derivative works of, distribute or make the data available to anyone else, however you got it: on screen, exported, from the API or typed out by hand.
- **No extracting by any means (1.5(h), 14.2 "Extract", 14.4).** Scrapers are barred, and so are copy-and-paste, screenshots and retyping by hand. The API is the one allowed way to pull data, and only for personal use.
- **No AI models (1.6).** You may not give PFF data, or anything derived from it, to any generative AI, language model or cloud AI service. A local statistical model you build and run alone on your own machine is allowed. Two exceptions: a Pro subscriber may use AI coding tools to write the code of a personal app, as long as the tools never see the data; and a local model's output may go to an AI if it cannot be used to recover the underlying numbers.
- **Derived data is still PFF's (14.2, 14.4, 14.6).** Any metric, average, model or summary worked out from PFF data is "Derived Data", owned by PFF and bound by the same limits. Aggregating, normalizing or rescaling the data does not take it out of the terms.
- **Public distribution includes a code repository (14.2, 14.4(b)).** Making data, derived data or a personal app built on it visible to anyone else is barred, whether or not money changes hands. A website, an app, a file share, a code repository, a chat server or a post all count. Hosting a personal app anywhere another person can reach it is named outright.
- **Storage (14.4(e)).** Data may be kept only on devices you alone control, only as long as an app needs it, and only while the subscription lasts.
- **No working out PFF's grading (14.4, "reverse engineer").** You may not use PFF data to infer how PFF grades.
- **API limits (3.6, 14.7).** API calls spend monthly tokens, with rate and field limits PFF can change. The terms also point to a "Permitted Sharing of Free Content" section (1.9) that the page does not show.

What this means for AFM:

| Use | Allowed under PFF Pro? |
|---|---|
| Cain reads PFF's pages and forms his own view of what looks wrong in a world | Yes |
| A script on Cain's Mac pulls PFF data and sets it beside a world's book, for Cain's eyes only | Yes. Claude may write the script as long as Claude never sees the data. |
| That script's verdict goes to a Claude thread, with numbers that give PFF's figures away | No (1.6) |
| A target file in `data/real-world/` built from PFF data (even averages) | No (public repository, derived data) |
| An engine constant sized to land on a PFF number, then shipped in the public app | No, read strictly: the constant is derived data in a publicly distributed app |
| A PFF-style grade designed by AFM itself, from AFM's own play log | Yes. An idea isn't PFF data; only their numbers and their method are theirs. |

The gray middle: a script on Cain's Mac that prints only "over" or "under" for each check, with no numbers, might pass 1.6(b)'s exception. But tuning the public engine from it still leans on derived data. I would not build on that.

## 3. What the data would unlock (if a license allowed it), ranked by impact

Each item: what PFF data it uses, the lane or gap it unlocks, its impact. The free sources AFM already uses stop at the NFL for every per-man count.

1. **College pass rush and protection.**
   - Data: pressures, hurries, hits and sacks by rusher and blocker; pass-rush win rate; time to pressure; pressure to sack. Every FBS game.
   - Unlocks: the college pass rush, measured today only on the NFL's slope ("No public college source counts pressures", `docs/match-engine.md`, the heavier college edges' check of 2026-12-20). Also GAPS "FBS corners' blitzes get home two and a half times as often as the NFL's" (no real college count), "An edge's Power Rush pays a quarter of his Finesse Rush", the missing sacks in nickel and dime at college, and the college half of the four-man rush and lanes D1 and D2.
   - Impact: high. The pass rush is the engine's most tuned area and has never had a college target.

2. **Blocking by man (pass and run), at every level.**
   - Data: pressures allowed by blocker, true pass sets, run-block grades by man and by concept.
   - Unlocks: value model VM2's first "what real data can't say" item, linemen's blocking man by man (`docs/value-vs-real.md`, section 8); GAPS "A lineman's Anchor and Strength pay little" (held for usage); the stopped Weight lane's holding the point (`weight-lane.md`); the lines' worth in the value tables.
   - Impact: high. Five of eleven men on offense have no per-man yardstick.

3. **Coverage by man.**
   - Data: targets, catches, yards and passer rating allowed by defender; snaps in man and in zone; press rate by man and level; forced incompletions; coverage grades.
   - Unlocks: GAPS "A corner's Press still pays about nothing", "A corner's Communication pays nothing" (busts, not charted free), "The safeties' share of picks stays short of real", "Contested balls are picked twice as often as real", lane SF7's leftovers. Also step 2 of the value model, which carries the defensive backs' hands. The press rate now comes from PFF's free articles (34% NFL, 25% college); the charting would give it by player and down.
   - Impact: high.

4. **Missed tackles and who makes the tackle.**
   - Data: missed tackles by man and level, tackles and assists, stops, yards after contact allowed.
   - Unlocks: GAPS "A defensive back's tackling pays three times what real misses cost", "The tackle fight reads every level against the pros' mark" (realism audit item 3's seventh lane, traced and not built), the tackle leaders running over real, "Two men at a short catch" ("no real number in the repo sizes it").
   - Impact: high.

5. **College runs by contact and by concept.**
   - Data: yards before and after contact, forced missed tackles, runs by concept and gap, run-defense stops.
   - Unlocks: GAPS "College runs rarely break long" (GP1's targets; cfbfastR already gives run lengths, but not where contact came), the college yards after contact (item 3's seventh lane), "A back's yards after contact still go with his yards before contact" at college, the run fits ("not charted in any free file").
   - Impact: medium-high.

6. **Development curves from grades by year.**
   - Data: the same player's grade season by season, from true freshman to the pros, with snaps.
   - Unlocks: the sizes of the progression design (`docs/design/progression.md` and `progression-everyday.md`, all proposed, not confirmed), breakouts, the year a position matures, decline ages by position.
   - Impact: high for development. Caution: reading growth is fine; using grades to work out how PFF grades is barred (14.4).

7. **College passing under pressure, and decisions.**
   - Data: time to throw, depth of target, throwaways, scrambles, big-time throws and turnover-worthy plays, all by level.
   - Unlocks: GAPS "A pressured passer seldom throws it away" (FTN covers only the NFL), "Picks come from the wrong throws" at college, the college scrambles at a third of real (item 3's tenth lane), the quarterback off script (EG7) at college.
   - Impact: medium-high.

8. **College value tables against real.**
   - Data: PFF's college WAR by position. Only the top 32 of 2020 are public.
   - Unlocks: VM2 checked the engine's worth by job against real only at the NFL. This would check FBS too, and the step 2 placement by worth.
   - Impact: medium-high.

9. **Alignment and personnel below the NFL.**
   - Data: snaps by alignment (slot, wide, inline, box, deep, edge) and college personnel groupings.
   - Unlocks: GAPS "One table of backs for every level" (the NFL's table is used at every level, "no public count of the kind for college or high school"), "The world's NFL offenses line up with three receivers too often" (a college read beside it), lane SF2's personnel at college.
   - Impact: medium.

10. **Receivers' hands and routes.**
    - Data: drops, contested catches, yards a route run, routes by alignment and depth.
    - Unlocks: GAPS "Height pays in contested targets, not in contested catches", "Wide receivers' drops spread wider than real", tight ends' routes (SF2) at college.
    - Impact: medium.

11. **Scheme rates by college team.**
    - Data: coverage shells, blitz rate, play-action rate, motion, RPO rate, by team and season.
    - Unlocks: the game-planning lanes' calibration at college (GP1-GP7), lane SF1's play-action call rate at college, EG6's red zone at college, how far college staffs differ in style.
    - Impact: medium.

12. **The draft from college production.**
    - Data: college grades and rate stats (pass-rush productivity, yards a route run, missed tackle rate) against where each man was drafted and how he did.
    - Unlocks: AI draft boards that read production and fit (`draft-overreach.md`: AI boards ignore scheme fit), DL10's draft grades and look-backs, the college prospect card.
    - Impact: medium.

13. **Transfers across levels.**
    - Data: a transfer's grades and snaps before and after he moved, such as Group of 5 to Power 4.
    - Unlocks: GAPS "The portal tape's sizes have no real source", how much a step up in level costs, the portal's market by production in recruit negotiation.
    - Impact: medium.

14. **College special teams.**
    - Data: kick distance and hang time, returns, muffs, kick tries by distance.
    - Unlocks: GAPS "College and high school muffs have no real count", "College tries few kicks of 50+" (no real count of college tries by distance yet).
    - Impact: low-medium. cfbfastR's play text could give much of this for free.

15. **Penalties by man and level.**
    - Data: flags by player and kind, college included.
    - Unlocks: EG5's fouls at college, GAPS "Ineligible downfield short of real" (NFL done; college has no count).
    - Impact: low-medium.

16. **A staff grade on every snap, AFM's own.**
    - Data: none. The idea of grading every man on every play, built on AFM's play log and shown as your staff's read with its noise.
    - Unlocks: scouting reads and the tape (DL11's tape against the engine), the player page's game grades.
    - Impact: medium. Allowed today with no subscription: it is a design, not PFF's data or method.

17. **Coaches' effect on growth.**
    - Data: grade growth of players under real position coaches.
    - Unlocks: RW1's room read and the staff's development credit.
    - Impact: low. Too noisy to size much.

18. **NIL pricing.**
    - Data: none useful. PFF doesn't price NIL.
    - The NIL gaps (receivers' paid medians, quarterbacks' 75th percentile) read the College Sports Commission's figures and On3, not charting.
    - Impact: low.

High school: PFF doesn't chart it, so none of this reaches AFM's high schools.

## 4. Paths that work

- **A written license from PFF.** The terms say any right beyond personal use needs a written agreement signed by a PFF officer (14.3). AFM is a free, non-commercial game. A short request asking for a research license to use aggregate college charting rates as engine targets, with no PFF numbers shown in the game, costs nothing to send. The answer may be no, or a price. Only Cain can send it.
- **The Big Data Bowl's PFF slice.** The 2023 Big Data Bowl (pass rush and pass blocking) shipped PFF's scouting charting for part of an NFL season (weeks 1 to 8 of 2021, to be checked): who rushed, who blocked whom, and the hits, hurries and sacks each blocker allowed. Big Data Bowl data is licensed CC BY-NC 4.0 for non-commercial use (`docs/research/sequencing.md`, section 6, from the 2025 rules page; the 2023 page still needs checking). It is NFL only and half a season, but it is the per-blocker pressure file that `data/real-world/README.md` says no free source has. Kaggle is blocked from cloud threads: Cain would download it on his Mac into Downloads, and a thread would read the averages from there. It unlocks items 1 and 2 at the NFL, and through "read against the level", a better start at college.
- **Free sources first for everything they reach.** cfbfastR and CFBD for college run lengths, kicks, muffs, penalties and tries by distance (items 5, 14 and 15, in part). PFF's free articles for headline rates, as the press rate already is (a few figures, cited, as the project does now).
- **Cain's own eye.** With a consumer plan Cain can read PFF's college pages and say what looks off in a world, in his own words. That stays inside the terms, and it is how Cain already finds bugs in gameplay.

## 5. Questions for Cain

1. **Don't buy PFF Pro for AFM on the consumer terms.** Under them, AFM gets only what Cain reads himself. My pick: don't buy it for AFM.
2. **Ask PFF for a written non-commercial license.** Claude drafts a short request for Cain to send, naming the college rates in section 3 (items 1-5 first) and promising no PFF numbers in the game. My pick: yes.
3. **Get the 2023 Big Data Bowl's PFF slice.** Cain downloads it on his Mac, after a thread checks the 2023 rules. One fresh engine-research thread reads per-blocker pressures, pass sets and rusher wins from it as NFL targets for items 1 and 2. My pick: yes.
4. **Use cfbfastR and CFBD for the college targets they reach.** A fresh thread pulls college run lengths by contact where the play text allows, college kicks by distance, muffs and penalties. My pick: yes.

## Sources

- PFF Terms of Use, last updated 12 October 2026: https://www.pff.com/terms (read through the browser on Cain's Mac; pff.com is blocked from cloud threads).
- PFF+ and PFF Pro plans: https://www.pff.com/lp/membership and https://www.pff.com/news/introducing-the-next-generation-of-pff-products (Pro: Premium Stats Pro, CSV exports and API access; the plan's price and exact college endpoints not confirmed here).
- Big Data Bowl data terms: `docs/research/sequencing.md`, section 6.
- The stalled items: `GAPS.md`, `docs/value-vs-real.md` section 8, `docs/match-engine.md`, `data/real-world/README.md`.
