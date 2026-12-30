# Old backups who win jobs back

2026-12-30, thread "Stop old backups winning jobs back". In standard careers too many NFL men past 30 went from a part-time role back to a starting job. Every size here is proposed, not confirmed. Open development (Gen 2) careers play exactly as before.

How it's read: as in `old-veterans.md`. `open_check` plays a full-size world on for 12 seasons in a standard career with NFL games on the engine (Draft check workflow, `check` on `growth`), and the seasons 2030 to 2037 stand beside the real NFL of 2013 to 2025. "A job" is 60% of what a starter at the position plays. "Before" is main with the cap room fix (PR 1739, `good-starters-signed.md`). Seeds 421, 431, 451 and 651, before and after. Two worlds with the same code differ by 2 to 5 points at one position.

## The cause

**It starts in free agency.** An old backup rarely beat a teammate on merit. He was signed in camp by a club that had nobody, and won the job there. Of 100 men of 29 or older with a job, 28 had one at another club the year before (real 19) and 17 were part-timers at another club (real 8). Only 38 had simply kept theirs (real 57).

The market didn't clear in spring, for three reasons:

1. **A man asked for a price no club paid.** His ask came from a table by grade and age, whoever wanted him, and fell 1% a market day.
2. **Clubs counted his age twice.** The market's price already falls with age. The club took another point off its read of him for every year past his prime.
3. **Clubs had no cap room in March.** PR 1739 fixed this one.

So good men sat without a club until camp, their old clubs filled the hole, and in August they landed anywhere.

**The second cause is the depth chart.** In standard careers a club's own view of its men (their years, last year's starter, what the staff thinks of them) said who dressed, never who played. The game started the better rating of that day, so a point of swing put a man of 30 back in. That view reached the field only for quarterbacks and in Gen 2.

## What was built

Standard careers only.

1. **He asks what clubs would pay** (`market.rs`, `calls`, `heard`). His agent hears the best price of any club with a use, a place and room for him. He asks that and at most 10% more, by his greed (`HOPE`), and never more than his own price.
2. **He comes down faster** (`COMES_DOWN`). With no offer he drops 10% a market day toward what clubs would pay, never under it. 3% was tried: 65 of 100 starters had a deal by the draft on seed 421 against 71.
3. **His years count once** in a free agent's price (`worth_of`). Trades still count them twice.
4. **His own club hears the same market** when it talks about a new deal (`resign_talks`, `agent_read`).
5. **The depth chart decides who starts** at every position but the kicking jobs (`pro/mod.rs`, `standing`, `held_for`). Last year's starter keeps his small edge all season (1.5 points, 3 at quarterback).
6. **No head start on his successor.** Last year's quarterback has no edge over the man his club took in round one of its last two drafts (`first_round_plan`).

There is no rule on age or snaps.

## After

| Of 100 | Real | Before | After |
| --- | --- | --- | --- |
| Part-timers of 31 or older who have a job a year later | 8 | 15 | 11 |
| The same, safeties | 10 | 14 | 10 |
| The same, receivers | 6 | 11 | 9 |
| The same, tight ends | 8 | 10 | 10 |
| Part-timers of 27 to 30 who have a job a year later | 12 | 16 | 15 |
| The same, safeties | 10 | 23 | 21 |
| Men with a job who keep one, 27 to 30 | 59 | 53 | 55 |
| Men with a job who keep one, 31 or older | 48 | 39 | 39 |
| Men with a job who keep it at the same club, 31 and 32 | 38 | 19 | 26 |
| Men with a job who keep it at the same club, 33 or older | 32 | 10 | 22 |
| Jobs at 29 or older held by the club's own starter | 57 | 38 | 48 |

| Snaps in 100 by men of 31 or older | Real | Before | After |
| --- | --- | --- | --- |
| Safety | 10.7 | 12.6 | 11.7 |
| Receiver | 8.6 | 10.6 | 8.6 |
| Tight end | 13.4 | 10.8 | 10.8 |
| Edge rusher | 13.7 | 12.4 | 12.1 |
| Defensive tackle | 13.3 | 12.0 | 13.1 |
| Linebacker | 10.4 | 10.9 | 11.0 |
| Corner | 7.5 | 5.4 | 6.2 |
| Tackle | 15.3 | 17.7 | 16.8 |
| Guard and center | 13.7 | 15.1 | 14.6 |
| Back | 4.9 | 2.9 | 2.5 |
| Quarterback | 32.2 | 18.9 | 22.3 |

**Free agents with 60% of the snaps last year** (`signing_check` on seeds 421 and 431, spring 2026; the last column is 431 alone, since 421's games weren't played):

| Signed, in 100 | Real | Spring 2026 | Spring 2027 |
| --- | --- | --- | --- |
| A week in | 64 | 61 | 39 |
| Two weeks | 74 | 70 | 43 |
| The draft | 78 | 71 | 45 |
| June 1 | 83 | 73 | 45 |
| Opening day | 90 | 91 | 90 |

With PR 1739 alone, eight springs gave 27 by the draft and 75 on opening day. Everyone graded 80 or better signs in the first weeks of 2026, and 95 to 100 of 100 by the draft of 2027. Of the men graded 72 to 80, 75 to 87 have a club on opening day (62 with PR 1739 alone).

**What had to hold**

| | Real | Before | After |
| --- | --- | --- | --- |
| Points a team game | 22.5 | 24.8 (23.1 to 26.4) | 24.0 (23.3 to 24.6) |
| The usual NFL man's rating | | 75.4 | 75.3 |
| First-round quarterbacks' share of the snaps, years 1 to 4 | 63, 72, 59, 55 | 56, 61, 59, 53 | 50, 56, 51, 56 |
| Undrafted men in 100 Pro Bowlers | 6.2 | 0.7 | 1.2 |
| Undrafted men in 100 starters | 13.1 | 6.7 | 7.0 |

**Nobody lands in the wrong place.** On seed 421's clubs corners take 0.7% of the free safety's snaps (3.5% when the ratings alone decide), and the nickel's split between corners and safeties is the same.

**Gen 2.** Seed 421 played on for two seasons under the Open rules, on main's engine and on this one: all rows of every pro's career and every pro on every date are the same.

**The arms not taken**, seeds 421 and 431:

- *The prices without the depth chart.* Men of 31 or older rose to 14.7 of 100 snaps (12.7 before, real 11.2). Good old men signed early, and nothing held the jobs for younger ones.
- *The depth chart without the prices.* 12.7, as before, and even fewer of the jobs at 29 or older were held by the club's own starter (28 of 100). The men still changed clubs in camp.
- *A club bidding only what its room holds* changed nothing.

## What is left

- **Middling starters still wait after the first spring.** 45 of 100 starters on the market have a deal by the draft of 2027 (real 78), nearly all of them graded in the 70s. Their clubs have no opening, or no room. By opening day they have one.
- **First-round quarterbacks play a little less**, about 4 of 100 snaps, which is near what luck gives over four worlds, though the earlier trial worlds point the same way. Clubs now settle the job in March, and the draft still puts 4.0 quarterbacks a year in round one (real 3.2).
- **Safeties of 27 to 30** still win jobs back twice as often as real ones.
- **Undrafted stars** are too few in standard careers. The depth chart wasn't the cause.
- **Backups change clubs too often**: at 27 and 28, 38 of 100 part-timers play elsewhere a year later (real 29).
- **Trades** still count a man's years twice.
- **Gen 2** has the same free agency.
