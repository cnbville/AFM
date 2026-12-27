# The room: a hard worker lifts it, a coaster pulls it down

2026-12-27, thread "Let hard workers lift their room" (step 2 of the personality plan). Cain, 26 December: "you'll never truly change a player, gives more meaning to scouting on personality"; "how much depends on the level of the teammates. So a contender might risk it because the team around him is strong enough to pick up the slack. But a bad team already against the odds rather have hardworking players." Every size here is proposed, not confirmed. How it works: `docs/reference/how-it-works/open-development.md`, "His own hours".

## The cause

A man's own hours read his makeup, his job, his rival, his home, his mood, his contract. Nothing read the men he shares a room with, so a worker like Amon-Ra St. Brown was worth his own ratings and no more, and a star who coasts cost only himself. One new cause does it for every team (`training/room.rs`).

## What real research says

- Cashiers work faster on a shift with a fast colleague, the slow ones most, and only when he can see them: [Mas and Moretti 2009](https://www.aeaweb.org/articles?id=10.1257/aer.99.1.112). A 10% faster shift lifts a man by about 1.5%.
- Professional soccer players run more beside teammates who run more: Cohen-Zada, Dayag and Gershoni, Management Science 2024.
- Air Force cadets put in squadrons by lot got fitter or less fit with their friends, and the least fit moved them most: Carrell, Hoekstra and West 2011. So a full pull is a little stronger than a full lift here.
- St. Brown catches 202 balls after every practice, and Jameson Williams says it moves the others (ESPN).

Read from summaries, not the full papers. None of them sizes it for a position room, so the sizes are the plan's own, tried on real rooms first.

## The sizes

A best worker the whole room hears turns five hours into six. A starter who coasts, with nobody to carry it, turns five into 4.0 on a bad team, 4.4 on the usual one and 4.9 on a contender. The Gen 2 test world (July 2025, seed 823), 76,000 men:

| His own hours | NFL | FBS |
| --- | --- | --- |
| Rooms somebody lifts | 69 of 436 | 311 of 1,806 |
| Rooms somebody pulls down | 38 of 436 | 153 of 1,806 |
| Men who work over 5% more for it | 7 in 100 | 9 in 100 |
| Men who work over 5% less for it | 4 in 100 | 4 in 100 |
| On average, before it is taken off the level | +0.5% | +0.8% |

- **Jackson Ross** (work ethic 19, Leadership 15) puts 10 to 16% on the hours of the other 13 receivers in his room.
- **Chad Turner** (work ethic 3), on a team a little under the usual one, takes 7 to 16% from his. Chris Samuels, his best teammate there, goes from 9.9 hours to 8.6.
- **It doesn't make the strong stronger much:** the rooms of FBS teams one spread over their conference work 0.5% more than the usual one and those one spread under it 0.4% less, which is a quarter of a percent of what they learn.


## Full worlds: every level holds

Each world was played eleven seasons with college games on the engine, once with the room and once without it, from the same morning (Draft check, `growth`). The same code on the same world gives the same run to the last digit, so what parts two runs is the change and the luck it stirs up, never the machine. The first two pairs stand on main at 0b875bb3, the last ones on pull request 1697 as well, which makes a pro's own hours count 3.5 times as much.

What the room moved each level's average by, in points, over the pairs:

| | After 7 seasons, mean of the pairs | After 11 seasons, mean of the pairs | After 11 seasons, pair by pair (421, 431, then 421, 431, 451 with 1697) |
| --- | --- | --- | --- |
| NFL | +0.12 | +0.01 | -0.18, -0.22, +0.03, +0.30, +0.13 |
| FBS | +0.04 | +0.02 | 0.00, +0.05, +0.04, +0.02, -0.03 |
| FCS | -0.02 | -0.01 | -0.06, -0.04, +0.09, +0.07, -0.13 |
| Small colleges | -0.01 | -0.05 | -0.11, -0.05, +0.03, -0.08, -0.05 |
| High schools | -0.01 | 0.00 | -0.01, 0.00, -0.01, 0.00, +0.01 |

- **After seven seasons** (the mark set for this) every level is within 0.15 points of the run without it in four pairs. In the fifth, seed 431 with 1697, the NFL is 0.42 over and FBS 0.23 over. That is luck: the gap there jumps about from year to year (-0.06, +0.24, +0.04, +0.42) rather than growing, the four other pairs go both ways, and the same seed's NFL ends anywhere from 75.0 to 75.5 across the last four versions of the code without a room.
- **The best 1 in 100** don't move in the NFL (mean 0.0, from -0.4 to +0.5) or in high school (+0.1). At FBS they end 0.4 higher (+0.1 to +0.8), and over the last five Januaries FBS holds 4% more men as good as the best 1 in 100 at the start (325 against 297 in the very last). Great workers who find each other get a little more out of it.
- **NFL stars:** 21 against 22 and 13 against 13 on main, 76 against 84, 51 against 57 and 76 against 74 with 1697, which is what makes more of them.
- **Points:** the NFL's don't move (23.0 a team game with it, 23.2 without). FBS teams score 0.3 more, 26.0 against 25.7, on the way to the real 27.6.
- **What the room does to hours** stays as sized on the test world: a spread of 0.01 to 0.04 between men's log hours at every level, beside 0.30 to 0.57 for their own makeup (0.10 in high school).
