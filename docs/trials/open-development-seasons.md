# Open development played on for seasons (Gen 2), measured

2026-12-24 and 25, thread "Integrate Gen 2 player development". Two reads. First the build as Cain tuned it, topic by topic (`docs/design/gen-2-decisions.md`, D13 to D16), with the long world that set its sizes once more. Below it Codex's build before the tuning, the read that started it. Measures only: nothing here changes the game.

## The build today

### Twelve seasons, every team

`open_check` on one full-size world (seed 421): an FBS career from 1 January 2026 to 1 January 2038 with nobody touching anything, once under each rule, games on the stand-in (the Draft check workflow, `growth`). Every player on every team is read each New Year.

| Overall, open minus standard | 2027 | 2028 | 2029 | 2030 | 2031 | 2032 | 2033 | 2034 | 2035 | 2036 | 2037 | 2038 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| High school | -0.1 | 0.0 | 0.0 | +0.1 | +0.2 | +0.2 | +0.2 | +0.1 | +0.2 | +0.2 | +0.2 | +0.2 |
| FBS | -0.2 | -0.2 | 0.0 | -0.2 | +0.1 | +0.4 | +0.3 | +0.3 | +0.7 | +0.7 | +0.6 | +0.6 |
| FCS | -0.2 | -0.3 | -0.3 | -0.1 | +0.1 | +0.5 | +0.6 | +0.5 | +0.8 | +0.8 | +0.7 | +0.6 |
| D2, NAIA, D3, JUCO | -0.2 | -0.2 | -0.2 | 0.0 | +0.5 | +0.7 | +0.8 | +1.0 | +1.0 | +1.0 | +0.9 | +1.0 |
| NFL | -0.3 | -0.3 | -0.1 | -0.3 | -0.3 | +0.2 | +0.4 | +0.5 | +0.4 | +0.6 | +1.0 | +0.9 |

| After twelve seasons, standard and open | Everyone | Best tenth | One in a hundred | Stars | Gain a year |
| --- | --- | --- | --- | --- | --- |
| High school | 27.6 and 27.8 | 35.8 and 36.8 | 44.1 and 45.1 | 9,754 and 10,718 | +2.06 and +2.01 |
| FBS | 55.1 and 55.7 | 65.1 and 66.3 | 74.1 and 74.5 | 172 and 199 | +2.84 and +2.70 |
| FCS | 49.2 and 49.9 | 58.0 and 59.1 | 64.8 and 65.7 | 168 and 275 | +2.58 and +2.41 |
| D2, NAIA, D3, JUCO | 45.7 and 46.7 | 53.2 and 54.4 | 59.5 and 61.0 | 496 and 990 | +2.23 and +2.07 |
| NFL | 75.3 and 76.2 | 84.1 and 83.8 | 90.8 and 90.4 | 42 and 31 | +0.45 and +0.40 |

Stars are the men at or above the mark their level's best one in a hundred reached on the first day.

- **Every level stands where the standard game puts it,** within a point in every season. Two standard careers on this world, played on two builds of the same day, ended up to 0.6 points apart themselves.
- **About as many stars.** 31 in the NFL (28 and 42 in the two standard careers), 199 at FBS (178 and 172), 275 at FCS (267 and 168), a tenth more in high school. Only the small colleges have more, 990 against 588 and 496.
- **Every position is within 3 points at every level.** The widest in the NFL: safeties +3.0, tight ends +2.5, linebackers +2.3, receivers +2.2, edge rushers -1.1.
- **Pros win more by skill and less by body.** After twelve seasons a pro's body is 3.8 points under a standard league's (FBS 1.7, FCS and small colleges about 1), and his 56 taught skills together are 3.3 under: he has the skills his job asks for and fewer of the others. The rating counts a body for less than games do, so clubs that judge by it keep the better skill. Clubs that judge by what wins games are step 2 of the value model (`docs/design/value-model.md`), agreed and not built.
- **A draft tells a little less.** Three years on, its order goes with how good the men turned out by 0.50, by 0.59 and 0.62 in the standard careers. The first round's men stand at 80.6 (81.5 and 81.7), the later rounds' at 74.8 (74.2). No club can read a ceiling any more.
- Before that, three worlds over three seasons (seeds 421, 431 and 451, on the sizes of the morning of 25 December): no level more than 0.2 points apart.

