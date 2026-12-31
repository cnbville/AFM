# Who lasts

2026-12-31, thread "Let build and habits decide longevity". Until now how long a man's body lasts was one roll at birth, so nobody could see a future Frank Gore coming. Now part of it is his build, his injuries and how he looks after himself. Standard and Open development careers alike. Every size here is proposed, not confirmed.

The rule for this lane: the averages stay. How much men play at each age and position was fitted to real life before (`gen2-fine-tuning-2.md`, `old-backups.md`), and this only changes who lasts.

## What real careers say

2,137 NFL men who played at 27, classes 2002 to 2017, followed to the end; 2,589 to 2020, followed for five years (nflverse; `data/real-world/nfl_longevity.json`, built by `scripts/nfl_longevity.py`). A season counts with six games or more. All at the same pay, games and draft pick:

| | Seasons after 27 |
| --- | --- |
| The usual man | 2.7 (backs 1.8, corners and linebackers 2.3, safeties 2.9, tackles 3.2, quarterbacks 5.0) |
| A spread more pay | +0.88 ± 0.06 |
| Each season lost to injury by 27 | -0.44 ± 0.10 |
| A spread heavier than his position | -0.13 ± 0.05 |
| A spread more athletic at the combine | +0.16 ± 0.13 |
| 300 more carries by 27 (backs) | +0.05 ± 0.13 |
| Weight gained since the combine, suspensions | nothing past luck |

- How good he is decides most. The game had that already.
- **Injuries** cost the same at every position, whether they came early or late.
- **Weight** costs most at safety, guard, center, edge and back, and nothing at tight end. One position's number alone is mostly luck, so each is pulled toward the league's.
- **Athletes** last no longer in the game than in real life once the tests are read beside a scout's view of how good they are (+0.20 in the game), so nothing was added.
- **Habits** can't be read from public data. Twin studies of strength say about half of how a body ages runs in the family and the rest is how a man lives. That is the anchor, and it is an anchor, not a measurement.

## What the game did

Six national classes (250,000 boys each) in each kind of career, read the same way: a year of born longevity was worth 0.2 seasons, a season lost to injury nothing (+0.05 to +0.10), weight nothing, habits nothing in a standard career.

## What was built

`lasting.rs`; how it works in `docs/reference/how-it-works/development.md`, "Who lasts". Born luck keeps six parts in ten. Build, injuries and habits share the rest, each read beside the usual man at his position.

**Tried and changed.** At first a man's habits were read beside the usual man of his level, college included, and he took what they gave him into the NFL. In Open careers only hard workers get that far, so every pro lasted 0.3 years longer than before. Read beside other pros it was still 0.2 at 27 and more later, since careless men wash out young. Now a man is read beside the pros of 26 and older at his position.

**A side effect, fixed.** A standard career's skill limits are read beside how the usual man's body changes to 30 (`limit_tables.csv`), and that table was drawn from boys who mostly never weigh what a pro does. Light men last longer now, so the table's safeties of 28 were 2 points of speed fresher than before and every real one read as slow for his age. The table's boys now stand in for the usual pro, and it is back within a tenth of a point on average.

**What the first full world showed.** Men of 32 and older fell by about a quarter in a played world (547 of the best-read men against 704 and 739 before), though the classes had held. The rule counted every "major" injury, which in the game is any of eight weeks or more. The real study counted a season a man lost, 45% of its games. In a class the two are the same. In a played world a broken bone in December is major and costs three games, so pros of 27 carried 0.61 of them against the 0.25 the rule expected, and every body gave out half a year early. Now the game counts lost seasons as the real study does. Read that way a season adds 0.087 lost seasons a man in a played world and 0.087 in today's NFL (2016 to 2024), so the injuries themselves were right. The usual man of 27 has lost 0.33 seasons in the NFL and a few in college, so the rule reads a man beside 0.4.

**Two older checks read the wrong men.** The one on how backs age follows generated boys, lighter than pro backs, so their bodies last longer now; they stand in for the usual pro too, and it holds at its old limits. The one on when quarterbacks peak read a single class with 16 of them, which swings by a year and a half; read on all 32 classes they peak at 27.3 on the old rules and the new.

