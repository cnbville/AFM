# Why position switches dried up, and why edge rushers became receivers

2026-12-30, for Cain ("yes" to college coaches moving players more easily, 2026-12-29). Open development careers only: a standard career plays exactly as before. **Every size is proposed, not confirmed.** How it works: [open-development.md](../reference/how-it-works/open-development.md) and [ratings.md](../reference/how-it-works/ratings.md), "Moving later".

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
- **Standard careers have the same two causes.** Not changed.
- **Open development numbers from before 2026-12-30** that lean on a career's first fall were read on worlds without the repair.
