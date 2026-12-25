# The program's bar and the hot seat

Design, 2026-12-10. Cain agreed to the four questions and the lane order on 2026-12-20 ("agreed"). PB0 (the measure) and PB1 (the bar) built 2026-12-20, PB2 (goodwill, heat and the firing read) 2026-12-21, PB5 (coordinators and position coaches) and PB3 (the goals, the heat's readers and rewards) 2026-12-22; PB4 not built. Every size here is proposed, not confirmed.

## Where it comes from

Thread "Trace coordinator job turnover" (`docs/trials/coordinator-turnover.md`, PR 988). Cain, 2026-12-10:

- "i'm not sure why you aren't asking yourself why they're being fired more then real life, seems like there is a root cause instead of lowering the firing bar"
- "I also worry that program expectation is not looked at enough with firing. Like for example a JMU or Boise state in real life is a strong school in a weak division so they're expected to win 9-3 at least and 8-4 is a 'bad' season [...] a Boise state adjacent school with back to back winning seasons but no prospect of play-offs should be on the hot seat while a bad school in a good conference that went 1-11 and now is 4-8 or 5-7 can be concidered improving depending on the recruiting class etc. Perhaps we should design a formula that calculates intangible improvements"
- "make sure the bar syncs with long term success and gradually lowers or increases. A good coach with 3 good years, should feel the pressure to perform in year 4. While simultaniously a coach who has 3 good years, then a bad 4, shouldn't be punished toooooo harshly. [...] i don't want you to see it just as a 'firability meter' but as a system to keep a player on his toes/engaged. Look at a Coach sweeney from Clemson last two years"
- "agreed" (18:30 UTC) to: (A) the bar, (B) the season judged against it, (C) coordinators judged on their own side.

This spec does not touch your coach's ratings (Cain wants a new clean design there).

## The problem today

What a college head coach is judged on (`world/staff.rs`, `college_review`; how it works in `docs/reference/how-it-works/staff-and-coaches.md`, "Job security"):

1. **Wins against the roster, not against the program.** The core of the read is `vs_expectation`: wins above what the preseason rosters said he should win (`college.rs`, `win_chance`). Boise State going 8-4 with an 8-4 roster reads as fine. Real Boise fired Andy Avalos at 5-5 in November 2023, two games before the end, a year after a 10-4 title game season.
2. **The program's history is one small term.** Prestige moves the AD's bar by ±0.02 and the firing chance's slope. Nothing remembers that a program went to six straight playoffs.
3. **No milestones.** A bowl, a conference title or a playoff win count only as wins. A 10-3 team that misses the playoff and a 10-3 team that wins its first conference title in 20 years read the same.
4. **No memory of a coach's good years.** Only his last two seasons count. Three great years buy nothing in year four except the "prove-it year" for a few loyal winners.
5. **Improvement reads only roster strength and classes** (`direction`). Close losses, the margin against the schedule, young players getting better and who stayed are not read.
6. **The boss's goals and the bar are separate.** Your boss's season goals (`folk/boss.rs`, `draft_goals`) aim a little above your last three years' win share, so they never ask a dominant program for anything new.
7. **Coordinators are judged on the team's record**, plus a flat 42% roll after an ordinary season (`staff_review`; the trace). Their own side of the ball (`SeasonTotals.epa`, `epa_allowed`) is stored and never read.

The NFL (`nfl_firing`, `midseason.rs`) and high school (`hs_review`) read last season's win share the same way.

## What real football does

All numbers from `data/real-world/coach_firings.json` (`scripts/coach_firings.py`): Wikipedia's FBS coaching changes for 2010-2025 against every FBS season in CFBD's schedules. 1,992 program seasons with 6+ games and at least three FBS seasons before. "The program's record" below means its win share over the five seasons before, a plain stand-in for the bar.

### Who gets forced out

188 of 1,992 seasons ended with the head coach forced out (9.4%; 85 of them in season). Another 126 left for another job, 32 resigned and 17 retired: 18.2% changes a season in all (the world sits at 18.1%).

The same record reads differently by tier. Share forced out:

| Season's win share | Under .25 | .25-.40 | .40-.50 | .50-.60 | .60-.70 | .70-.80 | .80+ |
|---|---|---|---|---|---|---|---|
| Power programs | 26% | 20% | 16% | 12% | 3.5% | 2.3% | 0% |
| Group of 5 | 20% | 18% | 10% | 1.3% | 2.4% | 1.1% | 0% |

The season against the program's own record says more than the record alone. Share forced out by the gap (season minus the program's five-year win share):

| Gap | -.30 or worse | -.30 to -.20 | -.20 to -.10 | -.10 to 0 | 0 to +.10 | +.10 to +.20 | +.20 or better |
|---|---|---|---|---|---|---|---|
| Power | 24% | 18% | 17% | 11% | 6% | 3% | 1.4% |
| Group of 5 | 19% | 18% | 15% | 10% | 6.5% | 2.5% | 1.0% |

A winning season is safe at a program used to losing and not safe at one used to winning:

| The program's record before | Season .50-.60 | Season .60-.70 |
|---|---|---|
| Under .40 | 0 of 71 | 0 of 55 |
| .55-.70 | 10% | 2.9% |
| .70 or better | 8.6% | 7.4% |

36 coaches were forced out after a winning season (about two a year): Mark Richt (Georgia 2015, 10-3), Bo Pelini (Nebraska 2014, 9-4), Kevin Sumlin (Texas A&M 2017, 7-6), Jimbo Fisher (Texas A&M 2023), Andy Avalos (Boise State 2023), James Franklin (Penn State 2025, after a 13-3 playoff semifinal year). A few are off-field causes inside the season's window; the season records include the interim's games.

Milestones count. A power program that went to a bowl in four of its five years before: 17% forced out after missing one, 5% after making one. At a power program that rarely goes, making a bowl: 4.5%.

Tenure: a first season almost never ends in a firing (2 of 265, 0.8%), a second 7%, later seasons 14-16%. A season 0.1+ under the program's record: 1% in year one, 20% in year two, 28-33% after.

Goodwill is real. Seasons 0.1+ under the program's record, third season on, by how his two seasons before stood against it:

| His two seasons before | Forced out |
|---|---|
| 0.2+ over in sum | 16% (14 of 90) |
| Near it | 20% (40 of 197) |
| 0.2+ under in sum | 36% (36 of 99) |

Progress is real. Losing seasons, second season on: 14.5% forced out when 0.15+ better than last season, 25% when about the same.

And many bad seasons are kept: 171 seasons under .34 in a coach's third season or later ended with him still there.

### Clemson, Boise State, JMU, Vanderbilt

From CFBD's results (`data/real-world/program_bar.json`, `scripts/program_bar.py`):

- **Clemson** 2015-2020: six straight playoffs, two titles (14-1, 14-1, 12-2, 15-0, 14-1, 10-2). Then 10-3, 11-3 (ACC title), 9-4, 10-4 (ACC title and the playoff), 7-6 in 2025, the worst since 2010. Dabo Swinney was named on the hot seat going into 2026 (CBS Sports, On3), said "we fried it, and that's nobody's fault but mine", and stayed. His buyout after 2025 was about $60 million. The 2023 season (4-4 at one point, the "Tim from Clemson" radio call) already drew public heat.
- **Boise State**: 10+ wins in most seasons since 2010, Mountain West titles 2014, 2017, 2019, 2023-25, the playoff in 2024 (12-2). Avalos went 7-5 in 2021 and 10-4 in 2022 and was fired at 5-5 in November 2023, in danger of the program's first losing season since 1997 ([CBS Sports](https://www.cbssports.com/college-football/news/boise-state-fires-andy-avalos-broncos-move-on-from-coach-amid-5-5-record-in-2023-season)). Spencer Danielson's 9-5 in 2025 (a third straight league title, a bowl blowout) drew criticism for an offense that couldn't reach the playoff.
- **James Madison**: 11-2, 9-4, then 12-2 in 2025 with its first Sun Belt title and the playoff. Bob Chesney left for UCLA.
- **Vanderbilt**: 2-10, 0-9, 2-10, 5-7, 2-10 from 2019 to 2023. Clark Lea was extended after 5-7 in 2022 and kept after 2-10 in 2023, then went 7-6 and 10-3 and signed a six-year extension in November 2025.

### Coordinators

Real FBS coordinator changes run about 40% of seats a season; about 10% of seats are let go by a head coach who stays (the trace's estimate; nobody publishes a count). A head coach on the hot seat often fires a coordinator to save himself (LSU let Joe Sloan go after Brian Kelly in 2025; Florida's Billy Napier refused to give up play calling and was fired).

### The 24-team playoff

From 2027 the playoff takes 24 teams (4 power conference champions, the best Group of 6 champion, 19 at-large, seeds 1-8 with byes) and the power conference title games end after 2026 (`docs/research/cfp-24-team.md`, PR 1016). Making the playoff becomes about as common as an 11-win season is today.

## The design

### 1. The bar (agreed item A)

**What it is.** Each program, NFL club and high school has a bar: what its people expect a season to reach. It belongs to the program, not the coach. A new coach inherits it.

