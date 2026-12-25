# Open development played on for seasons (Gen 2), measured

2026-12-24, thread "Integrate Gen 2 player development". Two reads. First the build as Cain tuned it that day, topic by topic (`docs/design/gen-2-decisions.md`, D13 to D16). Below it Codex's build before the tuning, the read that started it. Measures only: nothing here changes the game.

## The build today

### A whole class, 250,000 boys each way

`open_class` (`crates/afm-tools/src/bin/open_class.rs`): the same boys from 14 through high school, college, the draft and their pro careers, once with a standard career's hidden ceilings and once without.

Four classes, seeds 2026 to 2029, on the sizes of 25 December, standard | open:

| Level and age | Overall | One in a hundred | His skills | His body |
| --- | --- | --- | --- | --- |
| High school, 14 | 24.1 / 24.3 | 34.9 / 37.3 | 20.3 / 20.7 | 31.6 / 31.4 |
| High school, 17 | 29.9 / 30.1 | 46.1 / 46.5 | 25.5 / 25.7 | 39.6 / 39.4 |
| College, 18 | 43.9 / 44.8 | 56.5 / 57.4 | 39.0 / 40.6 | 54.9 / 54.0 |
| College, 20 | 48.8 / 49.3 | 64.1 / 64.9 | 44.7 / 45.6 | 58.2 / 57.7 |
| College, 22 | 51.7 / 51.6 | 67.0 / 68.3 | 48.3 / 47.9 | 59.4 / 59.6 |
| NFL, 22 | 69.4 / 70.8 | 82.7 / 82.4 | 66.8 / 71.2 | 76.3 / 73.8 |
| NFL, 24 | 70.7 / 72.1 | 84.2 / 84.2 | 68.5 / 72.7 | 76.7 / 74.2 |
| NFL, 28 | 74.7 / 76.1 | 88.8 / 87.9 | 73.7 / 78.1 | 77.7 / 74.5 |

- **The level holds.** In high school and college the two classes are within a point of each other at every age. From 18 on the best one in a hundred are about a point better in the open one.
- **Pros are about 1.5 points better.** A pro keeps learning and nothing stops him, so 20% of pro seasons are at 80 or better against 12%. At 90 and over it's the same (0.7%).
- **Pros win more by skill and less by body** (4 points up, 2 to 3 down). In the standard class the better athlete is also the more skilled man (a correlation of 0.3 in the NFL). In the open one it's the other way round (-0.25 to -0.35): what a man learns no longer follows his body, so an average athlete who learns his job makes a club.
- **The best 14-year-olds stand out more** (one in a hundred 2.4 points higher), and by 17 it's half a point: the past fades.
- **A late start is made up.** Skills at 14 run from 24.7 (began at 5 to 7) to 16.9 (began at 14). At 21 they are 48.1 and 47.3.
- **Late risers are real.** On the star ratings the world uses, 19 of 100 draft picks were recruits with two stars or fewer, 16 in the standard class (measured on the sizes of the evening before). In the real 2026 draft it was 50 of 257, 19 of 100 ([On3](https://www.on3.com/nfl/draft/2026/draft-by-stars/)). Five-stars drafted: 53 and 64 of 100, real [63](https://www.on3.com/rivals/news/on3-data-reveals-5-star-recruits-have-63-draft-rate).
- **Every position keeps its share.** No spot is more than half a point off among high school seniors (quarterbacks 5.8% in both) or more than a point off in the draft (quarterbacks 6.2%, 6.4% in the standard class; edges 12.0% and 11.0%).
- **Fewer men change position:** 4.5% of college men play a spot they didn't play in high school, 8.8% in the standard class. Skills his old job never used stay near where they were at 14, so his staff sees a bigger step back and moves fewer men. Those who do move start 1.3 spreads behind the others there in the new job's skills, 1.1 in the standard class.
- **Kickers and punters arrive rawer:** at 21 in FBS they are 5 and 4 points below the standard class's.

### Whole seasons, every team

SEASONS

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
