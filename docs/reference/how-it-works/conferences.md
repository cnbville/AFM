# Conferences: moves and league schedules, how it works today

"Leagues and levels below the FBS" checked on 2026-12-25 (thread "Let small colleges change leagues or drop football"), before it merged. Checked over main 998a942 on 2026-12-23 (thread "Make big leagues invite the right schools"), before it merged; "League rules by year" and "League schedules" over main 36eed60 on 2026-12-23 (thread "Follow each league's rules by year"); "When the games are played" over main 2762c18 on 2026-12-24 (thread "Balance road and home games"), its Week 0 and games a season over main d8f77f6 the same day (thread "Stop so many teams opening early"), when teams open over main af2859f4 the same day (thread "Stop college teams opening weeks late"), "Who comes to town" over main 40fb483 the same day (thread "Give college seasons their real length"), "Published schedules" over main 71017cd2 on 2026-12-25 (thread "Play the published future schedules").

Who changes FBS conference after 2026, what the networks pay for a school, and what a league with no team left holds. The history before 2026 is the real one (`college_history.csv`). Every size here is proposed, not confirmed; the targets are the real moves of 2005-2025 (`data/real-world/realign_real.json`, from `data/real-world/scripts/realign_real.py`).

## Quick answers

- What is a school worth to the networks? Its pull (0.55 × fans^1.5 + 0.25 × prestige + 0.2 × tradition) times its market, (its homes ÷ 2.5 million)^0.25 (`world/finance/college.rs`, `media_value`).
- Does a school count its whole state? No. Its homes are its state's people times its share of the pull of the Division I schools there that play: Rice brings the part of Texas that watches Rice, Nebraska all of Nebraska (`media_value`). Before 2026-12-23 every school counted its whole state.
- Who picks, the league or the school? The league. Its members read each school, invite the ones that clear their bar, and the school says yes or no (`world/finance/realign.rs`, `realign`, `case`, `yes_chance`).
- What does a league read? The school's TV draw and its last three seasons against who it played, each against the league's average member; whether it played worse than the league's weakest member; its academics; its mean miles to the members; its ties; members in its state with more pull (`realign::case`).
- When does a league shop? Always when it is under eight members, 80% of summers after it loses a member, 45% when its deal comes up within two seasons, 15% otherwise (`realign::shop_chance`).
- Does a big league ever take a school from below that has played worse than its weakest member? No: that school's bar is out of reach (`realign::case`). Between power leagues and below them it only costs the read.
- How many does it take? Up to four when it refills (under eight or a member lost), else two, and never past 18 members for a power league or 14 for the others (`realign::realign`, `POWER_MOST`, `OTHER_MOST`).
- Does a school ever say no? Yes. A power school never steps down; a school from below says yes to a power league 95% of the time; any other move needs more pay after the exit fee, or (inside the Group of 5) a league much nearer home for about the same money (`realign::yes_chance`).
- Can an FCS school be invited? Yes. A league under eight members fills from below; its results read at 0.6 of an FBS season's (`realign::form`, `FCS_FORM`). Since 2026-12-25 any league outside the power four also asks one when it has lost a member, is under twelve or simply has room (`world/lower/levels.rs`, `to_fbs`): the FCS school its members read best, if it has 10,000 seats and clears the bar. It says yes seven times in ten and pays the NCAA's 5 million dollar fee.
- Does a league of dropped programs still draw schools? No. A dropped program keeps its last conference (Wichita State's 1985 Missouri Valley, Pacific's Big West), but only schools that play count as members; a league with none holds no deal (`college::football_members`, `open_deals`, `run_deals`).
- Is Notre Dame ever invited? No: it stays independent (`realign::realign`).
- What does the brand page (L7) read? The same case: its target is the next level's league that reads you best, and "would vote you in" is that league's bar (`legacy/college.rs`, `target_conf`, `brand_vs`).
- What happens to an older file's deals? Their price per unit of pull is refit once on load on today's values, so what each league is paid today doesn't move (`college::reprice_deals`, `Deal::by_share`).

- Do leagues below the FBS change? Yes, since 2026-12-25, at every level: schools change league, leagues begin and end, and schools move up or down a level ("Leagues and levels below the FBS" below). Before that nothing below the FBS ever moved after 2026.
- Are the real future schedules in the game? Yes, every opponent the FBS schools had published by 25 December 2026: the whole 2026 season, and from 2027 to 2037 what is out so far ("Published schedules" below). The dates are the world's own.
- Who does a school play in its league? The opponents its league plays every year, then the ones it has waited longest for, so no pair waits longer than the rotation needs ("League schedules" below). Before 2026-12-23 the open games were drawn at random each year.
- What if a storm is due? The game moves a day or two, to an open Saturday, or is a no contest ([clock.md](clock.md), "Games the weather moves"; `world/storms.rs`, over main 2bfe026 on 2026-12-25).