## Classes after

24 national classes of 250,000 boys each, the old rules beside the new, the same boys' luck.

| | Standard, before | Standard, after | Open, before | Open, after |
| --- | --- | --- | --- | --- |
| Men of 30 and older, in 100 pro seasons | 6.2 | 6.0 | 6.0 | 6.4 |
| Men of 33 and older | 1.1 | 1.0 | 1.7 | 1.7 |
| Years the pros of 27 last beyond the usual body | +0.19 | +0.17 | +0.13 | +0.20 |
| The same at 30 | +0.48 | +0.38 | +0.37 | +0.46 |

These 24 were read with the old count of injuries and its 0.25, which in a class come to about the same. Eight of them again on the final rules: men of 30 and older are 8.85 in 100 of all pros on file, 8.87 on the old rules.

So old men play about as much as before. Who they are is different, read beside men of the same rating and position who play at 27:

| Seasons after 27 | Real | Standard | Open |
| --- | --- | --- | --- |
| The usual man | 2.7 | 1.7 | 1.9 |
| Each season lost to injury | -0.44 ± 0.10 | -0.14 ± 0.04 | -0.34 ± 0.07 |
| A spread heavier | -0.13 ± 0.05 | -0.04 ± 0.02 | -0.13 ± 0.03 |
| A year born with | can't be seen | +0.18 ± 0.01 | +0.23 ± 0.02 |
| A year his habits gave | can't be seen | +0.27 ± 0.03 | +0.34 ± 0.08 |

In Open careers an injury and weight cost what they cost real men. In standard careers they cost about a third to a half, since a year of a lasting body is worth fewer seasons there and careers end sooner in a class than in a world. The sizes are the same in both, and a played world shows the real cost in a standard career too (below).

## Worlds after

A small world (seed 907, the whole NFL, every NFL game played) for nine seasons twice from the same morning, on the old rules and the new.

| Last five seasons | Standard, old | Standard, new | Open, old | Open, new |
| --- | --- | --- | --- | --- |
| Snaps in 100 taken by men of 31 and older | 13.0 | 13.0 | 13.2 | 13.3 |
| By men of 28 to 30 | 30.5 | 30.5 | 26.1 | 25.8 |
| By men of 24 and younger | 18.1 | 18.5 | 22.0 | 22.1 |
| Men of 30 and 31 in the league, last season | 283 | 296 | 152 | 154 |
| Men of 32 and older | 234 | 237 | 150 | 148 |

Position by position the two differ by up to 3 points, as two worlds of the same rules do. Men of 27 have lost 0.40 to 0.46 seasons there, the 0.4 the rule expects.

Two full worlds for twelve seasons (seed 421, 1,170 men who played at 27 in the standard career, 1,106 in the open one), who still plays within five years, beside real careers:

| Seasons | Real | Standard | Open |
| --- | --- | --- | --- |
| The usual man | 2.35 | 2.38 | 2.35 |
| Each season lost to injury | -0.24 ± 0.07 | -0.22 ± 0.05 | -0.22 ± 0.06 |
| A spread heavier | -0.07 ± 0.03 | -0.08 ± 0.05 | -0.19 ± 0.05 |
| A spread of better habits | can't be seen | +0.15 ± 0.04 | +0.32 ± 0.05 |
| A year born with | can't be seen | +0.14 ± 0.03 | +0.18 ± 0.04 |

So in a played world, unlike in the classes, injuries cost a man what they cost real men in both kinds of career, and weight does in a standard one. In an open career a heavy man pays about twice the real price, 2 noises over, and good habits pay twice what they do in a standard one: a man's own hours also grow his skills there, which keeps him in the league on their own. Not traced further.

## What a coach sees

Nothing shows the roll. A card on the player page, "How long he'll last", says in words what his doctors, his strength coach, his record and his build say. A prospect's medical notes say the same about his build and his habits. In a talk, a man past 26 whose body holds up or gives out far off the usual says so himself.
