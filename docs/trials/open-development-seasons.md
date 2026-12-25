# Open development played on for seasons (Gen 2), measured

2026-12-24, thread "Integrate Gen 2 player development". Two reads. First the build as Cain tuned it that day, topic by topic (`docs/design/gen-2-decisions.md`, D13 to D16). Below it Codex's build before the tuning, the read that started it. Measures only: nothing here changes the game.

## The build today

### A whole class, 250,000 boys each way

`open_class` (`crates/afm-tools/src/bin/open_class.rs`): the same boys from 14 through high school, college, the draft and their pro careers, once with a standard career's hidden ceilings and once without.

Four classes, seeds 2026 to 2029, on the sizes of 25 December, standard | open:

| Level and age | Overall | One in a hundred | His skills | His body |
| --- | --- | --- | --- | --- |
| High school, 14 | 24.1 / 24.3 | 34.9 / 37.5 | 20.3 / 20.7 | 31.6 / 31.4 |
| High school, 17 | 29.9 / 30.1 | 46.1 / 46.7 | 25.5 / 25.8 | 39.6 / 39.4 |
| College, 18 | 43.9 / 45.2 | 56.5 / 57.7 | 39.0 / 41.0 | 54.9 / 54.2 |
| College, 20 | 48.8 / 49.8 | 64.1 / 65.8 | 44.7 / 46.1 | 58.2 / 57.9 |
| College, 22 | 51.7 / 52.0 | 67.0 / 68.8 | 48.3 / 48.4 | 59.4 / 59.8 |
| NFL, 22 | 69.4 / 71.5 | 82.8 / 82.5 | 66.8 / 72.1 | 76.4 / 72.8 |
| NFL, 24 | 70.7 / 72.4 | 84.2 / 83.7 | 68.5 / 72.7 | 76.7 / 73.5 |
| NFL, 28 | 74.7 / 75.7 | 88.8 / 87.1 | 73.7 / 77.2 | 77.7 / 71.9 |

