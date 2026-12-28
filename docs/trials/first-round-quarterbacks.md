# First-round quarterbacks

2026-12-28, thread "Let first-round quarterbacks play". In standard careers first-round quarterbacks had 15 to 36 of 100 snaps in their first four years (real 55 to 72), and quarterbacks of 31 or older about 50 (real 32). Every size here is proposed, not confirmed.

How it's read: `qb_check` plays a full-size world on with NFL games on the engine, and `tools/nfl/quarterbacks.py` sets it beside the real NFL (`qb_careers.json`, `playing_time.json`).

## Before

Seed 421's own history, 2016 to 2025:

| | Real | World |
| --- | --- | --- |
| First-rounders' share of the snaps, years 1, 2, 3, 4 | 62, 72, 59, 55 | 26, 30, 42, 39 |
| Snaps by men of 31 or older | 32 | 37 |

Played on, 2031 to 2037, it got worse: 52 and 47 for the older men on seeds 421 and 431.

## Three causes

**1. A quarterback's years went wrong.** Each man against his own fourth season, in points of his rating (one point is about 0.018 expected points a dropback in the engine):

| Season | 1 | 2 | 3 | 6 | 10 | 12 |
| --- | --- | --- | --- | --- | --- | --- |
| Real | -2.3 | +0.6 | level | level | level | |
| World | -2.8 | -1.7 | -1.1 | +1.6 | +2.9 | +2.9 |

Real quarterbacks jump after one season and then stay where they are. By age they are level from 24 to 33, 3 points worse at 34 and 35, 6 at 39. The world's kept getting better to about 31 and were still as good as at 27 when they were 35. His growth took no account of what a first season teaches, and his craft began to fade three years later than everyone's. So a rookie met a man of 33 at the top of his career.

**2. Clubs started today's better man and nothing else.** A top-10 pick comes in 4.6 points behind the usual starter, the 11th to 32nd pick 7.4. One who was 4 to 8 points behind the man in front of him played 7 snaps in 100. One who was ahead of his man played 60 to 90. Real clubs play a first-rounder for what they drafted him to be. The depth chart had such a rule, but in a standard career it never reached the field: the game picked its starter on the true ratings.

**3. A club forgot its own plan.** The draft room reads its need from today's ratings too. So a club that had just taken its quarterback of the future saw the same hole a year later and took another. Played-on worlds drafted 15 to 19 quarterbacks a class (real 10.8) and 4 to 5 in round one (real 3.0), so each first-rounder was a weaker man with less of a job. Real clubs with a first-round quarterback took another in rounds 1-3 in 2 of 83 drafts the year after and 4 of 77 the next. Any club does in 16 of 100, and from the third draft so do they.

## What was built

Standard careers only. Open development careers play exactly as before.

1. **What a pro season teaches** (`development.rs`, `pro_lesson`). A quarterback's first NFL season teaches his skills 2.6 times the usual growth, each later one 0.58 of the one before.
2. **When he fades** (`QB_CRAFT_AGES`). His craft starts to go about 34, five years sooner than before, and the loss levels off 2.5 years in, as bodies do.
3. **What his club sees in him** (`pro/mod.rs`, `belief`, `trust`). The club that drafted him counts him as what it drafted him to be, as far as it still goes by that: all of it before he plays, half after a season as its starter, a third after two, a fifth less after a year on the bench. Half after 1,000 snaps is what real careers say: 600 dropbacks tell half of what a quarterback is. A top-10 pick is drafted to be a point better than the usual starter, the 20th a point worse. This view decides who starts, who is benched and who gets a look late in a lost season. A star keeps his job over any rookie; an ordinary veteran doesn't.
4. **A club keeps to its plan** (`plans_on_quarterback`). In the two drafts after it took a quarterback in round one, a club counts as having its franchise man.

There is no rule that a first-rounder starts.

## After

Seeds 421 and 431 played on from 1 January 2026 for 12 seasons, NFL games on the engine; the tables read 2031 to 2037. "Two fixes" is without the club's plan and the slower trust.

| | Real | As it was | Two fixes | All |
| --- | --- | --- | --- | --- |
| First-rounders' share of the snaps, years 1 to 4, seed 421 | 62, 72, 59, 55 | 16, 19, 25, 30 | 44, 31, 41, 36 | 41, 40, 48, 43 |
| The same, seed 431 | | 21, 22, 18, 24 | 38, 32, 34, 35 | 43, 46, 50, 36 |
| Snaps by men of 31 or older, 421 and 431 | 32 | 43, 45 | 24, 23 | 23, 26 |
| Took another in rounds 1-3 a year after a first-rounder | 2 of 83 | | 21 of 63, 33 of 68 | 2 of 53, 3 of 53 |
| The same, two years after | 4 of 77 | | 17 of 58, 22 of 65 | 3 of 46, 4 of 50 |
| Quarterbacks drafted in round one, a year | 3.0 | | 5.7, 5.8 | 4.8, 4.9 |
| Quarterbacks drafted, a class | 10.8 | 16.5, 14.8 | 14.4, 15.4 | 12.4, 12.6 |
| NFL points a team game | 22.5 | 23.3, 24.3 | 23.3, 23.7 | 23.2, 24.4 |

**Why a first-rounder is still short of real.** The jobs are there: all first-rounders together now play at least as many snaps in their first four years as real ones. But the world drafts almost five of them a year and real drafts take three, so each has less of the job. The 11th to 32nd picks come in 7 points behind the usual starter. That is the draft room putting too many quarterbacks in round one, not the club's choice of starter, and it needs its own fix.

**Older men** now play a little less than real ones, 23 and 26 in 100 against 32, and men of 25 to 30 a little more. A quarterback of 31 to 33 is as good as he was at 27, as in real life, but his club holds his age against him from 33 and a young man for what he was drafted to be.

**Tackles.** They share the first cause: they grow until 31 and hardly fade. First-rounders play close to real (36, 55, 56, 57 and 47, 52, 63, 69; real 64, 69, 67, 60), so clubs do find room for them. Men of 31 or older have 25 and 31 of 100 snaps (25 and 29 as it was, real 15). Not touched here.

The first two fixes alone were also run apart: the years by themselves took the older men from 43 and 45 to 27 and 30 and moved first-rounders to 22 to 39; the club's belief by itself moved almost nothing (older men 42, first-rounders 22 to 35).
