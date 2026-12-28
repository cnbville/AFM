# Linebackers in the draft of an Open career

2026-12-28, thread "Draft good Gen 2 linebackers and quarterbacks". The trial of undrafted men who break out (`undrafted-breakouts.md`) left one gap: too many starting linebackers, quarterbacks and tight ends of Open careers come from outside the draft. Every size here is proposed, not confirmed. Standard careers don't read this grade and stay as they are.

How it's read: `open_check` plays a full-size world twelve seasons from 1 January 2026 with every college and NFL game on the engine, and `tools/gen2/undrafted.py` counts who starts five years after each class. `tools/gen2/draft_order.py` reads the classes themselves: how the grade orders the men who might be drafted, beside how good they are. No draft reads that second number.

## The real numbers, corrected

The list this gap was judged by counts the edge rushers of a 3-4 defense as linebackers. With them out, by snaps on the line, 13.6 in 100 starting off-ball linebackers of 2018 to 2025 were undrafted (it said 12), and 6.3 in 100 linemen (it said 8). `undrafted_breakouts.json` holds both.

## Before

Undrafted men in 100 starters:

| Position | Real | Seed 421 | Seed 431 | Seed 451 |
| --- | --- | --- | --- | --- |
| All | 13.1 | 16.7 | 14.9 | 15.1 |
| Linebacker | 13.6 | 17.3 | 17.5 | 14.0 |
| Quarterback | 3.3 | 14.7 | 10.0 | 8.3 |
| Tight end | 9.8 | 21.9 | 13.8 | 16.3 |
| Defensive line | 6.3 | 11.5 | 13.0 | 15.0 |
| Back | 9.4 | 7.3 | 14.4 | 12.0 |
| Receiver | 15.0 | 16.2 | 15.4 | 16.7 |
| Offensive line | 15.5 | 17.5 | 13.9 | 13.1 |
| Defensive back | 16.2 | 20.5 | 17.1 | 18.3 |
| Pro Bowlers | 6.2 | 5.9 | 2.9 | 2.3 |

Most of the old gap at linebacker (24 to 33) went when growth, the linebackers' own jobs and the rookies' age were fixed on 26 and 27 December. What the grade itself does wrong shows in the classes: the grade left 8 linebackers a year better than its usual late pick, more than at any other position.

## Why

**The draft grade was taught the day before growth changed.** Its weights come from trial games: classes play each other, and the final scores say what each sign of a man is worth. That was done on 25 December. Since 26 December a man learns from his own plays (`gen2-decisions.md`, D17), so what he has played says how good he has become. The grade still weighed playing time as before.

The same measurement on both engines, points of the grade for one unit of playing time, beside what the grade had:

| Position | The grade had | Measured on 25 December's engine | Measured today |
| --- | --- | --- | --- |
| Linebacker | nothing | 0.00 ± 0.16 | 1.63 ± 0.11 |
| Quarterback | 0.72 | 0.67 ± 0.16 | 1.74 ± 0.15 |
| Receiver | 1.51 | 0.66 | 2.67 ± 0.29 |
| Edge rusher | 0.82 | 0.66 | 2.05 ± 0.24 |
| Safety | 0.39 | 0.42 | 1.28 ± 0.26 |
| Tackle | 0.65 | 0.59 | 1.31 ± 0.28 |
| Back | 2.22 | 2.27 | 2.96 ± 0.25 |
| Defensive tackle | 1.03 | 0.90 | 1.22 ± 0.30 |
| Corner | 0.88 | 1.08 | 1.13 ± 0.30 |
| Tight end | 1.05 | 1.02 | 0.58 ± 0.31 |
| Guard and center | 0.70 | 0.29 | -0.23 ± 0.18 |

On the old engine the measurement finds what the grade had at nine of eleven positions, so the method is the same one.

**A linebacker's grade read no playing time at all.** On today's engine it is his strongest sign. So 14 in 100 drafted linebackers had hardly played in college (2 to 8 at the other positions). They were 65 overall where the other drafted linebackers were 73. Three-year starters went undrafted instead, and started in the NFL.

**The film grade of coverage is not the cause.** It is too low, but a linebacker's draft grade doesn't read it.

**Tight ends: nothing is missing from their grade.** Every sign was weighed again and the order didn't get better.

## What was built (`data/draft_grade/grade_table.json`)

Playing time weighs what today's trial games say, at every position: 26 new classes (seeds 863, 877 and 881, scale 0.05, drafts 2018 to 2026) and 208,000 trial games. Each position's grades are then put back on the scale they had, so the k-th best man of a class still has the grade its price was settled on. No position gets a bonus, and nothing hidden is read or taught.

The first draft of a career that starts in January or spring is read by the stat book's table (`first_grade_table.json`). It keeps its weights: that class grew up under the old rules.

## The classes

The grade scored on every filmed class of six worlds (11 drafts each, seeds 421, 431 and 451, before and after). "Lost" is how much better the best men of a class are than the men the grade puts in the draft, in points of overall. "Left" is how many men it leaves each year who are better than its usual late pick. "Hardly played" is how many of its picks in 100 had less than a third of their position's usual plays in their last season.