**The ladder of milestones.** A season's mark is the rarest milestone it reached. Each milestone is worth how rare it is at that level in that era: −log2 of the share of teams that reach it. So the worth comes from the rule book and the world's own results, never a hand-set table. FBS, from CFBD (proposed reading of the real shares):

| Milestone | 2014-2023 (4 teams) | 2024-2026 (12 teams) | 2027 on (24 teams, projected) |
|---|---|---|---|
| A bowl | 0.76 | 0.72 | 0.72 |
| A winning season | 0.90 | 0.87 | 0.87 |
| 9 wins | 1.85 | 1.60 | 1.60 |
| 10 wins | 2.39 | 2.38 | 2.38 |
| Conference title game | 2.72 | 2.91 | gone at power level |
| Conference title | 3.46 | 2.99 | 2.99 |
| 11 wins | 3.21 | 3.08 | 3.08 |
| The playoff | 5.00 | 3.49 | 2.50 |
| A playoff win (second round) | | 4.08 | 3.09 |
| Quarterfinal won / semifinal | 5.00 | 5.08 | 5.09 |
| Title game | 6.00 | 6.08 | 6.09 |
| National title | 7.00 | 7.08 | 7.09 |

The world counts the shares itself each season (the build's `bar_check` prints them beside these). The NFL's ladder is its own (a winning season, the playoffs, a division title, a playoff win, the conference final, the Super Bowl, the title), and each state's high schools theirs (the playoffs, a district title, each state round, the state title, from `hs_playoff_formats.csv`).

**How it moves.** After each season the bar moves 40% of the way toward a better mark and 20% of the way toward a worse one (agreed sizes, proposed, not confirmed). Success raises expectations fast; failure lowers them slowly.

**What the program's means add.** Real expectations also follow money and standing: Texas A&M after its spending, Vanderbilt after its stadium rebuild and NIL. Each season the bar also drifts 10% toward the mark that programs with the same money, conference and name (`program::lived`) reach on average (proposed, not confirmed). This is how a school that moves up a league, or whose donors build (Capital), gets a higher bar without winning first.

**Replayed on real seasons** (2010-2025, the sizes above; mark, the bar before the season, the heat it left):

| Season | Clemson | Boise State | Vanderbilt |
|---|---|---|---|
| 2019 | 14-1 title game: 6.0 vs 5.87, none | 12-2 league title: 3.46 vs 2.84, none | 3-9: 0 vs 0.69, 0.58 |
| 2021 | 10-3: 2.39 vs 5.74, 1.89 | 7-5: 0.9 vs 2.65, 1.75 | 2-10: 0 vs 0.44, 0.44 |
| 2023 | 9-4: 1.85 vs 4.75, 2.90 | 8-6 league title: 3.46 vs 2.47, none | 2-10: 0 vs 0.28, 0.28 |
| 2024 | 10-4 playoff: 3.49 vs 4.17, 0.68 | 12-2 quarterfinal: 4.08 vs 2.87, none | 7-6: 0.87 vs 0.23, none |
| 2025 | 7-6: 0.87 vs 4.03, 3.16 | 9-5 league title: 2.99 vs 3.35, none (bank) | 10-3: 2.38 vs 0.48, none |

Clemson's 2025 is the hottest season in its replay, its 2023 next: both match the real noise. Vanderbilt's 2-10 in 2023 leaves little heat because the bar had already come down to "a bowl now and then". Boise State's bar sits near a league title every year, so 7-5 in 2021 is hot there; the same 7-5 at Vanderbilt in 2024 is a breakthrough. Clemson's bar after 2025 (about 3.4) still sits above an 11-win season or a league title: the bar comes down over years, not in one.

### 2. Goodwill (agreed item A)

Each coach has a goodwill bank with his program. A season above the bar adds how far above it was. The bank keeps two thirds of itself each year, so a season's credit is mostly gone in three (proposed, not confirmed). A season under the bar draws on the bank first; only what the bank can't cover becomes heat.

So Michigan's 8-5 in 2024, the season after a 15-0 title, leaves no heat in the replay; a 9-4 a year later does. Penn State's 13-3 semifinal season in 2024 covers a 7-6 full season, but not the pace of the 3-6 start that got James Franklin fired in October (see 5).

A new coach starts with an empty bank. A coach who leaves and comes back starts over too.

### 3. The season against the bar (agreed item B)

**Heat** is the shortfall the bank doesn't cover. It is the same for every coach at that program and that bar. It drives everything around the job:

- the press and the hot seat story (`storylines`, `seat_look`) and the questions at the press conference;
- your boss's mood in meetings, and his goals next season;
- donors' warmth and their giving (Capital's donors, the booster talks);
- recruits' and players' question whether you'll stay (`claims`);
- your assistants' feel for their own futures (they look around more).

**Firing** is a second read on top of heat. Heat says how much people want change; the firing read says whether the boss can and will make it:

- the boss's patience and judgement (stored), and a new boss who didn't hire him;
- the coach's tenure: year one almost never, year two rarely (the real table above);
- **legacy**: a coach who won a national title or several conference titles here gets a shield that fades slowly and never goes to zero. It makes firing rarer, never heat smaller. This is Swinney: hot, kept;
- the buyout against what the school can pay (as today);
- never while playing for a title (as today).

The sizes come from fitting the real tables above on the world's history: share forced out by tier and record, by the gap to the program's record, by tenure, with and without goodwill, improving or not. The build's measure (`bar_check world`) prints the world's tables beside `coach_firings.json`.

**What he had.** The roster read stays, as how well he coached what he had (agreed item B), and it counts both ways at a smaller size than the bar: a thin roster that wins lowers the heat, a stacked roster that loses raises it. Penn State was ranked second before the 2025 season.

**Progress** (agreed item B, "intangible improvements"). In his first three seasons the read also asks whether the program is getting better, from what a boss can see:

- the margin against the schedule, season on season (`schedule_share`, `power`);
- close losses (one score) against blowouts;
- his recruiting classes against the three before him (as today);
- his young players' growth against their age group (the L3 develop goal, `folk/develop.rs`);
- who stayed: his starters and good young players who didn't enter the portal.

Progress counts fully in year one, two thirds in year two, a third in year three, and not after (proposed, not confirmed). Real: losing seasons that improved by 0.15 or more were forced out at 14.5%, flat ones at 25%. This is Vanderbilt in 2022 and 2023: under a low bar already, with the margin and the classes moving.

### 4. The bar shown to you (agreed item A)

Before each season your boss gives you the bar as goals with a reason, in words, never a number ("We've won the league three years running. This group should be in the playoff."). The goals are the next rungs of the ladder from where the bar sits: one he expects, one that would be a good year, one that would be special. Your boss's goals (L3, `draft_goals`) read the bar in place of the last three years' win share. Since 2026-12-21 a new coach's first three seasons read the team he took over (`boss::build_years`, real FBS climbs 2005-2025, in `docs/reference/how-it-works/people.md`, "The season's wins goal"): PB3 keeps them, with the bar in place of the four seasons before as the program's own level (proposed, not confirmed).

**A dominant program always has a next step.** The ladder's top is the national title, and a bar near the top asks for the playoff's later rounds and titles. Above the field, people also read the things beyond the record that real boards and fans talk about: the rival, an unbeaten season, the top recruiting class, players drafted in the first round, the NFL's view of your program. They feed the heat only a little and the rewards a lot.

**Rewards follow the bar both ways.** A season over the bar fills your bank and brings what real programs give: an extension or a raise (`pay`), a bigger staff pool, a room from the donors (Capital), more say. This is the reason to keep playing at Ajax in year five: the board wants more, and gives more.

The public bar you set (`Mine.expectation`, "We're here to win championships") moves your program's bar for three seasons instead of being added to your review on its own.

### 5. In season

The hot seat store (`hot_seat.rs`) reads the season's pace against the bar: the milestone the season is on track for, from the record so far and the games left (the power rating's win chances, `power.rs`), and the bank. A firing in season still needs a seat public for a week. A 3-6 start after a semifinal year empties the bank fast because the pace is far below the bar, not because the bar moved.

### 6. Every seat and every coach

The same bar, bank, heat and firing read for every head coach at every level: your seat and every AI coach. The NFL owner and the high school principal read their own ladders. Only the boss's makeup differs.

### 7. Coordinators (agreed item C)

Each coordinator is judged on his own side of the ball:

