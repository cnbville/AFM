# What makes high schools differ (engine gaps topic F, item 10)

Design round, 2026-12-08, thread "Make high schools differ like real" (engine gaps topic F, items 9 and 10, Cain: "Agree on all"). Every part below is how real high schools work; the sizes are proposed, not confirmed until the measure (HS5) lands them. HS1 to HS4 are built (each lane's own note below); HS5 is not.

## Why

Realism audit item 7 (`docs/trials/realism-audit-seed321.md`): the world's high school games end too close. On the seed 321 world's 14,078 schools, winners score 27.0 points and win by 13.1; real winners score 38.9 and win by 25.9 (`data/real-world/hs_scores.json`). The losers are at real (13.9 against 12.9). Two causes were traced:

1. **The schools are too alike.** Their starters' overall spreads 2.3 points from school to school; the high school test league, which plays real-sized margins, spreads 4.8.
2. **The engine's high school game turns a gap into points weakly.** Every world team moved twice as far from the mean still wins by only 16.6. That is the engine's own lane; item 9's read gives it real targets ("The real game" below, and `GAPS.md`).

This design is the first cause: what makes one real high school so much stronger than the next ones on its schedule, and what the world leaves out.

## What it does in the game

- **The best players bunch up.** In a real class the country's top 300 come from 248 schools: 38 schools hold two or more, Mater Dei six and IMG five, and private schools hold about a quarter of them. A district has its giant and its doormats.
- **Boys move.** One or two in a hundred change schools a year: a family move, playing time, a coach who left, trouble, a powerhouse's pull. Your best sophomore can leave for the private school across town; a family that moves into your district can hand you a starter.
- **Programs differ in what they build.** A big school with money has a full staff and a strength coach; a small school's coaches teach all day and lift in PE. Its boys grow a little slower.
- **Each school has its real numbers.** Varsity rosters run from 25 to 60 (the read's tenth and ninetieth percentiles, median 43); a 1A school's best men play both ways and a 6A school keeps its sophomores on JV. Schools mostly play their own size, so the numbers decide who you play more than how you do.
- **The scores look real.** Winners near 38, losers near 12, nearly half the games won by four scores or more, and a team's season average margin spreading about 17 points a game from school to school.
- **At every seat.** High school: your school's town, size and standing decide your roster, and a move-in or a transfer out is news. College: the best recruits sit at the private powers, the academies and the big public programs, so a staff's trips follow them. NFL: draft classes show their real roots (the academies, the private powers, the big Southern public schools).

## What the world does today, against real

| | World today | Real |
|---|---|---|
| Schools with two or more of the top 300 | not measured; today's rule gives about 5 (95th percentile 8) | 38 schools, 90 of the 300 (ESPN 300, class of 2026) |
| Private schools' share of the top 300 | not measured; nothing draws talent to them at 14 | 22% by name, 26% of the top 100, against 15% of all teams by the same name test |
| Boys who change schools a year | the top 3% of each state's 15 to 17 year olds, and rare escapes from a bad home | Georgia 1.28% of athletes (2024-25), Indiana about 2.6%, Texas about 1.7% |
| Boys at a school | 0.5 to 1.5 times its state's average whatever its enrollment (about 36 to 107 boys at scale 1; enrollments 60 to 4,000+) | 1.03 million boys at 14,269 schools with 11-player football (NFHS), about 72 a school; varsity rosters 25, 43 and 60 (tenth percentile, median, ninetieth; the read) |
| A bigger varsity roster, a better season | not read | no link: r = 0.0 over 52 teams, since teams play schools their own size |
| Starters' spread from school to school | 2.3 points of overall (seed 321) | the test league's 4.8 gives a 21.9 margin; real is 25.7 |
| A team's season average margin, spread from school to school | not read | 18.3 points a game, 16.7 with a game's luck taken out (56 11-player teams, the read) |

Sources: `data/real-world/hs_games.json` (the read, `scripts/hs_games.py`), `data/real-world/hs_top_recruits.json` (`scripts/hs_top_recruits.py`), NFHS's participation survey (1,029,588 boys in 11-player football in 2024-25; 14,269 schools sponsoring it in 2024), the GHSA's count for 2024-25 (5,916 transfers of 462,492 athletes, as On3 and the Atlanta Journal-Constitution reported it), the IHSAA's average (about 4,200 of 160,000 a year, 2017) and the UIL's estimate (up to 15,000 in 2024, against 859,301 athletes).

## The four causes in the code

1. **No family chooses a school.** `new_kid` draws a boy's talent from his state's football culture; his school was drawn before him and doesn't read him. Spread at random inside their states, the real top 300 would share a school about five times a class, not 38.
2. **Only standouts move.** `recruiting::high_school_transfers` moves the top 3% of each state's 15 to 17 year olds (to a powerhouse, prestige 0.75 or more, or a national one out of state) and a rare escape from a bad home. A family move (`background::LifeEvent::FamilyMove`) changes the family's money and leaves him at his school. Nobody leaves for playing time, a coach or trouble.
3. **Every staff grows boys about the same.** High school coaching is 0.6 of the head coach's teaching and 0.4 of a staff read as `4 + 12 × resources` (`world/season.rs`, `develop`). No high school has a strength staff, so the body's coaching reads only his own professionalism, less 0.2, at every school (`world/people.rs`, `support_ctx`). The five high school rooms (Capital C6, the weight room among them) only run from the game's start, so the world's 30 years of history had none. Spring ball by state and Texas's athletics period are built, the same week for every school of a state.
4. **The pool ignores enrollment.** `World::add_class_aged` puts each boy at a school drawn twice at random in his state, the bigger of the two kept half the time, so a school's share of its state's boys runs from 0.5 to 1.5 times the state's average while `high_school::generate_state_schools` draws enrollments from 60 to over 4,000 (cities and suburbs 1,400, small towns 600, rural schools 250, times a log-normal of 0.5). A rural school with 200 students gets nearly as many boys as a suburban one with 2,500. Since schools play their own classification (`hs_year.rs`, districts by state and classification, as real), this matters most for each school's numbers and its classification, less for its margins.

Built and staying: each state's transfer rule and sit-out, the boarding academies' own classes (`recruiting::boarding_intake`), the private powers' hunts at 14 (SK67), powerhouses' pull on standouts with the coach's name, home and money holding them back, the chain reaction (prestige that climbs with alumni), districts by classification, two-way play (a man listed both ways when he beats a starter by 4), and the high school rooms from the game's start.

## The real game (item 9's read)

One polite read of MaxPreps on 2026-12-08: 68 random 2026 varsity teams (56 play 11-player football, 9 eight-man, 1 six-man, 2 without a schedule), their 699 played games' scores and, where the schools kept stats, both teams' totals. 11-player games (605): winners 38.1, losers 12.4, margin 25.7 (median 27), 22% by 8 or less, 48% by 28 or more, 33% by 35 or more, the loser shut out in 22%, which agrees with McKnight's 2020s (38.9, 12.9, 25.9).

Team lines from the 190 11-player games where both schools' entries hold their scores:

| A team game | Winners | Losers | Both |
|---|---|---|---|
| Points | 39.4 | 13.4 | 26.4 |
| Plays (runs + passes; a sack is a run) | 46.0 | 45.7 | 45.8 |
| Passes | 33% | 40% | 36% |
| Yards a play | 8.29 | 5.04 | 6.67 |
| Yards a carry | 7.49 | 4.30 | 5.99 |
| Yards a pass | 9.93 | 6.14 | 7.85 |
| Completions | 63% | 51% | 56% |
| Points a play | 0.86 | 0.29 | 0.58 |
| Touchdowns | 5.6 | 1.9 | |
| Giveaways | 0.79 | 1.66 | |
| Picks a pass | 2.6% | 4.9% | 3.9% |
| Sacked (as the defense entered it) | 0.56 | 1.59 | 1.08 |
| Punts (where kicks were entered) | 1.2 | 2.8 | |
| Drive ends counted (touchdowns, field goal tries, punts, giveaways) | 7.6 | 6.7 | |

- MaxPreps keeps no drives. The last row is a floor: it leaves out turnovers on downs and the ends of halves, so real teams have about 9 drives a game.
- Close games (8 or less) run 49 plays a team at 0.47 to 0.54 points a play; blowouts (28 or more) 42 to 44, since a running clock comes in.
- The engine's high school game (item 7's trace): 55 plays a team game, 9.0 drives at 2.27 points each, 0.37 points a play, picks on 1.3% of throws. So it has about the real number of drives, but each drive runs a play too long and scores half a point too little, and picks come a third as often as real. That is the engine's own lane (`GAPS.md`).

## My proposal: lanes HS1 to HS5

Real life is the default in each, so none of them is a question. Sizes are proposed, not confirmed until HS5 measures them.

### HS1. The pool follows enrollment

- A school's boys in a class come from its enrollment: about half its students are boys, and a share of them play football. The share falls as schools grow, since a small school needs nearly every boy and a big one cuts and loses boys to other sports (no public count by school size; sized so the national total stays at NFHS's 1.03 million and the varsity rosters land on the read's 25, 43 and 60).
- The world's schools are the real 11-player schools (14,078 against NFHS's 14,269), so their enrollments start where real 11-player schools' do. The towns too small for 11 play eight-man or six-man football in real life (10 of the read's 66 teams): its own lane, in `GAPS.md`.
- JV and freshman squads, two-way play and the depth chart follow from the numbers through what is built.
- Effect: each school's numbers and classification are real; a big school picks its starters from more than twice the varsity a small one has (60 against 25). The link from roster to a season's margin stays near the read's none, since schools play their own size.
- Built 2026-12-09 (its own thread): a new boy goes to a school in his state by its enrollment to the 0.65, each state's total kept, and no school has under 105 students (Texas's six-man line). On four fresh classes of a small world (seed 463, scale 0.25): 71 boys a school on average (NFHS 72); varsity rosters 35, 50 and 64 at the 10th, 50th and 90th school (the read's 25, 43 and 60). The small end runs big because the world has too few small schools and its varsity holds the JV boys (`GAPS.md`). How it works: `docs/reference/how-it-works/recruiting.md`. Sizes proposed, not confirmed, until HS5.

### HS2. The family picks his school at 14

- Each family chooses among the schools it can reach: its zone school (most families, most of the time), a private school by money, faith and academics (with aid for an athlete), an open-enrollment, magnet or charter school where its state allows one, a boarding academy (built), or a move into a stronger district.
- Football weighs by what the family and the youth coaches can see at 13 (his overall against his class, never his hidden potential), the family's ambition and drive, and the school's football name. Money, distance and the family's ties keep most boys at their zone school.
- The private powers' hunts at 14 (built) read the same boys and the same choice.
- Sized to the ESPN 300 of the class of 2026: 248 schools for 300 boys, 38 holding two or more, private schools near a quarter.
- Effect: the biggest lever for the spread inside a schedule. The district's private power or magnet school starts every class with more of the best boys.
- Built 2026-12-09 (its own thread): after a new class is drawn by enrollment (HS1), each family weighs football (`world/school_choice.rs`). It sees his overall against his class with the youth coaches' noise (0.4 of a standard deviation), and football steers it from 1.2 above the class (about the top eighth), more with the family's ambition, what it wants for him and his drive. A school's football name is its prestige cubed, lifted by a famous coach's name, so a powerhouse stands far above a good program. The routes: a private school within 40 miles with aid that grows with his standing, another public school in his town, or a family move into a stronger zone within 60 miles, which takes money. A settled home and a strong coach at the zone school hold him. The best boys' families choose first, and a school takes at most 2 plus 0.6 of its drawn class. Measured on two fresh full-size worlds with four classes and no history (`choice_check 1.0`, seeds 479 and 487, about 30 seconds each), each class's top 300 by hidden potential: 25 and 27 schools hold two or more (6 before; real 38, which also has the transfers of HS3 and IMG's classes), holding 58 and 63 of the 300 (real 90), at most 5 and 4 at one school (real 6), private 22% and 23% (real 22%; 13% before). 2.4% of all boys move for football (two thirds of them families who move or a public school in town), and 41% of the top 300. A power holds 156 boys over four classes (107 before). Sizes proposed, not confirmed, until HS5.

### HS3. Every boy can transfer

- A family move moves him to a school in the new town (today it changes the family's money only).
- He can also leave for playing time (stuck behind a starter at his position), after his coach is fired or leaves, after discipline or trouble, or for a powerhouse's or private school's pull, which reaches every boy by his standing instead of only the top 3%. Each state's sit-out rule (built) applies.
- Sized to the states' counts: Georgia 1.28%, Texas about 1.7% and Indiana about 2.6% of athletes a year.
- Built 2026-12-09 (its own thread; `world/hs_transfer.rs`). The cause: only the top 3% of a state's boys could move (to a random powerhouse), plus a buried powerhouse backup and a rare escape; a family move changed only the family's money; and a high school move was counted in the same `transfers` as a college transfer, which the portal, bonds, belief in promises and the talks read. Now:
  - A family move (the life event each February, about 2% of families a year) lands near home (64%), elsewhere in the state (18%) or in another state (18%, by its boys and nearness), as the Census's movers do. Most moves near home keep his zone school (60%), a junior often stays behind for his senior season (50%), a senior in his last term finishes where he is, and a private school or academy keeps its boy. Otherwise he goes to the new home's public school, drawn by enrollment as HS1 draws, under the state's rule for a bona fide move.
  - Each June every boy of 15 to 17 is read for his own reasons. A stronger program pulls by his standing against his class in his state (seen with 0.25 of a standard deviation of noise), on HS2's football weight and routes (a private school within a daily drive, a public school in town, or a move into a stronger zone), with the national powers, the hunts, NIL, a strong coach at home, a crowded room, his competitiveness and the sit-out as before. A boy who won't start next fall leaves to play at the best school within reach where he would start: fully as a senior or behind a starter his own age or younger, a quarter as often behind a senior, more after a backup season. A starter may follow his old head coach to a new school within reach. A boy suspended last season may start over at a school nearby. A new head coach lifts every pull by half. A school takes at most four football moves a summer and one boy who comes to play at each position.
  - A high school move has its own count (`Person::hs_transfers`), which the states' one free transfer and the feeder read; an older file's high schoolers have theirs moved over on reading.
  - Measured on two fresh full-size class sets with no history (`transfer_check 1.0`, seeds 503 and 509, about 90 seconds each; no world run): 1.76% and 1.75% of boys aged 15 to 17 change school in a year (0.99% for a family move, 0.60% to play, 0.17% for a stronger program, the academies' and rough homes' the rest); Georgia 1.53% and 1.71% (real 1.28%), Texas 1.72% both (about 1.7%), Indiana 2.03% and 1.80% (about 2.6%). Each class's top 300 after one summer: 25 and 28 schools with two or more holding 66 and 77 (HS2 alone 25 to 27 holding 58 to 63; real 38 holding 90 after three summers), 9% of the 300 transferred that summer. A fresh world has no last season, so the coach and trouble moves show only in a played world (HS5). Sizes proposed, not confirmed, until HS5.

### HS4. Staffs and strength programs differ

- Each school's staff grows with its enrollment, money and standing: a big program's position coaches and a strength coach, a small school's three or four teachers who coach.
- A high school strength coach counts in the body's coaching as a college's strength staff does, and the high school rooms (C6) run in the world's history as they do in the game.
- Held small: growth from a staff stays inside what real programs show. No public number sizes it, so it is sized so the world's spread and the read's margins land (proposed, not confirmed).
- Built 2026-12-09 (its own thread; `world/hs_staff.rs`). The cause: every AI school's staff read was 4 + 12 × resources for every room, whatever its size (a 250-student school had a coach in every room), no high school had a strength coach (the body's coaching read the boy's own professionalism less 0.2 everywhere), and the five rooms ran only from the game's start. Now:
  - A school keeps 3.5 + 1.9 ln(enrollment / 150) + 4 (resources − 0.4) + 2 (prestige − 0.3) assistants, coordinators included, 3 to 15 (TSSAA: 6A schools nearly nine, 1A about half). The rooms fill in one order (the lines, the secondary, the linebackers, receivers, backs, then the quarterbacks with the seventh man and the kickers). A room with its own coach reads as before; one without gets its coordinator if he came up in it, else the coordinator stretched (1.5 less, your own staff's rule). The same count makes your staff when you take a job, the names on an AI school's staff page and the stipends in its books.
  - Each school has a strength coach or not, bigger and richer schools first: a full-time strength and conditioning teacher at 4% of schools in 1996 and 12% from 2026, a football assistant who runs the weight room on a stipend at the next 13% to 25%, so 37% have one in 2026 (a 2024 survey of a Southwestern state's athletic directors: 62.9% had no dedicated strength coach). He counts in the body's coaching as a college's strength department does (0.4 of his points over the typical school's, speed and burst, the injury guard, the weight plan's pace), and shows on the staff page beside the trainer.
  - Both are read around the typical school's, boy by boy, so the high schools' mean growth stays where it was. On four fresh classes (seed 541, scale 0.25; no world run): staffs 4, 6 and 10 at the 10th, 50th and 90th school (3.3 under 300 students, 9.3 at 1,500 to 2,500, 10.4 above); a boy's staff read spreads 2.7 points from school to school (2.2 before), and the strength program 2.4 points (none before); 37% of schools have a strength coach and 13% a full-time one (23% and 2% under 300 students, 66% and 39% above 2,500).
  - The five rooms run from the start of recorded history, as in the game, and the district redoes a weight, film or locker room half a level behind its target with chance 0.06 + 0.1 × resources a year (about once a decade), since without it 30 years of aging would have left most rooms at the floor.
  - Measured with lane HS5. Sizes proposed, not confirmed.

### HS5. The measure

- A small world on a new seed, then `match_check hs` on its schools: boys and varsity rosters by enrollment, the top 300's schools, transfers a year, the starters' spread, winners, losers and margins, and the season margins' spread inside schedules (real 16.7 with luck taken out) against the read. A full-size world comes with the next rebuild, its cost asked first.

### Order and saves

- HS1 first, since HS2 works on its numbers; then HS2, HS3 and HS4 side by side; HS5 last.
- The engine's high school lane (plays a drive, points a play, picks, from the read) runs beside them. The margins are judged when both are in, so no world size is tuned to make up for the engine.
- A save keeps every boy already in high school where he is. Each new class of 14-year-olds follows the new rules, so a save changes over four years; a new world has it from its history.

## Left out, in `GAPS.md`

- **Eight-man and six-man football.** Real small towns play it (10 of the read's 66 teams); the engine plays only 11.
- **Talent hotbeds inside a state.** Talent reads the state's football culture only, so South Florida, Houston and Atlanta are no richer than the rest of their states.

## Cain's answer

Taken under Cain's night proxy (he was asleep; his standing rule is to pick the most realistic option and build), 2026-12-09: yes to HS1-HS5 as proposed. HS1 goes first, then HS2, HS3 and HS4, each lane in its own thread. HS5's world run waits for his yes on its cost. His own word comes with the morning's list of decisions taken for him. Every size stays proposed, not confirmed, until HS5 measures it.
