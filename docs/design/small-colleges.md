# Small colleges change leagues, change level or drop football

Final college pass, piece 32 (gaps 2 and 3 of the long-run world read, both high). Built 2026-12-25 while Cain slept, under the coordinator's proxy: the design is Claude's pick, his to change. Every size is proposed, not confirmed. How it works today: `docs/reference/how-it-works/conferences.md`, "Leagues and levels below the FBS", and `new-teams.md`, "Colleges that drop football". The code is `world/lower/`.

## The root cause

- **Leagues and levels:** the summer's realignment (`finance/realign.rs`) only walks the leagues that hold a TV deal, and only the FBS leagues do. Nothing else ever asked a school below it anything, and a new program was an independent for good.
- **Dropping football:** a program's dark years came only from the real history file, which ends in 2025. No yearly step read a school's students, money, travel or results, so nobody could stop, while about six a year start.

## What happens in real life

`data/real-world/small_college_moves.json` (every move from 2005 to 2026, its sources in `data/real-world/README.md`).

| Below the FBS, a year | Real |
|---|---|
| Schools that change league inside their level | 18 to 20: FCS 3.9, Division II 5.9 (3.8 one by one), NAIA 4.6, Division III 6.7 |
| Leagues that begin, and that end | about 0.5 each. Half of all moves come from one of them |
| Up to the FBS | 1.0 (1.6 since 2022) |
| Division II to FCS | 0.95 (1.2 since 2018). The movers had about 8,000 students where the level's middle school has 3,400, and most of them won |
| NAIA to Division II | 1.3 (0.65 since 2016) |
| Every other step, up or down | 0.05 to 0.45 each |
| Programs that stop, 2016-2025 | 5.4 to 5.9: FCS 0.1, Division II 1.5, NAIA 1.0, Division III 1.3, junior colleges 1.7 |
| Of them whole schools that close | about half outside the junior colleges, all but a few private with about 1,000 students |

The gap report's "1.5 a year stop" was too low.

What the real stops say:
- **Closings** are about the school: small, private, falling numbers. A selective college hardly ever closes, a public one almost never.
- **Football alone** goes where few people come, the team loses, the trips are long or the league falls apart. All six FCS schools that cut it were private with small crowds; eight of Division II's sixteen were public.
- High school graduates fall 13% from 2025 to 2041 (WICHE 2024), so small private colleges get fewer students.

## The design

**One read for everything** (`world/lower/mod.rs`, `Fit`). What a league is worth to a school, and what the league's members make of the school, comes from the same facts:

| Read | What it is |
|---|---|
| Miles | mean miles to the members, by level: an FCS team flies, a Division III team rides a bus |
| Ties | members it has a rivalry or years in a league with |
| Size, kind and academics | how far it is from the members' students and admissions, and how many are state colleges to a private one or the reverse. In the real leagues of 2026 a Division III school rides 130 miles farther to be among its own kind and 50 for each doubling of size |
| Names and results | the members' names for the school; the school's results and name for the members |
| The playoff place | whether the league's champion has one with it in |
| Its own kind | Black colleges, non-scholarship teams (the Pioneer League), selective colleges (the Patriot League) |
| The rest of the school | what basketball, the other teams, the president and the alumni make of a league: its own draw, held for eight years, since the game plays only football |
| A short league | less worth for every member it lacks |

1. **Leagues shop** each July (`leagues.rs`): always when short of the members a playoff place takes, often when one left, now and then otherwise. The members ask the school they read best; it goes if it gains enough, or to a better league that would have it too. Division III schools need more, since they have the most leagues around them and still move least.
2. **Leagues end** when they stay short a second summer. The rest go together where they fit, or each finds its own.
3. **Leagues begin** when six or more neighbours would all gain by one of their own and no old league falls short for it.
4. **An independent picks first**, before the leagues shop: the best league that would have it. So a new program finds one, and one near it.
5. **Levels** (`levels.rs`): a big school that wins goes up, a small one that loses goes down, a short league calls one up from below. The new level's transition keeps it out of the playoffs for its real years. A selective college leaves the FCS only for Division III, and one in Division III stays.
6. **Up to the FBS:** a Group of 6 league short of twelve, or one that lost a school, asks the FCS school it reads best with 10,000 seats, and the NCAA's 5 million dollar fee is paid.
7. **Stops** (`stops.rs`): in July some boards put football on their table, about 27 a year, and in December they answer: one in eight ends it. Four stops in ten come without a word before. A school closes by its size, falling students and selectivity; half the size is four times the risk, as the 17 private four-year colleges that closed in 2016-2025 fit best. Football goes by size, falling students, results, crowds, trips, a league that is short or none at all, and what the school pays for its teams.
8. **Everyone goes free:** commits and signees at once, players through the winter window, the coaches, analysts and support staff when the year turns, next season's games off the books.
9. **Your own school** tells you: a letter in July when its board asks what football costs, the answer after the season, and a letter that holds the clock when the school moves or stops.

