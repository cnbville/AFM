# Old veterans

2026-12-29, thread "Give NFL veterans realistic snaps". In standard careers men of 31 or older played too much at tight end, safety and receiver and too little at edge. Every size here is proposed, not confirmed.

How it's read: as in `old-tackles.md`. `open_check` plays a full-size world on for 12 seasons in a standard career with NFL games on the engine (Draft check workflow, `check` on `growth`, `rules` on `standard`, `games` on `nfl`). The tables set 2031 to 2037 beside the real NFL of 2013 to 2025 (`playing_time.json`, nflverse). Age is the season less the year of birth. Two worlds with the same code differ by 2 to 5 points at one position, so read the averages.

## The causes

**Edge rushers left too early.** After the Super Bowl a man weighs going on by how good he is, and the game read that off his rating: 78 was a starter and 85 a star at every position. But the typical starting tackle rates 84 and the typical starting edge rusher 78. So a good edge rusher left like a man who can't find a job. Of 100 edge rushers with a job at 31 or 32, 36 never played again (real 16). Real men with a job leave at nearly the same rate everywhere. Corners, safeties and receivers rate low too, so their good men also left early, which hid part of the second cause.

They also faded with the receivers and corners, half a year before the tight ends, tackles and defensive tackles. Real edge rushers of 31 or older play as much as those do: 13 of 100 snaps, against 14 at defensive tackle, 13 at tight end and 15 at tackle.

**Everyone else learned too long.** A season at 29 taught a receiver, a tight end or a safety as much as his first one. This is the cause already found for quarterbacks and linemen. Real receivers and tight ends gain in their first one to three NFL seasons (a tight end 0.3 of the spread between starters after his first), nothing after that, and lose about a tenth of it every season from their fourth.

## What was built

Standard careers only. Open development careers play exactly as before.

1. **Who goes on** (`world/pro/mod.rs`, `places`, `walks_away`). A man goes by his place at his position in the league, not by his rating. With a starting job his usual last season is at 32 at least, whatever his position; without one it is his position's own age, as before. Quarterbacks keep the old rule, because another thread is at work on them.
2. **What a pro season teaches** (`development.rs`, `pro_lesson`). Backs, receivers, tight ends, linebackers, corners and safeties learn as quarterbacks and linemen do: the first NFL season teaches 2.6 times the usual growth, each later one 0.58 of the one before.
3. **Elusiveness grows with the body** (`feet_lesson`), so that lesson doesn't touch it: it is feet and hips and already faded with the body. Quarterbacks keep it as it was.
4. **When an edge rusher fades** (`LINE_AGES`). With the men across from him, half a year later than before.

There is no rule on age or snaps.

**Why backs too.** The first version left them out, and then `peaks_at_realistic_ages_by_position` failed: everyone else's best season had moved to 26.0 and a back's stayed at 25.7. Real backs peak first. The same man's yards a carry fall every year from 24 (`nfl_ageing.json`), so a back gains nothing from a season at 26 either. With the lesson his best season is at 25.1, a year before the others again.

## After

Seeds 421, 431 and 451 played on from 1 January 2026, before and after, averaged.

| Snaps in 100 by men of 31 or older | Real | Before | After | After, each world |
| --- | --- | --- | --- | --- |
| Edge rusher | 13.4 | 10.0 | 15.1 | 12.1, 14.0, 19.1 |
| Tight end | 13.4 | 15.9 | 13.5 | 15.1, 11.4, 14.0 |
| Safety | 10.7 | 14.4 | 14.4 | 17.7, 11.3, 14.3 |
| Receiver | 8.5 | 9.6 | 9.7 | 9.3, 10.3, 9.6 |
| Defensive tackle | 13.5 | 11.0 | 12.7 | 13.5, 13.3, 11.3 |
| Linebacker | 10.4 | 10.4 | 12.2 | 12.6, 9.6, 14.4 |
| Corner | 7.5 | 6.7 | 6.4 | 6.4, 6.4, 6.5 |
| Back | 5.5 | 3.3 | 3.7 | 2.1, 6.2, 2.7 |
| Tackle | 15.2 | 20.9 | 20.7 | 17.7, 24.2, 20.3 |
| Guard and center | 13.6 | 15.8 | 16.4 | 15.7, 17.4, 16.0 |

At 29 and 30 receivers take 14.9 snaps in 100 (17.1 before, real 11.0), tight ends 16.7 (17.6, real 14.2) and safeties 15.7 (16.3, real 13.4).

The first version, without backs, played the same three worlds. Its code for the four positions differs only in elusiveness: edge 13.3, tight end 15.1, safety 14.2, receiver 10.0. Over all six worlds that is edge 14.2, tight end 14.3, safety 14.3 and receiver 9.9.

So edge rushers are where real ones are and tight ends came closer. Receivers and safeties of 31 or older didn't move. Two mistakes were hiding each other there: they learned too long, and their good men left too early. Each fix alone shows it.

| Snaps in 100 by men of 31 or older, two worlds, first version | Real | Before | Retirement only | Learning only (receivers, tight ends, safeties) | Both |
| --- | --- | --- | --- | --- | --- |
| Tight end | 13.4 | 15.1 | 20.2 | 10.6 | 13.3 |
| Safety | 10.7 | 15.1 | 20.2 | 10.8 | 14.5 |
| Receiver | 8.5 | 10.5 | 13.3 | 7.9 | 10.4 |
| Edge rusher | 13.4 | 9.1 | 11.9 | 8.3 | 12.3 |

Learning alone lands them nearly right, but only because good men of 31 or 32 still left twice as often as real ones.

| Of 100 men with 60% of a job, never play again, all positions but backs and quarterbacks (first version) | 27, 28 | 29, 30 | 31, 32 | 33 or older |
| --- | --- | --- | --- | --- |
| Real | 4 | 10 | 14 | 28 |
| Before | 9 | 12 | 26 | 41 |
| After | 6 | 13 | 20 | 37 |

**Levels hold.** The usual NFL man rates within a point of before at every position (75.2 for all, 74.7 before; the most at safety, 73.0 and 72.1, and at back, 73.8 and 73.0). A season has 21 stars (22 before). On the engine the same clubs score 24.4 points a team game (24.6, real 22.5), run for 123 yards (123, real 118) and give up 2.3 sacks (2.4, real 2.4). In the first version's worlds men of 31 or older won 23 of 100 Pro Bowls (22 before).

**Open careers.** 100,000 boys grown to the end of their careers under the Open rules come out the same to the last digit.

**The arm not taken.** The learning rule for edge rushers and defensive tackles too: edge rushers of 31 or older fell to 7.8 of 100 and defensive tackles to 11.1. So those two keep the old way.

## What is left

- **Old backups win jobs back too easily.** Of 100 safeties with a part-time role at 27 to 30, 22 have a job a year later (real 10); tight ends 15 (8), receivers 16 (10). A man with a job keeps it as often as a real one. At the same rating old and young play alike, and a club plays today's better man, so a small swing in rating puts a man of 30 back in. It is the depth chart's own fix, the same one left over at tackle.
- **Clubs draft too few receivers.** 9.3 of 100 picks (real 13.4), with defensive tackles at 11.5 (8.8) and edge rushers at 12.9 (11.6). So there are fewer young receivers to push the old ones out.
- **Good edge rushers wait for a club.** 15 of 100 men who rate as a second starter are unsigned on 1 September (tight ends and receivers 3).
- **The class sim** (`career.rs`), which makes the test league's teams, still weighs retirement by the raw rating. It feeds no career.
- **Quarterbacks and Open careers** still go by the raw rating too.
