# Clubs that drafted over a good quarterback

2026-12-29, thread "Stop drafting over good quarterbacks". Standard careers. Every size here is proposed, not confirmed.

A club whose passer had been in the league's better half and was under 35 still took a quarterback in round one in 25 of 219 drafts. Real clubs did in 1 of 225 (`data/real-world/qb_careers.json`).

How it's read: seeds 421, 431 and 451, played on from January 2026 with NFL games on the engine. Each draft morning every club's quarterback room was written down and the same draft made eight times over. The last check is `qb_check` over twelve drafts a world.

## Three causes

**1. Most of those passers had already gone.** In 20 of the 28 cases traced, the good passer had left his club before the draft. Clubs lost one good passer in three each spring. Real clubs lose about one in twelve (a count from memory of 2007-2026, not from a file). Four things in the market did it, at every position:

- A club weighing its own man never asked who would play without him. It read its need with him still on the chart, so the only good man it had looked like no need at all.
- AI clubs couldn't write a low first year, as real deals and your own talks do. There was "no room" for a deal that real clubs fit every spring.
- A release was weighed against the man's cap hit. His dead money is spent either way, so it should be weighed against what the release saves.
- A GM who doesn't like restructures let a star go rather than borrow. One club cut a 91-rated quarterback for 0.7% of the cap.

**2. A top-eight pick made a happy club a buyer.** Any club without a "franchise quarterback" paid the full quarterback price near the top, whatever its need. Franchise men stopped at 30, though a quarterback's age is a need only from 35. A club with a 92.9-rated 32 year old took one in all eight replays.

**3. Clubs read their passer by his rating alone.** A 79 who had just led the league in expected points left his club reading a hole.

## What was built

1. A club's price for its own man goes up toward his market rate by the share of a starting job only he fills (`market::hole_without`).
2. An AI club writes a low first year for its own starter when the usual deal doesn't fit (`Offer::low`).
3. It makes room for a man it can't replace, as it does for a tag, and borrows past its GM's habit before it lets go of anyone worth his deal (`make_room`).
4. Releases are weighed by what they save.
5. A franchise quarterback is one until 35, and the top-eight price goes by the club's need.
6. The draft's need at quarterback reads his play over three seasons with his rating (`pro/passers.rs`).

There is no cap on quarterbacks and no rule about this case. The first four work at every position, for AI clubs and your staff alike. Open development careers draft on their own board, so only the first four reach them.

## Result

Three worlds, twelve drafts each, 2026 to 2037. "Before" is main at 6f1377d on the same seeds.

| | Real | Before | After |
| --- | --- | --- | --- |
| Clubs with a top-16 passer under 35 that took one in round one | 1 of 225 | 19 of 220 | 10 of 205 |
| Clubs with a passer ranked 17 to 24 | 16 of 126 | 19 of 110 | 19 of 113 |
| Clubs with a passer ranked 25 or lower | 30 of 106 | 18 of 104 | 29 of 103 |
| Quarterbacks in round one a year | 3.0 | 3.7 | 3.8 |
| Rounds 2-3 and 4-7 | 2.3 and 7.0 | 2.9 and 6.2 | 3.0 and 6.0 |
| First-rounders' share of the snaps, years 1 to 4 | 62, 72, 59, 55 | 56, 59, 63, 63 | 53, 60, 65, 59 |
| NFL points a team game, all seasons | 22.5 | 24.5 | 24.7 |

**Drafts over a good passer are halved, not gone.** The clubs that need a quarterback now take one as often as real ones do.

**Round one didn't fall.** The quarterbacks that clubs with a good passer no longer take go to clubs without one. So this was not the cause of the gap between 3.8 and 3.0, as the last report guessed.

**On the same draft mornings** (18 mornings, eight replays each, passers under 35 in the top 16 who were still at the club, 203 rooms), how often the club took one in round one:

| Only the market fixed | Franchise man to 34 and the top-eight price by need | And his play read too |
| --- | --- | --- |
| 11.6 | 9.6 | 3.8 |

**Good passers stay.** On draft day the club still had its top-eight passer under 35 in 87% of cases (69% before), and its 9th to 16th in 77% (67%), on seeds 421 and 431. Good starters at every position re-sign more often: tackles, corners, guards and safeties went from 27% to 38% of expiring deals to 47% to 68%. A year's re-signings rose from 106 to 134 and tags fell from 15 to 4. Clubs start the next year with less room: 10% of the cap on average (17% before).

**NFL scoring is level.** The three worlds moved by +1.0, -0.3 and -0.3 a team game, which is one world's chance.

**Open development careers** don't change: 3.3 quarterbacks a year in round one over 16 drafts (2.6 and 4.0 on seeds 431 and 421), 3.3 over 24 drafts before.

**Tried and left out:** low first years for every club and not only a man's own (no better, deeper debts); the coaches' calls on an ageing curve of each position; reading the passer by the league's read of him (still mostly his rating); dropping the coaches' call where his play clears the line. None moved the number past chance.

## What's left

- About a third to a half of good starters with expiring deals are still unsigned on draft day, though nearly all sign by kickoff. Other clubs can't write a low first year for them; letting every club do so made deeper debts and moved nothing.
- Round one still has 3.8 quarterbacks a year (real 3.0). By the passer a club had, clubs now draft like real ones. The extra ones go to clubs whose main passer of the season before is no longer on file: 17 of the 79 taken from 2031 to 2037. Not traced.
- A top passer of 35 or older signs for one year, and a one-year deal can't be spread, so he leaves too often.
- A rebuilding club pays a passer of 28 or older a fifth less and can lose a star that way.
- A man in the last year of his deal can still be traded by a club that has nobody behind him.
