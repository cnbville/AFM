# How the game works today

A quick-answer reference for questions like "how is the forty worked out?" or "how much does the head coach's eye count in college scouting?". One plain page per system. Every fact names the file and function it comes from, so an answer can be given in seconds and checked in one jump.

These pages describe what the code does on `main`, not what the design docs planned. Where they differ, the page says so. Each page's second line says which commit it was checked against.

## Pages

| Page | Covers |
|---|---|
| [ratings.md](ratings.md) | The 67 attributes and 5 hidden traits, scales, position ratings and fit, level-relative ratings, ranges on screen |
| [ab-tests.md](ab-tests.md) | The A/B tests (`ab_check`): pure arms, the as-recruited groups, the drafted lens at the NFL and the rule that body leans are sized on drafted men at the same draft slot |
| [body.md](body.md) | Height, weight, arms, hands, body growth by age, the weight room, the combine and the forty, speed "for his size" |
| [development.md](development.md) | Potential, ceilings, growth by age, slumps and breakouts, coaching × coachability, ageing |
| [progression.md](progression.md) | The split ceiling: each technique skill's limit from body and makeup, the hidden knacks, everyday room closing, breakouts that close room, skill projects and AI staffs' bets, the trims |
| [open-development.md](open-development.md) | Open development (Gen 2), the choice at the start of a career: skills with no ceiling that grow only from attended coaching time, two priorities a week, hurt players' film and lifting, the format 3 save |
| [tendencies.md](tendencies.md) | The 15 tendencies, where they come from, coaching styles, instructions, how the engine reads them |
| [match-engine.md](match-engine.md) | How a snap is simulated and every check: what it reads and what it doesn't |
| [play-calling.md](play-calling.md) | Play calling, playbooks, game plans, coach quality in calls, level rule differences |
| [scouting.md](scouting.md) | What a staff knows: noise, who reads what and how the reads are weighed, ranges, potential hints |
| [draft.md](draft.md) | NFL draft value and boards, declaring, combine effects, the live draft, undrafted, rookie deals |
| [recruiting.md](recruiting.md) | Stars and rankings, offers, what a recruit weighs, visits, signing, the portal, NIL |
| [academic-progress-rate.md](academic-progress-rate.md) | The NCAA's Academic Progress Rate: what it counts, the May ruling by season, practice and postseason penalties, five-win bowl teams |
| [coach-attributes.md](coach-attributes.md) | Your coach's ten attributes, his alone, and what a point of each does, how they grow, archetypes and the Headhunter's two abilities, `ten_check` |
| [staff-and-coaches.md](staff-and-coaches.md) | Coaches and staffs: their ratings, where they come from, what each role affects, the ladder, hiring and firing, job security |
| [clock.md](clock.md) | The six-part day: the day's steps in clock order, the sections and where Continue stops, live moments, your seat's time zone, when results and lines show, practice and meeting hours, the draft's three nights |
| [dates.md](dates.md) | Dates and hours as text: the one helper in the calendar, its forms ("Wed 4 Mar", "4 March", "7:30 PM"), the year where it matters, talk days against today, the ISO data form the screens parse |
| [numbers.md](numbers.md) | Numbers and money on the screens and in the game's own text: the two helpers (`app/ui/numbers.js`, `afm_engine::numbers`) held to one table of cases, their forms ("1,250", "$450K", "$12.5M", "$12.5 million", "45K"), missing values, and the checks that keep each one helper |
| [team-short-names.md](team-short-names.md) | Team short names: each team's real letters from the data, the rule for the rest, clubs by home |
| [text.md](text.md) | Capitals in joined text: the one helper that moves text between a line's start and its inside (`upper_first`, `lower_first`, `lower`, `line`), what counts as a name, and the check that keeps it one helper |
| [training.md](training.md) | The practice week per level, time budgets, plans, who teaches, how training becomes growth |
| [flaws-and-tools.md](flaws-and-tools.md) | The 56 flaws and tools: where they come from, how a year changes them, each one's situation in the engine, the stress return, the tape's tags, counts by stage |
| [injuries.md](injuries.md) | Injury odds in games and practice, what reads them, types and lengths, recovery, carry-over |
| [infractions.md](infractions.md) | The infractions rule book: every rule by level and era (NCAA, the College Sports Commission, state associations, the NFL), who it binds, its level in each era, the NCAA's process by era, the pending changes, the real targets and `infractions_check` |
| [nfl.md](nfl.md) | The living NFL: contracts, the cap, free agency, tags, trades, waivers, retirement, honors |
| [college-postseason.md](college-postseason.md) | Conference champions and tiebreaks, title games and the Group of 6 opt-out, Selection Day, the playoff by era (12 teams to 2026, 24 from 2027), the scheduling standards, the money and what reads a playoff place |
| [conferences.md](conferences.md) | Conference moves after 2026: a school's worth to the networks (its share of its state), what a league reads in a school, when it shops, who says yes, leagues with no team left; leagues and levels below the FBS: who moves, which leagues begin and end |
| [program-bar.md](program-bar.md) | The program's bar: each program's, NFL club's and high school's expectation, the ladder of milestones by level and season, the 40/20 move, the drift toward its means, what each season keeps of its postseason |
| [inbox.md](inbox.md) | The inbox: where a message comes from, what makes it "Needs you", the college seat's writers (the portal, the recruiting trail, signing days, NIL answers, the trainers, the coaching carousel, polls, selection day, honors, NCAA letters, practice cases) |
| [people.md](people.md) | Personality, morale, relationships, chemistry, talks, life off the field, media, fame and Aura, ethnicity by position and level |
| [new-teams.md](new-teams.md) | NFL expansion and the expansion draft, colleges starting football and their build year, colleges that drop it, new high schools and their zones, ground zero starts |
| [saves.md](saves.md) | Save and world files: what is in them, the two formats, how saving and loading use every core |
| [people-scan.md](people-scan.md) | The people's scan table: the small row a person the screens' walks read first, kept exact on every change, which commands use it, a screen's hold on the paid lines |
| [editor.md](editor.md) | The in-game editor: type over any number on any player (skills, ceilings, limits, hidden traits, personality, tendencies, body, position, contract, NIL) for your own tests, logged with Undo |
| [sandbox.md](sandbox.md) | Sandbox mode: the test switch that lifts your own limits (film, your week, staff, NIL, money, recruiting rules, rosters, the cap, practice, no-fire) and the jump to a date |
| [logos.md](logos.md) | Logo packs you install: matching pictures to teams, eras, your own logo per save, where logos show, the jerseys |
| [portraits.md](portraits.md) | OpenAI portraits of your own team: who gets one, the library outside the saves, the worker, the monthly limit, what a failure costs, the key, working on it without paying |
| [help.md](help.md) | The Handbook's pages and live examples, the "?" on each screen, the guided first week, first-time notes, the Help setting |
| [value-tables.md](value-tables.md) | The value tables: what each input and job is worth in points a game, where they are, how they are measured, and the nightly run that measures them again when the engine changes |
| [world-log.md](world-log.md) | The world log beside each world and save: what it keeps, every why, snapshots, sizes, how to read it |
| [hunt.md](hunt.md) | The hunt: your one target over seasons at each seat, heat, his say, the boss, look-backs, the AI's hunts and the generational prospect |
| [book.md](book.md) | The world reader's book: one SQLite file per world, its tables, checks against real, odd things, known issues, knobs, coverage, `afm_read` |
| [records-and-data.md](records-and-data.md) | Record books at every level, single games, team books, rate records, the era column, records that fell, chasing now, player analytics and seasons like his |
| [counts.md](counts.md) | The counts on screen: the roster, the places under the limit this season and next fall, a recruiting class, its offers out and places left; one function each, their words, and the class's places on your staff's commitments |
| [squad-filter.md](squad-filter.md) | The squad's quick filter: search, any attribute or stat against a number, positions; what it reads (your staff's ranges, your games) |
| [big-actions.md](big-actions.md) | Big actions: the one table of moves in the world (cuts, releases, trades, signings, hires, offers made or pulled), the question with its consequence before each, the one moves menu of a player or a coach and why a move is greyed, the undo on your own lists, the watch that keeps the table whole |
| [loading-and-errors.md](loading-and-errors.md) | Loading and errors: a page that shows it is loading once it takes longer than a blink, a page that fails saying why in its own place with Try again, where the why comes from (the game, the line to it, a bug in the page), toasts that never stack the same words, the save toast's name |
| [empty-places.md](empty-places.md) | Empty places: the one part every place with nothing in it uses, its three slots (what is empty, when it fills, a button to the place that fills it), `stEmpty`, what moved to it, which lines have a button, what a screen may restyle |
| [style-owners.md](style-owners.md) | Style owners: every style file loads into one page, so each owns its own prefixes and root words, the shared layer (Showtime, the frame, core), where a rule for another screen's part lives, the `every screen:` comment, the CI check and what it doesn't read |
| [sidebar.md](sidebar.md) | The sidebar: one table of every screen, its sections and who sees each line, the daily screens on top, which sections open, counts on closed sections, the search over screens, the test that keeps the table whole |
| [rive.md](rive.md) | Rive scenes: the vendored web runtime, the Settings switch, the slot and call-back contract between a screen and a .riv file, the `sky` feed (date, hour, weather), when a scene draws and stops, the Home test scene and what it costs |
| [tallies.md](tallies.md) | The Data section's running tallies: players, teams, games, classes, people and squads files per season beside each world and save, the expected pass model, charting depth and delay by your analytics head |
| [ground.md](ground.md) | Ground, the offseason game: the areas staffs split each state into, each school's area, the map art, travel and schools a day, each area's character in words, the map's history pins, the people on your ground, one memory per person, standing (Stranger, Known, Trusted, Home), day one from the world's history, your roots, fade, warnings, an area's level, the high school chain reaction (prestige on old players, move-ins by the state's rule), a following and famous names |
| [capital.md](capital.md) | Capital, the facilities layer: every college's donors (old and new money, hidden wealth and the development office's read as words, circles where a broken promise spreads, memory of each coach), pledges tied to the coach who closed them, ex-pros who join at their second contract, donors two schools can court; the 13 rooms and their levels from the real buildings, aging, the read against the conference, renovations and new buildings, temporary space, each room's tool, campus life in recruiting, the campus map |
| [scoreboard.md](scoreboard.md) | The scoreboard: every goal you are judged by (your boss's, the class goals, your ambitions, your level's five, your family's and the fans'), the seven lights, the one reading of each boss goal that his review runs on its day, what each goal kind reads, the next verdict, doors, strips and Home's card |
| [live-talks.md](live-talks.md) | Live talks, the typed lines answered by the AI on top of the chips: the key and the Keychain, the client and its fake, the spend book and the $50 cap, tickets, the contract with the screens, a section for each lane |

Code that does something its comment or design says it shouldn't: [oddities.md](oddities.md).

How each page is laid out: [_page-format.md](_page-format.md).

## Rules for threads

1. Answer "how does X work" from these pages first. Quote the fact and its source.
2. Open the code only when the page is missing the fact or looks stale (the commit line is old and the system changed since). Then add the fact to the page in the same thread.
3. Any build or lane that changes a system updates its page in the same PR, and bumps the commit line.
4. When a number in the world looks wrong, the page tells you where to look, not why it happens. Measure before explaining.