## League rules by year (`world/league_rules.rs`)

One place knows a college league's rules in a season. The schedule, the title games, the standings, the odds and the stories ask it. The rules are data, a source on each row: `data/real-world/league_games.csv` (counts) and `league_schedules.csv` (divisions, yearly games, `title`, `site`, `tiebreak`). After 2026 the last known rule goes on.

- **League games** (`games`): the league's real count that year, else eight, never more than one against each other member. The SEC 6, 7, 8 (1992) and 9 (2026); the Big Ten 9 from 2016; the Big 12 9 from 2011; the ACC 8, then 9 from 2026; the Pac-10 9 from 2006; the Pac-12 7 from 2026. Below the FBS too: the GAC 11, the PSAC 6, 7 and 10, and so on. Before 2026-12-23 every league below the FBS played eight and the ACC never moved to nine.
- **When not every member plays the same number:** in 2026 Boston College, Clemson, Florida State, Georgia Tech and North Carolina play eight ACC games and the other twelve nine, as published. From 2027 the ACC's 17 schools can't all play nine, so one plays eight, a different one each year (Clemson in 2027, as published). Any league with an odd total does the same.
- **Who plays the title game** (`race`): the two division winners, or the top two, by the league's own rule that year. Top two since: the ACC 2023 (and 2020), the Pac-12 2022, the Big 12 2017, the American 2020, Conference USA 2022, the Mountain West 2023, the SEC, Big Ten and MAC 2024. The Sun Belt and the SWAC still match division winners. The WAC played one in 1996-1998. The Power 4 play their last in 2026. A league that lost its divisions (three schools apart, or no game left for the others) plays its top two. Before 2026-12-23 every title game matched the top two.
- **Ties** (`Table`): each league's published steps, in order: head to head, the common opponents, the best placed of them down the table, the opponents' records, the division's record, total wins, the ranking. The ACC from 2026 goes from head to head to the ranking. A step that parts some of the tied keeps the best of them, who start over at the first step. A league with no steps on file: head to head (its division's record next, with divisions), the common opponents, the ranking. The SEC's scoring-margin step and the computers read as the ranking.
- **Where** (`title_site`): each year's real neutral site, else the better seed's stadium.
- **On screen:** `World::college_standings` gives a table for each division when the winners play for the title, else one table, in the league's own order. The team page, the polls page, the season page's finish and the standings page all read it.
- **What stays out:** 2020's pandemic rules (the world plays a full season), except the ACC's ten games with Notre Dame in it.

## League schedules (`world/league_rota.rs`)

Every college league at every level sets its games when the season's schedule is built (`schedule::build`), before contracts and other games go in.