- his side's EPA a play (`SeasonTotals.epa`, `epa_allowed`) against what his roster on that side should produce (the side's strength against the league's typical), over two seasons, the last counting more;
- only what the head coach can see (the stats, the tape, his staff's word; never hidden ratings);
- no flat base chance: a coordinator whose side is at or over what his men should do is very rarely let go;
- the head coach's heat still counts (a head coach on the hot seat makes changes) and so does their bond (`folk/bonds.rs`) and his loyalty;
- target: about 10% of FBS coordinator seats let go by a head coach who stays (the trace's estimate), measured on a world.

Position coaches are judged on their own room (the room's growth against its age group and the room's play) and sized on their own.

It needed "the offer bar" lane first (`docs/handoff/agreed-not-built.md`, 10b), which frees the voluntary moves the old firings stood in for; that lane merged 2026-12-10 (`docs/trials/offer-bar.md`).

## PB0, the measure (built 2026-12-20)

`bar_check` (`crates/afm-tools/src/bar.rs`, `bin/bar_check.rs`; the command in `CLAUDE.md`) only reads; no world plays differently for it.

- `bar_check real`: the real ladder by era and the bar replayed in Rust on `program_bar.json`'s ten real paths with the sizes above. It gives `program_bar.py`'s own marks, bars, heat and banks on every season to within 0.01 (`tests/bar_check.rs`), so PB1's engine code can be checked against the same paths.
- `bar_check world <world file>`: the world file and the log beside it. Bowls, conference title games and playoff rounds come from the log's college games (`games-college`), since the world file keeps only wins, losses and titles. It prints each FBS milestone's share and worth by era beside real; the world's FBS firing tables in the shape of `coach_firings.json`, read the same way (the program's five seasons before as the stand-in bar); the bar replayed on the same ten programs with the world's own ladder; the NFL's ladder beside its playoff rule; the high schools' by state.
- `bar_check world new [scale] [years] [seed]`: builds a world with its log first and keeps both in the temp folder.

What the stores don't keep yet, so PB1's store has to: the NFL's division titles, high schools' playoff appearances, district titles and rounds below the last four, and every FBS postseason game in the world file itself (today only the log has them).

### First read: seed 677, scale 0.02, 30 years, stand-in games

The full output is in `docs/trials/bar-check-seed677.md`. One small world on the stand-in, so the shape is the finding, not the exact sizes.

**The ladder.** In the four-team era (2014-2023, 1,290 team seasons) the world's shares sit near real: a bowl 0.80 against real 0.76, a winning season 0.95 against 0.90, the title game 2.81 against 2.72, a conference title 3.67 against 3.46, and the playoff's rungs exact by the rule. Big records are rarer than real: 10 wins 2.69 against 2.39 (15.5% of seasons, real 19%) and 11 wins 3.94 against 3.21 (6.5%, real 10.8%). The 2024-2025 seasons can't be read (see the gap below).

**Who is forced out.** The world forces out 13.6% of FBS head coaches a season against real 9.4% (in season 5.8% against 4.3%). The misses run the way this design's problem list says:

| Season | World | Real |
|---|---|---|
| Group of 5, under .25 | 42.7% | 19.5% |
| Group of 5, .25-.40 | 32.9% | 18.3% |
| Power, .25-.40 | 37.3% | 20.3% |
| Power, .50-.60 | 4.6% | 11.8% |
| Power, .60-.70 | 0.3% | 3.5% |
| Program used to winning (.55-.70 before), season .50-.60 | 4.9% | 9.9% |
| Program used to winning (.70+ before), season .60-.70 | 0 of 69 | 7.4% |
| Year 2, all | 14.2% | 7.1% |
| Year 6+, record under .40 | 67.0% | 28.6% |

- Losing seasons cost the job about twice as often as real, and winning seasons at programs used to winning almost never do: the world judges the record, not the program's bar (problem 1).
- Goodwill does nothing: seasons 0.1+ under the record after two good seasons are forced out at 32.9% (real 15.6%), after two bad ones 42.9% (real 36.4%) (problem 4).
- Progress does nothing: a losing season 0.15+ better than the last 35.6% (real 14.5%), about the same 38.0% (real 24.8%) (problem 5).
- No legacy shield: a long-time coach's bad season costs him two times out of three (real under one in three).
- The world keeps fewer bad seasons: 3.4% of seasons are a coach kept after a season under .34 in his third year or later (real 8.6%).
- Resignations are rare in the world (0.3% of seasons, real 1.6%); leaving for another job is a little high (8.0%, real 6.3%).

These are PB2's targets. PB2 measures again with the same command.

**A gap outside this lane (raised to Cain, not fixed here).** In both small worlds measured (seeds 677 and 679, scale 0.02) the FBS postseason thins out from 2023: bowls 36-38 a year to 2022, then 27, 8 and none in 2025; FBS conference title games 10 a year, then 7 in 2024 and none in 2025, with the power leagues' champions named without their games. Rosters are not empty (16 to 107 men at every program through December 2026), so it isn't the rankings' empty-roster filter. Traced 2026-12-20: NCAA postseason bans (a banned program plays no title game, bowl or playoff) covering 126 of 140 FBS programs in 2025; the two causes and what is left are in `docs/design/infractions.md`, "Postseason bans and NIL cases".

## PB1, the bar (built 2026-12-20)

The store, the ladder and the bar for every program, NFL club and high school (`world/bar.rs`; how it works in `docs/reference/how-it-works/program-bar.md`). Nothing reads it to decide anything yet, so no result changes: lanes PB2-PB5 read it.

- **What the world file keeps now.** Each college season's postseason (`ProgramSeason.post`: a bowl, the conference title game, the deepest playoff round, from its own games as they are played), each NFL season's division title (`NflTeamSeason.division_title`), and each high school season's playoffs, deepest round and district title (`HsSeason.playoffs`, `reached`, `district_title`). So the measure no longer needs the world log for the postseason.
- **The ladder.** Each college division, the NFL and each state's high schools keep their own counts a season. A season's mark is its rarest milestone's worth at its level that season, -log2 of the share of the level's team seasons of six games or more that reached it.
- **The bar.** It moves 40% toward a better mark and 20% toward a worse one, then drifts 10% toward its means. The first season on record sets it. The history books every season, so a career starts with 30 years of lived bars; an older file replays them from the seasons it keeps on load.

The picks taken in the build, all proposed, not confirmed:

1. **Which share prices a milestone.** A milestone the rule book sets the number of (the playoffs and each round, the title, conference title games, conference, division and district titles) reads this season's share alone, so the 24-team playoff and the end of the Power 4 title games re-price the ladder the season they start, with no stand-in table. A milestone the results decide (a bowl, a winning season, 9, 10 and 11 wins) reads its level's last ten seasons, so one odd year doesn't move it much. Why: the rule's own share is exact in its first season, and ten seasons hold about 1,300 FBS team seasons for the rest.
2. **Rounds.** Reaching a round counts every round before it, so a bye team counts in the round it skipped, as the design's 12-team ladder reads it (the quarterfinal is 8 of the field, byes included).
3. **The means.** For each program, the level's other programs this season, each by its average mark over its last five seasons, weighed by a bell on how near its name is (`Program.tradition`, the name a recruit reads, which carries `program::lived`; 0.08 wide) and its money (the log of its athletic budget in today's dollars, 0.3 wide), and a program in another conference that season at a quarter weight. A high school reads its state's schools the same way, its own classification full and the others at a quarter, by prestige and resources (0.1 wide). Every NFL club reads the whole league alike: under the cap and shared revenue the clubs' means are one, so the drift is the parity pull. Why: "programs with the same money, conference and name" read as a smooth average, not hard groups that a 12-team conference would leave thin.
4. **The first season.** Its mark sets the bar, with no drift. Thirty years of history wash out where it starts.
5. **A high school's district title.** The best district record in the district among schools that played district games; schools tied on it share it, as co-champions do.
6. **A bowl below the FBS.** Any postseason game past the conference's own counts as the bowl rung, so at the FCS and below it is mostly the playoffs.
7. **The NFL's rungs.** A winning season, a division title, the playoffs, the wild card round, the divisional round (byes included), the conference final, the Super Bowl and the title.
8. **An older file.** Its bars are replayed on load from what it kept: a file from before PB1 kept no postseason games, so those rungs count as none in its ladders until its next seasons are booked.

### Measured on seed 677, scale 0.02, 30 years, stand-in games

Built on the branch (main 75d55f4 with PB1) with `bar_check world new 0.02 30 677`, then read twice: with the log, and with `none`, from the world file alone. The full output is in the project folder at `afm/program-bar/bar-check-seed677-pb1.md`. One small world on the stand-in, so the shape is the finding.

- **The world file keeps the postseason.** Read from the file alone, the four-team and twelve-team eras' ladders are the log's to the season: every bowl, title game and playoff round the log holds is in the rows now. The NFL's division titles are the rule's share in every era (a quarter of the clubs from 2002, 6 of 29 before).
- **The ladder as the store prices it** (each era's seasons averaged): in the four-team era a bowl 0.85, a winning season 1.00, 10 wins 2.78, a conference title 3.68, the playoff 5.01, the title game 6.01, the title 7.01; in the twelve-team era the playoff 3.49, the quarterfinals 4.08, the title 7.08, the rule's own shares. The twelve-team era's title game (5.08) and bowl (0.99) read the thin postseason PB0 found from 2023 (raised there, not fixed here).
- **The bars after 2025.** FBS power programs: middle 1.52, a quarter of them over 2.16, the highest 4.52 (Alabama); Group of 5: middle 1.18, the highest 3.49. A real title contender's bar sits about 5 to 6 (Clemson 2019-2021 in the real replay), so the world's top bars sit a rung lower: the world's power programs reach 10 and 11 wins less often than real (PB0's first read), which is what the bar reads. NFL clubs: 0.41 to 2.82, middle 1.32 (the playoffs are worth 1.4 to 1.3). High schools in this world sit low (a quarter at 0) because a scale-0.02 world's states have so few schools a class that most of them make the playoffs, so the playoffs are worth almost nothing there; a full-size world's brackets read as real.
- **It moves as designed.** The world's James Madison: a title season in 2021 (5.52) lifts a 0.47 bar to 2.34, a 3.70 season to 2.67, then three seasons under it bring it back to 1.38. LSU's two 5.01 seasons in 2018 and 2019 lift its bar to 3.62, and five seasons of bowls bring it back to 2.0.
- **No result changes.** The same seed built at scale 0.01 with 3 years of history on main and on the branch gives the same seasons, record by record (`bar_check world new 0.01 3 677` on each: every FBS ladder, firing table and replayed path the same, and the high schools' and NFL's shares the same; only the new columns differ), as it should: the store only reads.

