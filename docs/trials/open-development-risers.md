# Late risers, position changes and small-college stars in an Open career

2026-12-25 and 26, thread "Measure Gen 2 on a full world". Cain agreed on 25 December to read these on a full world before anything changed. The causes were traced after it, and the two fixes built that night under his proxy. Every size here is proposed, not confirmed.

How it's read: `open_check` plays one full-size world twelve seasons from 1 January 2026, once under each rule, with nobody touching anything and games on the stand-in. `men.csv` keeps every man on every team each January and September, with his stars, his spot and his pick, and `tools/gen2/risers.py` reads it (the Draft check workflow, `growth`, then `risers` on the run). The first four drafts are men who grew up under the old rule, so an Open career is read on its last four, 2034 to 2037.

## What the worlds said before the fixes

| In 100 | Real | Standard, seeds 421 and 431 | Open, seeds 421 and 431 |
| --- | --- | --- | --- |
| Draft picks who signed on two stars or fewer | 14 to 15 | 9.8 and 7.4 | 9.2 and 5.0 |
| Bottom fifth of freshmen at the usual senior's level four Januaries on | not known | 6.2 and 6.0 | 0.9 and 0.9 |
| Returning college men who change position group, a year | 4.4 to 6.3 | 2.3 and 2.4 | 1.0 and 1.1 |

Real picks by stars are On3's for the drafts of 2017 to 2026.

- **Late risers were missing, and it wasn't luck.** A freshman from the bottom fifth almost never caught the usual senior. What the stars said on signing day hardly moved again.
- **Half as many men changed position,** most of all once the first classes had left.
- **Small-college stars are not a fault.** An Open career has about 1.8 times as many men over the small colleges' star mark as a standard one, but fewer of them are drafted from below the FBS (3.6 of 100 picks against 4.8 on seed 421) and real football drafts more, about 6 or 7. They are good for their level and stay there. Nothing was changed for them.

## Why

**Late risers: the order of a class was settled at 14.** With no dice and no hidden ceiling, two boys at one school part ways by their own hours, and those came from a fixed number, his drive, that counted as much at 14 as at 20. The boys who worked were already ahead at 18 and pulled further away every year. In a class of 250,000 a man's level at 18 told his level at 21 with a correlation of 0.87, against 0.78 in a standard class.

**Position changes: a man who moved was never taught his new job.** Everyday work teaches the skills his job uses. A skill only the new spot asks for began near nothing and grew at the same pace as anyone's, so he never caught up, and his staff, reading the same forecast, left him where he was.

## What was tried and dropped

Each ran on two classes of 250,000 boys beside a standard class.

| Idea | What it did |
| --- | --- |
| Teach a man more the further he is behind | Fewer stars at the top and no more risers |
| Best and worst staffs further apart | Nothing: bad and good freshmen are at the same schools |
| His hours swing from year to year at random | Nothing: the swings cancel out over four years, and it's a dice roll |
| News in his life moves his hours more | Too few men, no difference |

## What was built

1. **His habits show once he leaves home** (`training/hours.rs`, `SHOWS`). A high schooler lives at home and his school runs his week, so his own drive counts little there. At college the hours are his and it counts most. A pro's job brings the lazy ones back toward the rest. The usual gap between two typical players goes from 20% everywhere to about 6% in high school, 30% at college and 20% in the NFL. **This changes a size Cain agreed on 24 December.**
2. **A fighter stuck on the bench works more** (`CHIP`). A man far behind at his spot used to work less, whoever he was. Now his competitiveness beside the usual man of his level decides: the usual man still loses a little heart, a real competitor stays late, and his page says so.
3. **A new job is taught** (`new_job.rs`). For three years after a move his staff teaches him the skills his new spot asks for and his old one didn't, more the less the two jobs have in common, and it counts on that when it weighs the move.
People do settle with age: the order of a trait holds less from year to year in the teens than later (Bleidorn et al., Psychological Bulletin 2022, read from its abstract only).

