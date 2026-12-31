# Gen 2 fine-tuning, round two: picks who never play, and ageing position by position

2026-12-29/30, for Cain. Open development careers only. **Cain agreed to all five sizes on 2026-12-30 ("agreed"), and they are built** (`world/pro/mod.rs`, `HELD_PICKS`; `open_learning.rs`, `PRO_TILT`; `development.rs`, `OPEN_LATER_YEARS`; how it works in `docs/reference/how-it-works/nfl.md`, `development.md` and `open-development.md`). Round one: [gen2-fine-tuning.md](gen2-fine-tuning.md).

Cain on round one's one size for all pros: only if it "differs per position, a good safety can hold up longer than a corner, a good Wr can hold up longer than a Running back. QB's could be cool till 40". He doubted that ageing was the real cause: teams may draft for places better men already hold, or the players aren't good enough when they leave college. So both were measured first.

How it's read: four full-size worlds (seeds 421, 431, 451, 651), 12 seasons each from 1 January 2026, college and NFL games on the engine (the Draft check workflow, `growth`, `games` on `college`), then `check` on `misses`, seasons 2031 to 2037, drafts 2027 to 2033 for the first-rounders. The deciding pair is eight worlds on one build (main of 30 December with PRs 1733, 1734 and 1736) and one luck (203): the game as it is, and with every proposed size. Real: nflverse snap counts 2013-2025 (`data/real-world/filled_spots.json`, `starters_by_age.json`). Two four-world sets with the same sizes differ by about 1 to 2 snaps in 100 at one position.

## His two causes

1. **Drafting for filled places: no.** 18 of 100 first-rounders land where last season's starter is still there, real 22. Clubs draft over a good man less often than real ones.
2. **Not good enough on arrival: yes.** About 40 of 100 first-rounders rate under the league's lowest starters on draft day, most at quarterback and tackle. A man 4 to 6 points under never starts in 25 cases of 100, one 2 points over in 1. He sits, and in an Open career a man who sits hardly grows (D17), so he never arrives. Real clubs play them anyway.

## What was tried

1. **Clubs hold their own high picks for what they drafted them to be.** A club gives a man it took in the first 105 picks the standing his pick said he would have, and that trust is half gone after 1,000 snaps (or with the years). Standard careers do this for quarterbacks since PR 1709 (`world/pro/mod.rs`, `belief`); here it covers every position of an Open career. It reads the pick, the club and his snaps, never a hidden number.
   - Trust that takes 2,000 snaps to halve gave nothing more (never started 11.9 of 100, against 11.0), so 1,000 stays.
2. **Ageing by position.** Only tackle, inside line, tight end and corner held too long. How much a man still learns falls with age (`open_learning.rs`), and craft and body start to fade earlier (`development.rs`, `later_years`, years against the usual man):

   | | Learns less at 28 and older, more at 21 | Fade starts, today | Proposed |
   | --- | --- | --- | --- |
   | Tackle | 30 in 100 | +1.5 | -1.5 |
   | Guard, center | 15 in 100 | +1.5 | -1.5 |
   | Tight end | 15 in 100 | +0.5 | -0.5 |
   | Corner | 25 in 100 | -0.5 | -1.5 |

   A first, smaller set (earlier fading alone) left tackles at 21.8 of 100 snaps. Quarterback, back, receiver, safety, linebacker, edge and defensive tackle keep today's sizes: they fit already.

## The deciding pair

| In 100 | Real | Today | Proposed |
| --- | --- | --- | --- |
| First-rounders who never start in five years | 7.3 | 17.6 | 10.4 |
| ... quarterbacks | 14 | 33 | 17 |
| ... tackles | 3 | 25 | 9 |
| ... receivers | 8 | 16 | 7 |
| ... linebackers | 4 | 17 | 7 |
| ... corners | 4 | 15 | 11 |
| First-rounders' share of the snaps as rookies | 60.5 | 47.4 | 55.8 |
| ... quarterbacks | 67 | 33 | 47 |
| Snaps by men of 31 and older: tackle | 15.3 | 27.1 | 14.7 |
| ... guard and center | 13.8 | 22.3 | 14.3 |
| ... corner | 7.2 | 11.1 | 8.4 |
| ... tight end | 13.4 | 15.4 | 12.2 |
| ... quarterback (not changed) | 32.3 | 32.8 | 29.6 |
| ... quarterback, 36 and older | 11.5 | 11.5 | 10.4 |
| ... safety / receiver / back (not changed) | 11.0 / 8.6 / 4.9 | 10.8 / 8.6 / 3.5 | 11.2 / 8.4 / 3.5 |
| ... edge / defensive tackle / linebacker (not changed) | 11.9 / 12.6 / 11.3 | 11.1 / 12.6 / 11.4 | 11.7 / 12.3 / 11.6 |
| Starters aged 26 or younger | 51.9 | 44.0 | 47.4 |
| Undrafted men among the starters | 13.3 | 17.2 | 16.2 |
| Average NFL man, overall | not known | 75.0 | 74.9 |
| Points a team game, NFL | 23 | 23.7 | 23.5 |