10. **Who starts football** (`new_teams/college.rs`): six a year as before, now the colleges that look for students. None of the 67 that began in 2005-2026 is a selective one, so the boards of Emory or Caltech hardly ever want a team (`PICKY`). A team that comes back a level lower starts with that level's name and buildings, and with the crowd its name and its stadium draw.

**Who stays put:** the Ivy League, the NESCAC, the WIAC and California's junior college leagues take nobody and lose nobody. The Coast Guard and Merchant Marine academies never close, cut football or change level: the country pays for them.

## Measured

Eight times 20 summers from one world (seed 853) with the colleges' own years: their summers, boards and new programs, with made-up results in place of games (`realign_check`, `AFM_QUICK=1 AFM_DRAWS=1..8`). A year:

| Below the FBS | Game | Real |
|---|---|---|
| League moves, FCS | 3.7 | 3.9 |
| League moves, Division II | 3.8 | 3.8 to 5.9 |
| League moves, NAIA | 2.7 | 2.0 to 4.6 |
| League moves, Division III | 5.9 | 5.5 to 6.7 |
| Leagues that begin, and that end | 0.7 each | about 0.5 each |
| FCS to the FBS | 0.6 | 1.0 (1.6 since 2022) |
| Division II to FCS | 1.0 | 0.95 (1.2 since 2018) |
| NAIA to Division II | 0.8 | 1.3 (0.65 since 2016) |
| Division III to Division II | 0.5 | 0.3 to 0.45 |
| Division III to the NAIA, and back | 0.35 and 0.3 | 0.4 and 0.2 to 0.3 |
| Junior colleges to a four-year level | 0.2 | 0.3 to 0.5 |
| Down from the FCS and Division II | 0.35 | 0.4 |
| Programs that stop, a career's first five years | 5.2: FCS 0.3, Division II 1.55, NAIA 0.8, Division III 1.0, junior colleges 1.6 | 5.4 to 5.9: 0.1 (0.3 since 2005), 1.5, 0.8 to 1.0, 1.3, 1.7 |
| Of them whole schools that close | 1.75 | 1.9 |

After that the small colleges lose students and more stop: 5.7 a year in 2031-2035, 6.1 in 2036-2040 and 6.8 in 2041-2045, about 2.3 of them closings.

Short of real: the climb to the FBS. A Group of 6 league stops at 14 members and the FBS leagues' own summer (`finance/realign.rs`) seldom leaves one short, so there are fewer seats than schools that could fill them.

## Picks and why

- Every stop has two reasons from the school's own numbers, never a yearly quota.
- Stops are said in December. Real closings come in spring too, when a schedule is already built.
- FBS schools don't drop football or step down after 2026. Since 2005 one has stepped down (Idaho, 2018) and one stopped, for two years (UAB).
- Mississippi's junior college league never loses a school to a cut as easily as others: none of its 14 dropped football in 2005-2026.
- An FBS league asks no team that has played fewer than two seasons.
- No factor for a squad's size and none for a state's love of football: the real stops show neither.
- Division III leagues of six keep their playoff place from 2022, by the NCAA vote of January 2022. The game still asked for seven, also in the playoffs' field.

## Left out

- California's junior colleges are dealt into new leagues every two years.
- A district that ends football at several colleges at once (the four Maricopa colleges in Arizona, 2018).
- No endowments in the data, so a rich small college without a high bar can close.
- A new Division III league really waits two years for its playoff place.
