# Every college staff watches transfers first, measured

2026-12-25, thread "Make AI staffs watch transfers first" (final college pass, piece 29). How it works: `docs/reference/how-it-works/recruiting.md`, "Every staff's own read of him".

## The gap

Every AI staff read a man in the portal by one public number, his season, on the day he entered. So each staff saw all of them at once, all of them thought the same of him, and none ever misjudged a man. Only your staff had to find the hours to watch anyone (lane J11).

**Cause.** The portal's market was built on that one public read for everybody. Lane J11 built hours, readers and a file, but for your program only.

**Fix.** Every staff now works the portal with its own people, by the functions your staff uses: the same hours, the same nights, the same read. Its grade of a man decides whether it goes after him, the role it tells him, its money and the place he takes on its chart.

## How it was run

- The full-size world of seed 421, played on to 1 January 2027 on the code before this change, stand-in games.
- `portal_check <world> 31` from that day, three ways (`AFM_PORTAL_TAPE`): the old public read (`off`), the staffs' own reads (as built) and the tape alone (`film`).
- Then the old way and the new one from 1 January to 1 September 2027 (`roster_flow from`), against the rosters of 1 September 2026.
- One portal in one world, with no career in it. Men and staffs are counted at full size; "after him" is counted on one man in ten.

## What a staff knows of a man

How far each read sits from what he is on the morning he decides, in rating points:

| | Power 4 | Rest of FBS | FCS | Division II and below | Junior college |
|---|---|---|---|---|---|
| His season, a man who has played in college | 3.0 at every level | | | | |
| His season, a man who never has | 5.1, and 2.2 too high | | | | |
| The tape alone, one look | 4.1 | 4.5 | 5.0 | 6.1 | 5.3 |
| The tape alone, two looks | 3.1 | 3.1 | 3.6 | 4.8 | 4.0 |
| **The staff's grade, one look** | 2.8 | 3.0 | 3.2 | 2.8 | 3.1 |
| **The staff's grade, two looks** | 2.4 | 2.2 | 2.6 | 2.5 | 2.7 |

- **A season says a lot, however much he played.** So a tape adds most on the men who never played, and least on a starter.
- **Staffs know how sure they are.** What a read says it may be off by is what it is off by: 4.4 against 4.1 for one look at the tape at a Power 4 school, 2.6 against 2.8 for the grade.
- **The school that lands a man had him about 1 point too high** (1.1 at the Power 4, 0.8 to 1.2 at the other levels). Of all the staffs after him, the one that liked him best tends to win him. That is why some transfers turn out less than they were told.

## Who gets to whom

Men a staff watched in January:

| | A tenth watched fewer than | Middle | A tenth watched more than | After (middle) |
|---|---|---|---|---|
| Power 4 | 1,222 | **1,482** | 1,623 | 380 |
| Rest of FBS | 1,034 | **1,279** | 1,376 | 530 |
| FCS | 884 | **973** | 1,038 | 150 |
| Division II and below | 385 | **704** | 794 | 250 |
| Junior college | 837 | **886** | 945 | 380 |

About 17,000 men decided in January. Real: TCU's six evaluators are said to get through 500 to 1,000 men a cycle, and Penn State's general manager put his calls in January 2026 at 100 to 125 men in two weeks. So staffs here still reach more men than real ones do.

Staffs after a man on his first decision day:

| A man leaving | Before | Now | With no staff after him: before | now |
|---|---|---|---|---|
| Power 4 | 91 | **26** | 25% | 27% |
| Rest of FBS | 72 | **28** | 32% | 36% |
| FCS | 44 | **19** | 10% | 18% |
| Division II and below | 25 | **9** | 35% | 51% |

A man nobody goes after goes back to his school or keeps looking, week by week, until fall camp.

## Where they went in January

Men out of the portal by 31 January, before and now:

| From | Power 4 | Rest of FBS | FCS | Below | Junior college | Back, or no school yet |
|---|---|---|---|---|---|---|
| Power 4 | 551, **598** | 448, **421** | 189, **172** | 129, **139** | 57, **81** | 11, **65** |
| Rest of FBS | 477, **498** | 452, **476** | 224, **224** | 189, **157** | 81, **136** | 44, **92** |
| FCS | 152, **113** | 108, **120** | 72, **84** | 1,151, **1,136** | 156, **151** | 13, **46** |
| Division II and below | 194, **104** | 356, **170** | 172, **189** | 5,642, **5,442** | 858, **357** | 371, **619** |

