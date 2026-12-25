# The option offense: Army, Navy and Air Force run it

Design done 2026-12-24 (thread "Make service academies run the option"; final college list piece 25). Cain agreed to the design and to both questions the same day ("agree on all"). Every size below is proposed, not confirmed, until its lane measures it. Not built.

## 1. Why they don't run it today

Read from the code on main 40fb4836.

- A college staff installs one of five offenses (`world/systems.rs`, `OFFENSES`). None is an option offense, and a system moves the pass share by 9 points at most (`game/roster.rs`, `OffScheme::pass_lean`). So the academies pass on 40% to 46% of plays.
- The triple option is called only in high school: in the spread option, and in the wing-T, which no computer-run team installs (`game/calling.rs`, `run_weights`).
- That play is built wrong (`game/scrimmage.rs`). It is the zone read with a pitch man added after a keep. The halfback takes the dive and the fullback the pitch, the reverse of the real play.
- Its pitch looks broken too, from reading the code, not from running it: after a keep the quarterback aims 6 yards to the backside (`by - 6.0 * d`) while the pitch man sets up 4.5 yards to the front side (`Job::PitchMan`). OP1 checks this first with `play_trace`.
- No block below the waist exists. No personnel group has a fullback, two slotbacks and two split ends.
- `docs/design/build7-checklist.md` already says the triple option lives in high school and the service academies. Only the high school half was built.

## 2. What real life looks like

cfbfastR play-by-play, FBS against FBS, seasons 2014, 2019 and 2022-2026 (`docs/research/option/`). Academy figures are the mean of the three schools' seasons 2024-2026 unless noted.

| | Academies | All FBS |
|---|---|---|
| Pass plays, 2022-26 | Air Force 16%, Army 18%, Navy 23% | 49% |
| Pass plays when down 9 or more | 19% to 36% | |
| Rushing yards a game | 241 to 328 | 167 |
| Yards a carry | 5.3 | 5.0 |
| Runs that lose yards | 7% | 10% |
| The quarterback's share of carries, 2024-25 | 41% | 21% |
| Yards per pass play | 8.1 | 6.7 |
| Drives a game | 10 | 12 |
| Goes for it on 4th and 1-3 | 63% | 47% |
| Points a drive | 2.8 | 2.2 |

