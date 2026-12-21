# The program's bar: how it works today

Checked against main at 75d55f4 on 2026-12-20 (lane PB1, before it merged). The stand-in's game luck checked over main ce75ac0 on 2026-12-21, before it merged.

What a program's, an NFL club's or a high school's people expect a season to reach (`docs/design/program-bar.md`). Lane PB1 keeps the bar; nothing reads it to decide anything yet (goodwill, heat and the firing read are lane PB2, what you see is PB3, the in-season pace PB4, coordinators PB5), so it changes no result. Every size here is proposed, not confirmed.

## Quick answers

- Where is the bar kept? One store, `World::bars` (`world/bar.rs`, `Bars`): a book per college program, NFL club and high school by id (`college`, `nfl`, `hs`), and each level's season counts (`ladder`).
- Whose is it? The program's. A new coach inherits it (`world/bar.rs`, `Book`).
- What is a season's mark? The worth of the rarest milestone it reached (`bar::mark`).
- What is a milestone worth? -log2 of the share of its level's team seasons (six games or more) that reached it (`Bars::worths`).
- Does a world played on the stand-in price the ladder like the game's worlds? Near it: a stand-in college game is won at `win_chance` on the starters' rating gap with `COLLEGE_SPREAD` 2.5 (`world/season.rs`), sized so FBS win shares spread as real (0.214 apart in 2014-2023); a scale-0.02 world still has fewer 10 and 11 win seasons than real, since a program with under 22 men plays no game (`world/college.rs`) and FBS teams lose those wins (`docs/design/program-bar.md`, "The stand-in's game luck").
- Which share? A milestone the rule book sets the number of (the playoffs and each round, the title, title games, conference, division and district titles) reads this season's share; one the results decide (a bowl, a winning season, 9, 10 and 11 wins) reads its level's last ten seasons (`Rung::open`, `OPEN_SEASONS`).
- So does the 24-team playoff re-price the ladder? Yes, the season it starts: the playoff's share is this season's field over its teams. So does the end of the Power 4 title games in 2027 (`Bars::worths`).
- Which levels have their own ladder? Each college division, the NFL and each state's high schools (`bar::Level`).
- How does the bar move? 40% of the way toward a better mark, 20% toward a worse one; the first season sets it (`bar::moved`, `UP`, `DOWN`).
- What do the means add? Then 10% of the way toward the marks of programs with the same means (`bar::drifted`, `MEANS`).
- When is it booked? College: when the postseason ends (`college::finish`, `bar::book_college`). NFL: after the Super Bowl (`nfl_year.rs`, `bar::book_nfl`). High school: each state's finals (`hs_year::finish_state`, `bar::book_hs`).
- Does 2026 start with lived bars? Yes: the history books every season, so a new world's bars have 30 years behind them.
- An older world file? Its bars are replayed on load from the seasons it keeps (`bar::after_load`, called in `save::read_world`). A file from before PB1 kept no postseason, so its bowls, title games and playoff rounds, NFL division titles and high school playoffs, district titles and rounds count as none there.
- How is it measured? `bar_check world <file>` prints the store beside the measure's own ladder (`crates/afm-tools/src/bar.rs`, `stored_text`).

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

Booking a season again (a reload, the replay) takes the earlier booking off first (`Book::unbook`), so it is booked once.

## What it does not read yet

- No firing, review, goal, press line, donor or recruit reads the bar or its marks (PB2-PB5).
- Coaches' goodwill banks are not kept (PB2). `bar_check`'s own replay keeps one to size them.
- The big games (record against ranked teams and the rival) are PB2's.

## Where the knobs are

- `world/bar.rs`: `UP` 0.4, `DOWN` 0.2, `MEANS` 0.1, `OPEN_SEASONS` 10, `PEER_SEASONS` 5, `MIN_GAMES` 6, `NAME_SPREAD` 0.08, `MONEY_SPREAD` 0.3, `HS_MONEY_SPREAD` 0.1, `OTHER_CONFERENCE` 0.25 (all proposed, not confirmed).

## Related pages

- [staff-and-coaches.md](staff-and-coaches.md): the reviews and firings the bar will feed.
- [college-postseason.md](college-postseason.md): the postseason the ladder reads.
- [scoreboard.md](scoreboard.md): your boss's goals.
