# Old veterans

2026-12-29, thread "Give NFL veterans realistic snaps". In standard careers men of 31 or older played too much at tight end, safety and receiver and too little at edge. Every size here is proposed, not confirmed.

How it's read: as in `old-tackles.md`. `open_check` plays a full-size world on for 12 seasons in a standard career with NFL games on the engine (Draft check workflow, `check` on `growth`, `rules` on `standard`, `games` on `nfl`). The tables set 2031 to 2037 beside the real NFL of 2013 to 2025 (`playing_time.json`, nflverse). Age is the season less the year of birth. Two worlds with the same code differ by 2 to 5 points at one position, so read the averages.

## The causes

**Edge rushers left too early.** After the Super Bowl a man weighs going on by how good he is, and the game read that off his rating: 78 was a starter and 85 a star at every position. But the typical starting tackle rates 84 and the typical starting edge rusher 78. So a good edge rusher left like a man who can't find a job. Of 100 edge rushers with a job at 31 or 32, 36 never played again (real 16). Real men with a job leave at nearly the same rate everywhere. Corners, safeties and receivers rate low too, so their good men also left early, which hid part of the second cause.

They also faded with the receivers and corners, half a year before the tight ends, tackles and defensive tackles. Real edge rushers of 31 or older play as much as those do: 13 of 100 snaps, against 14 at defensive tackle, 13 at tight end and 15 at tackle.

**Everyone else learned too long.** A season at 29 taught a receiver, a tight end or a safety as much as his first one. This is the cause already found for quarterbacks and linemen. Real receivers and tight ends gain in their first one to three NFL seasons (a tight end 0.3 of the spread between starters after his first), nothing after that, and lose about a tenth of it every season from their fourth.

## What was built

Standard careers only. Open development careers play exactly as before.

1. **Who goes on** (`world/pro/mod.rs`, `places`, `walks_away`). A man goes by his place at his position in the league, not by his rating. With a starting job his usual last season is at 32 at least, whatever his position; without one it is his position's own age, as before. Quarterbacks keep the old rule.
2. **What a pro season teaches** (`development.rs`, `pro_lesson`). Receivers, tight ends, linebackers, corners and safeties learn as quarterbacks and linemen do: the first NFL season teaches 2.6 times the usual growth, each later one 0.58 of the one before.
3. **When an edge rusher fades** (`LINE_AGES`). With the men across from him, half a year later than before.

There is no rule on age or snaps.

## After

Seeds 421, 431 and 451 played on from 1 January 2026, before and after, averaged. One difference from the code that was merged: in the "after" worlds quarterbacks went on by the new rule as well. They were put back on the old one afterwards, because another thread is at work on them, and no world has been played since. The other positions' code is the same.

| Snaps in 100 by men of 31 or older | Real | Before | After | After, each world |
| --- | --- | --- | --- | --- |
| Edge rusher | 13.4 | 10.0 | 13.3 | 12.3, 11.4, 16.2 |
| Tight end | 13.4 | 15.9 | 15.1 | 14.8, 14.7, 15.9 |
| Safety | 10.7 | 14.4 | 14.2 | 16.6, 12.9, 13.2 |
| Receiver | 8.5 | 9.6 | 10.0 | 9.4, 10.4, 10.2 |
| Defensive tackle | 13.5 | 11.0 | 12.0 | 12.6, 13.2, 10.3 |
| Linebacker | 10.4 | 10.4 | 10.6 | 10.9, 8.8, 12.2 |
| Corner | 7.5 | 6.7 | 6.7 | 6.3, 6.9, 7.0 |
| Back | 5.5 | 3.3 | 4.9 | 2.7, 6.5, 5.6 |
| Tackle | 15.2 | 20.9 | 19.2 | 17.7, 23.1, 16.8 |
| Guard and center | 13.6 | 15.8 | 16.7 | 14.1, 18.2, 17.8 |

At 29 and 30 receivers take 14.9 snaps in 100 (17.1 before, real 11.0), tight ends 16.4 (17.6, real 14.2) and safeties 16.1 (16.3, real 13.4).

So edge rushers are where real ones are, and tight ends, receivers and safeties hardly moved. Two mistakes were hiding each other there: they learned too long, and their good men left too early. Each fix alone shows it.

| Snaps in 100 by men of 31 or older, two worlds | Real | Before | Retirement only | Learning only (receivers, tight ends, safeties) | Both |
| --- | --- | --- | --- | --- | --- |
| Tight end | 13.4 | 15.1 | 20.2 | 10.6 | 14.8 |
| Safety | 10.7 | 15.1 | 20.2 | 10.8 | 14.8 |
| Receiver | 8.5 | 10.5 | 13.3 | 7.9 | 9.9 |
| Edge rusher | 13.4 | 9.1 | 11.9 | 8.3 | 11.9 |

Learning alone lands them nearly right, but only because good men of 31 or 32 still left twice as often as real ones.

| Of 100 men with 60% of a job, never play again, all positions but backs and quarterbacks | 27, 28 | 29, 30 | 31, 32 | 33 or older |
| --- | --- | --- | --- | --- |
| Real | 4 | 10 | 14 | 28 |
| Before | 9 | 12 | 26 | 41 |
| After | 6 | 13 | 20 | 37 |

**Levels hold.** The best men at each position rate within 0.7 points of before (tackles 83.6, 83.5 before; edge rushers 78.6, 78.0). On the engine the same clubs score 24.0 points a team game (24.6, real 22.5), run for 121 yards (120, real 118) and give up 2.4 sacks (2.4, real 2.4). Men of 31 or older win 23 of 100 Pro Bowls (22 before), and as many stars stand out.

**Open careers.** 100,000 boys grown to the end of their careers under the Open rules come out the same to the last digit.

**The arm not taken.** The learning rule at every position, edge rushers, defensive tackles and backs too: edge rushers of 31 or older fell to 7.8 of 100, defensive tackles to 11.1 and backs to 3.6. So those three keep the old way.

## What is left

- **Old backups win jobs back too easily.** Of 100 safeties with a part-time role at 27 to 30, 22 have a job a year later (real 10); tight ends 15 (8), receivers 16 (10). A man with a job keeps it as often as a real one. At the same rating old and young play alike, and a club plays today's better man, so a small swing in rating puts a man of 30 back in. It is the depth chart's own fix, the same one left over at tackle.
- **Clubs draft too few receivers.** 9.3 of 100 picks (real 13.4), with defensive tackles at 11.5 (8.8) and edge rushers at 12.9 (11.6). So there are fewer young receivers to push the old ones out.
- **Good edge rushers wait for a club.** 15 of 100 men who rate as a second starter are unsigned on 1 September (tight ends and receivers 3).
- **The class sim** (`career.rs`), which makes the test league's teams, still weighs retirement by the raw rating. It feeds no career.
- **Quarterbacks and Open careers** still go by the raw rating too.
