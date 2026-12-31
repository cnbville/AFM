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

Six national classes (250,000 boys each) in each kind of career, read the same way: a year of born longevity was worth 0.2 seasons, a major injury nothing (+0.05 to +0.10), weight nothing, habits nothing in a standard career.

## What was built

`lasting.rs`; how it works in `docs/reference/how-it-works/development.md`, "Who lasts". Born luck keeps six parts in ten. Build, injuries and habits share the rest, each read beside the usual man at his position.

**Tried and changed.** At first a man's habits were read beside the usual man of his level, college included, and he took what they gave him into the NFL. In Open careers only hard workers get that far, so every pro lasted 0.3 years longer than before. Read beside other pros it was still 0.2 at 27 and more later, since careless men wash out young. Now a man is read beside the pros of 26 and older at his position.

## Classes after

CLASSTABLE

## Worlds after

WORLDTABLE

## What a coach sees

Nothing shows the roll. A card on the player page, "How long he'll last", says in words what his doctors, his strength coach, his record and his build say. A prospect's medical notes say the same about his build and his habits. In a talk, a man past 26 whose body holds up or gives out far off the usual says so himself.
