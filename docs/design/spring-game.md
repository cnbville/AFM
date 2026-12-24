# The spring game

Design round 2026-12-24 (thread "Design a real spring game"; item 26 of the last college pass, "The spring game does not exist"). Cain agreed to the design and all three questions the same day ("agree on all"). College only. Not built.

Every size, chance and lane split here is proposed, not confirmed, until the build measures it.

**Waits for:** Gen 2 player development (PR 1483), then the two-period spring practice fix in its own thread. Both change what a spring practice snap is and when spring happens.

## 1. What it is today

- The day is one scene with one button: the families on campus, the coaches' suite, then nothing (`world/ground/scenes/campus.rs`, `Kind::SpringGame`). No teams, score, crowd or standouts.
- The evening runs only the spring breakouts and one line of news, "Spring games around the country" (`world/clock.rs`, `evening`; `world/hs_year.rs`, `spring_game`).
- Every school has the same date, the third Saturday of April (`calendar/anchors.rs`, `YearDates::spring_game`).
- The stands hold only kids who already had a visit booked that day (`campus.rs`, `on_campus`), so a played career saw "0 recruits in the stands". A normal practice followed at 3:45 PM.

## 2. The teams

- You choose the split, as real coaches do:
  - **Two full teams**, drafted by you or by your assistants.
  - **Ones against twos.**
  - **Offense against defense**, with points for stops.
- The points are yours to set, starting from a real set. Florida 2026: 6 for a takeaway, 3 for a three-and-out or a stop on downs, 1 for a forced punt. Ohio State 2026: 3 for a takeaway, 3 for a three-and-out, 2 for a sack, 1 for a forced punt.
- Only men on campus in April play: early enrollees and January transfers, not summer freshmen, not men who left.
- Your staff warns you when a position is too thin for the split. Example: 11 healthy linemen can't fill two lines with backups, so they suggest offense against defense.

## 3. The game

- A real game on the match engine, with a score, a clock and a full box score.
- You watch it, call one side, or let your staff run it, on the game day screens.
- You set the rules: the quarters' length, the running clock and the situations to practice. Virginia Tech 2026: 12-minute quarters, a normal clock in the first, running after it except the last two minutes of each half.
- Quarterbacks can't be hit: a touch is a sack.
- You pick who sits out and who plays only a series. Injuries are real, so playing your star is a real risk.
- You choose how much of the playbook to show. The tape is public, so opponents can study it.
- It takes one of spring's practices and one of its scrimmages (`training/rules.rs`, `block_limits`), and no other practice runs that day.

## 4. What it's worth

- **Depth chart:** a snap counts like any other scrimmage snap, through the practice grade. One big day can't win a job, but it can tip a close battle.
- **Your view:** standouts, who struggled, and each position coach's word.
- **Fans and press overreact**, as in real life. A backup quarterback who throws three touchdowns becomes a story, and he and the starter both hear it.
- The box score stays out of career and season stats.

## 5. The day around it

- **Crowd:** from the fan base, hope (a new coach, a season that ended well, a new quarterback) and the weather.
- **Recruits:** your board is invited and comes on unofficial visits. They see the crowd and how men at their position are used.
- **Donors and high school coaches** are there too. Your hour with families before kickoff stays as built.

## 6. The rest of the country

- Every FBS and FCS program picks its own Saturday, from late March to early May.
- Each plays a real game or skips it, by its coach and its depth, on the same rules as you.
- Scores and standouts can be read for every one.
- The build measures the extra loading time before it merges.

## 7. Growth

- **Standard careers:** nothing extra. The spring breakouts agreed in the calendar design (topic 4) still land at the spring game, before kickoff, so you see them on the field.
- **Open development (Gen 2):** the snaps teach like practice snaps, with no jumps. A big crowd counts a little toward Composure, since Gen 2's topic 4 moves it by what a player goes through.

## 8. The three questions, all agreed 2026-12-24

1. **You can skip the spring game from 2026.** This replaces the 2027 start in Ground's GR55 (`world/ground/scenes/mod.rs`, `SPRING_GAME_CHOICE`). Around 20 major programs had already dropped theirs in 2025.
2. **An FBS spring game against another school can become legal by vote.** It joins the calendar's fixed list as item 16 (`calendar.md`, topic 11), with a yearly vote from 2028 that may never pass. The NCAA refused Colorado and Syracuse for 2025 and again for 2026. FCS schools may hold a joint practice from 2027.
3. **Build it as described** after Gen 2 and the two-period fix.