**It wasn't so at first.** On that morning's sizes the levels matched for five seasons and then climbed. By the twelfth January FBS and FCS men stood 2.1 points over a standard career's, small colleges' 2.4 and pros 3.5, with more than twice as many stars (442 against 178 at FBS, 64 against 28 in the NFL). Two causes, each fixed where it starts:

- **A man's own hours counted beside a man of middling drive.** Whoever works harder learns more, so the hard workers are the ones who reach college and the NFL, more so with every class that grew up this way. In the twelfth January the usual pro's own hours were worth 38% more learning than a middling man's, and college men's about 15%, so whole levels learned faster and faster. His hours count beside the usual man of his own level now, read every Monday (`training/hours.rs`, `usual`). The 20% between two typical players stays.
- **Boys already in high school on the first day fell short at the top** when they reached college, four and five seasons in: a standard start keeps part of their talent for later, and an open career never gave it to them. They get that part now (`roots.rs`, `keep_promise`).

The sizes by level were set again on it (`open_learning.rs`, `pace`), and one focus is 4.6 points a year in place of 5.25, so a skill still goes from 45 to about 70 in four years and two at once to about 63 each.

### A whole class, 250,000 boys each way

`open_class` (`crates/afm-tools/src/bin/open_class.rs`): the same boys from 14 through high school, college, the draft and their pro careers, once with a standard career's hidden ceilings and once without. Four classes, seeds 2026 to 2029, standard | open:

| Level and age | Overall | One in a hundred | His skills | His body |
| --- | --- | --- | --- | --- |
| High school, 14 | 24.1 / 24.4 | 35.0 / 37.7 | 20.4 / 20.7 | 31.6 / 31.4 |
| High school, 17 | 30.0 / 29.9 | 46.3 / 46.5 | 25.6 / 25.2 | 39.7 / 39.4 |
| College, 18 | 43.9 / 44.6 | 56.6 / 57.1 | 39.1 / 40.0 | 54.9 / 54.3 |
| College, 20 | 48.9 / 48.6 | 64.2 / 64.1 | 44.8 / 44.0 | 58.1 / 58.0 |
| College, 22 | 51.7 / 50.2 | 67.1 / 66.4 | 48.4 / 45.3 | 59.3 / 59.8 |
| NFL, 22 | 69.4 / 69.3 | 83.2 / 80.5 | 66.9 / 68.5 | 76.2 / 73.1 |
| NFL, 24 | 70.6 / 70.1 | 84.6 / 81.2 | 68.5 / 68.9 | 76.3 / 73.9 |
| NFL, 28 | 74.4 / 73.5 | 89.7 / 85.5 | 73.6 / 73.1 | 77.2 / 72.7 |

