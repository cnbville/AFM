# What college trouble costs in the draft

2026-12-28, thread "Make college suspensions cost realistic picks". A suspended or dismissed college player fell much too far in the draft, in both kinds of career. Every size here is proposed, not confirmed.

## The cause

4 points for a suspension and 8 for a dismissal were a guess, made when "suspended" meant a whole season out, and never set beside a real draft. Since 2026-12-23 coaches rule game by game, so a man who sat one game over a DUI got the same mark and paid the same price. It read neither what he did, how long he sat nor how long ago it was, and every mark added up in full. Three copies of the sum stood in the code, one a board.

## Before

One full-size world (seed 651) played on to its 2026 draft morning, once as each kind of career. Men with a clean record were given one kind of trouble and the draft was made again (`flag_check cost`, 6 drafts a row). How far they fell from where they went clean:

| Trouble | Standard: about pick 41 | about pick 104 | Open: about pick 29 | about pick 100 |
| --- | --- | --- | --- | --- |
| An arrest, no games | stays | stays | stays | stays |
| Any suspension, 1 to 12 games | 81 | 198 | 64 | 192 |
| Two suspensions, or sent off | 168 | 277 | 138 | 272 |

Of men worth about pick 100, 39 more in 100 went undrafted over one game in a standard career and 24 in an Open one; over a dismissal 71 and 76. A suspension three seasons back cost as much as last fall's.

## What real drafts did

- Weir and Wu (1,273 men drafted 2005 to 2009): a suspended man went about 25 picks later, a charged one about 15. Arrests without a charge moved nobody they could measure.
- Our own read of 2,502 men, drafts of 2005 to 2025, 134 of them with trouble (`data/real-world/red_flags.json`; one line each on their Wikipedia page, coded by hand): games sat 0.1 to 0.2 logs of the pick later, sent off 0.5 to 0.7 (1.7 to 2 times his pick). What it was, a second matter and how long ago it was didn't measure apart; those sizes are judgment. Pages say more about famous men, so every number reads low.
- Set beside those men, the old sizes charged 3 to 7 times too much (0.15 to 0.35 where 1 is right) and the new ones about right (0.43 to 1.20).
- A log of the pick is the same share for every man: a good player loses fewer places than a late-round one.

## After

The same mornings and the same men:

| Trouble | Standard: about pick 45 | about pick 107 | Open: about pick 31 | about pick 110 |
| --- | --- | --- | --- | --- |
| An arrest, no games | 43 | 125 | 42 | 125 |
| Team rules, 1 game | 43 | 130 | 46 | 130 |
| A DUI, 1 game | 47 | 135 | 50 | 135 |
| The same, three seasons ago | 43 | 127 | 44 | 129 |
| A fight, 2 games | 47 | 141 | 53 | 141 |
| A failed test, 4 games | 48 | 142 | 59 | 148 |
| NCAA benefits, 4 games | 41 | 124 | 39 | 122 |
| A DUI, then a fight | 48 | 143 | 64 | 150 |
| Sent off for theft | 62 | 180 | 91 | 193 |

Clean men go a little later than before, since the flagged men above them are back in their places. Averaged over the whole board a one-game DUI is worth 0.12 logs of the pick in a standard career and 0.24 in an Open one (real 0.18, give or take 0.23), a dismissal 0.32 and 0.58 (real 0.52, give or take 0.21).

Of men worth about pick 100 to 110, 11 more in 100 go undrafted over the DUI in a standard career and none in an Open one (39 and 24 before); over a dismissal 22 and 7 (71 and 76).

No hidden number is read: dealing every one of them out again moved no grade, no board and no pick (`grade_check hidden`).

## How many men have trouble

Not part of the cause. After three and a half seasons of today's night-by-night trouble (seed 661, `flag_check count`), 4 of the public's first 100 prospects had sat games or been sent off for trouble and 2.7 in 100 of the first 257. Among real men on file it is 4.0 in 100 first-rounders, 2.5 in 100 picks 33 to 100 and 2.3 in 100 later picks, and those are floors.

## Eleven seasons, before and after

Two full-size worlds (seeds 421 and 431) played on for eleven seasons with college games on the engine, as a standard and as an Open career, on the code before and after the fix (the Draft check workflow, `check` on `growth`). The first table reads every man who left college in 2026 or later and made a club, both seeds together, by his college record:

| | Standard, before | after | Open, before | after |
| --- | --- | --- | --- | --- |
| Drafted, in 100: clean | 39 | 39 | 39 | 39 |
| suspended | 39 | 44 | 31 | 42 |
| sent off | 28 | 40 | 34 | 41 |
| Seasons as a starter by undrafted men, in 100: clean | 11.8 | 11.7 | 19.9 | 19.5 |
| suspended | 17.5 | 15.9 | 29.4 | 22.9 |
| sent off | 45.8 | 27.2 | 47.9 | 41.2 |

- Men with trouble who make a club are now drafted about as often as clean ones. More of them make one, too: 526 against 372 in standard careers and 341 against 243 in Open ones, since clubs draft them and keep their picks.
- Sent-off men still start more often than their draft place says. That is as it should be: clubs pass on them for what they did, not for how they play. The groups are small (47 to 177 men), so the last rows are rough.
- **Undrafted starters, everybody** (`tools/gen2/undrafted.py`, the classes of 2026 to 2032): standard 8.2 in 100 before and after, Open 14.7 to 14.3 (real 13.1). Trouble was a small part of it, since only about 4 pros in 100 have any.
- **Undrafted Pro Bowlers:** standard 1.5 to 0.7 in 100, Open 3.1 to 3.3 (real 6.2). These are 0.3 to 2.6 men a season and swing by luck. The fix drafts some good men who used to slip through, so it can't bring this number up.