## 9. For the build

- **Dates.** Many readers take the one date: the spring breakouts, your interim job and AI summer exits (`world/staff/interim.rs`, `world/staff.rs`), the training frame (`training/rules.rs`), rehab holds, ring ceremonies (`world/stories/traditions.rs`), talks and the handbook. Search `spring_game` and decide for each whether it means this school's day or the end of spring everywhere.
- **Injuries.** The engine clears injuries between practice snaps (`game/flow.rs`, `practice_snaps`) and the training load draws them. The spring game must keep the engine's own injuries and not draw the day's load injuries as well.
- **Practice evidence.** A practice snap gives results at `PRACTICE_RESULTS` (`training/practice.rs`). The spring game uses the same weight, once, and replaces that day's sampled scrimmage.
- **Skipped games.** Breakouts still land when a school skips. The practice comes back as a normal one.
- **Live game.** `world/live_seat.rs` builds your real opponent's game. The spring game needs its own setup from one roster, and its own save slot.

| Lane | What it does | After |
|---|---|---|
| SG1 | The split, the staff's warning, the rules, the held-out list, the game on the engine (watch, call or sim), the box score, the depth chart and growth | Gen 2, the two-period fix |
| SG2 | The day: the crowd, invited recruits, donors, standouts, fans and press, skipping from 2026 | SG1 |
| SG3 | Every FBS and FCS program: its own date, its own game or skip, scores and standouts to read, the loading time measured | SG1 |
| SG4 | The vote (item 16) and, once it passes, a spring game against another school; the FCS joint practice from 2027 | SG3 |

## 10. Real numbers

Most were read in search results, not on the full pages. Check them again before setting any size.

| Fact | Source |
|---|---|
| Ohio State 2026: 40,240 in steady rain; defense beat offense 35-26 | [Eleven Warriors](https://www.elevenwarriors.com/ohio-state-football/2026/04/162297/ohio-state-defense-overcomes-fast-start-by-offense-to-win-spring-game-35-26/) |
| 2026 crowds: Auburn 34,276, Oklahoma 31,407, Georgia 31,012, Nebraska 27,188 (60,452 in 2024), Clemson about 25,000, Oklahoma State about 13,000 | [EssentiallySports](https://www.essentiallysports.com/ncaa-college-football-news-from-ohio-state-to-oklahoma-spring-game-attendance-paints-mixed-picture-across-college-football/), CBS Sports |
| Scores 2026: Oklahoma 31-3, Clemson 23-3, Nebraska 22-17 (offense against defense), Michigan 7-6 | [Oklahoma](https://soonersports.com/news/2026/4/18/football-red-team-tops-white-in-spring-game), [Clemson](https://www.foxcarolina.com/2026/03/28/defensive-line-propels-orange-squad-23-3-victory-2026-spring-game/) |
| Dates 2026: Clemson 28 March, most on 18 April, Eastern Washington about 1 May | same, [Spokesman-Review](https://www.spokesman.com/stories/2026/may/02/four-things-we-learned-from-eastern-washington-spr/) |
| Florida's points | [SI](https://www.si.com/college/florida/football/jon-sumrall-florida-gators-2026-spring-game-format-01knpx3q5v02) |
| Virginia Tech's clock | [SI](https://www.si.com/college/virginiatech/football/virginia-tech-reveals-2026-spring-game-format-and-teams-01kpetzysfrv) |
| About 20 major programs dropped theirs in 2025; more than 40 Power Four programs planned some spring finale in 2026 | [Salt Lake Tribune](https://www.sltrib.com/sports/utah-utes/2025/04/19/college-football-teams-are), CBS Sports |
| Colorado and Syracuse refused | [ESPN](https://www.espn.com/college-football/story/_/id/44448855/ncaa-denies-request-colorado-syracuse-spring-scrimmage) |
| FCS joint practices from 2027 | [NCAA](https://www.ncaa.org/news/fcs-oversight-committee-approves-legislation-to-modify-football-calendar/) |

## 11. Found on the way

- **Two practice periods from 2027** (high): 21 practices in two periods replace the one spring of 15. The game still plays 15 every year (`block_limits`). Its own thread, before this build.
- **High school spring games** (medium): Florida and Georgia schools play them; the game has none. Not part of this design.
