# Why position switches dried up, and why edge rushers became receivers

2026-12-30, for Cain ("yes" to college coaches moving players more easily, 2026-12-29). Open development careers first; standard careers since 2026-12-31 ([below](#standard-careers)). **Every size is proposed, not confirmed.** How it works: [open-development.md](../reference/how-it-works/open-development.md) and [ratings.md](../reference/how-it-works/ratings.md), "Moving later".

## Root causes

1. **A staff never asked who was ahead of a player.** It moved a man only when he fit another spot better. Once it had looked at a class, nothing changed, so nothing gave it a reason to look again. Real staffs move the men who don't play.
2. **A staff read an edge rusher's Speed as a receiver's.** Speed, Acceleration and Agility are rated for a man's size. An edge rusher of 236 lb with a Speed of 77 runs like a receiver of 186 lb with 64. The staff compared 77 with the receivers' 74 and saw a fast receiver. On the day he moved he also lost about 20 lb at once and kept his Speed, so he really became one.
3. **The first falls looked too busy because of the test tool.** Published worlds from before 22 December lack each man's grown height. The game repairs that when it opens a world; the tools didn't, so every man looked misplaced and the first fall moved 15 in 100 instead of 10. Careers in the game were never touched. All tools now open a world as the game does (`save::open_world`).

## Real switches

ESPN rosters of FBS and FCS, falls 2021 to 2026, 3,672 switches by men who stayed at their school (`data/real-world/position_moves.json`):

- FBS 4.8 to 6.8 of 100 returning men a year, FCS 4.1 to 6.7.
- By place in line in FBS: starters 4.0, second string 6.3, third 7.8, below it 12.1.
- 14.9 of 100 switches are undone the next fall.
- 1 switch in 1,200 takes a defensive lineman to receiver.

## The fix

- A spot where a man would start is worth 0.2 of a full fit more to his college staff than one where he would never play. With twice as many better men there as start, it is worth half. A better man who leaves first only counts for the years he is here (`athlete.rs`, `Line`, `IN_LINE`).
- A college staff reads his legs at the weight he would play there after a year, against the usual man there (`legs_there`).
- He keeps his pounds the day he moves. His new program changes his weight a third of the way a year (`set_position`).

## How it was sized

The same August was played again and again on worlds that had settled (seed 451 in 2031 and 2034), each time with one thing changed. Switches in 100 returning men:

| Worth of a starting place | All | FBS | Starters | Second string | Third | Below |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | 3.7 | | | | | |
| 0.05 | 3.9 | | | | | |
| 0.10 | 4.4 | | | | | |
| **0.20** | **5.7** | 6.5 | 3.2 | 5.2 | 5.3 | 7.5 |
| Real | 4.6 to 6.3 | 4.8 to 6.8 | 4.0 | 6.3 | 7.8 | 12.1 |

Then whole careers of 11 seasons, read from one 1 September to the next, seasons six to ten:

| Worth of a starting place | FBS | FCS | Smaller colleges |
| --- | --- | --- | --- |
| 0.15 (seed 431) | 4.2 | 3.6 | 3.7 |
| **0.20** (seeds 421 and 431) | 4.9 and 5.4 | 4.3 and 4.1 | 4.1 and 4.1 |
| Real | 4.8 to 6.8 | 4.1 to 6.7 | not known |

Moves from the defensive line to receiver, on the same Augusts: 8.5 to 10.2 of 100 before, 2.3 with his legs read at his size, 1.8 with the depth chart as well.

Tried and left out:

- **No bar at all** (a man moves for any gain): 4.0 in 100. The bar isn't the cause.
- **New misreads each fall, or a new head coach's own eye**: no change.
- **Extra pounds counted against a man on top of his legs**: it stops the last receivers, but it also moves heavy starters off their own spots (19 starters in 100 against 11) and linebackers no longer become safeties.
- **His legs read at his size in high school too**: seniors at running back fell from 9.6 to 7.4 of 100, so high school coaches read as before.

## Result

Six full worlds of 11 seasons from 1 January 2026 with every college and NFL game played, all on new luck (403): seeds 421 and 651 before the fix, 421, 431, 451 and 651 after it. Read from one 1 September to the next, in 100 returning men.

| | Before | Now (four worlds) | Real |
| --- | --- | --- | --- |
| FBS, falls 2027-31 | 4.1 | 6.3 to 6.6 | 4.8 to 6.8 |
| FBS, falls 2032-36 | 3.4 | 5.2 to 5.3 | 4.8 to 6.8 |
| FCS, falls 2027-31 | 3.6 | 5.8 to 6.0 | 4.1 to 6.7 |
| FCS, falls 2032-36 | 2.7 | 4.5 to 4.9 | 4.1 to 6.7 |
| Smaller colleges, falls 2032-36 | 2.9 | 4.8 to 4.9 | |
| Switches undone the next fall, in 100 | 2.1 and 2.4 | 5.8 to 6.1 | 14.9 |
| Edge rusher to receiver, in 100 moves between spots | 4.1 and 3.7 | 0.9 to 1.0 | about 0.1 |
| Moves into running back, in 100 switches | 12 | 7 | 7 |
| Defensive back to linebacker | 8 | 16 | 10 |
| Linebacker to the defensive line | 9 | 12 | 13 |
| Receiver to tight end | about 3 | 8 | 3 |
| Average FBS player | 54.8 | 54.6 to 54.7 | |
| Average NFL player | 74.6 and 75.3 | 74.8 to 75.1 | |

- The level of the game stayed where it was at every college level and in the NFL, and so did points a game.
- FBS rosters hold 7.5 backs of 100 (7.9 before, real 6.8 to 7.1).
- A standard career played from 1 January to 23 August 2026 on the old and the new code ends the same in every one of its 127 stores.

## What is left

- **Too many heavy receivers become tight ends and too many safeties become linebackers** (8 and 16 in 100, real 3 and 10). A high school coach still reads a heavy boy's Speed as it stands, so those boys probably arrive at college at a spot they are too big for. Reading it right there needs `OPEN_FIT` set again. Not tested.
- **Defensive linemen hardly ever become linebackers** (under 2 in 100 switches, real 8), the other side of the same lean toward heavier spots.
- **Quarterbacks almost never become receivers** (under 1 in 100 switches, real 3.5).
- **Few switches are undone**: 6 in 100, real 15.
- **Open development numbers from before 2026-12-30** that lean on a career's first fall were read on worlds without the repair.

## Standard careers

2026-12-31, for Cain. A standard career's college staffs had the same two causes, and they now go by the same rule at the same sizes. Players in a standard career still grow the old way, and a staff there still reads where a man is headed by his ceilings. An Open development career is untouched: the same career played for 30 days through fall camp on the old and the new code ends the same in all 128 stores.

**Before.** Four worlds played 11 seasons on, read from one 1 September to the next: FBS moved 2.2 to 2.3 of 100 returning men a year, FCS 1.9 to 2.0, smaller colleges 2.0 to 2.2, the same in the tenth fall as in the first (real FBS 4.8 to 6.8, FCS 4.1 to 6.7).

**Sizing.** The same fall camp again and again, seed 421, 2026, in 100 returning men (this count reads higher than one from September to September, which misses the men who changed school):

| What the staff weighs | FBS | FCS | Starters | Second string | Third | Below |
| --- | --- | --- | --- | --- | --- | --- |
| Nothing new | 3.0 | 2.3 | 1.8 | 2.1 | 2.9 | 4.6 |
| His legs at his size | 2.8 | 2.3 | 1.8 | 2.4 | 2.9 | 3.8 |
| The smaller bar (0.3% better, not 1.5%) | 4.0 | 3.4 | 2.5 | 3.0 | 3.8 | 5.7 |
| Who is ahead of him | 4.5 | 3.4 | 3.1 | 4.1 | 4.8 | 5.7 |
| His legs and who is ahead | 4.2 | 3.7 | 3.3 | 3.8 | 4.0 | 5.2 |
| The bar and who is ahead | 5.8 | 4.7 | 4.0 | 5.2 | 6.4 | 7.0 |
| **All three, as in an Open career** | **5.4** | **5.0** | 4.2 | 4.8 | 5.8 | 6.3 |
| Real | 4.8 to 6.8 | 4.1 to 6.7 | 4.0 | 6.3 | 7.8 | 12.1 |

His legs move the count little and the kind of move a lot. No defensive lineman becomes a receiver any more (0.8 of 100 switches before, real 0.1), and linebackers become defensive backs in 5 of 100 (10 before, real 5). The other way it goes too far, as in an Open career: safeties to linebacker 21 of 100 (10 before, real 10), receivers to tight end 7 (5 before, real 3).

A high school boy of a standard career still takes his new spot's weight at once. Keeping his pounds there too moved drafted bodies up to 3 lb away from the combine's, and those are set on the old way.

**Result.** Full worlds played on from 1 January 2026 with every college and NFL game, before and after on the same luck (601), read from one 1 September to the next (seeds 431 and 451, falls 2027 to 2036) and at the levels every January (421, 431 and 451):

| | Before | Now | Real |
| --- | --- | --- | --- |
| FBS, falls 2027-31 | 2.2 and 2.3 | 4.5 and 4.5 | 4.8 to 6.8 |
| FBS, later falls | 2.3 and 2.3 | 4.7 and 4.7 | 4.8 to 6.8 |
| FCS, falls 2027-31 | 1.9 and 1.9 | 4.1 and 4.0 | 4.1 to 6.7 |
| FCS, later falls | 2.0 and 2.0 | 4.2 and 4.3 | 4.1 to 6.7 |
| Smaller colleges, later falls | 2.1 and 2.1 | 4.1 and 4.1 | |
| Switches undone the next fall, in 100 | 4.7 and 5.0 | 9.3 and 9.4 | 14.9 |
| Linebacker to defensive back, in 100 switches | 10 | 5 | 5 |
| Defensive back to linebacker | 10 | 18 | 10 |
| Receiver to tight end | 4 | 6 and 7 | 3 |

- FBS stands a touch under the real range, FCS at its low end. The rate doesn't dry up: the tenth fall moves as many as the first.
- College players are as good as before (FBS average 54.9 in January 2037 in both), and so are the stars: the men over the mark of the first January's best one in a hundred were 121 to 147 in FBS in January 2037 before and 107 to 172 now, with no lean over the years.
- FBS rosters come out nearer real at three spots: backs 7.1 of 100 (7.6 before, real 6.8), offensive linemen 17.1 (16.5; 16.9), defensive linemen 15.4 (14.8; 15.5). Tight ends are a little fewer: 5.5 (5.8; 6.2).
- NFL linebackers are a point weaker (71.8, 72.8 before), since fewer fast men come to the spot and more heavy safeties do. The average NFL player is the same within 0.3.
- Points a game stayed the same in FBS (28.4 before, 28.5 now). In the NFL nine leagues read 24.2 on average before (22.7 to 25.4) and 25.0 now (22.8 to 26.1): no bigger than the spread between leagues, but on the high side.

Your college staff's moves now come to your inbox in a standard career too, in one message (`tell_your_moves`).

What is left is the same as above: the lean toward heavier spots, and switches undone less often than in real life.