On the class of 250,000 with all three at their first sizes (own hours 40% apart at college, college taught 4% slower), and the playstyle rule under them:

| | Standard | Open before | Open now |
| --- | --- | --- | --- |
| Bottom fifth of freshmen at the usual senior's level, in 100 | 10.7 | about 5 | 10.9 to 11.0 |
| Level at 18 against level at 21, correlation | 0.78 | 0.87 | 0.79 |
| The typical FBS man at 21 | 56.9 | 57.2 | 56.1 |
| Men who peak at 80 or better | 40 | 17 | 12 to 14 |
| Changed position group, in 100 a year, staffs willing to move a man for less than the class test's own bar | 0.5 | 0.2 | 1.1 to 1.2 |

A class test has one coach for each boy, no depth charts and no weekly job, so its shares are not a world's, least of all the stars' (a world's twelfth January had 31 of them in the NFL against 28 and 42 in two standard careers). The world decides.

## What the first worlds with the fixes said

Twelve seasons, both fixes at their first sizes. The first two worlds ran on the playstyle rule's earlier sizes and the third on its final ones, and they agree.

| In 100 | Real | Before, seeds 421 and 431 | With the fixes, 421, 431 and 421 again |
| --- | --- | --- | --- |
| Draft picks who signed on two stars or fewer | 14 to 15 | 9.2 and 5.0 | 17.6, 13.2 and 17.1 |
| Five-stars drafted within five years | 63 | 60.6 and not read | 45.5, 45.1 and 48.2 |
| Bottom fifth of freshmen at the usual senior's level | not known | 0.9 and 0.9 | 2.9, 2.8 and 2.8 |
| Returning college men who change position group, a year | 4.4 to 6.3 | 1.0 and 1.1 | 3.1, 3.1 and 3.2 |

Late risers were there and so were position changes, and the worlds showed two things the class test couldn't:

- **College players ended 1.7 points under a standard career's at FBS,** 1.2 at FCS and 0.8 at the small colleges. Not the pace: a benched man's competitiveness was read against what the men who dress have, which is above most of a roster, so nearly every man behind a starter counted as short of fight and let his work go. The usual man on the bench lost a third of his hours in place of a tenth. He is read beside the usual man of his level now, every Monday, as his drive is (`hours.rs`, `usual_fire`). A class has no depth charts, so it couldn't show there.
- **Too few five-stars made it** and slightly too many men without stars. Own hours went from 40% between two typical college men to 30% (`SHOWS`, 1.6 in place of 2).

What the recruiting services get wrong was tried too: reading boys 40% worse put 20 of 100 picks at two stars or fewer. It isn't needed and it would have changed standard careers, so it was dropped.

## The quick worlds stopped telling about drafts

The combined draft grade merged that morning (PR 1670). It reads what college games show, and games on the stand-in show nothing, so an Open career played on them drafts almost blind: on seed 431, 52 of 100 picks had signed on two stars or fewer, 15 of 100 five-stars were drafted and the NFL's average fell from 75 to 72. A real career plays every game and isn't touched. `open_check` can now play the college and NFL games and leave the high schools on the stand-in (`college`; the workflow's `games`), which fits eleven seasons in a run.

Those two worlds still told where the colleges stand with the bench fix: 0.9 under a standard career at FBS, 0.7 at FCS and 0.4 below, all with college taught 4% slower, a size set before the bench fix to hold the levels down. It is taken back: college teaches at the pace it did before.

## The freshmen arrived a little weaker

Worlds that played every game (four, seven or eight seasons on seeds 421 and 431, before the last changes) showed what the quick ones hid: from the classes of 2030 on, FBS men stood 1.8 points under a standard career's, FCS men 1.8 and the small colleges 1.3. `risers.py` reads every level by years since high school now, and the gap was there on the first January after high school.

- **Not the position changes.** A man who changed spots stands about as far behind as one in a standard career does (FBS 2.7 points beside his class three years on, 1.4 there), and they are 16 of 100 men, so they cost a level 0.2.
- **It was the first fix.** With each part switched off in turn on the same class of 250,000, only high school's share of the own hours moved it: men signed by colleges stood at 43.25 at 18 with it and 44.13 without. The boys who worked used to pull ahead in high school, and they are the ones colleges sign. Counting their hours less there took almost a point off the best boys while the average hardly moved.
- **The fix is where it starts:** a high school teaches about 5% faster (`pace`, 0.835 in place of 0.795). The same class arrives at 43.85 beside a standard class's 43.92, and the usual boy of 17 stands at 29.9 beside 30.0.

## The final sizes

Both fixes at their final sizes, high schools teaching 5% faster, and everything main had by the evening of 26 December except the running backs' ageing, the linebackers' share of the back and the refitted usual man (each changes standard careers the same way). Two worlds, eleven seasons each, college and NFL games played (Draft check runs 51963744992 and 51963761780), beside the two standard careers.

| In 100 | Real | Standard, 421 and 431 | Open, 421 and 431 |
| --- | --- | --- | --- |
| Draft picks who signed on two stars or fewer, drafts 2030 to 2036 (2037 for the standard ones) | 14 to 15 | 10.1 and 8.5 | 14.5 and 10.3 |
| The same, the last three drafts (four) | 14 to 15 | 9.8 and 7.4 | 12.8 and 8.1 |
| Five-stars drafted within five years | about 50 on the count the world uses | 62.1 and 59.2 | 52.6 and 48.1 |
| Bottom fifth of freshmen at the usual senior's level | not known | 6.2 and 6.0 | 2.3 and 2.4 |
| Returning college men who change position group, first five falls | 4.4 to 6.3 | 2.9 and 2.9 | 4.5 and 4.6 |
| The same, later falls | 4.4 to 6.3 | 2.3 and 2.3 | 2.7 and 2.8 |

A single draft ran from 6 to 20 in 100 and the two seeds sit 4 apart, so luck is still large here. The two together stand at 12.4, a standard career at 9.3: most of the way to real, not all of it.

**Five-stars.** The 63 in 100 the earlier sections compare with is counted on about 33 five-stars a class. The world hands out ESPN's 46 on average (`recruiting.rs`, `SERVICE_TIERS`), which reaches further down the class, and the game's own mark for those is about half (`PRO_HOPE`). On that count the Open careers are at real and the standard ones about 10 over it.

| The usual man at the last January | Standard, 421 and 431 | Open, 421 and 431 |
| --- | --- | --- |
| High school | 27.7 and 27.7 | 27.7 and 27.7 |
| FBS | 55.0 and 54.9 | 55.1 and 54.9 |
| FCS | 48.9 and 49.2 | 48.8 and 49.0 |
| Small colleges | 45.9 and 45.8 | 46.2 and 46.2 |
| NFL | 75.1 and 75.0 | 75.4 and 75.4 |

Every level ends within half a point of a standard career's. On the way the NFL dips to 73.6 in the fifth January (standard 74.8 and 75.0) and is back by the eighth.

**Small-college stars are not short.** Men at or over the first January's best one in a hundred, a year over the last four Januaries: FCS 229 and 256 (standard 158 and 163), the small colleges 1,001 and 1,053 (593 and 659), FBS 321 and 312 (168 and 196). Of 100 picks 2.0 and 2.9 were last at an FCS school and 3.6 and 1.8 below it in the last three drafts (standard 2.9 and 2.6, 1.9 and 2.2; real about 6 to 7 for both together).

**One focus** still takes a skill from 45 to 71 in four college years, two at once to 64.

**What is left:** position changes fall by half once the classes that were there on the first day have left, in both kinds of career. The staff's bar for a move (`world/season.rs`, `reconsider_positions`) is where to look; it changes standard careers too, so it is its own piece of work.
