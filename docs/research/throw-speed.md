# Real throw speed by age and level, and a velocity-to-rating map

Research only (2026-12-21, thread "Find real throw speed by age and level"). Nothing in the engine was changed or tuned. Everything marked "proposed, not confirmed" is Claude's reading for Cain.

**The question.** The game's QB Arm Strength runs about 54 for elite high school seniors, 76 at the draft and 79 at peak. Is that a wider gap than real throw speed?

## Answer in one line

No. The real gap from an elite high school senior to an NFL passer is about 11 mph (about 25%), and a 25-point rating gap fits that at about 2.3 rating points a mile an hour. The curve does not look too wide. The evidence is thin, though (see "How solid is this"), and there is no real football data for ages 14 to 16 at all.

## What was found

Hosts that would hold the primary tables (ourlads.com, nfl.com, oldschoolqb.com, PubMed Central, topvelocity.org) are not on the session's allow list, so every figure below comes from search summaries, not from the pages. Each one needs a look at its page before anyone builds on it.

| Level and what was measured | Real mph | Source | Label |
|---|---|---|---|
| Elite high school, average release velocity | 43.4 | [OldSchoolQB's evaluation page](https://oldschoolqb.com/our-qb-evaluation-process/): "Elite HS 43.4, College 48.5, NFL 54.3" (a training site; no method or sample given) | [published], weak |
| College, average release velocity | 48.5 | same page | [published], weak |
| NFL, average release velocity | 54.3 | same page | [published], weak |
| High school camp throws with a sensor ball | 40.8 and 44 (one boy, two sets) | An NCSA profile of a 2023 Wilson QBX camp quarterback, via search | [published], one boy |
| NFL passers over a game, against their best throws | 45 to 50 over a game, 54 to 58 at best | [Wilson's QBX camp materials](https://www.wilson.com/en-us/blog/football/events/2023-qbx-camp-results-wrap), via search | [published], weak |
| NFL combine, radar gun behind the receiver, one throw to each side | 2022 and 2023 classes mostly 53 to 58; 17 of the 2008 to 2023 passers at 59 or more; record 62 (Josh Allen, 2018); 60 for Logan Thomas (2014) and Bryan Bennett (2015) | [Ourlads' combine table, 2008 to 2023](https://www.ourlads.com/story/default/Quarterback-Ball-Velocity-at-NFL-Combine-2008-2020/10243/dh/) and [NFL.com](https://www.nfl.com/news/se-louisiana-s-bryan-bennett-hit-60-mph-with-combine-throw-0ap3000000488449), via search | [published] |
| High school and college passers in a motion lab | about 22 m/s (49 mph) at best; one older study 18.2 m/s (41 mph) | Fleisig, Escamilla and Andrews 1996 and Rash and Shapiro, as quoted in a [University of Kentucky thesis](https://uknowledge.uky.edu/cgi/viewcontent.cgi?article=1033&context=khp_etds), secondhand | [published], secondhand |

Things that look like contradictions and are not:

- **Pro day and Sport Science readings of 69 to 75 mph** (Zach Wilson at 69, Dillon Gabriel at 74.9, Allen at 74.3 in a Sport Science test) use other guns, other balls and other points of release. They are not the combine's number and are left out.
- **Next Gen Stats "speed"** for a passer is how fast his body moves at release, not the ball. It tells nothing here.
- **Combine passers are the best college passers.** College average (48.5) and combine (about 55) differ for that reason, and the combine's one best throw sits above an in-game average (Wilson's 45 to 50).

**No football source gives throw speed or distance by age 14 to 18.** The searches found only baseball pitchers. For what it is worth: a 420-pitcher study found about 1.5 mph a year, and a small study of 25 big-league pitchers put 80% of peak speed at about 13.5 years and 90% at 15.4, with the peak at 18 to 20. That is a different motion and a different ball, so it is the shape of a curve and nothing more. No throw-distance data (yards by age or level) turned up either.

## What the game does now

- The engine's ball speed is 16.5 + 0.13 × Arm Strength yards a second (`docs/reference/how-it-works/match-engine.md`, the passer's window; `game/scrimmage.rs`, `window`). One yard a second is 2.045 mph.
- At the numbers Cain quoted: Arm 54 is 48.1 mph, 76 is 53.9 and 79 is 54.7.
- At each level's typical starter (the doc's test league: 38.7 in high school, 62.3 in FBS, 86.8 in the NFL; the older figure for a typical NFL passer was 80): 44.0, 50.3 and 56.9 mph (54.9 at 80).
- Arm Strength also sets reach: the longest throw is half a yard a point (about 65 yards for a typical NFL starter, 60 college, 52 high school) and a spot past 25 + 0.45 × Arm is never open.
- The yearly growth profile (`attributes.rs`, `ATTRIBUTE_PROFILES`) has Arm Strength done growing early, with a technical window of 14 to 22. The game's own "76 at the draft, 79 at peak" is that shape.

## Does the curve look too wide?

Three readings, each against the real table above.

1. **The shape is right.** Real: elite senior 43.4, draft class about 55, NFL average 54.3. That is 11 to 12 mph of growth by the draft and about nothing after. The game has +22 points to the draft and +3 after. Same shape.
2. **The size is right at the game's own anchors.** On the map below, 54 to 79 is 43.4 to 54.3 mph, which is exactly the real elite-senior-to-NFL step. Nothing needs to shrink.
3. **The engine's ball speed is flatter than the ratings.** At 0.13 yards a second a point, 25 rating points are only 6.6 mph of flight. So the same 54 to 79 step changes the ball by 6.6 mph, where the real step is 11 mph. The NFL end is right (54.7 against 54.3) and the high school end is about 5 mph too fast (48.1 against 43.4). This is the one place the numbers do not agree. It is not a problem with the rating curve. It is the engine's speed-per-point, and it may be on purpose, since range and the window carry the rest of the arm. Not tuned here; see "What the data would change".

## Proposed map: velocity to rating (proposed, not confirmed)

A straight line through the two real anchors that match the game's own ends: rating = 54 + 2.3 × (mph − 43.4). It is for a **combine-style best throw**, not a game average.

| mph | 30 | 35 | 40 | 43.4 | 45 | 48.5 | 50 | 54.3 | 56 | 58 | 60 | 62 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| rating | 23 | 35 | 46 | 54 | 58 | 66 | 69 | 79 | 83 | 88 | 92 | 97 |

- 62 mph (the combine record) is 97, so a 99 is a once-a-generation arm and the cap is not crowded.
- The combine's usual range, 50 to 62 mph, is 69 to 97. The typical NFL starter on this map is about 80 (54.7 mph), not 86.8 (57.7 mph, about 3 mph above the real average), so the older 80 is the one that fits.
- The FBS typical starter (62.3) is 47.1 mph; real college 48.5. Close.
- High school typical starter (38.7) is 36.8 mph. No real average for all starters exists. Elite is 43.4, so a typical varsity starter at 37 looks plausible but is not measured.

### Proposed age shape (proposed, not confirmed, low confidence below 17)

Anchored on three real points (elite senior 43.4 at 17 to 18, draft class about 55 at 21 to 22, peak about 55 to 56 at 25 to 27). Ages 14 to 16 borrow the baseball pitchers' shape (about 80% of peak speed at 13.5, 90% at 15.4) applied to the elite senior's level, because nothing else exists.

| Age | 14 | 15 | 16 | 17 | 18 | 20 | 22 | 25 to 27 |
|---|---|---|---|---|---|---|---|---|
| elite boy, mph | about 35 | about 38 | about 41 | 43.4 | about 46 | about 51 | about 55 | 55 to 56 |
| rating by the map | about 35 | about 42 | about 49 | 54 | about 60 | about 71 | about 80 | 80 to 83 |

The game's "76 at the draft" is 0.5 mph under the map's 80 at 22. Inside the noise.

## How solid is this

- **Strong:** the combine range (50 to 62, record 62) is a published radar record, and the top-end checks out.
- **Weak:** the 43.4, 48.5 and 54.3 triple comes from one commercial page with no method. It agrees with the combine and the one camp boy, which is why it is usable, not because it is proven.
- **Missing:** football throw speed or distance by age 14 to 16; anything on how a rating relates to yards; a college sample larger than "the combine".
- **A different gun and ball will move everything.** The 22 m/s lab figure is lower than the combine's and the Pro Day figures are far higher. A map built on one gun is a map for that gun.

## What the data would change

Not built, not asked for. For Cain's later call:

1. If the 43.4 turns out to be too low for elite seniors (camp data with a real gun would say), the high school end of the map moves up and the 54 rating becomes a 58 or 60 on it. The curve gets narrower, not wider.
2. If the engine's ball speed is meant to track real mph, 0.13 yards a second a point would be about 0.21 on this map (0.435 mph a point is 0.21 yards a second), which also moves every passing window. That is an engine retune with its own measuring pass (`fit_check`, `match_check`) and is Cain's call. Built 2026-12-21 at the map's slope (`ball_speed`; results in `docs/match-engine.md`, "Ball speed by Arm Strength, on the real map"). The map's high school end is slower than the engine's own range: 36.8 mph carries 30 yards at 45 degrees with no air, where a typical high school starter may throw 42 yards from him and 52 at most. So a ball is never slower than the speed that reaches its spot (`docs/match-engine.md`, "High school passing depth"). A real ball tracking or radar read of high school game throws by length would settle it.
3. A real distance table (yards by age and level) would settle the other half of Arm Strength, the longest throw, which the engine sets at half a yard a point. Nothing was found.

## Sources

- [OldSchoolQB, evaluation process](https://oldschoolqb.com/our-qb-evaluation-process/): 43.4, 48.5 and 54.3 mph.
- [Ourlads, QB ball velocity at the NFL combine 2008 to 2023](https://www.ourlads.com/story/default/Quarterback-Ball-Velocity-at-NFL-Combine-2008-2020/10243/dh/) and [NFL.com's combine velocity reports](https://www.nfl.com/news/lynch-goff-create-most-velocity-on-combine-throws-0ap3000000640929): radar readings, 17 passers at 59 or more, Allen's 62.
- [Wilson QBX 2023 camp wrap-up](https://www.wilson.com/en-us/blog/football/events/2023-qbx-camp-results-wrap): sensor-ball camps, NFL 54 to 58 at best and 45 to 50 across a game.
- [Fleisig, Escamilla, Andrews 1996, baseball pitching against football passing](https://www.semanticscholar.org/paper/Kinematic-and-Kinetic-Comparison-between-Baseball-Fleisig-Escamilla/ef8aad71ba066628c4068a6aa83791d59d470977), and a [University of Kentucky thesis on collegiate passers](https://uknowledge.uky.edu/cgi/viewcontent.cgi?article=1033&context=khp_etds): 22 m/s and 18.2 m/s.
- [Predictors of throwing velocity in youth pitchers](https://www.sportssurgerychicago.com/2016/07/28/predictors-throwing-velocity-youth-adolescent-pitchers-2/) and [Eisenmann's 25-pitcher note](https://joeeisenmann.substack.com/p/chasing-velo-a-preliminary-analysis): the baseball age shape (weak, a different throw).
- Game side: `docs/reference/how-it-works/match-engine.md` (ball speed 16.5 + 0.13 × Arm, longest throw, level typicals), `crates/afm-engine/src/attributes.rs` (`ATTRIBUTE_PROFILES`, armStrength row).

To get at the primary tables, ask Cain to allow ourlads.com, www.nfl.com and oldschoolqb.com on the environment.
