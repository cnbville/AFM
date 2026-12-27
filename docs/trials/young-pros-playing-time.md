# Young pros' playing time

2026-12-27, thread "Give young pros real playing time". The body ageing lane (PR 1679) saw that men of 21 and 22 play too little in the NFL: backs that young had 4 to 7% of their position's snaps, real 12%. Every size here is proposed, not confirmed.

How it's read: `open_check` plays a full-size world from 1 January 2026, and `tools/gen2/playing_time.py` sets who played in 2031 to 2037 beside the real NFL of 2013 to 2025 (`data/real-world/playing_time.json`). Age is the season less the year he was born. Seeds 421 and 431: Open careers with college and NFL games on the engine, standard careers with the NFL's.

## Before

Snaps in 100, all positions:

| Age | Real | Open career | Standard career |
| --- | --- | --- | --- |
| 22 or younger | 6.9 | 2.2 | 2.8 and 3.0 |
| 31 or older | 12.1 | 15.2 | 15.2 and 16.0 |

By years in the league instead, an Open career is at real: rookies have 11.1% of snaps (real 10.8), second-year men 12.9 (13.5), third-year men 12.9 (13.1). A club plays a rookie as much as a real one does. The rookies are too old: 12 to 19 in 100 drafted men are 22 or younger, real 34 to 37 in the drafts of 2022 to 2026.

## Why

**Men who would be drafted stayed in school for NIL pay.** By years out of high school, picks in 100 (seed 421's history, then its future):

| Drafts | 3 years | 4 | 5 or more |
| --- | --- | --- | --- |
| World, 2018 to 2021 | 29 | 37 | 34 |
| Real, 2017 to 2020 | 26 | 49 | 25 |
| World, 2023 to 2025 | 7 | 24 | 69 |
| Real, 2023 to 2026 | 20 | 34 | 46 |
| World, 2029 to 2033 | 7 | 21 | 72 |

The world was close until the first NIL winter and broke there. A prospect weighs his NIL pay against his slot, and pay worth three tenths of the slot took away half of everything pay could: 2.25 points of log-odds. A second-round junior went 45 times in 100, and hardly anybody read in rounds five to seven did.

That size was fitted on the NFL's lists of early entrants (100 in 2022, 63 in 2026). The lists leave out the fourth-year men with the COVID year in hand. The world's count held them. So matching the two counts sent the third-year men back to school. Who is really drafted says otherwise: third-year men went from 26 to 20 in 100 picks. The ones who stopped coming out were the men past the last pick, 28 undrafted underclassmen in 2021 and 5 in 2024.

## What was built (`world/early_entry.rs`)

1. **The pull of NIL pay.** The pay that takes half of the most pay can take is 6 times his slot, not 0.3 (`NIL_HALF`). A man paid three quarters of his slot loses half a point, one past the last pick paid three times his slot loses 1.5.
2. **A fourth-year man counts on his spring degree** (`degree`). Only a degree in hand, or one due that December, counted before, so a man one term from it was read as one who hadn't started.

Sizes tried on seed 421, standard career, games on the stand-in, drafts of 2029 to 2033 (`entry_check play`), picks in 100 by years out:

| The half | 3 years | 4 | 5 | Aged 22 or younger |
| --- | --- | --- | --- | --- |
| 0.3, as it was | 7 | 21 | 72 | 19 |
| 1 | 10 | 22 | 68 | 22 |
| 2 | 14 | 22 | 63 | 27 |
| 3 | 14 | 24 | 61 | 27 |
| 3, with the degree | 15 | 25 | 59 | 29 |
| **6, with the degree** | **16** | **26** | **58** | **31** |
| 12, with the degree | 17 | 26 | 56 | 32 |
| No pull at all | 20 | 28 | 51 | 36 |
| Real classes of 2018 to 2020 | 23 | 30 | 47 | |
| Real draft of 2026 | 16 | 44 | 40 | 35 |

Those real classes all had a fifth season or more to play and NIL pay to play it for, the closest real men to the five seasons everybody has from 2026.

## After

The same four worlds with the fix, seasons 2031 to 2037. Snaps in 100, before and after:

| | Real | Open 421 | Open 431 | Standard 421 | Standard 431 |
| --- | --- | --- | --- | --- | --- |
| All, 22 or younger | 6.9 | 2.2, 3.8 | 2.1, 3.8 | 2.8, 4.9 | 3.0, 4.6 |
| All, 31 or older | 12.1 | 15.2, 14.8 | 15.0, 14.7 | 15.2, 14.5 | 16.0, 15.7 |
| Backs, 22 or younger | 11.7 | 2.6, 4.8 | 2.6, 6.0 | 4.0, 7.7 | 3.7, 10.6 |

- **The draft.** Of the men drafted from 2027 on, 21 to 36 in 100 are 22 or younger in a year's class (real 34 to 37, 12 to 19 before). Third-year men are 5 to 21 picks in 100, usually 10 to 17 (real 20, 7 before).
- **How good each level is** has not moved: the average FBS man is within 0.2 points and the average NFL man within 0.35 of the same world without the fix, both ways. The best one in a hundred FBS men are 0.2 to 1.6 points weaker in every year read, because more of them leave a year earlier.
- **Rookies** still have their real share in Open careers (10.4 and 10.6, real 10.8) and a little less in standard ones (9.5 and 8.9).
- **Undrafted men in Open careers** made 2.7 in 100 Pro Bowls in both worlds, against 4.9 and 3.3 before (real 6.2). Over five seasons that is a handful of men, so part of it can be luck. It has not been told apart from an effect of the fix.

## The two questions beside it

- **Too many old men in standard careers: only a small part is the same cause.** Older rookies push everybody after them up by about a third of a year. With the fix the men of 31 or older still have 23 to 30 in 100 snaps at tackle (real 15), 21 to 22 inside (14), 16 at safety (11) and 47 to 52 at quarterback (32). Open careers have the same trouble on the line. A second cause holds the places there.
- **Backs who are gone too early: another cause.** Backs of 29 or 30 were on a club again a year later 50 to 53 times in 100 in standard careers before and 57 after (real 61), those of 27 or 28 66 (real 71).

## What is left

- **Fifth-year men are still 52 to 72 picks in 100, real 46.** Open careers have the most. So the youngest men are still short of their real share, most of all in Open careers.
- **First-round quarterbacks hardly play.** In standard careers they had 10 to 16 in 100 of the spot's snaps in each of their first four years before the fix and 15 to 36 after it, real 55 to 72. Clubs draft about 19 quarterbacks a year, real 11.
- **First-round tackles start 2 to 4 points behind the usual starter and don't pass the old ones.**
