# Undrafted men who break out in an Open career

2026-12-26 and 27, thread "Let undrafted players become stars". Cain asked on 26 December: "how do we leave room for those UDFA's that go off once they get into the league, how are they the next step ?" He said yes the same day to the one size that needed him ("Yes, for pros only"). Every size here is proposed, not confirmed.

How it's read: `open_check` plays a full-size world from 1 January 2026 under the open rule, college and NFL games on the engine, and `tools/gen2/undrafted.py` sets every pro's career beside the real ones (the Draft check workflow: `growth` with `games` on `college`, then `check` on `undrafted`). The real side is every class of 2013 to 2021 followed for five years, from nflverse's rosters, snap counts and honors (`data/real-world/undrafted_breakouts.json`). A starter had at least half of his side's snaps over a season.

## Real, and an Open career before

In 100, the last five of ten seasons, seeds 421 and 431:

| | Real | Before |
| --- | --- | --- |
| Starters who went undrafted | 13.1 (8 to 17 by season) | 15.2 and 16.0 |
| Pro Bowlers | 6.2 | 2.5 and 1.6 |
| All-Pros, both teams | 7.7 | 2.4 and 1.9 |

So undrafted men found work in an Open career, but hardly any became a star. Real classes give 2.2 Pro Bowlers in five years each; these gave 0.2 to 0.6. Standard careers are short of them too (1.9 of 100 Pro Bowlers).

## Why

**A pro hardly moved.** What sets one pro apart from the next, his snaps, his own hours and his coaches, was worth 20 to 24% of a small year of learning. The best and the worst pros of an age parted by 0.4 points a year. Real ones part by about 2 to 2.5, read from ten years of published ratings and from how long honors last. So the order of draft day held for good: ranked by rating, a class five years on still stood in its draft order at 0.84 of 1, real 0.52.

**The depth chart never reached the field.** A club ordered its men by its own view of them, and the match engine then named its starters again by their true ratings. The club's view only said who dressed. Nobody saw it while the two agreed, but it meant nothing a club believed about a rookie could keep him on the bench. This holds in standard careers too, where it stays as it was.

## What was built

1. **Snaps and own hours count 3.5 times as much, for pros only** (`open_learning.rs`, `STAKES`, `set_apart`). The usual pro learns what he did before (`USUAL_PRO`); a man who plays and works pulls away and one who doesn't falls back. At worst a man learns nothing. Coaches keep their 20%, and which skills grow still follows what he does on the field. High school and college are untouched.
2. **An undrafted man starts behind** (`world/pro/mod.rs`, `unproven`). Thirty-two clubs passed on him, so his own holds 5 points against him until it has seen him play: 900 snaps clear it, and a season in the building a quarter of it. A drafted man starts with a part of it, from nothing in round one to 4 points in round seven.
3. **The club's view says who plays** (`standing`, `held_for`), in Open careers. Last season's starter keeps his edge all season.

Nothing reads a hidden number and no dice decide who breaks out. A man does it by winning snaps and by working.

## How big

Eight worlds of twelve seasons with parts 2 and 3 in, the last five seasons, seeds 421 and 431:

| In 100 | Real | 1 (as it was) | 2.5 | **3.5** | 4.5 |
| --- | --- | --- | --- | --- | --- |
| Pro Bowlers who went undrafted | 6.2 | 1.6 and 1.4 | 5.7 and 2.4 | **6.2 and 4.3** | 6.5 and 4.3 |
| All-Pros, both teams | 7.7 | 0.5 and 1.9 | 5.7 and 1.0 | **5.2 and 2.4** | 5.7 and 3.4 |
| Starters who went undrafted | 13.1 | 17.8 and 16.5 | 17.6 and 18.2 | **20.3 and 19.2** | 19.8 and 18.8 |

3.5 is the smallest size that brings the stars near real on both seeds, and 4.5 adds nothing. All-Pro teams are 42 men, so one man is 2.4 in 100: read them loosely.

## The same worlds on the final code

A test then found that part 1 had also moved what everybody expects of high school and college players, years before anyone can know who works and plays as a pro. That is out: it counts in a pro's own forecast only (`outlook.rs`, `ahead`). Both worlds were played again on that code (runs 52060000636 and 52060003159):

| In 100, last five seasons | Real | As it was | Final |
| --- | --- | --- | --- |
| Pro Bowlers who went undrafted | 6.2 | 1.6 and 1.4 | **4.9 and 3.3** |
| All-Pros, both teams | 7.7 | 0.5 and 1.9 | **1.9 and 3.8** |
| Starters who went undrafted | 13.1 | 17.8 and 16.5 | **18.2 and 19.9** |

Two runs of one size differ by one to two Pro Bowlers in 100. Over the four worlds at 3.5 the average is 4.7, real 6.2, before 1.5.

What else moved, on the final code:

| | Real | As it was | Final |
| --- | --- | --- | --- |
| A class's draft order five years on, correlation | 0.52 | 0.84 and 0.85 | 0.76 and 0.77 |
| Undrafted rookies who start, a class (11 to 17 in worlds without part 2) | 3.2 | 6.9 and 8.0 | 7.4 and 8.0 |
| The typical pro, January 2038 | | 75.1 and 75.4 | 74.7 and 74.8 |
| Picks who signed on two stars or fewer, drafts 2030-37 | 14 to 15 | 13.4 and 11.4 | 14.9 and 11.8 |

- The league stands as high as before, and the best clubs are no further from the worst (starters 1.0 to 2.0 points apart from season to season, 0.9 to 1.7 before).
- Late risers in the draft hold. The second seed drifts under real in later drafts, before this change and after it.
- Position changes in college didn't move.

## What was tried and dropped

About 120 versions ran first on a closed league of 32 clubs, in minutes each.

| Idea | What it did |
| --- | --- |
| Only more playing time for young men | First-rounders got it, and pulled further away |
| What a man does on the field counts more | Real plays say his role is worth 4.8 points a year at most, and it already is |
| Coaches count more with the rest | Pulled whole clubs apart, since a staff teaches everybody |
| A lucky year that makes a star | Never: no dice in an Open career |

## What is left

- **Stars are at about three quarters of real** (4.7 of 100 Pro Bowlers, real 6.2). A bigger size adds none.
- **Too many undrafted starters in years three to five** (14 to 21 a class, real 11 to 12) and twice as many rookies, with and without this change. Nearly all of it is at linebacker (24 to 33 in 100 starters, real 12), quarterback (8 to 16, real 3) and tight end (15 to 27, real 10). The two best linebackers a draft leaves rate better than the usual pick of rounds one to three, so the draft grade misses them.
- Standard careers: the depth chart still doesn't reach the field, and undrafted stars stay too few.