## PB2, goodwill, heat and the firing read (built 2026-12-21)

The college review after the regular season, the NFL's Black Monday and the high school review after the state finals read the bar now (`world/staff/review.rs`; how it works in `docs/reference/how-it-works/program-bar.md`, "The firing read"). The old reads (the record against prestige with patience, the NFL's wins against the owner's mark, the high school's last two seasons) are gone; the interim's own call, prove-it deals, firings for cause, the buyout and the boss's hurry stay.

- **Goodwill.** Each head coach keeps a bank with his program on the bar's store. A season over the bar adds what it beat the bar by; a season under it is paid from the bank first. The bank keeps two thirds a year. A new coach starts at zero. The world file keeps each season's coach, heat and bank; an older file replays them on load.
- **Heat** is the shortfall the bank didn't cover. The review reads it with the roster both ways (winning more than his roster should takes heat off, a stacked roster that loses adds it), the boss's and the stories' push, and the boss's error.
- **The firing read** is a logistic fit to real FBS head coaches still in the job after the regular season, 2010-2025 (`data/real-world/coach_heat.json`, `fit_after_the_season`, 1,690 seasons, 85 forced out; from `scripts/coach_heat.py` on Wikipedia's coaching changes and CFBD's schedules): heat, his first and second season, titles here (legacy, which makes a firing rarer and never takes heat away), a regular-season win over a ranked team, two or more ranked losses with no ranked win, the rivalry game won or lost, and progress in seasons 1-3.

What real firings say (`coach_heat.json`, every forced exit, season 3 on): no heat 4.3% forced out, heat 0.5-2 about 28%, a bank that covered part of a shortfall of a rung or more 5% against 36% with none, heat of a rung or more with a national title here 11%, one conference title 19%, none 39%; a coach in seasons 1-3 with heat who improved his win share by 0.15 or more 0 of 47 against 14.5%.

The picks taken in the build, all proposed, not confirmed:

1. **After the season, not with it.** The engine reads the fit without the in-season firings, since the review comes after them; the in-season firings stay the hot seat's (lane PB4).
2. **The mark at the review.** The college review comes before the bowls, so the season's mark there counts a bowl for a bowl-eligible team (six wins and a winning record) and the playoffs as they stand; the bar books the full season after the bowls.
3. **The ladder before the season.** The review prices the season on the latest ladder from before it, since this season's isn't booked yet.
4. **The roster both ways** at 1.5 rungs a share of the season won over or under what the roster should have won (`ROSTER`), the boss's and the stories' push at 4 rungs a share of a season (`SHARE_HEAT`, since .500 to .750 is about one rung), and the boss's error at 2 rungs a share of the old spread (`ERROR_HEAT`).
5. **Progress a boss sees** besides the record (the margin a game, close losses against blowouts, his classes, the roster against the one he inherited) at -0.6 (`PROGRESS_SEEN`), beside the fit's own win-share gain.
6. **Legacy fades** 5% a year to half (`LEGACY_FADE`, `LEGACY_FLOOR`).
7. **A new athletic director** in his first three seasons who didn't hire him fires 1.3 times as readily (`NEW_AD`).
8. **The other levels** are sized on the world so each keeps its old rate: the NFL on the fit shifted +0.75 (`NFL_SHIFT`), high schools +1.0 (`HS_SHIFT`; +0.2 since 2026-12-24, "High schools, sized on a full-size world" below). The colleges below the FBS were sized the same way at first (the FCS at 0.79 of the FBS's chance, the rest at 1.15) and re-sized on real on 2026-12-22 ("Below the FBS, sized on real", below).
9. **The expired deal reads the fit** (2026-12-22, night proxy, a gap found by PR 1342). A deal that ran out after a season under the bar (a read of 0.12 or more, `UNDER_READ`) was never renewed, on top of the fit's own firings. The fit already counts deals not renewed as forced out (`scripts/coach_heat.py`), and real FBS schools extend the head coaches they keep: of 188 forced out after the season, 2010-2025, one was a deal not renewed (Doc Holliday, Marshall, after 2020; `coach_firings.json`). Now an expiring deal is the same draw as a firing, with nothing owed (the buyout is 0, so the boss's full chance); a coach it lets go is "not retained when his contract ran out", and a kept coach is renewed. Every college level (not measured on a world).
10. **The vote of confidence counts goodwill once** (2026-12-22, night proxy, a gap found by PR 1334). The fit already lowers a coach's chance for his titles here, and his bank already takes off what it covers; a second roll then saved 60-95% of the loyal winners the fit fired, and read "winning" as a .700 career record at any school. Now the review draws once: under the fit's chance he is fired, and between it and the chance with nothing built here (no legacy, an empty bank) a coach five seasons or more in the job who rarely left one gets the vote of confidence and a prove-it year, if the season without that goodwill is under the bar (`review::Read::without_goodwill`, `staff::stayed`). His firings stay at the fit's rate; the vote only names which kept coaches were kept by their record here (proposed, not confirmed; not measured on a world).
11. **The last-chance season reads the fit** (2026-12-22, night proxy, a gap found by PR 1339). Any season under the bar ended a prove-it year for sure; real FBS head coaches five seasons or more in the job, kept after heat of 0.5 or more and under the bar again, were forced out after the season 23% of the time (6 of 26), and 8% when goodwill or titles had covered the down year (4 of 48; `coach_heat.json`, `last_chance`, from `scripts/coach_heat.py`). Now the prove-it year's review is the fit's own draw with one term fitted on top of it: the down year's heat times this one's (`review::PROVE_IT`, 0.977 ± 0.6). The NFL's and high schools' reviews are unchanged (not measured on a world).
12. **A kept coach's deal follows his standing** (2026-12-22, night proxy, a gap found by PR 1344). A coach kept at the end of his deal after a season under the bar got the program's full new term (4 to 6 years) at the same pay. Real schools add a year or two to a coach they keep through a down year (Mike Stoops at Arizona, Chuck Priore at Stony Brook) and withhold the customary extension with his pay kept (Luke Fickell at Wisconsin, 2025). Now, after a season under the bar, an expiring deal runs the coming season and one more, or two more when his read past his goodwill sits low on the fit's bend, at the same pay, and no early extension or raise comes from a good record (`staff::kept_term`; sizes proposed, not confirmed; not measured on a world).

### Measured on seed 677, scale 0.02, 30 years, stand-in games

Main (ce75ac0) and the branch built with `bar_check world new 0.02 30 677`. The full outputs are in the project folder at `afm/program-bar/bar-check-seed677-pb2.md` and `bar-check-seed677-pb2-main.md`. One small world on the stand-in, so the shape is the finding.

| | Main | PB2 | Real |
|---|---|---|---|
| FBS forced out a season | 13.4% | 12.7% | 9.4% |
| FBS in season | 5.4% | 7.5% | 4.3% |
| FBS after the season | 8.0% | 5.3% | 5.2% |
| FCS | 15.3% | 10.3% | none in the repo |
| Smaller colleges | 7.7% | 4.5% | none in the repo |
| NFL | 18.5% | 15.5% | none in the repo |
| High schools | 1.4% | 1.5% | none in the repo |

FBS seasons from the third on, forced out by heat (world main / PB2 / real): no heat 5.0% / 3.6% / 4.3%, 0-0.5 25.4% / 25.0% / 16.3%, 0.5-1 37.9% / 34.5% / 27.3%, 1-1.5 39.7% / 31.2% / 28.4%, 1.5-2 30.3% / 21.6% / 27.8%. First seasons stay near real (0.5% to 5% a band, real 0% to 8%).

- **After the season the FBS is at real**: 5.3% against 5.2%, down from main's 8.0%, and the heat bands from 1 up sit near real's.
- **In season it rose** to 7.5% (real 4.3%): a coach kept on a chance of 0.2 or more carries the hot seat into the next season (`hot_seat::SEAT_CARRY`), and the real fit keeps many more coaches with heat at a chance of 0.25 to 0.35 than the old read did, so more seats carry into a season whose in-season chance was sized on the old read. That is lane PB4's to read against the bar and the bank, and with it the low-heat bands (0-1), where most of the world's extra firings are in-season ones.
- **The NFL** came out at 15.5% against main's 18.5% (124 against 148 forced out in 799 seasons; the first try, at a shift of 1.0, gave 21.2%). One small world, so the shift stays at 0.75 for the world measure.
- **The FCS and the smaller colleges** fire less than before (10.3% against 15.3%, 4.5% against 7.7%), about in proportion to the FBS's own drop after the season (to two thirds), as sized.

## PB3, the goals, the heat's readers and rewards (built 2026-12-22)

How it works: `docs/reference/how-it-works/program-bar.md`, "The boss's goals", "Rewards on the bar" and "Who reads the heat". Picks taken in the lane, every size proposed, not confirmed:

