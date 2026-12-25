# The program's bar: how it works today

Checked against main at ce75ac0 on 2026-12-21 (lane PB2, before it merged). The prove-it year on the bar checked over main f9cc910 on 2026-12-21, before it merged. The stand-in's game luck checked over main ce75ac0 on 2026-12-21, before it merged. The vote of confidence counting goodwill once checked over main ef80d4b on 2026-12-22, before it merged. The last-chance season checked over main 8f1160e on 2026-12-22, before it merged. The expiring deal checked over main 71c765f on 2026-12-22, before it merged. A kept coach's deal by his standing checked over main d05d177 on 2026-12-22, before it merged. The boss's goals, the heat's readers and the rewards checked over main 98a7518 on 2026-12-22 (lane PB3), before it merged. The levels below the FBS checked over main d05d177 on 2026-12-22 (lane PB5 and the kept coach's shorter extension merged after, not measured with them), before it merged. A stand-in's games checked over main 7842e1d on 2026-12-23, before it merged. A season without a postseason (a ban) checked over main e660252 on 2026-12-24, before it merged. The high schools' shift on the fit checked over main e92316c5 on 2026-12-24, before it merged.

What a program's, an NFL club's or a high school's people expect a season to reach (`docs/design/program-bar.md`). Lane PB1 keeps the bar; lane PB2 keeps each head coach's goodwill bank and the heat, and the reviews after the season read them to fire or keep him and lane PB3 the goals your boss sets, the talk about a coach's job, donors and rewards (the in-season pace is PB4). Every size here is proposed, not confirmed, except the firing read's, which are a fit to real firings.

## Quick answers

- Where is the bar kept? One store, `World::bars` (`world/bar.rs`, `Bars`): a book per college program, NFL club and high school by id (`college`, `nfl`, `hs`), and each level's season counts (`ladder`).
- Whose is it? The program's. A new coach inherits it (`world/bar.rs`, `Book`).
- What is a season's mark? The worth of the rarest milestone it reached (`bar::mark`).
- And when a ruling closed the postseason? The season counts as what teams of its record reached at its level over the ten years before it, never under what it did reach (`bar::closed_mark`; "A closed postseason" below).
- What is a milestone worth? -log2 of the share of its level's team seasons (six games or more) that reached it (`Bars::worths`).
- Does a world played on the stand-in price the ladder like the game's worlds? Near it: a stand-in college game is won at `win_chance` on the starters' rating gap with `COLLEGE_SPREAD` 2.5 (`world/season.rs`), sized so FBS win shares spread as real (0.214 apart in 2014-2023); the seed 677 world at scale 0.02 still had fewer 10 and 11 win seasons than real, partly because a program with under 22 men played no game; since PR 1312 a thin program plays after the spin-up with its missing starters at its division's typical starter (`world/college.rs`; `docs/design/program-bar.md`, "The stand-in's game luck").
- Which share? A milestone the rule book sets the number of (the playoffs and each round, the title, title games, conference, division and district titles) reads this season's share; one the results decide (a bowl, a winning season, 9, 10 and 11 wins) reads its level's last ten seasons (`Rung::open`, `OPEN_SEASONS`).
- So does the 24-team playoff re-price the ladder? Yes, the season it starts: the playoff's share is this season's field over its teams. So does the end of the Power 4 title games in 2027 (`Bars::worths`).
- Which levels have their own ladder? Each college division, the NFL and each state's high schools (`bar::Level`).
- How does the bar move? 40% of the way toward a better mark, 20% toward a worse one; the first season sets it (`bar::moved`, `UP`, `DOWN`).
- What do the means add? Then 10% of the way toward the marks of programs with the same means (`bar::drifted`, `MEANS`).
- When is it booked? College: when the postseason ends (`college::finish`, `bar::book_college`). NFL: after the Super Bowl (`nfl_year.rs`, `bar::book_nfl`). High school: each state's finals (`hs_year::finish_state`, `bar::book_hs`).
- Does 2026 start with lived bars? Yes: the history books every season, so a new world's bars have 30 years behind them.
- An older world file? Its bars are replayed on load from the seasons it keeps (`bar::after_load`, called in `save::read_world`). A file from before PB1 kept no postseason, so its bowls, title games and playoff rounds, NFL division titles and high school playoffs, district titles and rounds count as none there.
- How is it measured? `bar_check world <file>` prints the store beside the measure's own ladder (`crates/afm-tools/src/bar.rs`, `stored_text`), the world's FBS firings by heat beside the real ones (`heat_text`) and head coaches forced out a season at every level (`forced_text`).
- What is goodwill? Each head coach's bank with his program: a season above the bar adds how far above; one under it draws on the bank first; the bank keeps two thirds of itself a year (`bar::judged`, `KEEP`). It is booked with the season, on the coach the season is credited to (`Marked.coach`, `Marked.bank`), so a new coach starts empty, and so does one who left and came back. A head coach suspended for most of a season keeps his own bank, and a stand-in's games count in it as his roster should have done in them (`bar::his_season`; `staff-and-coaches.md`, "Who led the games"); the bar itself moves on the team's real season.
- What is heat? The shortfall under the bar the bank didn't cover (`Marked.heat`), the same for every coach at that program and bar.
- Who reads the heat beside the reviews? The press, recruits, players, donors and his own assistants (lane PB3, "Who reads the heat" below).
- Where do your boss's goals come from? The next rungs of the ladder from where the bar sits (lane PB3, "The boss's goals" below).
- What reads it? The reviews after the season: the college athletic director's (`staff::college_review`), the NFL owner's on Black Monday (`staff::nfl_firing`) and the high school principal's (`staff::hs_review`), through `staff/review.rs`. See "The firing read" below.

## What each season keeps

- College (`program.rs`, `ProgramSeason.post`, `Post`): a bowl (any game past its conference's own, a playoff game too), its conference's title game, and the deepest playoff round it played, in rounds from the title game (0 the title game, 1 the semifinals, 2 the quarterfinals). Each postseason game adds to it as it is played (`college.rs`, `Post::played`, `rounds_from_final`), and the season's row takes it at the season's end. A bye's round counts once the team plays the next round.
- NFL (`nfl_year.rs`, `NflTeamSeason.division_title`): the division winners are each conference's first seeds, one a division (`black_monday`, `field`). The round it went out in was kept already (`round`).
- High school (`high_school.rs`, `HsSeason.playoffs`, `reached`, `district_title`): made the playoffs (a seed in a bracket), the deepest round reached in rounds from the state final (`hs_playoffs.rs`, `Bracket.reach`, noted each time a round's slots are set; a pool of eight counts as the quarterfinals), and a district title: the best district record among the district's schools that played district games, ties sharing it (`hs_year.rs`, `district_champions`).

## The ladder

The rungs (`bar::Rung`): a bowl, a winning season, 9, 10 and 11 wins, the conference title game, a conference title, a division title, a district title, the playoffs, the rounds from the round of 64 to the title game, and the title.

- College: a bowl, a winning season, 9, 10, 11 wins (vacated wins count), the title game, a conference title, the playoffs, each round reached, the national title (`reached_college`).
- NFL: a winning season, a division title, the playoffs, the wild card round, the divisional round, the conference final, the Super Bowl, the title (`reached_nfl`).
- High school: a winning season, a district title, the playoffs, each state round reached, the state title (`reached_hs`).
- Reaching a round counts every round before it, so a bye team counts in the round it skipped.
- A level's season row keeps its team seasons of six games or more and how many reached each rung (`Rungs`); a season of fewer games still gets a mark (`MIN_GAMES`).

## The bar

Each season (`book_level`):

1. Each team's mark from this season's ladder.
2. Its book takes the season: the mark, the bar before it (none for the first) and the means.
3. The means: the level's other programs this season, each by its average mark over its last five seasons (`PEER_SEASONS`, `Book::recent`), weighed by how near its name and money are, as a bell (`NAME_SPREAD` 0.08 of the name, `MONEY_SPREAD` 0.3 of the log of the budget; a high school's `HS_MONEY_SPREAD` 0.1 of its resources), a program in another group at a quarter weight (`OTHER_CONFERENCE`). College reads its conference that season, the name `Program.tradition` and the athletic budget in today's dollars (`staff::budget_today`); a high school its state's classification, `prestige` and `resources`; every NFL club the whole league alike.
4. The bar moves toward the mark (40% up, 20% down), then 10% toward the means. The first season's mark sets it, with no drift.

### A closed postseason

An NCAA ban or a state association's leaves a team no title game, bowl or playoff to reach (`ProgramSeason.post.closed`, from `CollegeSeason::banned`; `HsSeason.closed`, from `association::Held::banned`). Until 2026-12-24 that season was marked as one that missed them, so a 10-2 coach could be in heat for a bowl nobody let him play, and his program's bar fell with it.

- Its mark is the average mark of the level's seasons with a record near its own over the ten years before it (`closed_mark`, `near`, `SHARE_NEAR`), at an FBS program at least a bowl's worth once it won six with no losing record, and never under what it did reach. A ban excuses the bowl, not the losing.
- One mark, so everything that reads it follows: the reviews of computer coaches and yours (`staff/review.rs`), the heat and the goodwill bank, the bar itself, the talk about his job, donors, new deals and your boss's reward talk (`boss::season_over`).
- The ladder still counts only what was reached, so nobody else's milestones get cheaper.
- A banned team is not still playing for a title, whatever its rank (`college::still_contending`): the review no longer skips it.
- Your boss says so in the review meeting (`boss::review_open`).
- A season in an older file keeps the mark it was booked with. The NFL closes no postseason.

Booking a season again (a reload, the replay) takes the earlier booking off first (`Book::unbook`), so it is booked once.

## The firing read (lane PB2)

`world/staff/review.rs`. The review reads the season against the bar, then the boss's chance to make a change.

1. **The season so far.** College reviews come the Sunday after rivalry week, before the bowls: the season's mark reads what it has reached by then, in the FBS a bowl once it is eligible (six wins and no losing record), below it a place in its division's playoff field, picked before the review (`reached_college_so_far`; "Below the FBS" below), on the ladder as it stood after last season (`worths_before`); a season whose postseason was closed reads its record instead (`closed_mark`). The NFL reads Black Monday's: a winning season, the division and the playoff field. A high school's season is booked by the state finals, so its review on 20 January reads the booked mark.
2. **The heat** at the program's bar before the season and his bank (`Book::standing`, `bar::judged`).
3. **The read** (`Read::settle`): the heat, less 1.5 heat a share of the season won over the roster's expectation (`ROSTER`: a thin roster that wins lowers it, a stacked one that loses raises it), plus the boss's other reads kept in season shares at 4 heat a share (`SHARE_HEAT`: your boss's trust and goals, the stories around him, a new NFL owner), plus the athletic director's read error (`ERROR_HEAT` 2 heat a share of his judgement's 0.02-0.1). Never under 0.
4. **The chance** (`Read::chance`), a logistic on real FBS head coaches still in the job after the regular season, 2010-2025 (`data/real-world/coach_heat.json`, `fit_after_the_season`, from `scripts/coach_heat.py`): −2.976 (`INTERCEPT`), +1.992 × (1 − e^(−read / 0.4)) (`HEAT`, `HEAT_SCALE`), −2.728 in his first season and −1.247 in his second (`SEASON_1`, `SEASON_2`; a new NFL owner lifts them by his sweep, `fresh`), −1.702 × legacy (`LEGACY`: a national title here counts 2, a conference title 1, before this season, each fading 5% a year to half, capped at 2, over 2; the NFL counts Super Bowl titles 2 and appearances 1, high schools state titles 2), −0.859 for a regular-season win over a team in the AP poll the week of the game (`BEAT_RANKED`), +0.201 for two or more ranked losses and no ranked win (`RANKED_LOSSES`), −0.451 for winning the rivalry game (the last one played) and −0.024 for losing it (`RIVAL_WON`, `RIVAL_LOST`), and progress in seasons 1-3 at weights 1, 2/3 and 1/3: −0.326 × his win share's gain over last season (held to 0.3, over 0.3; `PROGRESS`) and −0.6 × the mean of what else a boss sees (`PROGRESS_SEEN`: the margin a game against last season's over 10 points, close losses against blowouts, his classes against the three before him and the roster against the one he inherited).
5. **The boss.** College: × the athletic director's hurry (`hot_seat::ad_hurry`), × 1.3 for a new athletic director in his first three seasons who didn't hire him (`NEW_AD`), × the level's readiness to let a coach go (FBS 1, FCS 0.85, Division II 0.42, the NAIA 0.2, Division III 0.06, junior colleges the NAIA's; `level_share`, sized on the seed 701 world so each level's after-the-season share meets real's in `data/real-world/coach_firings_lower.json`), × the buyout factor (as before), at most 0.85, none while still playing for a title. NFL: the fit shifted by +0.75 (`NFL_SHIFT`), × the owner's hurry, at most 0.9. High school: the fit shifted by +0.2 (`HS_SHIFT`, sized on a full-size world, so 7% to 8% of schools let their head coach go a year and about 22% fill the job since head coaches also leave on their own, [staff-and-coaches.md](staff-and-coaches.md), real 15% to 24% by state, `data/real-world/hs_coach_changes.json`; it was +1.0 until 2026-12-24, sized on a scale-0.02 world whose schools mostly win their state title every year), at most 0.85, none after a state title.
6. A season under the bar is a read of 0.12 or more (`UNDER_READ`): a vote of confidence is read from it (item 7). A deal that runs out is the same draw as a firing (college, since 2026-12-22): with nothing owed the buyout factor is 1, a coach the draw lets go is "not retained when his contract ran out", and a kept one is renewed (`staff::college_review`): after a season under the bar by a year or two past the coming season at the same pay, with no early extension or raise for a good record (`staff::kept_term`; [staff-and-coaches.md](staff-and-coaches.md), "Contracts"). The fit already counts deals not renewed as forced out, and real FBS schools extend the coaches they keep (one of 188 forced out after the season, 2010-2025, was a deal not renewed). Before 2026-12-22 any expiring deal after a season under the bar ended for sure. The for-cause review and a kept coach's seat carried into next season (`hot_seat::carry`) work as before.
7. **The vote of confidence** (college, since 2026-12-22): the review draws once against the chance above and against the same season read with nothing built here (`Read::without_goodwill`: no legacy, an empty bank, the shortfall the bank covered back as heat, `Read.covered`, with the same reads beside it, `Read.beside`). Under the first he is fired; between the two his record with this program kept him, and a coach five seasons or more in the job who rarely left one gets a vote of confidence and a prove-it year, if that bare read is under the bar. The vote comes out of the coaches the fit keeps, so titles and goodwill here count once (before, a second roll saved 60-95% of loyal winners the fit had fired, and read a .700 career record at any school as winning).
8. **The last-chance season** (college, since 2026-12-22): a prove-it year ends at the next review either way, read through the same fit and draw with one more term: +0.977 × the heat the season he was backed after left (`Marked.heat`, `bar::Book::heat_of`) × this season's, both on the fit's bend (`PROVE_IT`, `Read.pressed`). It is fitted on top of the shipped fit on real FBS head coaches five seasons or more in the job and kept after a season under the bar (`coach_heat.json`, `last_chance`: ±0.6). So at heat 1 both years, with nothing else, he goes 42% of the time before the boss's reads, against 24% without the down year; at or over the bar this time the term all but goes with the heat. A firing names his prove-it year in the news. Real: kept after heat 0.5 or more, then a second season under the bar, 23% forced out after it (6 of 26; the term predicts 21%), 0 of 15 after one at or over it; when goodwill or titles covered the down year, 8% (4 of 48). Before 2026-12-22 any season under the bar ended a prove-it year for sure.

### Below the FBS

Built over main 9371caf on 2026-12-24, before it merged. Only the FBS plays bowls. Until then the review credited every college team with six wins with a bowl, and below the FBS the bowl rung is as rare as a playoff place, so a 6-5 FCS coach was read as a playoff coach.

- **What counts** (`review::reached_college_so_far`): a winning season, 9, 10 and 11 wins, the league title and a place in the division's own playoff. Six wins earn nothing by themselves. The field is picked the Sunday its regular season ends, weeks before the review, so a team in it is read as in the playoffs, its bye or first round still to come.
- **A team still in its playoff** isn't reviewed that Sunday, as an FBS team chasing the title isn't (`college::title_ahead`).
- **Ranked games** are read by the division's own weekly ranking (`college-postseason.md`, "Below the FBS"), not the AP poll, which never holds a smaller school.
- **During the season** each level fires on its own share of the FBS's readiness (`in_season_share`: the FCS 0.22, every level below it 0.1; 0.4 and 0.2 before).
- **Measured** on seed 829 (scale 0.02, 30 years, seasons 2001-2025), the same world before and after; forced out a season (in season / after it):

| Level | Before | After | Real |
|---|---|---|---|
| FBS | 8.9% (3.6 / 5.3) | 8.8% (3.3 / 5.5) | 9.4% (4.3 / 5.2) |
| FCS | 8.9% (2.2 / 6.7) | 8.0% (1.4 / 6.6) | 7.3% (1.3 / 6.0) |
| Division II | 5.1% (1.5 / 3.6) | 4.6% (0.7 / 4.0) | 4.6% (0.8 / 3.8) |
| NAIA | 4.5% (1.7 / 2.7) | 2.9% (0.7 / 2.2) | 2.4% (0.4 / 2.1) |
| Division III | 2.7% (1.6 / 1.1) | 1.6% (0.8 / 0.8) | 1.9% (0.7 / 1.1) |
| Junior colleges | 3.6% (1.6 / 2.0) | 3.0% (1.0 / 2.0) | none |

- **Why the after-season sizes hold.** The heat an FCS coach at .500-.790 leaves went from 0.02-0.09 marks to 0.23-0.38, and the chance for a .600 coach who missed the playoffs from about 2.3% to 2.7%. Two things pull the other way: a team still in its playoff is no longer reviewed (13% of FCS reviews), and wins over ranked teams count for the first time. So the level's average chance stayed (the FCS 6.02% to 5.98%), and who goes changed, not how many.
- **The class rank** (one rank everywhere, `class_rank.rs`) hardly moves a firing: it is half of one of up to three progress parts, in seasons 1-3 only. On the same reviews it changes the FBS's yearly rate by under 0.01 points, and one coach's chance by about 0.01 to 0.04 points on average; below the FBS nothing measurable.

Real FBS head coaches after the regular season (`coach_heat.json`, third season on, all forced out, in season included): 4.3% at no heat, 16% at 0-0.5, 27% at 0.5-1, 28% at 1-1.5 and 1.5-2. A coach whose bank covered part of a shortfall of 1 or more: 5%; with an empty bank 36%. Heat 1 or more with a national title or two conference titles here 11%, none 39%. Seasons 1-3 at heat 0.5 or more: 0 of 47 improving by 0.15 were forced out, 14.5% of the rest.

## The boss's goals (lane PB3)

`world/folk/bar_goals.rs`, set by `boss::draft_all` at the goals meeting. In words with a reason, never a number of the bar.

- **The bar he asks by** (`asks`): your program's bar, with what you said in public on it. In your first three seasons after a team that had fallen, the mark a team like that reaches by then (`boss::build_years`, which reads the bar at your arrival, in win share, as the program's own level in place of its four seasons before).
- **The wins he asks for** are what teams at your level win in seasons that reach that mark: the win shares of the level's last ten years near it, averaged (`bar::share_at`), less 0.01 a point of his patience over 10.
- **The ladder is next season's** (`bar::ahead`): the newest season's worths, with the FBS playoff's rungs on the new season's own field.
- **Three tiers** (`milestones`, `Goal.tier`): what he expects (the rarest milestone at most 0.15 over the bar, `EXPECT_REACH`), a good year (the first 0.25 or more over it, `GOOD_OVER`) and a special one (the first 0.5 over that, `SPECIAL_OVER`). A milestone your team can't reach (an independent's conference title, a postseason ban) isn't asked. A program with no rung left over its bar is asked to go unbeaten.
- **Only what he expects can count against you.** A good year met adds 0.04 of trust and a special one 0.08 (`GOOD_TRUST`, `SPECIAL_TRUST`); missing one is "Not this year" on the screens and costs nothing. The midseason pace, your talks, the scoreboard and the high school school review read it the same way.
- **Playoff goals** still open at the review are settled the morning after the game that decides them (`boss::settle`, up to 45 days on): the college and NFL reviews come before the title games.
- **Before he sits down with you**, the setup page, the offer letter and Home say the same three in one line (`bar_goals::expectation`).
- **What you say in public** (championships promised, "it's a process") lies on the bar you are judged by, up to 0.4 marks (`bar::lift`, `PUBLIC_LIFT`): three seasons when it raises it, the first only when it lowers it. The season's booking keeps it (`Marked.lift`); the program's own bar never moves with it.