- **How many:** each member's own count that year (`league_rules::games`, above).
- **Every year:** the league's divisions and yearly opponents of that season, from the real leagues' formats since 1984 (`data/real-world/league_schedules.csv`; after 2026 the last known format goes on). A league with no format on file plays only its listed rivalries every year (`form`).
- **Rivalries:** a league whose yearly games are all on file lets its other rivalries rotate, as the SEC does with Alabama and LSU from 2026. A rivalry with a school that joined later stays yearly.
- **The rest rotate** (`worth`, `opponents`): the return of last season's first game comes first, then pairs that have never met, then the longest wait. Most leagues play an opponent two years running, home and away; the ones marked `single` change every rotating game each year (the SEC, Big Ten, Big 12 and ACC now).
- **Where:** the school that hosted longest ago hosts (`hosts`). A site repeats only when home and road games can't come out even otherwise (one more or fewer in an odd count), and a pair that has repeated is the last to repeat again. A yearly rivalry keeps its real alternation (`data/real-world/rivalry_hosts.csv`, `rivalry_host`); a neutral site stays neutral. Rivalries outside a league use the same alternation.
- **Members change:** the memory is by pair of schools, so a newcomer has met nobody and comes first; everyone else keeps their turn. A newcomer joins the smallest division. Divisions are dropped when one is three schools bigger (`split`) or when they leave a member no game for the rest of the league, as in the ACC with Notre Dame in 2020 (`form`).
- **Army and Navy** play eight league games each beside their own game, which is never a league game.
- **Memory:** every pair's last meeting and when each last hosted, up to 30 years back, on the season (`CollegeSeason::met`). A file from before 2026-12-23 has none and starts from the seasons it holds.
- **Weeks:** a league that plays in every week it has (the GAC's 12 schools, 11 games in 11 weeks) takes its weeks from the rounds of a round robin, seated around its rivalries' dates (`schedule.rs`, `round_robin`). One game at a time left its last pairs without a week.
- **An odd count** (the ACC's 17 schools at nine games) leaves one school a game short, a different one each year (`league_rules::games`).

Over 40 seasons of one format (`tests/league_rota.rs`, 146 real leagues since 1984 and plain ones of 4 to 24 schools): the longest wait between two members, and the longest until a school hosts the same opponent again.

| League | Longest wait | Hosts again within | Real plan |
|---|---|---|---|
| SEC from 2026 | 2 years | 4 | the same |
| SEC 2014-23 | 6 | 12 | the same |
| Big Ten from 2024 | 3 | 12 at worst | everyone home and away in five |
| Big 12 from 2024 | 2 | 10 at worst | everyone home and away in four |
| ACC from 2024 (17 schools) | 3 | 10 at worst | everyone home and away in seven |
| MAC, CUSA, 14 schools in divisions | 7 | 8 | 6 to 7 |

In a league whose opponents change every year, nine games in ten go to the other school and the tenth stays, to keep home and road games even; the real leagues plan their sites years ahead and do a little better.

Real waits by league: `data/real-world/league_rotation.json`.

## Published schedules (`deals::publish`, `league_rota::Form::published`)

Before 2026-12-25 the world signed every contract itself and drew every league's opponents from 2026 on, so a career's first schedules were invented although the real ones were out.

- **What is in it** (`data/real-world/future_games.csv`, the source of every row in `data/real-world/README.md`): all of 2026's FBS games as played (572 league games, 315 others), then what the schools have published: 302 contracts for 2027, 245 for 2028, 190 for 2029, 160 for 2030, down to 12 for 2037. About three of a Power 4 school's games outside its league are set for 2027 and four of a Group of 5 school's. League opponents already announced: the SEC to 2029, the Big Ten to 2028, the ACC and Big 12 for 2027, where a school's page lists them.
- **How the contracts go in:** once, on the books of the season before the first they cover, in place of the ones the world had signed for those seasons (`publish`, `to_publish`). The athletic directors then fill what is open around them (`top_up`). A smaller school that never gets a return game is a bought game with the going guarantee; the rest are home-and-homes; the money is the world's own, since few contracts are public. A Deal says so (`Deal::published`).
- **What still gives way:** when a season has too many games, the world's own contracts go first, then a published bought game, then a published series, of which only that season's game goes; yours go last (`trim`, `stands`). From 2027 the playoff's qualifying standard (ten games against Power 4 schools and Notre Dame) came after most of these lists, so a Power 4 school whose published three are all smaller schools buys one out. A pair that shares a league by then leaves its game to the league, and a school that no longer plays football drops out.
- **League games:** an announced pair plays before the yearly opponents and the rotation, at its announced site (`worth`, `ANNOUNCED`), while both schools are still in the league they were in for 2026. The rotation fills the rest and counts them in its memory.
- **Neutral sites:** the real stadium (`SITES`; the ones marked `PUBLISHED_ONLY` never host a game the world signs itself), for rivalries and league games too: Florida and Georgia in Atlanta in 2026 and in Tampa in 2027. A game abroad is played at its host's own stadium.
- **Rivalries that rest:** the seasons Oregon and Oregon State, Pittsburgh and West Virginia, USC and Notre Dame, Wyoming and Colorado State, Houston and Rice, and SMU and TCU don't have on their published schedules are pauses (`rivalries.csv`).
- **The real moves into 2026** were known the year before, so the 2025 season's books already read a school's 2026 league (`deals::standing`).
- **How much of it is played** (`tests/published_games.rs`, stand-in games): every announced league game (952 of 952) and 314 of 2026's 315 other games, then 295 of 302 in 2027, 234 of 245 in 2028, 182 of 190 in 2029, 157 of 160 in 2030, 114 of 116 in 2031 and 82 of 83 in 2032. The rest are bought out, mostly for the ten-game standard or a season with too many games.
- **A week for every contract:** with no Saturday open for both, games in the way change weeks, along a chain when one move isn't enough (`contract_week`, `swap_weeks`). A rivalry outside a league whose week is taken is played on another: USC meets UCLA in rivalry week, so before 2026-12-25 its game with Notre Dame was never on the schedule.
- **Short of the qualifying standard:** a Power 4 school keeps the dates it still needs for one (`book_one`), and a date filled late goes to another Power 4 school that is short too (`schedule.rs`, `build`).
- **Your career:** a career that starts in 2025 or 2026 has them, an older save still in those seasons takes them on load (`deals::ensure`), and one further on keeps its own books. Your own bookings always stand. The Schedule screen's seasons ahead say "published" and list the league games already announced (`season_page::college_ahead`).

## Leagues and levels below the FBS (`world/lower/`)

Each July from 2026, once the FBS leagues are done (`lower::summer`, on the money year's day): the levels first, then each level's leagues. A move is said that day and takes effect with the next football year. The design and its measures: `docs/design/small-colleges.md`. Every size is proposed, not confirmed.

- **What is a league worth to a school?** One read (`mod.rs`, `Fit`, `school`): 1 is a league of neighbours like itself.
  - Off it: the mean miles past what the level's teams travel easily (FCS 350, Division II and NAIA 220, Division III and junior colleges 150; `reach`), members twice its size or half of it (`other_size`), members of the other kind, state colleges to a private one or the reverse (`other_kind`), admissions apart from its own, and every member the league lacks for a playoff place (`THIN`). How much size and kind weigh against miles is read off the real leagues of 2026 (`data/real-world/scripts/league_fit.py`): in Division III a league all of the other kind keeps a school away as 130 more miles do.
  - On it: rivals and old league mates (`TIE`), the members' names (`RANK`), a playoff place for the champion (`BID`), and a league of its own kind (`KIN`: the Black colleges' leagues, the Pioneer League for teams without scholarships, the Patriot League for colleges that pick their students).
  - The rest of the school (`rest`): what its basketball, its other teams, its president and its alumni make of the league. The game plays none of that, so it is the school's own draw, held for eight years. The real leagues of 2026 start on the good side of it.
- **What do a league's members read in a school?** The same miles, ties, size and academics, its results against theirs and its name against theirs (`members`). A league short of members asks for less (`BAR`, `BAR_THIN`, `BAR_SHORT`).
- **When does a league shop?** Always when it is short of the members a playoff place takes (six; four among the junior colleges), four summers in five at just that many or after it lost one, half the time with one more, else one in four (`leagues.rs`, `shop_chance`).
- **When does a school leave?** When the new league is worth enough more to it (`COST`; an FCS school needs less, it can move its football alone, a Division III school more, it moves everything). Once a league has asked it, it looks around: a better one that would have it too gets it (`best_of`). For four seasons after a move it hardly listens (`SETTLED`).
- **When does a league end?** When it is still short a second summer, or down to two (`fold`). Its schools go together into another league where they fit, two short leagues that fit go on as one under the bigger one's name, or each finds its own.
- **When does one begin?** When six or more neighbours would all gain by a league of their own and none of their old ones falls short for it (`found`). It takes a name of its part of the country.
- **Does an independent find a league?** Most summers it picks the best one that would have it, before any league shops (`ask`), so a new program is seldom alone for long and a far league short of members doesn't sweep it up.
- **Who never moves?** The Ivy League, the NESCAC, the WIAC and California's junior college leagues (`closed_league`).
- **Who goes up?** Below the FBS a school whose size and results stand out at its level (`levels.rs`, `UP`), or one a league short of members calls up (`call_up`). A selective college stays in Division III. Up to the FBS: the quick answer above, and never before a team has played two seasons (`could_step`).
- **Who goes down?** A small school that loses, and seldom (`DOWN`). A selective college from the FCS goes to Division III if anywhere, never to Division II or the NAIA (`leaves`; Birmingham-Southern and Centenary left Division I that way). The federal academies stay where they are. FBS schools don't go down.
- **How often can a school change level?** Once in eight years, after five seasons of games (`rooted`).
- **What does a new level cost?** Its real transition without a postseason (`wait`): two seasons in Division II, three in the FCS (four from Division III) and three in Division III, none in the NAIA. A school on its way to the FBS sits out its last FCS season and can play for a bowl at once up there, as the NCAA decided in June 2026. The real moves of 2022-2026 are in theirs too (`real_wait`).
- **Which real moves are still to come?** Valdosta State, Vermont State Castleton, Andrew and Faulkner for 2027 and Texas Wesleyan for 2028, as announced (`ANNOUNCED`).
- **Is each reason said?** Yes: the news, the school's page and the letter to you name the part of the read that gained it the most (`reason`). What the rest of the school makes of the league is the reason only when nothing anyone can look up stands out (`SAID`).
- **Where do I see it?** The college news, the Money screen's list of the year's moves by level, and a letter that holds the clock when it is your school (`tell_you`).

## When the games are played (`world/season_dates.rs`)

- Why don't teams play five road games in a row any more? Before 2026-12-24 each game took a week its two sides had open, drawn at random, so nothing saw a team's run: 44% of Power 4 schools had three or more road games in a row. Now, once a season's opponents and sites are settled, every date is dealt again with each school's whole season in view (`schedule.rs`, `deal_dates`; `season_dates::deal`).
- How? A game moves to another week and the games in its way move back to the week it left, along a chain, until nobody plays twice. No opponent, site or number of games changes. Each game is tried in another week 120 times (`TRIES`), about a second and a half a season. At 40, until 2026-12-25, the dates hadn't always settled: twelve dealings of the 2027 season left nine FBS schools opening a week late, against three at 120.
- What does it read? Per level (`Habits`: `POWER`, `GROUP`, `FCS`, `SMALL`, `D3`): runs of three, four and five road or home games, opening away, the first two and last two games, league games in the first four weeks, other games late, every week gone by before a team has opened (`open_late`), open weeks early after that and two together. Each is worth points, in natural logs of how much rarer real schedules have it than chance. The NAIA and junior colleges have no real schedules on file and use Division II's.
- What keeps its date? A listed rivalry, a neutral-site game, a Week 0 game played by exception and Army-Navy. A Group of 6 league that finishes a week early (from 2027) still does.
- Who plays in Week 0, the Saturday before Labor Day weekend? As many games as really were played there that year, and nobody else (`schedule.rs`, `open_early`, `EARLY_GAMES`). It took an exception: a preseason classic, Hawaii and the teams that visit it, a game abroad, a waiver. FBS games: 7 in 2001 and 2002, 2 in 2003 and 2004, none 2005-2015, then 1, 5, 4, 2, 5 (2021), 11, 7, 4, 5 and 8 in 2026. Which ones: a kind of game first by how often each really was one (`EARLY_KINDS`: most often a Power 4 school and a Group of 5 one, then two Group of 5 schools, then an FCS visitor), and since 2016 one with Hawaii every year. Before 2026-12-24 every pair at every level rolled a flat 12%, so 12% of teams opened then in every season, Division III too.
- When does everyone start there? In the FCS and Division II from 2026, in the FBS from 2027 (`schedule.rs`, `first_week`; `calendar/anchors.rs`, `STANDARD_START_FBS`): the season opens on the 14th Saturday before its end, so there are no exceptions and an FBS team has two open weeks. With Labor Day on September 1 or 2 (2030, 2031), Labor Day weekend already is that Saturday and nobody plays before it (`long_fall`). The Calendar calls the opening Saturday Week 1 from 2027 (`YearDates::cfb_week_number`; the name is expected, not announced). Division III has 11 Saturdays every year, so it starts on Labor Day weekend and in a long fall a week after it (92% of its teams in 2024 and 2025); the NAIA and junior colleges keep the old 12% (no real schedules on file).
- Can a team open late? Hardly ever in the FBS, and nowhere more than a week late, as in real life: of 1,572 real FBS team seasons in 2014-2026, eight opened after Labor Day weekend (most had an opener cancelled), one of them two weeks after it; outside the Ivy League and the NESCAC, nine of 5,104 teams at any level opened later than their second week (`schedule_runs.json`, `opens`). At first a team that hadn't opened yet paid for its first idle week only, so waiting three weeks cost its dates no more than waiting one: Air Force opened on September 13, 2025, with both its open weeks gone, and played 12 weeks in a row. A week late in the game, 2015-2028, and really: FBS 0.3% (0.5%), FCS 1.7% (3.5%), Division III 7.2% (about 5%), Division II 0.6% in a fall without a week to spare (about 3%) and 21.3% in one with it (26% to 51%). Later than that: none at any NCAA level.
- Which leagues really start late? The Ivy League on the third Saturday in September and the NESCAC in mid-September, every year. Not in the game yet: their teams open with everyone else, and the Ivy League plays its level's 11 or 12 games, not its real 10.
- How close to real is Week 0? The share of teams playing then, real (`schedule_runs.json`, `week_zero`) and the game's (one run a span, 2020 left out):

| Level | 2008-2015, real | game | 2016-2019, real | game | 2021-2025, real | game | 2026, real | game | 2027-2029, game |
|---|---|---|---|---|---|---|---|---|---|
| Power 4 | 0.0% | 0.0% | 2.4% | 2.7% | 5.5% | 3.9% | 10.4% | 8.8% | 98.5% |
| Group of 5 | 0.0% | 0.0% | 4.5% | 4.3% | 10.4% | 13.1% | 13.0% | 11.4% | 98.1% |
| FCS | 0.5% | 0.4% | 3.4% | 4.0% | 5.6% | 5.6% | 88.3% | 97.6% | 98.4% |
| Division II | | 0.0% | | 0.0% | 0.5% | 0.0% | 73.8% | 78.7% | 78.3% |
| Division III | | 0.0% | | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% | 0.0% |

- How many games does an FCS school play? 12 from 2026, and in the long falls before (2003, 2008, 2013, 2014, 2019, 2024, 2025), else 11 (`games_target`). Before 2026-12-24 always 11. The FBS plays 12 from 2006, and in 2002 and 2003.
- How close to real is it? The share of teams with a run at least that long, real 2014-2025 (`data/real-world/schedule_runs.json`) and the game's (2014-2035 as built with the date dealing; with Week 0's rules, 2008-2025 and 2026-2035, three road games in a row: Power 4 1.5% and 1.5%, Group of 5 12.9% and 9.7%, FCS 18.1% and 20.9%, Division II 16.5% and 14.5%, Division III 7.1% and 8.6%; with late openers priced, 2021-2028: 1.9%, 12.1%, 21.0%, 15.8% and 8.0%):

| Level | 3+ road games in a row, real | game | before | 4+ road, real | game | before | 3+ home games, real | game | 4+ home, real | game |
|---|---|---|---|---|---|---|---|---|---|---|
| Power 4 and Notre Dame | 2.5% | 1.2% | 43.8% | 0.0% | 0.0% | 11.9% | 44.4% | 48.9% | 10.6% | 7.8% |
| Group of 5 | 11.3% | 11.5% | 58.8% | 0.6% | 0.2% | 22.5% | 16.3% | 18.9% | 1.8% | 1.1% |
| FCS | 20.6% | 20.7% | 62.2% | 3.5% | 2.2% | 23.7% | 18.3% | 15.3% | 3.5% | 1.4% |
| Division II | 16.0% | 15.1% | 54.0% | 2.3% | 2.2% | 18.4% | 16.0% | 16.4% | 2.2% | 1.7% |
| Division III | 9.6% | 8.0% | 49.1% | 0.6% | 0.3% | 14.7% | 12.6% | 11.3% | 1.0% | 0.4% |

- How many home games does a Power 4 school play? Real: five 1.8% of seasons, six 36.7%, seven 57.8%, eight 3.4%. The game: five 2.5%, six 28.0%, seven 66.4%, eight 2.9% (three worlds, 2014-2033). Before "Who comes to town" below, eight at 7.6%; before the date dealing, 15.1%.

- Who hosts a home-and-home first? Whichever way leaves both schools nearer a normal number of home games in the two seasons (`deals.rs`, `first_host`, `home_games`), the league's extra home game this year or next counted in; a coin flip between two as good. Before, it was always a coin flip.
- Does a school sign a road trip that leaves it short of home games? No: a Power 4 school headed for five home games, or a Group of 5 school headed for four, signs a home-and-home or a neutral site only the way round that keeps it home (`HOME_FLOOR`). Your own bookings are yours.
- Does Notre Dame play ten home games? Not since 2026-12-24. As an independent it filled all twelve dates in a Power 4 school's proportions, eight of them visitors it bought. The dates a league would fill are Power 4 home-and-homes now (`deals::mix_short`, `MIX_DATES`), and a program with seven home games buys no more late (`deals.rs`, `home_most`).

## Who comes to town (`world/deals.rs`)

- How often does a Power 4 school host an FCS team? Nearly every season, with nine league games as with eight. The visitor is a date of its own: whether he comes is one roll a season (`hosts_fcs`) at the real rate for the school's league and year (`fcs_visits`), and the school keeps a date open for him until it signs him, two to six years out (`fcs_kept`). Before 2026-12-24 he was a fixed share of the dates outside the league, so a ninth league game cut him with everything else, and home-and-homes signed ten years ahead took his date first.
- What are the real rates? 0.95 with eight league games. With nine: 0.7 through 2020, 0.83 to 2024 and 0.94 since; in the Big Ten, which barred these games from 2016 and since July 2017 allows one in a year with four league home games, 0.3, 0.55 from 2021 and 0.73 from 2024. The Group of 5 0.97. Notre Dame has hosted one ever, in 2023. From `data/real-world/scripts/college_schedule_mix.py`.
- What does a school drop when its league goes to nine games? The kind of contract it now has most too many of, the newest first (`trim`). It used to be the newest whatever it was, which is the FCS visitor: 0.43 a Power 4 school in 2026 (real 0.88).
- How many home games are too many? Seven is a full season at a Power 4 school and one in twenty takes an eighth; six in the Group of 5 and one in ten takes a seventh (`home_most`, `HOME_FULL`, `ONE_MORE`; real 2014-2025: eight at 3.4%, seven at 10%). Until 2026-12-25 the Group of 5 was full at seven too, and about 22% of its seasons had that many; now about 13% in 2021-2028 and 17% in 2026-2032, when fewer games are published and the qualifying standard takes dates. A school that full buys no more home games and hosts no home-and-home leg, and the date left is played away. When its league's fifth home game falls in a season it already sold out, it buys out the newest Group of 5 visitor (`trim`, `HomeGames::over`).
- Does Notre Dame fill its fall? It signs first and is filled first, since it has no league to fall back on. Its one season in the ACC (2020) no longer wipes its books for the years after (`guest`).

- How close to real is it? Games outside its league a Power 4 school plays in a season, real (`data/real-world/scripts/college_schedule_mix.py`) and the game's (three worlds). From 2027 a Power 4 school plays ten games against its own kind, so it buys fewer Group of 5 games in the game:

| Seasons | FCS visitor, real | game | before | Power 4 opponent, real | game | before | Group of 5 visitor, real | game | before | At a Group of 5 school, real | game | before |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 2014-2019 | 0.76 | 0.76 | 0.64 | 1.16 | 1.30 | 1.36 | 1.24 | 1.11 | 1.19 | 0.37 | 0.33 | 0.31 |
| 2021-2025 | 0.82 | 0.84 | 0.68 | 1.23 | 1.26 | 1.29 | 1.17 | 1.03 | 1.13 | 0.30 | 0.33 | 0.35 |
| 2026 | 0.87 | 0.78 | 0.43 | 1.26 | 1.07 | 1.18 | 1.03 | 0.89 | 1.04 | 0.15 | 0.34 | 0.42 |
| 2027-2033 | | 0.86 | 0.60 | | 0.96 | 1.07 | | 0.86 | 1.00 | | 0.33 | 0.33 |

## A school's worth to the networks

- Pull: 0.55 × fans^1.5 + 0.25 × prestige + 0.2 × tradition (`college::pull`).
- Market: (people in its state, millions, 2020 Census × its pull ÷ the pull of every FBS and FCS school in the state that plays this season ÷ 2.5)^0.25 (`media_value`, `state_people`, `HOMES_TYPICAL`). The 2.5 is only a scale: deals are priced per unit of value, so it cancels out of every price.
- A deal pays `k` × the members' mean value × 1.035 a year from 2026; `k` is fit when the world opens its deals (each league's 2026 payout ÷ its mean value), and a deal sold again after it runs out pays `k` × its members' mean value then (`open_deals`, `run_deals`).
- `media_worth` is a school's own value at its league's `k`; below FBS, the league's payout shared by value among the members that play (`college::media_worth`).