- **How many run it.** FBS teams under 25.5% passes: six in 2014 (the academies, Georgia Tech, Georgia Southern, New Mexico), four in 2019, the three academies in 2022, 2024, 2025 and 2026, and two of them in 2023 (Navy threw 30%). Rice passed on 29% and 27% in 2025-26 under Scott Abell, who brought a shotgun option from Davidson. In the FCS: Davidson, The Citadel, Kennesaw State (in 2022).
- **Seeing it before doesn't help much.** A defense that had already met an option team that season did no better the second time: -0.002 EPA a play, give or take 0.03, over 32 games, with both teams' level taken out.
- **No extra catch-up at halftime.** Option offenses go from +0.10 EPA a play in the first half to +0.06 in the second. Everyone else goes from +0.03 to -0.01, the same drop.
- **Low blocks.** From 2022 only linemen and stationary backs may block below the waist, and only inside the tackle box ([ESPN](https://www.espn.com/college-football/story/_/id/33784212/ncaa-college-football-rules-panel-approves-changes-targeting-rule-faking-injuries)). Earlier seasons allowed more. OP1 sources each step.
- **Army tried to leave it.** It moved to the shotgun in 2023 after that rule, struggled, and brought much of the old offense back ([CBS](https://www.cbssports.com/college-football/news/army-football-tried-and-failed-to-quit-the-flexbone-how-a-rocky-breakup-made-the-black-knights-stronger), read through a search summary).
- **Navy** has run a hybrid of the Wing-T, the triple option and the spread option since 2024 under Drew Cronic ([Stripes](https://www.stripes.com/sports/2024-03-27/navy-football-new-offense-spring-practice-13439881.html), read through a search summary).

## 3. The design (agreed 2026-12-24)

- **A sixth offense, the option.** It lines up a fullback, two slotbacks and two split ends. Army and Air Force mix under center and shotgun. Navy mixes in the Wing-T.
- **The real play.** Two defenders are left unblocked. The quarterback reads the first to give to the fullback or keep, then the second to keep or pitch. His decisions and ball handling decide whether he gets it right.
- **Low blocks.** Smaller linemen can cut bigger ones, under each season's rules.
- **Passing off the run.** They throw rarely, but deep, when the safeties come up to stop the run.
- **The defense's answer.** Each defender has one man: fullback, quarterback or pitch. Undisciplined defenders lose theirs. Having faced an option team earlier that season gives no bonus.
- **Who runs it.** The academies look for option coaches first. Any other school gets it only by hiring one. You can install it anywhere or drop it at an academy, and either way you pay the normal cost of switching offenses.
- **Recruiting.** Option staffs want running quarterbacks, fullbacks and quick, lighter linemen. Passers and top receivers hold the offense against you.
- **No free wins.** The option gets no bonus of its own. The results are checked against the real numbers in section 2.
- **On screen.** You can call the option, or order the give, the keep or the pitch yourself. After the play you see who was read and whether the read was right.

### Cain's two answers (2026-12-24, "agree on all")

1. **Build it as described:** yes, in three steps in order: the plays, then coaches and recruiting, then the screens.
2. **Academies in your current save switch too:** yes. They install it next spring with the players they have, so their first year can be rough.

## 4. The build steps

One fresh thread each, in this order. Each updates its how-it-works page in the same pull request.

### OP1. The plays (engine)

- Trace today's high school play with `play_trace` first, and confirm or drop the pitch finding in section 1.
- The set: a fullback behind the quarterback, two slotbacks off the tackles, two split ends, under center and from the gun.
- The triple option: the fullback's dive read off the first unblocked man, then the keep or the pitch read off the second, to the same side. The backside slotback is the pitch man. It replaces today's high school play.
- The plays around it in a real option book: the midline, the rocket toss, the fullback's own runs, the quarterback's follow, and play action and deep throws off the same look. The Wing-T's runs exist already.
- Blocks below the waist: who may throw one and where, by season and level, each step sourced; how a cut changes the size battle; the man who recovers his feet; the foul. Injuries go through the existing collision rules.
- The defense: a job for each man (fullback, quarterback, pitch), kept or lost by Discipline and Play Recognition. The option's part of `docs/design/game-planning.md` topic 4 (veer and arc blocks, the scrape exchange) is built here; the rest of topic 4 stays with lane GP3.
- The caller: the option's pass share by down, score and clock, and its fourth downs. Check whether the staff's own fourth-down sums reach the real rate before adding any lean.
- A game's novelty effect already exists (`world/trends.rs`, `team_novelty`). Check that it doesn't pay a defense for a second meeting, and that the option isn't paid twice.
- `OffScheme` gets its sixth college slot in the test tools here, so the engine can be measured. No world team installs it until OP2.
- **Done when:** an academy-like team on the typical FBS schedule sits near every row of the table in section 2, a caller with poor readers does worse than one with good ones, and no other system's numbers move. Points a drive is a check, not a target to tune to: it depends on the men.

### OP1 built (2026-12-24)

The code is `crates/afm-engine/src/game/option.rs`; how it works is in `docs/reference/how-it-works/match-engine.md` ("The triple option") and `play-calling.md` ("The option's staff"). What it measures is in `docs/match-engine.md`, "The option's plays". Every size is proposed, not confirmed.

**The trace.** Section 1's finding is true: today's high school play pitched the ball on 1 triple option in 300. The pitch man set up on the other side of the quarterback's run.

**Low blocks: who may throw one, by season.** `option::low_block_ok` holds these steps.

| Rule book | Who may go low | Source |
|---|---|---|
| College to 2010 | Anyone but a man split out coming back at the ball | [NCAA panel, 2000](https://s3.amazonaws.com/ncaanewsarchive/2000/association-wide/football-rules-panel-tabs-changes-in-blocking-substitution---2-28-00.html) |
| College 2011-15 | Linemen near the ball anywhere; the rest from the front or driving out | [NCAA, April 2011](https://ncaanewsarchive.s3.amazonaws.com/2011/april/prop-approves-football-rules-changes.html) |
| College 2016-17 | The rest from the front only | [CBS Sports, 2016](https://www.cbssports.com/college-football/news/what-you-need-to-know-about-college-footballs-major-rule-changes-for-2016) |
| College 2018-21 | Nobody more than 5 yards past the line; everyone but the interior linemen from the front | [NCAA, April 2018](https://www.ncaa.com/news/football/article/2018-04-13/alteration-football-kickoff-rule-approved), [NFF](https://footballfoundation.org/news/2018/8/23/important-rule-changes-for-the-2018-college-football-season.aspx) |
| College from 2022 | Only linemen and backs set inside the tackle box, inside it | [ESPN](https://www.espn.com/college-football/story/_/id/33784212/ncaa-college-football-rules-panel-approves-changes-targeting-rule-faking-injuries), [Fox Sports](https://www.foxsports.com/articles/cfb/2022-ncaa-rules-changes-address-targeting-faking-injuries) |
| High school | Linemen on linemen in the free-blocking zone; from 2021 only at the snap | [NFHS](https://nfhs.org/stories/blocking-below-the-waist-in-free-blocking-zone-addressed-in-high-school-football-rules), [2021 changes](https://khsaa.org/httpdocs/football/2021/NFHSDocs/2021%20NFHS%20Football%20Rules%20Changes%20-%20FINAL%20-%20June%202021.pdf) |
| NFL | No staff teaches it, so nobody does | |

**Picks made along the way (proposed, not confirmed).**

- The staff's own fourth-down sums took an academy-like team from 48% to 53% on fourth and 1 to 3, real 63%. So the option's staff leans to going for it (`GO_OPTION`), gone by 5 yards to go.
- `team_novelty` is a flat bonus for facing a rare family. It doesn't look at who met whom, so it pays nothing extra at a second meeting. The option's plays don't read it a second time.
- Low blocks are thrown only by an option staff. Other teams' games stay as they were.
- Only the test tools have the system. High schools that call the triple option (the spread's and the Wing-T's books) get the new play now.
- One in five snaps from the gun. Navy and Air Force live under center, Army in both; OP2 puts the share on each coach.

### OP2. Coaches and recruiting (world)

- The option as an installed system (`world/systems.rs`): the fit arrays are 11 long and saved, so a sixth offense widens them with a default for older saves. Its overlap with the other systems, and its fit values measured with `fit_check values`.
- Coaches who know it: academy staffs at the world's start, plus the few others real life has, and the schools that ran it when the history begins, sourced. After that it moves only with the coaches.
- Hiring: an academy's search puts option coaches first. It can still hire someone else, as Army did.
- The three flavors: how much each staff plays under center, from the gun and out of the Wing-T, kept on the coach.
- Recruiting and bodies: what option staffs look for, and what the offense costs with passers, receivers and pass-blocking tackles.
- Existing saves: the three academies' staffs learn the option on load and install it at the next spring install, at the normal learning cost. If you coach an academy, your offense stays yours: the option is offered, never forced (proposed, not confirmed).
- **Done when:** on a small world the academies pass at real rates season after season, the number of other option teams stays near the real count, and an old save loads and switches the next spring.

### OP3. The screens

- The option on the identity and install screens at college and high school. Today they refuse the wing-T outside high school (`afm-game/src/lane_gameplan/identity.rs`).
- The call sheet and live calls: the option, or an ordered give, keep or pitch.
- The play log and the 2D view: who was read, what he did, and whether the read was right.
- The opponent page and your staff's week, when an option team is next.

## 5. Not part of this

- **High:** college offenses are too alike. The spread in pass share between teams is 4.3 points, real about 8, so there are no true pass-first teams such as Hawai'i (65% in 2026). Its own thread.
- **Medium:** computer-run high schools never install the Wing-T or the option, though many real ones do. Its own thread, after OP1.