- **Half as many men jump from the lower divisions to the FBS** (550 to 274). A big staff spends its hours on the men who look best for its room, and a lower-division season is read down for the level. Most of these men are never watched by an FBS staff in time.
- **Schools promise less often what they can deliver.** Of the men a Power 4 school took from another one and told he would start, 48% do on 31 January (60% before). From FCS it is 50% (59%), from the rest of FBS 53% (55%).

## A year: new men a school

1 September 2026 to 1 September 2027. Real is 2026 (`data/real-world/roster_flow.json`).

| New men from | Power 4: before | now | real | Rest of FBS: before | now | real | FCS: before | now | real |
|---|---|---|---|---|---|---|---|---|---|
| Power 4 | 8.6 | **9.3** | 12.6 | 7.7 | **7.6** | 8.1 | 1.8 | **1.8** | 0.9 |
| Rest of FBS | 7.0 | **7.3** | 7.6 | 6.9 | **7.6** | 6.1 | 2.1 | **2.0** | 2.1 |
| FCS | 2.2 | **1.7** | 3.2 | 1.6 | **1.9** | 6.1 | 0.6 | **0.6** | 2.7 |
| Division II and below | 2.8 | **1.5** | 0.2 | 5.0 | **2.5** | 0.5 | 1.3 | **1.4** | 0.4 |
| Junior college | 1.9 | **1.6** | | 0.7 | **1.0** | | 1.5 | **1.5** | |
| High school, on aid | 19.5 | **19.4** | about 21 | 18.9 | **19.4** | | 16.8 | **17.0** | |

- **Rosters hold.** Scholarship places used stay at the limit (105.0 a Power 4 school at camp, 105.1 the rest of FBS, 99.9 FCS), and junior colleges end the year as full as they began it (97.8 men, 91.0 before, 96.5 the fall before).
- **More men go back to their school**: 3% of the Power 4's entrants and 6% of the rest of FBS's (1% and 4% before). Real: On3 counted 3.6% of the 2025 cycle's entrants as withdrawn.
- **Men with no school a year later**: 14% of the Power 4's entrants (17% before) and 21% of the rest of FBS's (24%). The NCAA counts about one in five.

## Your own staff

South Carolina from 1 January, with your staff working the portal (its offers carry no NIL money):

| | Before | Now |
|---|---|---|
| Men it signed in January | 11 | **12** |
| Their average rating | 56.4 | **62.6** |
| From below Division I | 9 | **1** |
| The middle Power 4 staff: men signed, average rating of all | 16, 60.2 | **15, 59.4** |

Every other staff used to call a man the day he entered, so yours lost the good ones and took men nobody else wanted. Now far fewer staffs are after him when he decides, and yours has watched him too.

## How long the days take

A January as South Carolina's head coach, both ways side by side on 4 cores: 31 days took 198 seconds before and 192 now. Without 20 January, a slow day either way (29 and 22 seconds), it is 168 before and 171 now. No other day differs by more than a second and a half. Without a career the same: 27 days with men in the portal took 106 seconds before and 98 to 106 now.

The staffs' nights are about one twentieth of a January day's work.

## What is Claude's pick

All proposed, not confirmed:

- **Six men a day for each evaluator, 12 before, for your staff too.** The only real count found is TCU's, and it is second-hand. At 12 the middle Power 4 staff watched 1,900 men in January. The position coaches' four a day has no source.
- **Three days of calls** on the season everyone sees, before a staff must have watched him.
- **Two points down the list** for every point a man clears a better level's bar by, so a staff spends its hours on men it could get.
- How far off a season reads (3 points, 5 for a man who never played) is measured, not picked.

## Left

- **FBS men still drop too far.** Over the year 15% of the entrants land below FCS (14% before), real about 2%.
- **FCS standouts still reach the FBS too rarely** (1.7 and 1.9 a school, real 3.2 and 6.1). They seldom enter in the first place ("Measured together" in `january-transfer-habit.md`).
- **A staff keeps watching as long as it has hours.** Real ones stop once they like enough men at a spot, so the counts above stay over the real ones.
- **Your own staff on portal duty fills thin starting spots only** (`GAPS.md`), from a board it draws once a night. At South Carolina it signed seven corners on 7 January for one thin spot (four corners and three guards before), and it replaces no lost depth. Other staffs chase upgrades anywhere and count each man as he signs.