## The league's read (`realign::case`)

Against the members it will have next season (those staying and those announced to join, `realign::roster`):

- 0.6 × its draw (its value ÷ the members' mean) + 0.4 × its form (its last three seasons' `season_share` ÷ the members' mean). 1 is an average member.
- −0.15 when its form is under the league's weakest member's (`UNDER_THE_LOWEST`).
- −0.5 × (the members' mean academics − its own, when lower) × the members' mean academics (`ACADEMICS`; AAU 1, R1 0.75, R2 0.5, other 0.25).
- −0.5 for a power league, −0.8 for the others, × (its mean miles to the members − 600) ÷ 1,200, from 0 to 1 (`MAP`, `MAP_SMALL`, `MAP_FREE`, `MAP_SPAN`; campus places from `geo::campus`).
- +0.04 for each member (up to three) it has a listed rivalry with (`calendar::data::RIVALRIES`) or has shared a league with, in the world's seasons or its real past (`shared_league`).
- −0.04 for each member in its state with more value (`TURF`).
- The bar: 0.95, + 0.05 for each member past 16; 0.55 for a league under eight; out of reach for a school from below to a power league when its form is under the weakest member's (`BAR`, `CROWDED`, `ROOMY`, `BAR_REBUILD`).

What it does not read: a school's budget, facilities or basketball, a reduced media share for a newcomer, or a vote member by member.

## The summer's moves (`realign::realign`)

- From 2027, each July with the money year (`college::money_year`). Leagues shop in order of their members' mean value, the richest first, each on its own draw.
- A shopping league reads every FBS school that fields a team (and the FCS when it is under eight), skips its own members, Notre Dame, schools already moving and a power school for a league below the power leagues, ranks those that clear the bar, and invites down the list up to its room. Each school is asked once a summer.
- The school's answer (`yes_chance`): 0 for a power school to a league below; 0.95 from below to a power league; else 0.4 to 0.8 when 0.85 × the new pay − its pay − a tenth of its exit fee (2 × its pay from a power league, 0.8 × otherwise; `EXIT_YEARS`) is above 0; else 0.4 for a Group of 5 school when the new league's members are 30% nearer and the pay within 10%.
- A move is announced that summer and takes effect on 1 July of the next season (`college::announce`, `switch`). An FCS school that moves up is FBS from that day.

## Measured (seeds 743 and 757, scale 0.02, stand-in games, 2027-2036)

Read with `realign_check` against the real moves of 2005-2025 (`realign_real.json`).

| | Main before (seed 743) | Now, seed 743 | Now, seed 757 | Real 2005-2025 |
|---|---|---|---|---|
| FBS moves a season | 2.44 | 0.44 | 0.44 | 4.14 |
| Into a power league from below | 6, all under half of FBS by form, 5 under the league's weakest | 0 | 0 | 14 in 21 seasons, form at the 83rd percentile, none under the weakest |
| Power to power | 0 | 2 (Clemson and Florida State to the SEC, both top 10% by form) | 1 (Miami to the SEC, top 2%) | 21 in 21 seasons |
| Below the power leagues | 16, nine of them into or out of the dead Missouri Valley and PCAA | 2 (UNLV and UTEP to the Pac-12) | 3 (Middle Tennessee to the MAC, San Jose State and UNLV to the Pac-12) | 50 in 21 seasons |
| Deals of leagues with no team | Missouri Valley, PCAA | none | none | none |

Why so few moves now: in these worlds no Group of 5 school plays as well as the power leagues' weakest member over three seasons (the Group of 5's best form 0.53 to 0.55, the power leagues' worst 0.53 to 0.55 in 2036; real top Group of 5 schools stand near the 85th percentile), so no school rises and no cascade starts behind it; the big Group of 5 leagues stand at 14, and FCS schools move up only into a league under eight.

## Where the knobs are

- `world/finance/realign.rs`: `DRAW_WEIGHT`, `FORM_WEIGHT`, `UNDER_THE_LOWEST`, `ACADEMICS`, `MAP`, `MAP_SMALL`, `MAP_FREE`, `MAP_SPAN`, `EXIT_YEARS`, `TIE`, `TURF`, `BAR`, `CROWDED`, `ROOMY`, `BAR_REBUILD`, `POWER_MOST`, `OTHER_MOST`, `SHOP_REBUILD`, `SHOP_LOST`, `SHOP_DEAL`, `SHOP_IDLE`, `FCS_FORM`.
- `world/league_rules.rs`: `DEFAULT_GAMES`; the rules are rows in `league_games.csv` and `league_schedules.csv`.
- `world/league_rota.rs`: `worth`'s ladder, `STARTS`, `REMEMBERED`, `split`; the formats are rows in `league_schedules.csv`.
- `world/finance/college.rs`: `HOMES_TYPICAL`, `DEAL_ENDS`, `state_people`.
- The measure: `cargo run --release -p afm-tools --bin realign_check -- [seed] [history_years] [future_years] [scale]` (`AFM_LOAD` reads a world and `AFM_PLAY=1` plays it on, `AFM_BUILT` writes the world as built and `AFM_SAVE` as played, `AFM_READS=1` prints each league's six best reads and a power league's four best from below).

## Related pages

- [college-postseason.md](college-postseason.md): conference champions, title games and the playoff.
- [program-bar.md](program-bar.md): what a program's people expect.
- [new-teams.md](new-teams.md): colleges starting football.