- **One goal he expects, two he hopes for.** The wins he asks for and one milestone near the bar are expected; the good year and the special one never count against you. If a miss of a special year cost trust, every ambitious boss would be an unhappy one.
- **The wins come from the level's own seasons**: what teams win when they reach that bar, over the last ten years. The old goal took your last three years and added a game.
- **The build years stay**, with the bar at your arrival as the program's own level (the fit read four-season averages).
- **What you say in public lifts the bar** you are judged by, in place of a separate push in the review. The program's own bar doesn't move with your words.
- **Playoff goals wait for the last game.** The reviews come before the title games, so a playoff goal still open is settled the morning after, and the reward talk with it.
- **Talk about a coach's job isn't his boss's seat.** Heat of a full mark after two seasons starts it. The press, recruits, players, donors and his own staff react; only the boss's seat lets the boss act (PB4 rebuilds that one).
- **New deals follow the bar** for AI coaches: a .600 record alone no longer earns one where the bar is higher, and a breakthrough is extended whatever is left (Indiana and Curt Cignetti, November 2024: a new eight-year deal in the first season of a six-year one).
- **Not built:** a goal for players drafted in the first round (the draft is after the review, so nothing could judge it in time).

**Measured** on one small world played twice from the same seed, without the lane and with it (scale 0.02, 30 years, seed 733, games on the stand-in; both `bar_check` reads in the project folder at `afm/program-bar/pb3/`). The lane changes who reads the bar, not the firing read, so firings should stay where PB2 and PB5 put them. They do:

| | Before | With PB3 | Real |
|---|---|---|---|
| FBS head coaches forced out a season | 9.3% (3.6% in season, 5.7% after) | 8.9% (3.7%, 5.3%) | 9.4% (4.3%, 5.2%) |
| FCS | 8.3% | 8.7% | 7.3% |
| Division II | 5.7% | 4.8% | 4.6% |
| NFL | 18.0% | 17.1% | - |
| High school | 1.3% | 1.7% | - |
| FBS head coaches who left for another job, 2016-25 | 6.5% | 7.0% | 6.3% |
| FBS coordinator seats that change a season, 2016-25 | 41.5% | 40.2% | about 40% |
| NFL coordinator seats that change a season, 2006-15 and 2016-25 | 28.1%, 30.7% | 36.1%, 33.7% | 56% in the 2026 cycle |
| FBS position coach seats that change a season, 2016-25 | 32.5% | 32.5% | about 40% |

- **NFL coordinators** move for other jobs more (9.2% to 14.1% and 9.7% to 12.2% of seats): men on a staff whose head coach is in heat now look around. The change is toward real, on about 640 seats a decade.
- **Everything else** sits inside one world's noise (an FBS rate carries about 0.7 points of it).
- **Who is talked about:** after 8.1% of FBS seasons (249 of 3,058) a coach past his first year stays on with a full mark of heat, before the ones a title here protects; the real FBS had 8.3% (166 of 1,992). That is about eleven names a year at 136 programs.
- **Not measured:** the goals, the reward talks and your public words need your seat, so tests check them (`tests/bar_goals.rs`, `public_bar.rs`), not this world. New deals and the donors' warmth aren't counted by `bar_check`.

## A closed postseason (built 2026-12-24)

A season under a postseason ban was marked as one that missed its bowl or playoff. It now counts as what teams of its record reached at its level over the ten years before it, for the coach, his goodwill and the program's bar alike (`bar::closed_mark`; how it works in `docs/reference/how-it-works/program-bar.md`, "A closed postseason"). Real schools judged those seasons on the field: Penn State's 8-4 in 2012 made Bill O'Brien coach of the year in the conference, and Ohio State's 12-0 the same year only helped Urban Meyer. Picks taken in the lane, proposed, not confirmed: the record's average mark in place of taking the postseason's rungs off the bar (which would have made every banned year an easy one), and a bowl's worth for six wins at an FBS program.

## PB5, coordinators on their own side (built 2026-12-22)

A kept head coach judges each coordinator on his own side of the ball (`world/staff/side_read.rs`; how it works in `docs/reference/how-it-works/staff-and-coaches.md`, the staff review). The old review gave every coordinator past his first season a 42% chance after an ordinary season (`STAFF_TURN` 0.3 × 1.4 for a coordinator) and never under 17% after a good one, because it was sized (minor bug 263) to make all on-field turnover real by firings alone, before the offer bar freed the voluntary moves. Coordinators now leave that review; position coaches keep it.

- **The side read.** When the regular season is booked, each team's offense and defense are read against their men: the side's production (expected points added a play on the engine, points a game on the stand-in) fitted on its starters' mean rating as they play and on the other side of the teams it played, one fit a division, side and kind of game, the residual in the fit's spread (`ProgramSeason::sides`). The NFL the same from its 32 clubs' points, only for a season played mostly on the engine (`NflTeamSeason::sides`).
- **The cut.** His last two seasons in the seat (the last two thirds), seen through the head coach's eye (his evaluation), on a logistic: about 3% at his men's level, 1.6% a spread over, 12% a spread under, 35% two under; the head coach's own heat on the program's bar falls on the weaker side, more when his seat is hot in public; a holdover he found there goes more readily, a man of his tree and a loyal head coach's less. No flat chance.
- **The NFL** reads its coordinators the same way on the club's bar, in place of the old (0.42 − the win share) × 1.5.

The picks, all proposed, not confirmed: the intercept −3.4 (`BASE`), 1.4 a spread under and 0.7 over (`UNDER`, `OVER`), the heat 1.5 on the weaker side's share 0.5 − 0.5 × the read (`HEAT`), the hot seat 0.4 (`HOT`), a holdover +0.4 and his tree −0.5 (`HOLDOVER`, `HIS_TREE`), loyalty −0.04 a point (`LOYALTY`), the eye's error 0.5 spreads at evaluation 10 (`EYE`), ten teams a fit, 200 snaps for expected points. The stats and the head coach's own read of his men are what he sees; the hidden ceiling is never read.

### Measured on seed 727, scale 0.02, 30 years, stand-in games

Main (362a02d) and the branch, each built with `bar_check world new 0.02 30 727`; both read with the branch's `bar_check`, whose new "Coordinators (lane PB5)" part reads every coordinator stint. The full outputs are in the project folder at `afm/program-bar/pb5/`.

FBS coordinator jobs that ended, a share of the seats a season, 2016-2025:

| Why | Main | PB5 | Real (estimate) |
|---|---|---|---|
| Let go by a kept head coach | 29.3% | 9.4% | about 10% |
| Left for another job | 19.0% | 17.3% | about 15% |
| Let go by the new staff | 11.3% | 11.8% | about 13% |
| Fired during the season | 1.7% | 2.3% | |
| Retired | 1.7% | 1.8% | 1-2% |
| **All** | **63.1%** | **42.8%** | **about 40%** |

- **The cut follows the side**: let go 43% of seasons whose side read under −1.5, 21% at −1.5 to −0.5, 6.8% near his men's level, 1.8% at 0.5 to 1.5 and none over 1.5. By the season's win share 21.7% at under 30% wins down to 1.2% at 80% or more (main 44% to 5.9%, and 35.6% at 60-69%: an 8-4 team lost a coordinator one season in three).
- **Head coaches** are forced out as before (FBS 9.8% a season against 9.5%, real 9.4%); the FCS's fell from 12.0% to 10.9%.
- **The NFL** on the stand-in has no side read, so only its heat reads: let go by a kept head coach 1.0% to 4.7% of seats, all changes 26.9% to 30.4%. Real changed 36 of 64 seats in the 2026 cycle with 10 new head coaches (CBS, Fox), so the world's NFL coordinator market is still slow; it reads its sides on an engine world, not measured here.

## PB5, position coaches on their own room (built 2026-12-22)

A kept head coach judges each position coach on his own room (`world/staff/side_read.rs`, `rooms`, `room_read`, `ROOM`; how it works in `docs/reference/how-it-works/staff-and-coaches.md`, the staff review). The old review gave every position coach past his first season `STAFF_TURN` 0.3 times the head coach's season against expectation (0.4 to 3) times his hidden teaching rating against the staff's (0.5 to 2), the last of the flat rolls minor bug 263 sized to make all on-field turnover real by firings alone. Both reads are gone.

- **The room read.** When the regular season is booked, each room's growth this year (the step that landed at fall camp) is read man by man against every college player his age at his level, as the teaching record reads it, and the room's mean against the same room at the division's other programs, in their spread (`ProgramSeason::rooms`). The world keeps no play read room by room, so a room's play is its side's read: the room's read is 0.7 of its growth and 0.3 of its side's read, put back in spreads (the kicking room reads its growth alone).
- **The cut.** PB5's logistic on its own weights (`ROOM`): his last two seasons in the seat through the head coach's eye; about 7% at his men's level, 3.7% a spread over, 19% a spread under, 44% two under; the head coach's heat falls on a room at a little more than half its weight on a side (0.8 against 1.5; 0.25 against 0.4 on a hot seat), the same holdover, tree and loyalty terms.

The picks, all proposed, not confirmed: the intercept −2.65, 1.2 a spread under and 0.6 over, the heat 0.8 and the hot seat 0.25, growth 0.7 and the side 0.3, two men for a room to be read, ten rooms a division.