- **The class tool reads seniors and pros low.** It has no calendar and no real teams. Beside a standard class it puts 22-year-olds in college 1.5 points and pros about a point lower, where the long world finds them up to 1.5 points higher on the same sizes. High school agrees. The long world is the measure for the levels; the class shows how a man grows.
- **The best 14-year-olds stand out more** (one in a hundred 2.7 points higher), and by 17 it's 0.2: the past fades.
- **A late start is made up.** Skills at 14 run from 24.8 (began at 5 to 7) to 16.9 (began at 14). At 21 they are 46.1 and 45.2.
- **An average athlete who learns his job makes a club.** In the standard class the better athlete is also the more skilled man (a correlation of 0.3 to 0.45 in the NFL). In the open one it is the other way round (-0.3 to -0.4): what a man learns no longer follows his body.
- **Fewer men change position:** 6 of 100 college men play a spot they didn't play in high school, 10 in the standard class, where a hidden ceiling tells the staff who would be better elsewhere.
- **A big arm and a big leg come with the skill**, as in the standard class (a correlation of about 0.65 at 14). Before the fix of 25 December they didn't: many passers reached the pros with a weak arm, and kickers and punters came 4 to 5 points short.
- **Late risers** (measured on the sizes of the evening of 24 December, on the star ratings the world uses): 19 of 100 draft picks were recruits with two stars or fewer, 16 in the standard class. In the real 2026 draft it was 50 of 257, 19 of 100 ([On3](https://www.on3.com/nfl/draft/2026/draft-by-stars/)). Five-stars drafted: 53 and 64 of 100, real [63](https://www.on3.com/rivals/news/on3-data-reveals-5-star-recruits-have-63-draft-rate).

### Games, once everybody in them grew up this way

The long worlds' own teams, `match_check` on the world as it stood on 1 January 2031, 2036 and 2038 (400 games a level, the Draft check workflow plays them once the seasons are done). Points a team, standard | open:

| | 2031 | 2036 | 2038 | Real |
| --- | --- | --- | --- | --- |
| NFL | 22.7 / 22.1 | 22.6 / 21.5 | 23.0 / 22.4 | 22.5 |
| FBS | 24.8 / 25.5 | 25.2 / 24.9 | 25.6 / 24.6 | |

**Games stay real.** In 2038 the open NFL gains 5.7 net yards a dropback and 4.9 a run (standard 5.9 and 4.5) with 2.2 sacks and 0.9 interceptions a team; FBS teams gain 6.2 and 5.1 (6.4 and 5.3).

The league the engine's tools play by default reads an open NFL too low: 20.3 points a team against 24.7 (`AFM_OPEN_LEAGUE=1 match_check`, 400 games; FBS 26.3 and 26.8, high school 21.9 and 22.0). Its men come from one class of 250,000 boys, and once a body no longer decides who makes it, one class holds too few good quarterbacks and running backs for 32 clubs: that league's starters there stand 4 to 5.5 points short, the long world's don't. Read an open league on a world that grew up that way.

That league still found three real faults on 24 December, when it scored 17.8, each fixed where it starts:

- **A strong arm no longer came with the skill.** At 14 a standard class's better passers also throw the farthest (a correlation of 0.63); in the open one it was 0.32, and none at all for kickers and punters, so many passers reached the pros with a weak arm. The boy who throws or kicks the farthest gets the job and the work again (`roots.rs`, `gifts`).
- **The last steps to the top were too cheap.** 1 in 80 of the pros' key skills stood past 99, none in a standard league. A point above 70 costs more work now (`open_learning.rs`, `SCALE`).
- **Nobody taught the few skills the games ask of a spot beside its rating**: a receiver's blocking and hand use, a passer's and a tight end's running (`BESIDES`).

## Codex's build, before the tuning

The proposals at the end were answered in the four topics.

### The question

Codex tested the Gen 2 build player by player and week by week. Its own notes leave one thing open, what happens to whole teams over seasons: "The proposed price could underdevelop players with few recorded tasks. Check the actual weekly gain […] before making a rollout decision" (`docs/design/gen-2-decisions.md`, 23 December). This is that check.

### How it was run

- **All teams.** `open_check <world> standard` and `open_check <world> open` (`crates/afm-game/src/bin/open_check.rs`) on the world Codex's own tests use (seed 7, scale 0.05). The same college career starts on 9 February 2026 in both, once with the switch off and once with it on, and plays on with nobody touching anything. Games are on the stand-in. Every 1 January it reads every player.
- **One coach's year.** A second open career with priorities set on all 96 of his men (half of them one, half two), played to 1 January 2027, and the first 40 of those plans in a standard career, played 380 days.
- **Read one arm against the other, never against real life.** A 0.05 world has a twentieth of the players.

### What it found

#### 1. The body is the same

A year's gain in the 12 body ratings (nine physical ones and arm, kick and punt power) is within 0.1 of a point in both arms, at every level and age. The physical limits hold.

#### 2. In open careers players barely improve, on every team

A year's gain of the men who were there the year before:

| | Overall, standard | Overall, open | Each of his 56 taught skills, standard | Open |
|---|---|---|---|---|
| High school | +1.9 to +2.0 | +0.7 | +0.9 | -0.2 |
| FBS | +2.3 to +2.4 | +0.5 | +1.2 | -0.1 |
| Colleges below FBS | +1.8 to +1.9 | +0.4 | +0.9 | -0.2 |
| NFL | +0.1 to +0.5 | -0.2 to 0 | 0 to +0.2 | -0.2 to -0.3 |

What an open career still gains comes from the body. So the whole country gets weaker, season after season:

| Overall, open minus standard | 1 Jan 2027 | 1 Jan 2028 | 1 Jan 2029 | On 1 Jan 2029, standard and open |
|---|---|---|---|---|
| FBS, everyone | -1.8 | -3.7 | -5.6 | 43.2 and 37.6 |
| FBS, age 22 | -1.4 | -3.2 | -5.4 | 46.8 and 41.4 |
| Colleges below FBS | -1.4 | -3.0 | -4.6 | 38.1 and 33.5 |
| High school, age 18 | -1.2 | -2.5 | -3.7 | 30.4 and 26.7 |
| NFL, everyone | -0.4 | -0.9 | -1.8 | 63.1 and 61.2 |
| NFL, age 24 | -0.8 | -1.9 | -4.1 | 58.6 and 54.5 |

The best fall with the rest: the top tenth of FBS players starts at 53.3 in the standard career after three seasons and at 47.2 in the open one. In the NFL older men keep their jobs because young ones no longer pass them: 193 thirty-year-olds against 165.

#### 3. Your own coaching gains less than in a standard career

The same men with the same priorities, without those who had a slump. The two rows are different men and skills, so read across, not down:

| | Standard, one football year | Open, one football year |
|---|---|---|
| One priority all year (15 skills) | +1.8 | +1.3 |
| Two priorities, each (28 skills) | +3.1 | +0.7 |
| Every other taught skill | +1.3 | 0.0 |

#### 4. Why

- **Only the priorities teach.** A standard year adds about 58 points over a college player's 56 taught skills: the year's growth, team practice, meetings, snaps and what his games show. Open development switches all of that off for these skills and pays for the one or two priorities.
- **The priorities pay little.** A full year is worth 2.7 points below a rating of 60 (`open_learning.rs`, `TRIAL_YEAR_UNITS`, marked "Proposed smoke-build price"). Codex's calendar check gives a starting receiver 2.2 of them.
- **Codex's own example had two parts.** 2.05 points a year in every skill a player uses, and 4.65 to steer. A receiver at 45 got to 54 with ordinary work and to 70 with one focus in four years (`docs/design/gen-2/history.md`, correction 2). The build has the second part only, at 2.7. The same receiver stays at 45, or gets to 54 with one focus all four years.

#### 5. A slump never heals

About 6 players in 100 have a slump in a year (`development.rs`, `slump_chance`). It takes 2 to 6 points off every skill, on purpose: in a standard career the room under his ceiling stays, so he grows back over the next years. An open career has nothing that gives them back. In the open year a slump cost a player about 215 points over his 56 skills, and a player without one gained 1.3. That is why the average falls. Decision D07 asks to keep "hot stretches, slumps and recovery": the recovery is missing.

Every skill that games test also loses a quarter point a year, the average of those slumps (`development.rs`, "Item 14"). In a standard career the growth from games pays it back. In an open one games teach nothing.

### Proposals (answered since)

1. **Give everyday work its share.** Each attended week also teaches every skill his job uses, for every team, starting from Codex's example: 2.05 points a year for a full year's work, 4.65 to steer.
2. **Give pros a smaller size of it,** set by measuring. Codex's size lifts them too far.
3. **Let slumps heal.** A slump's points on taught skills come back over the next year, as lost sharpness already does (`training/prep.rs`). The yearly quarter point comes off for skills that games don't teach.

An estimate of the first one, not a test. It adds Codex's sizes to what the open year gave the same men, on the build's own cost curve, at 80% to 95% of the year attended:

| Overall a year from taught skills | Standard | Open, as built | Open with everyday work |
|---|---|---|---|
| High school | +1.4 | 0.0 | +1.4 to +1.7 |
| College | +1.9 | +0.1 | +1.4 to +1.7 |
| NFL, up to 25 | +0.7 | 0.0 | +1.1 to +1.4 |
| NFL, 26 to 29 | +0.3 | 0.0 | +1.1 to +1.3 |
| NFL, 30 and over | -0.4 | -0.4 | +0.7 to +0.9 |
