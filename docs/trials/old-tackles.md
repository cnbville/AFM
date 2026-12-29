# Old tackles

2026-12-28, thread "Let young tackles take over jobs". In standard careers tackles of 31 or older played 25 to 31 of 100 snaps (real 15), and guards and centers of that age 22 (real 14). Every size here is proposed, not confirmed.

How it's read: `open_check` plays a full-size world on in a standard career with NFL games on the engine (Draft check workflow, `check` on `growth`, `rules` on `standard`, `games` on `nfl`). The tables set 2031 to 2037 beside the real NFL of 2013 to 2025 (`playing_time.json`, nflverse). Age is the season less the year of birth.

## What real tackles do

- The usual snap at tackle is played at 26.9, at guard and center at 27.0. The men across from them are as old: edge rushers 26.8, defensive tackles 26.8.
- Tackles of 23 to 26 play 45 of 100 snaps.
- A regular of 24 to 26 is a regular again next season 67% of the time, at 29 or 30 61%, at 31 to 33 53%. Edge rushers go from 57% to 44%, defensive tackles from 64% to 46%.
- A tackle of 31 or older who has lost his job, or missed much of a season, is a regular again a year later 13% of the time. In the game it was 37%.

Pressures allowed by the same tackle from one season to the next (2016 to 2025, about 400 pairs of seasons) are too noisy to time his fade: a year's change is known to about a point in 100 dropbacks, and no age stands out. So the sizes rest on who plays.

## The cause

**The game gave linemen a year and a half more than everyone else, and taught a tackle of 29 as much as a rookie.** So he was at his best at 28 to 30, as good at 31 as at 27, and won his job back from any young man who had it for a while.

Both parts are in `development.rs`. The first is the profile's offset, +1.5 years on his body and his craft, where a tight end and a defensive tackle have +0.5. The second is the first cause found for quarterbacks (`first-round-quarterbacks.md`), in the same code.

The other two causes found for quarterbacks don't hold here to the same degree. First-round tackles do get the job: 52 to 60% of it in their first year and 65 to 77% in their fourth, before anything was changed (real 76 and 72).

## What was built

Standard careers only. Open development careers play exactly as before. Tackles, guards and centers, since they share both parts.

1. **When he fades** (`LINE_AGES`, `later_years`). Half a year after the usual man, not a year and a half.
2. **What a pro season teaches** (`pro_lesson`). The quarterbacks' own rule: his first NFL season teaches 2.6 times the usual growth, each later one 0.58 of the one before.

There is no rule on age or snaps.

## After

Seeds 421 and 431 played on from 1 January 2026 for 12 seasons, all on the same code.

| Snaps in 100 | Real | Before, 421 and 431 | After, 421 and 431 |
| --- | --- | --- | --- |
| Tackles, 31 or older | 15.3 | 28.4, 29.9 | 17.1, 21.4 |
| Tackles, 23 to 26 | 44.8 | 32.5, 29.1 | 38.3, 39.2 |
| Tackles, 22 or younger | 7.0 | 4.0, 4.0 | 5.2, 3.3 |
| The usual snap at tackle | 26.9 | 28.2, 28.3 | 27.3, 27.7 |
| Guards and centers, 31 or older | 13.7 | 22.1, 22.8 | 12.7, 17.7 |
| The usual snap at guard and center | 27.0 | 27.9, 27.8 | 26.9, 27.4 |

| Both seeds, a season | Real | Before | After |
| --- | --- | --- | --- |
| Tackles of 31 or older with 60% of a job | 9.2 | 17.9 | 10.7 |
| Tackles of 24 or younger with 60% of a job | 14.7 | 9.0 | 11.1 |
| Tackles of 31 or older who win a job back | 13% | 37% | 19% |
| Guards and centers of 31 or older with 60% of a job | 11.7 | 21.2 | 13.4 |
| Guards and centers of 24 or younger with 60% of a job | 17.8 | 14.3 | 19.2 |

The same tackle against himself at 27, in points of his rating:

| Age | 22 | 24 | 26 | 28 | 30 | 32 | 34 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Before | -4.0 | -1.8 | -0.5 | +0.3 | +0.2 | -0.5 | -1.9 |
| After | -4.5 | -1.3 | 0.0 | -0.1 | -0.9 | -2.4 | -4.1 |
| An edge rusher | -3.0 | -1.3 | -0.2 | -0.2 | -1.1 | -3.1 | -6.4 |

**Careers.** A tackle's last season with snaps comes at 28.6, 29.2 before; a guard's or center's at 28.4, 29.0 before. In the real years read the same way it is 27.3 and 27.8.

**Levels hold.** The best 64 tackles average 83.5 (83.6 before), the best 96 guards and centers 82.4 (82.5), the league 74.5 and 74.7 (74.9 and 74.7). On the engine the same clubs score 23.7 and 24.0 points a team game (22.8 and 23.5 before, real 22.5), run for 126 and 127 yards (120 and 125, real 118) and give up 2.1 and 2.2 sacks (2.2 and 2.2, real 2.4). The arm below, with the same tackles to 0.3 points, scores 23.1 and 23.3, so most of that is one world's luck.

**The arm not taken.** No extra years at all (`LINE_AGES` 0) moved nothing further: tackles of 31 or older 17.6 and 23.0, guards and centers 12.5 and 15.5.

**What is left.** Tackles of 31 or older still play 2 to 6 snaps in 100 more than real ones, and first-rounders start a little late. In a standard career a club plays today's better man at every position but quarterback, so an old man who is a point better keeps a young one waiting. That is the depth chart's own fix.

## The other positions

Read in the same worlds, before the change:

| | Usual snap, real | Usual snap, world | 31 or older, real | 31 or older, world |
| --- | --- | --- | --- | --- |
| Receiver | 26.0 | 26.7 | 8.6 | 11 |
| Tight end | 26.8 | 27.3 | 13.4 | 17.5 |
| Safety | 26.5 | 26.9 | 10.7 | 14.6 |
| Linebacker | 26.5 | 26.5 | 10.4 | 10.2 |
| Corner | 26.1 | 26.4 | 7.5 | 7.4 |
| Defensive tackle | 26.8 | 26.7 | 13.3 | 12.2 |
| Edge | 26.8 | 26.2 | 13.7 | 7.8 |

None of them has the extra year and a half. Receivers, tight ends and safeties share the other half of the cause, learning too long, at a third of the size. Edge rushers are wrong the other way: men of 31 or older play half of what real ones do. Not touched here. Taken up on 2026-12-29 in `old-veterans.md`.