- **The level holds.** In high school and college the two classes are within about a point of each other at every age. From 18 on the best one in a hundred are one to two points better in the open one.
- **Pros are about a point better, the very best a little rarer.** 16% of pro seasons are at 80 or better against 12%, and 3 in 1,000 at 90 or better against 6 or 7. The best pros' single skills are as high as a standard league's (one in a hundred at 95 to 97), but few of them have the best body too.
- **Pros win more by skill and less by body** (4 points up, 3 to 6 down). In the standard class the better athlete is also the more skilled man (a correlation of 0.3 in the NFL). In the open one it's the other way round (-0.25 to -0.4): what a man learns no longer follows his body, so an average athlete who learns his job makes a club.
- **The best 14-year-olds stand out more** (one in a hundred 2.6 points higher), and by 17 it's half a point: the past fades.
- **A late start is made up.** Skills at 14 run from 24.7 (began at 5 to 7) to 16.9 (began at 14). At 21 they are 48.8 and 47.9.
- **Late risers are real.** On the star ratings the world uses, 19 of 100 draft picks were recruits with two stars or fewer, 16 in the standard class (measured on the sizes of the evening before). In the real 2026 draft it was 50 of 257, 19 of 100 ([On3](https://www.on3.com/nfl/draft/2026/draft-by-stars/)). Five-stars drafted: 53 and 64 of 100, real [63](https://www.on3.com/rivals/news/on3-data-reveals-5-star-recruits-have-63-draft-rate).
- **Every position keeps its share.** No spot is more than half a point off among high school seniors (quarterbacks 5.8% in both) or more than a point off in the draft (quarterbacks 6.1%, 6.4% in the standard class; edges 10.6% and 11.0%).
- **Fewer men change position:** 4.7% of college men play a spot they didn't play in high school, 8.7% in the standard class, where a hidden ceiling tells the staff who would be better elsewhere. Those who do move start as far behind the others there as in the standard class (1.0 and 1.1 spreads in the new job's skills).
- **A big arm and a big leg come with the skill**, as in the standard class (a correlation of about 0.65 at 14). Before the fix of 25 December they didn't: many passers reached the pros with a weak arm, and kickers and punters came 4 to 5 points short.

### Whole seasons, every team

`open_check` on three published full-size worlds (seeds 421, 431 and 451), an FBS career from 1 January 2026 to 1 January 2029 with nobody touching anything, games on the stand-in. Every player on every team is read each New Year, standard | open:

| Level | Gain a year | Season 1 | Season 2 | Season 3 | After three seasons, everyone | Best tenth | One in a hundred |
| --- | --- | --- | --- | --- | --- | --- | --- |
| High school | +2.02 / +2.01 | +1.93 / +1.83 | +2.05 / +2.07 | +2.07 / +2.14 | 27.6 / 27.7 | 35.7 / 36.4 | 44.0 / 44.1 |
| FBS | +2.76 / +2.75 | +2.75 / +2.64 | +2.79 / +2.78 | +2.74 / +2.82 | 54.6 / 54.4 | 64.8 / 65.4 | 74.5 / 75.1 |
| FCS | +2.47 / +2.39 | +2.47 / +2.32 | +2.49 / +2.40 | +2.45 / +2.43 | 49.3 / 49.1 | 58.3 / 58.9 | 65.1 / 66.1 |
| D2, NAIA, D3, JUCO | +2.18 / +2.15 | +2.09 / +2.02 | +2.22 / +2.18 | +2.22 / +2.25 | 45.2 / 45.0 | 53.2 / 53.4 | 59.8 / 60.4 |
| NFL | +0.40 / +0.26 | +0.38 / +0.14 | +0.40 / +0.28 | +0.43 / +0.37 | 75.0 / 74.9 | 83.7 / 83.5 | 90.5 / 90.6 |

- **Every level stands where the standard game puts it.** After three seasons no level is more than 0.2 points apart, the best tenth not more than 0.7.
- **The first season runs a little behind, the third has caught up.** Pros feel it most: +0.14 against +0.38 in the first year, +0.37 against +0.43 in the third. The likely reason is the slumps: their points come back over the next year, and on a career's first day there are none from last year to come back.
- **A few more college men stand out:** the best one in a hundred at 0.6 to 1.0 points higher, high school and NFL the same.
- **The draft tells as well as in a standard career.** Over nine drafts its order goes with how good the men turned out by 0.62 in standard careers and 0.62 in open ones, and the first round's men stand at 80.7 and 80.8.

Two of the standard runs stopped after their second or third season on two crashes of the main game that were fixed the same morning (PR 1597: a scout who had left his club, and a refused NIL deal at the arbiter). For seeds 431 and 451 the standard side is therefore the run of the build before; on seed 421, where both ran, the two are 0.02 points apart on average.

### Games, once everybody in them grew up this way

`match_check` on the test league, whose men come from a class (`afm_tools::league`), a standard one and an open one (`AFM_OPEN_LEAGUE=1`), 400 games a level, on the build of 25 December with that morning's engine lanes from main in it (the build before them gave the NFL 24.3 and 22.7). Points a team:

| Level | Standard | Open | Real |
| --- | --- | --- | --- |
| High school | 22.2 | 23.2 | |
| FBS | 26.4 | 26.8 | |
| NFL | 23.8 | 22.3 | 22.5 |

**Every level's games hold.** In the open NFL a pass gains 6.5 yards an attempt (standard 7.1, real 7.05) and a run 4.9 (4.6, real 4.5).

It wasn't so at first. On the sizes of the evening of 24 December the open NFL scored **17.8**, and it would have come slowly: a boy who was 14 on the first day turns pro eight seasons later. Three causes, each fixed where it starts:

- **A strong arm no longer came with the skill.** At 14 a standard class's better passers also throw the farthest (a correlation of 0.63); in the open one it was 0.32, and none at all for kickers and punters, so many passers reached the pros with a weak arm. The boy who throws or kicks the farthest gets the job and the work again (`roots.rs`, `gifts`). Alone it is worth about 3 points a team (18.2 to 21.1, 1,200 games each).
- **The last steps to the top were too cheap.** 1 in 80 of the pros' key skills stood past 99, none in a standard league, and pros were about 1.5 points too good, more so on defense, whose jobs are mostly skill. A point above 70 costs more work now, and pros learn a little slower (`open_learning.rs`, `SCALE`, `PACE`).
- **Nobody taught the few skills the games ask of a spot beside its rating**: a receiver's blocking and hand use, a passer's and a tight end's running (`BESIDES`).

What is left is in who makes a club, not in how they grow: at the same rating an open pro has better skills and a weaker body, and the rating counts a body for less than games do. Clubs that judge by what wins games are step 2 of the value model (`docs/design/value-model.md`), agreed and not built.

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
