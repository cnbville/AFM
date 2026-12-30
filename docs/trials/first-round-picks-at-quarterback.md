# Quarterbacks in the first round

2026-12-29, thread "Draft fewer first-round quarterbacks". Clubs in standard careers took five quarterbacks a year in round one (real three), so each had less of a job. Every size here is proposed, not confirmed.

How it's read: `qb_check` plays a full-size world on with NFL games on the engine, and `tools/nfl/quarterbacks.py` sets it beside the real NFL (`qb_careers.json`). Seeds 421, 431 and 451, twelve drafts each, 2026 to 2037, all on the same code but for the change.

## Two causes

**1. Coaches didn't see men who left college early.** A man's plan to declare for the draft stays on his record once he is a pro. The coaches' roster calls (`roster_call::calls_by`) skipped every man with one: 525 of the 1,923 men on NFL clubs in seed 421, the stars first, at every position. A star's backup then read as the starter, so the coaches called for a man over him and the club paid a quarterback's full price. Two smaller things pushed the same way: a quarterback counted as old at 31, and a coaches' call lifted a club with its franchise man past the test that it has one.

**2. The draft counted three quarterbacks a club.** What clubs draft for sets how high each position stands on the boards (`league::demand`). Real clubs keep 2.47 quarterbacks on opening day. Counting three made quarterbacks 6.4% of what clubs draft for (real 4.5%), and every quarterback in a class stood too high. At the same time a club with its franchise man was barred from one in every round. Real clubs with a good passer take a backup in rounds 4-7 as often as the others, about one draft in five.

The clubs' own boards are not a cause: they lift quarterbacks no more than other positions.

## What was built

1. A plan to declare speaks only for a man still in college.
2. A quarterback's age is a need from 35. Real clubs with a passer in the better half aged 31 to 34 took one in round one in 1 draft of 84, with one of 35 or more in 11 of 61.
3. A club with its franchise quarterback hears no call for another, and pays no top-eight premium.
4. The draft counts 2.47 quarterback places a club (`places_kept`).
5. That club may still take one backup in rounds 4-7 (`franchise_need_in_round`).

There is no cap on quarterbacks a round and no bonus or malus on the position. Round one held between one and nine a year after the change.

## Result

Drafted a year, three worlds together:

| | Real 2000-2025 | Before | Cause 1 | Both, no late backup | Both |
| --- | --- | --- | --- | --- | --- |
| Round 1 | 3.0 | 5.1 | 4.5 | 4.5 | 3.8 |
| Rounds 2-3 | 2.3 | 3.4 | 3.2 | 2.8 | 3.3 |
| Rounds 4-7 | 7.0 | 4.6 | 5.3 | 3.7 | 6.4 |
| All | 12.2 | 13.2 | 13.0 | 11.0 | 13.5 |

One arm's round-one number is sure to about 0.3 a year.

| | Real | Before | Both |
| --- | --- | --- | --- |
| First-rounders' share of the snaps, years 1 to 4 | 62, 72, 59, 55 | 46, 47, 52, 49 | 46, 51, 58, 49 |
| Snaps by men of 31 or older | 32 | 21 | 19 |
| NFL points a team game, all seasons | 22.5 | 23.3 | 23.2 |

**First-rounders' snaps rose only a little**, in years two and three. The picks from 11 to 32 still arrive about 8 points behind the usual starter.

**The freed picks** go to tackles and edge rushers, by 40 draws of five draft mornings on seed 421: tackles 5.0 to 5.7 in round one, edge rushers 6.8 to 7.4, everyone else within 0.3. Starters and backups at all eleven positions stay within half a point of where they were.

**NFL scoring** looked a point higher after the last season (24.7 against 23.4). That was one season's chance. Over all the seasons it is level, and one season differs from the next by about a point.

**Tried and left out:** a steeper price for quarterbacks (exponent 2.0 for 1.6). Round one 3.6 against 3.8, no more than chance.

**Open development careers** don't change: 2.9 to 3.2 in round one before. Their undrafted starting quarterbacks (11.5 and 9.7 of 100 starters before, 13.5 and 11.3 after, real 3.3) have another cause: a few good men graded 8th to 36th in their class.

## What's left

Clubs whose passer has played in the league's better half and is under 35 still take one in round one in 25 of 219 drafts. Real clubs did in 1 of 225. That is about the whole gap between 3.8 and 3.0. Likely, not checked: the draft asks whether his rating is 82, not how he has played.

Checked since: `good-quarterbacks-kept.md` (2026-12-30). Most of those passers had left before the draft. Such drafts are halved, but round one stayed at 3.8, so they were not the gap.