The same sizes on the build of the day before (luck 201 and 202) gave the same picture: never started 17.1 to 11.0, tackles 26.9 to 15.4, inside line 22.4 to 13.5, tight end 16.9 to 13.7, corner 11.0 to 7.9. College and high school don't move.

- **Tight end is the weakest case**: today 15.4 and 16.9 in the two sets, proposed 12.2 and 13.7, real 13.4. The change is right on average and small.
- **Quarterbacks lose about 3 of 100 snaps past 31**: the drafted young ones play instead. The oldest, 36 and up, keep theirs.

The same worlds in the wider career tables (`check` on `young`):

| | Real | Today | Proposed |
| --- | --- | --- | --- |
| First-rounders who start in three or more of five years | 66 | 60 | 65 |
| Second round: never start in five years | 26 | 33 | 29 |
| Picks 65 to 105: never start in five years | 44 | 50 | 43 |
| How well the pick tells a rookie's snaps (1 is fully) | 0.61 | 0.47 | 0.56 |
| ... his fifth year's | 0.47 | 0.37 | 0.40 |
| Starters who start again 1 / 2 / 3 years on | 63 / 52 / 42 | 61 / 52 / 44 | 60 / 52 / 43 |
| Undrafted among starting quarterbacks | 4 | 13 | 9 |
| ... safeties | 17 | 21 | 24 (within luck) |

Late picks aren't pushed out: from pick 106 on nothing moves past luck.

## The build, measured again

The five sizes as built, on the same four worlds with one luck (203, 12 seasons, 2031 to 2037 read), beside the real NFL and the trial's own "today" and "proposed":

| | Real | Today | Proposed | Built |
| --- | --- | --- | --- | --- |
| First-rounders who never start in five years | 7.3 | 17.6 | 10.4 | 10.9 |
| ... quarterbacks | 14 | 33 | 17 | 23 (79 men) |
| ... tackles | 3 | 25 | 9 | 11 |
| First-rounders' share of the snaps as rookies | 60.5 | 47.4 | 55.8 | 57.5 |
| Snaps by men of 31 and older: tackle | 15.3 | 27.1 | 14.7 | 14.0 |
| ... guard and center | 13.8 | 22.3 | 14.3 | 15.0 |
| ... corner | 7.2 | 11.1 | 8.4 | 7.7 |
| ... tight end | 13.4 | 15.4 | 12.2 | 11.3 |
| Starters back with their club a year later | 71.6 | 64.1 | not read here | 66.1 |
| Undrafted men among the starters | 13.3 | 17.2 | 16.2 | 15.5 |
| Average NFL man, overall | not known | 75.0 | 74.9 | 74.9 |
| Points a team game, NFL | 23 | 23.7 | 23.5 | 23.3 |

The other seven positions' snaps past 31 stay within 1 to 2 of 100 of today's. Tight end is again the lowest beside real: 2 of 100 under it, about what luck gives. The worlds were played before main's #1740, #1742, #1743 and #1747 came in; #1747 changes standard careers only. Runs: 52814451470, 52814454869, 52814458601 and 52814461815, read by 52865211506.

## What is left

- **Clubs lose their own starters too fast**, at every position: 64 of 100 are back the next year, real 72 (56 before PR 1736). No size here touches it.
- **Undrafted men start too often**: 16 of 100, real 13, safety most (25, real 17). The draft grade misses good men there. Its weights may not be taught by true ratings (Cain's rule), and no trial of either round moved it.
- **Too few third-year men in round one** (PR 1734: 36 of 100, real 59). The cause seen, not tested: the best college men gain too much between their third and fifth year in an Open career. The 15 best at a position gain 4.2 points at safety (standard careers 2.1), 3.6 at linebacker (1.9), about 3 at receiver (1) and 4.4 at quarterback (3.4). The likely lever is the learning pace at 20 to 23 (`open_learning.rs`, `PACE`).
- **Defensive tackles change jobs too often**: 44 of 100 starters aged 23 to 28 start again, real 60 and 58.
- **A few more men than real play half their side's snaps**: 21.1 a club, real 19.8 (the engine's rotations, standard careers too).

## Notes for the build

- The switches are off this branch. The patch that holds them is in the project folder at `afm/gen2/finetune/round2/trial-final.patch`: `BELIEF_QB=1 BELIEF=1 TILT_OT=0.3 CRAFT_OT=-1.5 BODY_OT=-1.5 TILT_IOL=0.15 CRAFT_IOL=-1.5 BODY_IOL=-1.5 TILT_TE=0.15 CRAFT_TE=-0.5 BODY_TE=-0.5 TILT_CB=0.25 CRAFT_CB=-1.5 BODY_CB=-1.5`.
- `open_check` read the published worlds without the step the game takes after loading (`World::after_load`), so men in worlds built before 22 December lacked some frame and skill numbers. It reads them as the game does now. The deciding pair was played that way; the sets before it weren't, and they say the same.
- Runs, today: 52716186422, 52716202170, 52716217430, 52716232489. Proposed: 52716194576, 52716209648, 52716224623, 52716240010. Read by 52759745603, 52759749103, 52759752668 and 52759756621.