### Measured on seed 727, scale 0.02, 30 years, stand-in games

Main (9df253b, with the coordinators) and the branch, each built with `bar_check world new 0.02 30 727`; both read with the branch's `bar_check`, whose new "Position coaches (lane PB5)" part reads every position coach stint. A first branch world at an intercept of −3.2 let 6.1% go, so it was raised once. The full outputs are in the project folder at `afm/program-bar/pb5-rooms/`.

FBS position coach jobs that ended, a share of the seasons held, 2016-2025:

| Why | Main | PB5 rooms | Real (estimate) |
|---|---|---|---|
| Let go by a kept head coach | 23.4% | 9.0% | about 10-12% |
| Left for another job | 12.5% | 8.8% | |
| Let go by the new staff | 12.2% | 11.8% | |
| Fired during the season | 0.4% | 0.3% | |
| Retired | 1.2% | 1.5% | |
| **All** | **49.8%** | **31.5%** | **about 40%** |

- **The cut follows the room**: let go 34.5% of seasons whose room read under −1.5, 18.0% at −1.5 to −0.5, 7.5% near his men's level, 3.8% at 0.5 to 1.5 and 1.5% over 1.5 (main 41% to 13%: the old roll barely read the room). By the season's win share 14.7% at under 30% wins down to 1.3% at 80% or more (main 39.9% to 5.9%, and 24.4% at 60-69%). Every room 9% to 12%.
- **Coordinators and head coaches** move as before: FBS coordinators all changes 40.2% to 39.7%, head coaches forced out 8.7% to 8.8% a season.
- **What is left.** All position coach changes sit at 31.5% against about 40% real, because position coaches leave for other jobs 8.8% of seasons (12.5% on main, where the old roll's openings pulled men along). Real staffs lose many position coaches to promotions and lateral moves; no count in the repo sizes that, so the voluntary market is its own lane, not more firings.

## The stand-in's game luck, sized on real records (2026-12-21)

PB1's read found the world's 10 and 11 win seasons rarer than real, so its top bars sat about a rung low. Traced:

- **The game's own worlds are at real.** The three full engine worlds (seeds 421, 431 and 451, main b745c35) in 2014-2023: 10 wins or more in 18.6-19.4% of FBS seasons (real 20.3%, CFBD), 11 or more 11.5-11.8% (11.6%), teams' win shares 0.215-0.219 apart (0.214), 12.71 games a season (12.75).
- **The narrow spread was the stand-in's.** `bar_check world new` plays its history on the stand-in, where a college game is a coin weighted by the starters' rating gap at `COLLEGE_SPREAD` (`world/season.rs`). At its old, never-sized 3.5 the luck was too wide for the world's FBS spread of team strength (5 rating points): win shares 0.196 apart, 10 wins 13.4%, 11 wins 6.9%. Replaying the world's own 2024-2025 games at each size put real's regular-season spread (0.222) at about 2.5.
- **Built: 2.5.** A team 5 points better wins about 7 in 8 (4 in 5 before). The seed 677 world rebuilt on it, 2014-2023: win shares 0.214 apart (real 0.214), 9 wins 27.3% (29.4%), 10 wins 16.7% (20.3%), 11 wins 7.8% (11.6%); the ladder's 10 wins worth 2.58 (real 2.39), 11 wins 3.68 (3.21). Proposed, not confirmed. On engine worlds the same constant weighs a conference title game a team might decline and the pregame stories' read, so those now read a favourite as the engine plays him.
- **What is left in a small stand-in world.** On the seed 677 rebuild, at scale 0.02, a program with under 22 men played no game (`college.rs`, the spin-up's empty-roster check), and a fifth of FBS teams lost a regular-season game that way each season, nearly always against a thin lower-division opponent they would beat: 12.49 games a season against real 12.75. Since PR 1312 (2026-12-21) only the spin-up before recorded history sits such a program; after it a thin program plays on the stand-in with its missing starters at its division's typical starter, so those games are played. A thin top (unbeaten seasons 0.2% against real 0.4%) may still keep 11 wins short; a rebuilt world would tell. The world's top bars are one draw: 4.14 after 2025 on the rebuilt world (4.52 before).

PB2's measure above ran on the old 3.5, so its stand-in reads (the FCS's and smaller colleges' shares of the FBS's chance, sized to keep their old rates) read worlds whose college records now spread wider; the NFL's stand-in is its own and didn't change. The colleges' shares were re-sized on real on 2026-12-22 (below).

Raw output, the replay tool and the real scripts are in the project folder at `afm/program-bar/win-spread/`.

## Below the FBS, sized on real (2026-12-22)

PB2 sized the colleges below the FBS to keep their old rates, on a world where most of them barely played: before PR 1312 a program under 22 men played no game, so at scale 0.02 most smaller colleges had few seasons for a bar to read. On current code (seed 701, scale 0.02, 30 years, the stand-in at 2.5) they fired far more than real after the season.

**Real** (`data/real-world/coach_firings_lower.json`, `scripts/coach_firings_lower.py`): each division's Wikipedia season page's coaching changes, read as the FBS's are, against CFBD's team counts. The NAIA is read against its 96 programs in `colleges_lower.csv`. A year counts only where its page lists changes for 8% or more of the teams. Forced out a season (in season / after it): the FCS 7.3% (1.3% / 6.0%) over 1,490 team seasons; Division II 4.6% (0.8% / 3.8%) over 652; the NAIA 2.4% (0.4% / 2.1%) over 288, only 7 firings; Division III 1.9% (0.7% / 1.2%) over 956. The lower pages may miss a quiet parting, so these are floors. No junior college table exists.

**Cause.** One share for every level below the FCS (1.15) set its review above the FBS's. The other cause was the door for an expiring deal. A deal that ran out after a season read at 0.12 or more was never renewed, at every level. The smaller colleges' deals are short and run out often, so that door alone let 4-12% of their coaches go a season (a junior college 12.3%). On the FBS it is 0.75%. PR 1344 then made an expiring deal the same draw as a firing, so the share below covers both.

**Built.** Each division has its own share of the FBS's readiness to let a coach go: the FCS 0.85, Division II 0.42, the NAIA 0.2, Division III 0.06, and junior colleges the NAIA's (`FCS_SHARE`, `D2_SHARE`, `NAIA_SHARE`, `D3_SHARE`, `JUCO_SHARE`). The draw on an expiring deal goes through it too, so a short deal doesn't let coaches go more often than the level's firings would. The FBS is unchanged. Proposed, not confirmed.

| After the season | Main | Try 1 | Try 2 | Over PR 1344 | Built | Real |
|---|---|---|---|---|---|---|
| FCS | 9.1% | 6.1% | 6.0% | 3.8% | 6.1% | 6.0% |
| Division II | 11.7% | 5.0% | 3.9% | 2.2% | 3.6% | 3.8% |
| NAIA | 10.0% | 2.4% | 2.9% | 1.8% | 1.8% | 2.1% |
| Division III | 12.9% | 1.5% | 0.8% | 1.0% | 0.9% | 1.1% |
| Junior colleges | 19.4% | 5.8% | 4.7% | 1.7% | 2.0% | none |

Try 1 had the FCS at 0.55, Division II at 0.33, the NAIA at 0.2 and Division III at 0.07, on the old door. Try 2 had Division II at 0.25 and Division III at 0.05. "Over PR 1344" is try 2's shares (Division III at 0.06) on main with the expiring deal read through the fit: with the door gone the FCS and Division II fell under real, so their shares went up in proportion (0.85 and 0.42), and the built row is that run. Each is a fresh seed 701 world. One small world's noise is about 0.35 points at the NAIA and 0.7 at the FBS (5.4% and 6.1% after the season on the same FBS code). The `bar_check` level table now splits every division and shows in season and after it beside real. Outputs are in the project folder at `afm/program-bar/lower-levels/`.

**Bowls below the FBS (2026-12-24).** The review these sizes were set with read six wins as a bowl at every level, worth a playoff place below the FBS. It now reads each division's own playoff field, and the in-season sizes (0.4 and 0.2 of the FBS's, about twice real) went to 0.22 and 0.1. Measured on seed 829 before and after, the after-season shares above hold: FCS 6.6% after the season, Division II 4.0%, the NAIA 2.2%, Division III 0.8%; in season 1.4%, 0.7%, 0.7% and 0.8%. The why and the table: `docs/reference/how-it-works/program-bar.md`, "Below the FBS". Proposed, not confirmed.

## Below the FBS, the coaching market (2026-12-22)

After the firing read was sized on real, the colleges below the FBS still changed head coaches far too often, nearly all of it "left for another job". This is the market, not the review, so it is its own lane (thread "Keep small-college coaches as long as real").