| Position | Lost | Left | Hardly played |
| --- | --- | --- | --- |
| Linebacker | 1.64 to 1.04 | 8.4 to 5.2 | 14.4 to 5.6 |
| Quarterback | 1.08 to 1.03 | 1.9 to 1.9 | 5.6 to 3.5 |
| Back | 1.14 to 0.93 | 4.7 to 4.1 | 5.0 to 4.2 |
| Receiver | 1.11 to 1.02 | 6.6 to 6.0 | 5.1 to 4.2 |
| Tight end | 1.26 to 1.41 | 2.9 to 3.7 | 7.5 to 11.1 |
| Tackle | 1.00 to 1.00 | 2.7 to 3.2 | 4.6 to 4.1 |
| Guard and center | 0.92 to 0.96 | 4.1 to 3.9 | 3.8 to 4.0 |
| Edge rusher | 0.63 to 0.60 | 2.6 to 2.1 | 2.2 to 2.2 |
| Defensive tackle | 0.91 to 0.83 | 3.5 to 3.5 | 4.1 to 3.3 |
| Corner | 0.75 to 0.69 | 3.0 to 3.3 | 3.6 to 3.3 |
| Safety | 0.99 to 0.94 | 3.7 to 3.6 | 3.5 to 3.0 |

The two sets hold different men, so small steps are luck. On the same men (the classes from before, graded with both sets of weights) linebackers lose 0.71 ± 0.08 less, backs 0.11 ± 0.03, receivers and corners 0.08 ± 0.02, tackles 0.06 ± 0.03. Guards and centers lose 0.06 ± 0.02 more, tight ends 0.04 ± 0.04 more. The weights still follow the final scores there: teaching the grade with the hidden rating is what it must never do.

## After

Undrafted men in 100 starters and Pro Bowlers, the three seeds together (before to after), and each:

| | Real | Before | After | 421 | 431 | 451 |
| --- | --- | --- | --- | --- | --- | --- |
| All starters | 13.1 | 15.6 | 14.8 | 16.7 to 15.0 | 14.9 to 14.5 | 15.1 to 14.8 |
| Linebacker | 13.6 | 16.3 | 14.4 | 17.3 to 15.0 | 17.5 to 17.6 | 14.0 to 10.5 |
| Quarterback | 3.3 | 11.0 | 11.9 | 14.7 to 14.4 | 10.0 to 16.4 | 8.3 to 4.9 |
| Tight end | 9.8 | 17.3 | 18.6 | 21.9 to 22.0 | 13.8 to 16.5 | 16.3 to 17.3 |
| Defensive line | 6.3 | 13.2 | 11.4 | 11.5 to 9.4 | 13.0 to 10.9 | 15.0 to 13.9 |
| Pro Bowlers | 6.2 | 3.7 | 3.3 | 5.9 to 5.3 | 2.9 to 3.0 | 2.3 to 1.7 |

- **Linebackers are at real**, within what three worlds can tell.
- **Quarterbacks and tight ends didn't move.** A league has 32 quarterbacks who start for years, so one man moves a world by 2 to 4.
- **Undrafted Pro Bowlers** were too few and stay too few. The step from 3.7 to 3.3 is about one man every three seasons, less than two worlds differ.
- Each position gets as many picks a round as before (`grade_check picks`, 20 drafts of the seed 661 class that played its season on film), so the prices stay as they were settled.
- Dealing every hidden number in the world out again moves no grade, no board and no pick (`grade_check hidden`, three drafts).

## What was tried and dropped

- **All weights learned again, not only playing time.** Better at linebacker, worse at guard, corner and edge rusher. 26 classes are enough for one weight a position, not for 20.
- **Playing time in guards' and centers' grade below zero**, as measured. Within its noise of nothing, so it weighs nothing.

## What is left

- (Fixed the same day: [draft-red-flags.md](draft-red-flags.md).) **A suspension costs far too many picks, at every position** (`grade/board.rs`, `FLAG`, over `red_flag_discount` in `career.rs`). A suspended season takes 2.6 points off a grade and a dismissal 5.2, and they add up. The best fifth of a position goes around pick 28, with a red flag around pick 92; from the middle of the position on, a man with one usually goes undrafted. The best quarterback of one class, 84 overall, went undrafted that way. Real clubs took suspended men about 25 picks later and charged ones about 15 (Weir and Wu, Journal of Sports Economics, 1,200 players drafted 2005 to 2009). One in ten of the best graded men carries a flag, and they are a third of those who go undrafted. This is the second cause behind undrafted starters, quarterbacks first. Read from the boards (how far a man's number sits under his grade), not from the save. Making it right will also send some of today's undrafted Pro Bowlers into the draft.
- **Quarterbacks.** Two thirds of the undrafted quarterbacks' starting seasons (seeds 421 and 431) belong to men among the twelve best graded of their class. A third of those carried a flag. The rest sat between sixth and twelfth, where a point of grade parts a fourth-rounder from nobody's pick.
- **Tight ends.** Nothing is missing from their grade, and playing time isn't it. The undrafted who start were graded just past the last pick. Not explained yet.
- **Defensive linemen**: 11.4 undrafted in 100 starters, real 6.3. It showed only with the corrected count.
- The weights were learned on main e514097. Receivers' pace (PR 1706) and effort without the ball (PR 1707) came after.