## Rewards on the bar (lane PB3)

- **Yours** (`boss::earned`, `reward_open`): a good year (a good goal met, or the season 0.25 marks or more over the bar) opens a talk where he puts one thing behind it, a special one (a special goal met, or the title from under its bar) two. You pick: a new deal (two more years and a raise on the table, and you talk out the rest: `staff-and-coaches.md`, "Your own contract"), 10% more staff money, a project, and in college 10% more recruiting money or 8% more for the players' pay. After a special year an NFL owner can hand you the final say on the roster. Left to your staff, it is staff money.
- **AI head coaches** (`staff::college_review`, `pay::nfl_kept`): a good year is a season 0.25 marks or more over the bar (`REWARD_OVER`) or a title, no longer a .600 record or wins over the roster, so nine wins earn a new deal where a bowl is a good year and not where the playoff is the bar. A season a full mark over it (`BREAKTHROUGH`) is extended whatever is left on the deal.

## Who reads the heat (lane PB3)

`world/staff/hot_seat.rs`. The boss's own seat (`on`) is unchanged; these read the heat his last booked season here left (`heat`).

- **People talk about his job** (`talked`): heat of 1 mark or more (`TALK_HEAT`) after two or more seasons here, no title here fresh enough to stand on (`TALK_LEGACY`), until this season runs 0.1 of a win share over the last one from game 4 on. Of real FBS seasons 2010-2025, 18% left that much heat and 15% kept the coach (`coach_heat.json`, `by_heat`); without first-year men and title winners about one in ten, the ten to fifteen names on a preseason list.
- **Whether his job is in doubt** (`unsure`: his seat, the talk, or an interim's): a recruit's and a transfer's question, your tenure point, a rival staff's claim about your job (`ground/race.rs`), a player's question about next year, a long promise's belief, the staff's win-now lean, the portal desk's nerve. The press asks about it and the hot-seat story runs on it.
- **His own read** (`feel`, 0-1): the heat on the firing read's bend, times the grace of a second season and of his titles here, as the review weighs them. He weighs an offer by it (up to 0.03), his assistants theirs (up to 0.025, `STAFF_SEAT`), and his staff takes more academic risks in recruiting.
- **Donors** (`capital/gifts.rs`): a yes to a drive reads the last two seasons over or under the bar (`results`), not the win share; after the season each donor who knows the head coach warms (up to 0.06) or cools (up to 0.08) toward him (`after_season`); and the big booster walks away on the heat (0.025 + 0.06 at its fullest, `program::BOOSTER_HEAT`), not on any season under .400.

## What it does not read yet

- The in-season hot seat still reads the season's pace on its own (PB4).
- No goal asks for players drafted: the draft is after his review.
- Progress doesn't read who stayed (his starters and young players who didn't enter the portal) or his young players' growth against their age group; the roster against the one he inherited stands in for growth.

