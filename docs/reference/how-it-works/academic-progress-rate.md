# The Academic Progress Rate: how it works today

Checked against main at 18ee352 on 2026-12-25, with the lane that built it, before it merged.

Files: `world/apr.rs` (all of it), `world/ncaa.rs` (`ProgramEra::apr`, `banned`, `cut_in`, `practice_cut`), `training/rules.rs` and `training/week.rs` (the practice penalty), `world/bowls.rs` (`by_rate`), `crates/afm-game/src/lane_compliance/progress.rs` (the screen).

## What it counts

- Who has it? FBS and FCS programs, from the 2003-04 school year (`counts`, `FIRST_YEAR`). Division II's Academic Success Rate carries no team penalty, and Division III, the NAIA and the junior colleges have no such rate.
- Who is counted? Every scholarship man on the roster at a term's census date: about September 7 for the fall (`fall_census`), January 27 for the spring (`spring_census`). Where a school gives no athletic aid (the Ivy League, the Pioneer League, the academies) its recruited men count. A man with his degree and no season left is out (`open`).
- What can he earn? Two points a term: one for his grades, one for coming back or graduating. The rate is the points earned over the points possible, times 1,000 (`points`, `Year::rate`).
- When is the grades point earned? In the fall for 6 hours passed (`fall_grades`); in the spring for being eligible in the fall, summer school included (`spring_grades`, `camp_grades`).
- When is the other point earned? At the next census (`came_back`): back at his school, on the team or off it, or graduated. A graduate student's return isn't counted since 2020-21. A mission or service takes the point out of the count.
- What does a transfer cost? Nothing when he was eligible: the lost point comes out of the count (`excused`). From 2007-08 to 2019-20 he also needed a 2.6 GPA; before 2007-08 every transfer cost a point. To a junior college he needed a 3.3 until 2025-26. One who failed costs both points.
- And a man who leaves for the pros? Nothing if he was eligible and has signed by the next September; else a point (`close`).
- Seniors whose last season is over? Most stay for the spring and are counted for it, their grades drawn as a term's are, and graduate in May at the rate everyone does (`commencement`, `college::may_chance`). At the typical school a B student without his degree leaves in January 22 times in 100 (35 when clubs are looking at him, to train), and another 22 in 100 stop going to class in the spring (`DRIFTS`, `TRAINS`, `SPRING_STOPS`). A fifth-year man without his degree in May earns nothing for the term; 60% of the fourth-year ones come back for the fall (`FIFTH_YEAR`).
- A man who quits football? 35 in 100 leave school too (`QUITS`). One hurt out of football keeps his aid and nearly always stays.
- What moves those chances? His grades and his school's academic support against its division's typical school (`Help::adrift`): a school a tenth under it loses 1.8 times as many, and a university as selective as Stanford a fifth as many (`SCHOOL`, `SELECTIVE`). This is most of what sets one program's rate apart from another's.
- What about his last term's classes? A man who leaves for good without a degree had mostly stopped going: 85 in 100 fail it, so he costs both points; 30 in 100 of those training for the draft (`LAST_TERM`, `PRO_LAST_TERM`).
- When does a year close? At the fall census after it: the year's points, and the names of the men who cost points, kept for five years (`close`, `keep_names`).

## The ruling

- When? The third Tuesday of May (`notice_day`), for the season that follows, on the four school years that ended the summer before (`notices`, `numbers`). May 2026 rules the 2026 season on 2021-22 to 2024-25.
- The line? 930 over four years (`below`). For 2012 and 2013 it was 900, or 930 over two years; for 2014, 930 or 940. Fewer than three years of points: no ruling. Three years, or a squad so small that four years hold fewer than 240 points: judged on the best the rate could be at 95% (`squad_size`).
- The first time under it? No postseason, and in season 16 hours a week for 20 and two days off for one (level 1). Again: also no spring practice or spring game the next spring, and 4 hours a week in winter for 8 (level 2). Three clean years wipe the level (`carried`). Real rules had a third level from 2012 to 2015; it isn't built.
- What saves the postseason? (`rule`, `Relief`) For a repeat team, 950 over the last two years, which also keeps it at level 1. For the fifth of FCS programs with the least money (`poor`): once, graduating half its men; twice in five years, a rate that is getting better. For anyone once in five years: a waiver, when the newest year is 945 or better and 10 better than the one before.
- The pandemic? No penalties for the seasons 2021 to 2023, and nobody lost a postseason in 2020 or 2024.
- Before 2012? (`old_rule`, seasons 2006 to 2011) Under 925 a team lost a scholarship for each man who left ineligible, at most 9 (6 in the FCS). Under 900 the years in a row counted: a warning, then practice, then the postseason.

## What reads it

- The postseason: `ProgramEra::banned`, so the standings, the bowls, the playoffs, your boss's goals and a job's file treat it as any ban (`infractions/arrive.rs`, `closed_through`, `running`).
- Practice: each program under a penalty has its own year (`week::program_frame`, `Frame::cut`) and rule book (`Book::cut`). A plan is cut to fit, AI and yours alike. Growth reads the lost work against a full week (`Frame::whole`): a level 2 spring week gives the technique families 15% of a full one's work. A staff's own season week runs 15 of the 20 hours with two days off, so level 1 cuts only a plan longer than that. An open career's forecast of a skill reads the same weeks (`training/seat.rs`, `instruction_projection`).
- Five-win teams (`bowls::by_rate`): since the 2015 season they fill the last bowl places by the rate, the best first. From 2026 a bowl's own league may first send one of its own at 930 or better. Before 2015, and for a team without a rate, the committee's order.
- Other code reads the rate through `apr::public_rate` (the last May's), `apr::notice` (a season's ruling), `apr::forecast` (the next one as it stands) and `apr::loses_spring`.

## What you see

- Compliance, the Progress rate tab: the last ruling and what it costs, the next as it stands, year by year, and who cost points and why. "Your risks" lists a penalty in force.
- A letter from academics when the ruling costs something (it stops the clock) or the rate is under 940, and one in September when the year's count leaves you under 940. Otherwise a line in the recap.
- A world or save from before this has no points. The count starts at the next census and the first ruling comes after three years; the tab says which May (`first_ruling`).

## How close it is

Measured on 2026-12-25 with `grades_check world <file> <days>` on a small world (seed 877, scale 0.02, stand-in games). Every size named here is proposed, not confirmed.

| | World, 2025-26 | Real, 2020-21 to 2024-25 |
|---|---|---|
| FBS rate | 973 | 962 to 977, average 971 |
| FCS rate | 963 | 950 to 964, average 959 |
| FBS grades points, return points | 977, 974 | 967, 972 (four years) |
| FCS grades points, return points | 972, 959 | 955, 960 (four years) |

The year after reads 10 to 18 higher: from 2026 every player has five seasons in five years, so for one year almost nobody runs out of football. Before the sizes were set the world stood at 984 to 990: men who left school for good still passed their last classes. The grades of men on the team weren't touched, so a few more points for grades are lost in real life than here.