**Real** (`data/real-world/coach_changes_lower.json`, `scripts/coach_changes_lower.py`): the same season pages and years as the firings, every change by why and where each replacement came from. Hired elsewhere a season: FCS 5.3%, Division II 6.9%, the NAIA 5.6%, Division III 3.6%; resigned 2.5%, 4.5%, 8.3%, 4.6% (some of those are moves the pages don't name). Replacements from the same school 21%, 28%, 52%, 39%; from a sitting college head coach 41%, 21%, 4%, 13%. A real head coach who moves goes mostly sideways in his own division or up to Division II, and seldom takes an assistant's job.

**Cause.** The searches read the divisions in the enum's order as one stacked ladder: the FCS over Division II over the NAIA over Division III over the junior colleges, each job's "one level below" the next division down, and the NAIA's place in a job's prestige 0.04 over Division III's. So every NAIA head search called Division III's sitting head coaches, for whom it read as a step up, and each Division II search the NAIA's: on seed 709 (0.02, 30 years) 88% of the Division III head coaches who left took NAIA head jobs and 90% of the NAIA's took Division II ones, and 81% of NAIA hires were sitting head coaches (real 4%). Beside it, a head coach weighed taking an assistant's job a level up at the 0.05 between the rungs, while a first head job is worth 0.17 to the man who gets it, so FCS and Division II head coaches took coordinator jobs a level up four to six times as often as real.

**Built** (two tries, on 12-year worlds of seed 709; sizes proposed, not confirmed):
- The ladder (`staff::ladder`): the FBS, the FCS, Division II, then the NAIA and Division III side by side, then the junior colleges. A job's level below is the next rung; both the NAIA and Division III sit at 0.2 in a job's prestige (0.22 and 0.18 before).
- The chair (`FIRST_HEAD`): a college, NFL or other-league head coach weighing an assistant's job counts the chair he'd give up at what a first head job is worth, 0.12 more if ambitious. A high school head coach's move to a college staff isn't read so.
- His own coordinator (`KEEP_KNOWN`, 1.5): a head search weighs that the program's own coordinator knows the roster, the signed class and the campus.

Try 1 was the chair and the coordinator alone: the Division II head coaches stopped taking FCS coordinator jobs (52% of those who left to 4%) and took FCS head jobs instead, so the totals barely moved. Try 2 added the ladder.

| A season, 2016-2025 | Main all | Built all | Real all | Main left | Built left | Real left |
|---|---|---|---|---|---|---|
| FBS | 21.6% | 20.1% | 18.2% | 8.6% | 7.4% | 6.3% |
| FCS | 25.1% | 22.4% | 18.3% | 13.4% | 11.4% | 5.3% |
| Division II | 22.6% | 17.0% | 18.2% | 15.0% | 9.0% | 6.9% |
| NAIA | 27.1% | 16.2% | 17.7% | 18.9% | 8.4% | 5.6% |
| Division III | 16.1% | 13.6% | 13.2% | 8.7% | 7.3% | 3.6% |
| Junior colleges | 8.3% | 9.2% | - | 0.2% | 1.4% | - |

Forced out stays where PR 1341 put it (FCS 5.8%, Division II 3.2%, the NAIA 2.6%, Division III 1.3% over the 25 seasons). Division III's head coaches who leave now go to Division II head jobs (86%), the NAIA's too (88%), and junior college head coaches move up to NAIA and Division III head jobs (they never did, since no search read them as a level below).

**What is left.** The FCS: 56% of its head coaches who leave still take FBS coordinator jobs, about 6% a season against real 1-2% (the level's gap in a job's prestige, 0.2, outweighs the chair). Hires from the program's own staff stay at 3-9% against real 21-52% (built next, below), and Division II now fills 85% of its head jobs with sitting head coaches (real 21%), so the totals are near real below the FCS but the hires come from the wrong places. The world keeps almost no resignations (0.3-0.5% a season, real 2.5-8.3%). Outputs in the project folder at `afm/program-bar/market/`.

## Promotions from within (2026-12-22/23)

The first step of the coaching jobs list Cain agreed to on 2026-12-22 (thread "Promote more head coaches from within"): teams seldom made one of their own men head coach.

**Real** (`data/real-world/head_coach_promotions.json`, `scripts/head_coach_promotions.py`): 927 new permanent head coaches and why the man before each of them left. The FBS promotes more than the 9% read before, which covered 2021-2025 alone: 14% over 2010-2025. Why the job opened decides most of it: after a firing the FBS promotes 7% and the FCS 3%, after a head coach who left on his own 22% and 29%. About a fifth of the promotions below the FBS were position coaches or associate head coaches. No count exists for junior colleges and high schools.

**Cause**, from a trace of every head search of a seed 739 world on main:
- The search never read why the job opened. A team that wants to carry on and one that wants a change made the same list.
- Its own coordinators were on staff, free and wanted the job at 75-90% of college searches, but ranked about 30th of 65: outsiders came at their full reputation, and the work the school had watched counted for 1.5 points.
- His own position coaches were never on the list.
- An NFL club let its coordinators go the day it fired the head coach, so at 6 of 10 searches it had none to promote: 0 of 59 searches in ten years. Its promotions were all interims who kept the job.
- A man offered the head job at home weighed it as a move: his years there and his loyalty counted against it, and he had to clear the cost of uprooting.

**Built** (`staff.rs`, `at_home`, `carry_on`, `last_head`, `nfl_staff_review`, `weigh_offer_at`; how it works in `docs/reference/how-it-works/staff-and-coaches.md`, "Who gets promoted from within?"; sizes proposed, not confirmed). Three sizings on the same seed. The first took too many position coaches. The second grew the wish to carry on as a program's reach shrinks, and the FCS and Division III ran far over real in the first ten seasons. The third has one size.

New head coaches from the own staff, 2016-2025, seed 739 (0.02, 12 years, games on the stand-in):

| Level | Main | Built | Real | Built, after a firing | Real | Built, after he left on his own | Real |
|---|---|---|---|---|---|---|---|
| FBS | 5% | 17% | 14% | 9% | 7% | 27% | 22% |
| FCS | 4% | 19% | 19% | 9% | 3% | 27% | 29% |
| Division II | 3% | 7% | 28% | 3% | 9% | 8% | 35% |
| NAIA | 6% | 27% | 51% | 14% | 50% | 32% | 51% |
| Division III | 8% | 23% | 36% | 12% | 26% | 26% | 38% |
| Junior colleges | 5% | 20% | - | 4% | - | 30% | - |
| NFL | 9% | 14% | 17% | 12% | 14% | 29% | 40% |
| High school | 14% | 40% | - | 15% | - | 47% | - |

Position coaches are 2% of the FBS's promotions and 11-23% below it. How often head coaches change barely moves (the FBS 20.1% a season to 18.4%, real 18.2%; every other level within 1.1 points). One small world: a level's share is about 2 to 4 points of noise, the NFL's more (64 hires). The real NAIA's firing row is 8 hires.

**What is left.** Division II still fills 80% of its head jobs with sitting head coaches (real 21%): the NAIA's and Division III's winners outrank every assistant on its lists, its own men too. The NAIA and Division III promote about half and two thirds as often as real. Outputs in the project folder at `afm/program-bar/promotions/`.

## Division II head jobs (2026-12-23)

Thread "Fix Division II head coach hires", the gap promotions from within left: Division II filled 80% of its head jobs with sitting head coaches (real 21%).

**Real.** Division II's 104 named hires of 2022-2025 on Wikipedia's season pages (the pages `coach_changes_lower.json` reads), by the hire's previous job: about 28% its own staff, 45% assistants elsewhere and 21% head coaches. About half the outside assistants came from a level or two up (The Citadel's and Gardner-Webb's offensive coordinators, East Tennessee State's defensive coordinator, Navy's offensive line coach, Georgia's special teams coordinator, Rice's receivers coach), and about four in ten of those had only run a room. Most head coaches came from other Division II schools; sitting Division III and NAIA head coaches were about 7% of the hires.

**Cause**, from a trace of every college head search of the seed 739 world on main:
- A head search's list took assistants from its own level only, and head coaches from its own level and one below. For Division II that is its own coordinators against every head coach of Division II, Division III and the NAIA: an FCS coordinator or position coach was never on it.
- The trade reads Divisions II and III, the NAIA and the junior colleges as one level (`seen_at`, `SmallCollege`), so a Division III or NAIA head coach's record, name and heat reached a Division II search in full. They topped 73% of its lists, and a Division III head coach was hired at 45% of its searches.

**Built** (`staff.rs`, `candidate_pool`, `head_record_by`, `rung_share`, `hottest_by`, `at_home`; how it works in `docs/reference/how-it-works/staff-and-coaches.md`; sizes proposed, not confirmed):
- A college head search also calls the coordinators and position coaches a level up (Division II the FCS's, the FCS the FBS's, Division III and the NAIA Division II's), each on the interest he'd show.
- A rung down inside the trade's small-college level reads at `RUNG`, 0.49 a rung, as an FBS search reads an FCS head record: his head record, and his name and heat as far as they rise over the level's typical man, on the list, the short list and the out-of-work names.
- A position coach on another staff pays half of `SIDE_FIRST` (`SIDE_AWAY_SHARE`): his own school has watched what he hasn't run, an outside search reads his room at a bigger program.

Three tries on the same seed (0.02, 12 years, games on the stand-in), 2016-2025. The first (the list a level up, the record a rung down) took Division II to 69% sitting head coaches; the second (the name a rung down at 0.7) to 55%, the short list still full of Division III winners; the third reads the short list a rung down too and one size, 0.49, for everything.

| Division II | Main | Built | Real |
|---|---|---|---|
| Sitting head coaches | 80% | 29% | 21% |
| Assistants elsewhere | 12% | 47% | 45% |
| Its own staff (where each came from) | 7% | 21% | 28% |
| Promoted from its own staff, all | 7% | 22% | 28% |
| after a firing | 3% | 8% | 9% |
| after a head coach who left on his own | 8% | 29% | 35% |
| Position coaches among them | 11% | 17% | about a fifth |

The rest, built beside main: own staff promotions FBS 17% to 20% (real 14%), FCS 19% to 19% (19%), NAIA 27% to 30% (51%), Division III 23% to 24% (36%); a level's share is about 2 to 4 points of noise. Head coach changes a season: Division II 17.8% to 16.2% (real 18.2%), Division III 14.8% to 9.5% (13.2%), the NAIA 12.2% to 9.2% (17.7%), because Division III and NAIA head coaches who leave for another job fell from 7.7% and 6.1% a season to 1.7% and 1.3% (real 3.6% and 5.6%): Division II no longer takes them, and the world keeps almost none of their real moves (laterals at their own level, assistant jobs a level up, resignations). Outputs in the project folder at `afm/program-bar/division2/`.

**What is left.** The NAIA and Division III still promote less than real (30% and 24%, real 51% and 36%) and see too few head coach changes now. The FCS's head coaches still leave for another job twice as often as real (11.9% a season, real 5.3%), two thirds of them to FBS coordinator jobs.

## High schools, sized on a full-size world (2026-12-24)

Thread "Stop high school coaches getting fired so often". High school head coaches were fired about twice as often as before the review on the bar.

**Cause.** PB2 sized `HS_SHIFT` on a scale-0.02 world. A state there has a school or two in each classification, so 80% of the schools win the state title each season (seed 823), and a state champion is never fired. +1.0 gave about 3% there. In a full-size world 2.5% win one, and the same +1.0 fires 16%.

**Fix.** `HS_SHIFT` is +0.2, sized on the full-size seed 661 world (games on the stand-in). The fit, the bar and the champion's rule stay. Never size a high school rate on a small world; `bar_check` now prints the share of high school seasons that ended with a state title beside the firing rows.

| Share of schools a year | Before PB2 (2016-2025) | +1.0 | 0.0 | +0.2 | Real |
|---|---|---|---|---|---|
| Fired | 6.4% | 15.8% | 6.8% | 8.0% | nobody counts it |
| Head jobs filled | 14.2% | 29.7% | 16.1% | 17.9% | Texas 21%, Florida 23%, Southern California 19%, Maryland 15% |
| Hires from another job within 50 miles | 22% | 72% | 73% | 73% | 63% |

+1.0 is the winter of 2025-26; 0.0 and +0.2 are the winters of 2025-26 and 2026-27. Real counts in `data/real-world/hs_coach_changes.json`. The FBS, the smaller colleges and the NFL have their own sizes and are untouched. Proposed, not confirmed.

Head coaches almost never left to run a school or simply stopped coaching then; built the next day, below.

## High school coaches who leave on their own (2026-12-25)

Thread "Let high school coaches quit coaching". Firings were nearly half of all openings because almost nobody left by choice.

**Cause.** A high school head coach is a teacher first: his salary, his pension and his next step up are the school's. The world gave him a college coach's ways out only. Burnout reads the program's prestige as its pressure, and a high school's is near none, so nobody burned out. Retirement started at 60, though 30 years in the schools earn a full pension sooner. A move into school administration did not exist.

**Fix.** `world/staff/teachers.rs`: he can retire on his pension, move into administration or step down to teach, each from his own age, makeup, stress and home. How it works: `docs/reference/how-it-works/staff-and-coaches.md`, "The coaching ladder and the carousel".

| Share of schools a year | Before, winter 2025-26 | After, winter 2025-26 | After, winter 2026-27 | Real |
|---|---|---|---|---|
| Head jobs filled | 18.0% | 22.2% | 21.2% | Texas 21%, Georgia 24%, Florida 23%, Maine 23%, Southern California 19%, Maryland 15% |
| Fired after the season | 8.4% | 8.1% | 7.0% | nobody counts it |
| Retired, his health included | 3.1% | 3.4% | 3.4% | Texas 3.0% or more |
| School administration | 0% | 1.6% | 1.7% | Texas 1.6% or more |
| Stepped down | 0% | 1.5% | 1.4% | nobody counts it |
| Another job | 6.3% | 7.6% | 7.6% | |

| Share of the hires | Before | After, 2025-26 | After, 2026-27 | Georgia 2026 (98 hires) |
|---|---|---|---|---|
| Promoted from within | 23% | 25% | 25% | 30% |
| A head coach elsewhere the season before | 33% | 31% | 32% | 28% |

Real counts and sources in `data/real-world/hs_coach_changes.json`. Texas's reasons are floors ("at least 57 of 235 gave up coaching"). Nobody counts who steps down to teach, so that size only keeps the total near the states'. Measured on the full-size seed 661 world, games on the stand-in: the same hiring day in January 2026 before and after, then a year played on. Proposed, not confirmed.

**Promotions from within** needed no size of their own. A school carries on with its staff after a man who left on his own (`CARRY_ON`) and not after a firing, so they rose with the exits: a school promotes 36% of the time after a man who took another job, 25% after one who retired, stepped down or went into administration, 14% after a firing. The world keeps two coordinators a high school, and Georgia's 30% counts every assistant.

**The other high school rates on the full-size world.** Promotions from within, 40% on the 0.02 worlds, are 25% here, inside the noise of Georgia's 98 hires. In-season firings are 8 head coaches a season of 14,000 schools; real football has more men who go during a season, most by resigning, but nobody has counted them. Coordinators have no real count to set beside them.

## Lanes (agreed 2026-12-20)

Each in its own fresh thread, in this order:

| Lane | What it builds |
|---|---|
| PB0 | `bar_check`: the ladder's shares by level and era from a world's results, the bar replayed on real paths (the scripts here) and the world's firing tables beside `coach_firings.json` |
| PB1 | Built 2026-12-20. The bar: one store per program, club and school; the ladder by level and era from the rule book (the 24-team playoff in 2027, the end of the power title games); moving 40/20; the means drift; replayed through the 30 years of history so 2026 starts with lived bars |
| PB2 | Built 2026-12-21. Goodwill, heat and the firing read at every level, the roster read both ways and progress in years 1-3; replaces the core of `college_review`, `nfl_firing` and `hs_review` |
| PB3 | Built 2026-12-22. What you see and what it pays: the boss's preseason goals with their reason, the press and stories, donors and recruits reading the heat, rewards on the bar |
| PB4 | In season: the hot seat reads the pace against the bar and the bank |
| PB5 | Coordinators and position coaches judged on their own side (the offer bar lane it waited on merged 2026-12-10). Coordinators built 2026-12-22; position coaches on their own room built 2026-12-22 |

Each lane measures with `bar_check` on a small world and runs the world measure only with Cain's yes on its cost.

## Questions (Cain agreed to all four, 2026-12-20: "agreed")

1. **Milestones are worth how rare they are.** Each level and era's share of teams reaching it, so the 24-team playoff and the end of the power title games re-price the ladder by themselves. My pick: yes. Agreed.
2. **Heat and firing are two reads.** Heat comes from the bar and the bank, the same for everyone; legacy, the buyout, tenure and the boss's patience act only on whether he is fired. My pick: yes. Agreed.
3. **The big games.** A coach's record against ranked teams and the rival adds to the heat beside the milestones (Franklin's losing record against top-10 teams was the reason most cited when Penn State fired him). My pick: yes, sized from real firings. Agreed.
4. **Order.** PB0-PB4 in order; PB5 (coordinators) after PB2, since both rewrite the reviews in `world/staff.rs` (the offer bar lane it waited on merged 2026-12-10). My pick: yes. Agreed.

## Real sources

- Wikipedia, "YEAR NCAA Division I FBS football season", Coaching changes, 2010-2025 (read 2026-12-10), and the sportsdataverse `cfb_schedules` release (CFBD), 2005-2025: `scripts/coach_firings.py`, `scripts/program_bar.py`.
- Clemson 2025: [SI](https://www.si.com/fannation/college/cfb-hq/news/187-win-head-coach-dabo-swinney-faces-hot-seat-pressure-ahead-of-2026-college-football-season), [The Clemson Insider](https://www.theclemsoninsider.com/?p=666741); buyout: [SI](https://www.si.com/fannation/college/cfb-hq/news/dabo-swinney-buyout-contract-clemson-football-coach).
- Boise State 2025: [SI](https://www.si.com/college/boise-state/football/boise-state-offense-vanished-against-quality-defenses-during-2025-college-football-season). JMU 2025: [iHeart](https://937now.iheart.com/content/2025-12-22-jmu-closes-a-historic-year-on-college-footballs-biggest-stage). Vanderbilt: [WSMV](https://www.wsmv.com/2025/11/28/clark-lea-agrees-6-year-extension-remain-vanderbilt).
- 2025 firings: [6abc carousel](https://6abc.com/post/2025-college-football-coaching-carousel-firings-hirings/18019346/); LSU's coordinator: [On3](https://www.on3.com/college/lsu-tigers/news/report-lsu-fires-offensive-coordinator-joe-sloan).