## Where the knobs are

- `world/bar.rs`: `UP` 0.4, `DOWN` 0.2, `MEANS` 0.1, `OPEN_SEASONS` 10, `PEER_SEASONS` 5, `MIN_GAMES` 6, `NAME_SPREAD` 0.08, `MONEY_SPREAD` 0.3, `HS_MONEY_SPREAD` 0.1, `OTHER_CONFERENCE` 0.25, `KEEP` 2/3 (all proposed, not confirmed).
- `world/folk/bar_goals.rs`: `EXPECT_REACH` 0.15, `GOOD_OVER` 0.25, `SPECIAL_OVER` 0.5; `world/folk/boss.rs`: `GOOD_TRUST` 0.04, `SPECIAL_TRUST` 0.08; `world/bar.rs`: `PUBLIC_LIFT` 0.4, `PUBLIC_SEASONS` 3; `world/staff/hot_seat.rs`: `TALK_HEAT` 1, `TALK_SEASONS` 2, `TALK_LEGACY` 0.5, `TALK_BETTER` 0.1; `world/staff.rs`: `STAFF_SEAT` 0.025; `world/staff/pay.rs`: `BREAKTHROUGH` 1; `world/capital/gifts.rs`: `COOLED` 0.08, `WARMED` 0.06; `world/program.rs`: `BOOSTER_HEAT` 0.06 (all proposed, not confirmed).
- `world/staff/review.rs`: the fit's `INTERCEPT`, `HEAT`, `HEAT_SCALE`, `SEASON_1`, `SEASON_2`, `LEGACY`, `BEAT_RANKED`, `RANKED_LOSSES`, `RIVAL_LOST`, `RIVAL_WON`, `PROGRESS` (from `coach_heat.json`); `PROGRESS_SEEN` −0.6, `ROSTER` 1.5, `SHARE_HEAT` 4, `ERROR_HEAT` 2, `UNDER_READ` 0.12, `LEGACY_FADE` 0.95, `LEGACY_FLOOR` 0.5, `NFL_SHIFT` 0.75, `HS_SHIFT` 1, `FCS_SHARE` 0.85, `D2_SHARE` 0.42, `NAIA_SHARE` 0.2, `D3_SHARE` 0.06, `JUCO_SHARE` (the NAIA's), `FCS_IN_SEASON` 0.22, `SMALL_IN_SEASON` 0.1, `NEW_AD` 1.3 (proposed, not confirmed).

## Related pages

- [staff-and-coaches.md](staff-and-coaches.md): the reviews and firings the bar will feed.
- [college-postseason.md](college-postseason.md): the postseason the ladder reads.
- [scoreboard.md](scoreboard.md): your boss's goals.
