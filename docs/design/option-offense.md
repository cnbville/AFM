# The option offense: Army, Navy and Air Force run it

Design done 2026-12-24 (thread "Make service academies run the option"; final college list piece 25). Cain agreed to the design and to both questions the same day ("agree on all"). Every size below is proposed, not confirmed. Built: the plays (OP1) and the coaches, the recruiting and the older saves (OP2). OP3, the screens, on 2026-12-25: every step is built.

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

### OP2 built (2026-12-25)

The code is `crates/afm-engine/src/world/option_staff.rs`. How it works is in `docs/reference/how-it-works/staff-and-coaches.md` ("The option's coaches"), with the squads in `recruiting.md` and the gun and Wing-T shares in `play-calling.md`. Every size is proposed, not confirmed.

**Who ran it, by season (`RAN_IT`).** The table decides whose staffs know the option before a world's first season and again when its recorded history begins: 1984 and 1996 in a 30-year history, which the game plays after a 12-year spin-up. A school is in when a source names its offense as the option. Seasons before 1996 are the coach's tenure, not a source for each year; they matter only to the spin-up, which no one sees. Schools below the FBS are in as far as I found them, and more of them ran it.

| School | Seasons | Source |
|---|---|---|
| Air Force | 1980 on | [1996](https://en.wikipedia.org/wiki/1996_Air_Force_Falcons_football_team), [2025](https://en.wikipedia.org/wiki/2025_Air_Force_Falcons_football_team) |
| Army | to 1999, 2008 on | [1996](https://en.wikipedia.org/wiki/1996_Army_Cadets_football_team), [2001](https://en.wikipedia.org/wiki/2001_Army_Black_Knights_football_team) (spread), [2008](https://en.wikipedia.org/wiki/2008_Army_Black_Knights_football_team), [2025](https://en.wikipedia.org/wiki/2025_Army_Black_Knights_football_team) |
| Navy | 1995 on, with the Wing-T from 2024 | [1996](https://en.wikipedia.org/wiki/1996_Navy_Midshipmen_football_team), [2024](https://en.wikipedia.org/wiki/2024_Navy_Midshipmen_football_team) |
| Nebraska | to 2003 | [Tom Osborne](https://en.wikipedia.org/wiki/Tom_Osborne) ("I-form option"), [2004](https://en.wikipedia.org/wiki/2004_Nebraska_Cornhuskers_football_team) (West Coast) |
| Rice | 1994-2005 | [2003](https://en.wikipedia.org/wiki/2003_Rice_Owls_football_team), [ESPN, 2000](https://www.espn.com/ncf/preview00/s/rice.html) |
| Ohio | 1995-2000 (Jim Grobe's years) | [1997](https://en.wikipedia.org/wiki/1997_Ohio_Bobcats_football_team) |
| New Mexico State | 1997-2004 | [1997](https://en.wikipedia.org/wiki/1997_New_Mexico_State_Aggies_football_team), [2004](https://en.wikipedia.org/wiki/2004_New_Mexico_State_Aggies_football_team), [2005](https://en.wikipedia.org/wiki/2005_New_Mexico_State_Aggies_football_team) |
| Notre Dame | 1998-2001 | [1998](https://en.wikipedia.org/wiki/1998_Notre_Dame_Fighting_Irish_football_team), [2001](https://en.wikipedia.org/wiki/2001_Notre_Dame_Fighting_Irish_football_team) |
| Georgia Tech | 2008-2018 | [2008](https://en.wikipedia.org/wiki/2008_Georgia_Tech_Yellow_Jackets_football_team) |
| New Mexico | 2012-2018 | [2012](https://en.wikipedia.org/wiki/2012_New_Mexico_Lobos_football_team), [2017](https://en.wikipedia.org/wiki/2017_New_Mexico_Lobos_football_team) (from the pistol) |
| Georgia Southern | 1982-2005, 2010-2021 | [1997](https://en.wikipedia.org/wiki/1997_Georgia_Southern_Eagles_football_team), [2010](https://en.wikipedia.org/wiki/2010_Georgia_Southern_Eagles_football_team), [2015](https://en.wikipedia.org/wiki/2015_Georgia_Southern_Eagles_football_team) |
| The Citadel | to 1999, 2010-2022 | [1996](https://en.wikipedia.org/wiki/1996_The_Citadel_Bulldogs_football_team), [Post and Courier, 2010](https://www.postandcourier.com/sports/the-citadel-gsu-returning-to-triple-option-offense/article_f0fb6a2b-3a85-5f61-9da6-b187e1b77136.html) |
| Wofford | 1988-2017, partly the Wing-T's | [Mike Ayers](https://scfootballhof.org/coach-mike-ayers/), Post and Courier above |
| Western Kentucky | to 2002 | [1996](https://en.wikipedia.org/wiki/1996_Western_Kentucky_Hilltoppers_football_team) |
| Portland State | 1996 | [1996](https://en.wikipedia.org/wiki/1996_Portland_State_Vikings_football_team) |
| VMI | 2008-2009 | [2008](https://en.wikipedia.org/wiki/2008_VMI_Keydets_football_team), [2010](https://en.wikipedia.org/wiki/2010_VMI_Keydets_football_team) (pro-style) |
| Cal Poly | 2001-2019 | [2004](https://en.wikipedia.org/wiki/2004_Cal_Poly_Mustangs_football_team), [2009](https://en.wikipedia.org/wiki/2009_Cal_Poly_Mustangs_football_team) |
| Kennesaw State | 2015-2023 | [2016](https://en.wikipedia.org/wiki/2016_Kennesaw_State_Owls_football_team) |
| Carson-Newman | 1980-2016 | [a return to familiarity](https://thelastfullback.substack.com/p/carson-newman-a-return-to-familiarity) |
| Harding | 2007 on | [2023](https://en.wikipedia.org/wiki/2023_Harding_Bisons_football_team) |

By this table the FBS had 3 other option teams in 1996, 5 from 1998 to 2000, 2 in 2004, none in 2006, 1 in 2008, 3 from 2014 to 2018, 1 from 2019 to 2021 and none since: about 2 a season. Rice's shotgun option since 2024 is not counted.

**Who the academies hired.** Of their 16 head coaches hired since 1981, 12 ran the option there. Navy's Gary Tranquill (1982) and George Chaump (1990) and Army's Todd Berry (2000) and Bobby Ross (2004) didn't; Navy's Elliot Uzelac (1987) [ran the wishbone](https://www.washingtonpost.com/archive/sports/1989/12/12/naval-academy-dismisses-football-coach-uzelac/fa4094a7-f6d2-45f8-b06c-a0a84a53c576/). Other schools hold it against a coach: BYU's offer to Navy's Ken Niumatalolo in 2015 reportedly [came with strings](https://www.deseret.com/2015/12/18/20579101/navy-s-ken-niumatalolo-was-offered-byu-job-but-with-stipulations-sources-say), and in 2018 he [walked away from Arizona](https://footballscoop.com/news/update-at-arizona-where-a-familiar-name-returns) after its quarterback spoke out against the offense.

**Who keeps it when the head coach goes.** The other schools in the table changed head coaches 22 times from 1997 to 2025 (their coaching lists on Wikipedia). After the 15 who left on their own, for another job or into retirement, 8 schools kept the option: Nebraska in 1998, Georgia Southern in 2002, 2014 and 2016, The Citadel in 2014 and 2016, Cal Poly in 2009 and Harding in 2017. Ohio, Rice, Georgia Tech, Wofford, Western Kentucky, Cal Poly in 2020 and Carson-Newman dropped it. After the 7 who were let go, only Georgia Southern in 2018 kept it.

**What their squads look like.** ESPN's rosters through cfbfastR-data, 2009 to 2025, scaled to 120 men (`docs/research/option/squads.py`).

| | Team seasons | QB | RB | WR | TE | OL | DL | LB | DB | Linemen's weight |
|---|---|---|---|---|---|---|---|---|---|---|
| Everyone else | 2,280 | 5.5 | 9.2 | 16.5 | 7.3 | 19.4 | 18.0 | 15.1 | 21.1 | 303 lb |
| The academies | 36 | 4.9 | 14.1 | 13.0 | 3.9 | 23.0 | 15.0 | 19.3 | 18.4 | 279 lb |
| Other option teams | 26 | 5.0 | 12.0 | 15.1 | 5.1 | 19.4 | 16.4 | 17.8 | 20.8 | 293 lb |
| Georgia Tech, 2009-18 | 7 | 4.5 | 15.6 | 13.7 | 0.3 | 21.1 | 16.9 | 18.3 | 18.7 | 291 lb |

The depth chart follows the offense: three backs and two receivers start, with a man behind each. The room a recruit sees, his role, a promise of a start and a year's growth all read those places (`Installed::places`).

**What each rating is worth in it.** Measured like the other systems, but on option teams alone, so no other system's row moved (`fit_check option`, 100,000 games, seed 151; `data/fit_values.csv`). A slope no different from the usual one past its noise keeps the usual one. Points a game for ten rating points:

| Job | Rating | In the option | In the other five offenses |
|---|---|---|---|
| Quarterback | Decisions | 0.42 | 0.14 |
| Quarterback | Ball handling | 0.34 | 0.00 |
| Quarterback | Ball carrier vision | 0.26 | 0.00 |
| Quarterback | Speed | 0.13 | -0.17 |
| Quarterback | Arm strength | 0.45 | 0.84 |
| Quarterback | Medium accuracy | 0.19 | 0.92 |
| Quarterback | Short accuracy | 0.07 | 0.47 |
| Guards | Agility | 0.14 | 0.05 |
| Guards | Blocking in space | 0.09 (right guard) | 0.00 |
| Tight end | Run blocking | -0.08 | 0.31 |
| Slot receiver | Speed | -0.01 | 0.29 |

The quarterback who fits it reads, handles the ball and runs. The slot receiver and the tight end hardly count, because the slotbacks have their places.

**Measured on small worlds (2026-12-25).** Three worlds of 30 years each on the merged code, seeds 863, 877 and 881 (`academy_check option build <seed> 30 0.01`), 1996 to 2025, beside real life. The middle column is the same three seeds before the last two rules: an academy doesn't go after a rival's head coach, and it keeps the option while its coordinator's job is open.

| | Merged code | Before the last two rules | Real |
|---|---|---|---|
| Academy seasons on the option | 240 of 270 (89%) | 251 of 270 (93%) | 82 of 90 (91%) |
| New academy head coaches who ran it there | 27 of 37 (73%) | 24 of 28 (86%) | 12 of 16 (75%) |
| New academy head coaches who had led a rival academy | 0 of 40 | 3 of 30 | 0 of 16 |
| Academies that change head coaches in a year | 15% | 12% | 12% |
| Other FBS schools that run it, a season | 1.4 (0 to 4) | 1.2 (0 to 5) | 2.0 (0 to 5) |
| Those schools that drop it in a year | 17% | 18% | 13% |
| FBS schools that take it up, a year | 0.17 | 0.13 | 0.17 |
| Schools below the FBS that run it, a season | 2.0 | 2.2 | 4.4 or more |
| Those schools that drop it in a year | 13% | 15% | 8% |

- Only the earlier worlds logged every search. There the other option schools kept it after 16 of 30 head coaches who left on their own (real 8 of 15) and after none of 29 who were let go (real 1 of 7).
- An earlier version of this table set the coaches who come from the option beside the real ones who ran it at the academy. This one counts both the same way.

**It thins out in the last ten years.** The six worlds together, by decade:

| | 1996-2005 | 2006-2015 | 2016-2025 |
|---|---|---|---|
| Academy seasons on the option | 173 of 180 | 169 of 180 | 149 of 180 |
| The same, real | 24 of 30 | 28 of 30 | 30 of 30 |
| New academy head coaches who ran it there | 18 of 20 | 22 of 25 | 11 of 20 |
| Schools below the FBS that run it, a season | 4.0 | 1.6 | 0.7 |
| The same, real | 4.7 | 5.2 | 3.2 |

- **Too few option coaches are left outside the academies.** Below the FBS schools drop the option almost twice as often as in real life. In the earlier worlds the other option schools let their head coach go in 9.5% of their seasons (29 of 304), the real ones in 3.6% (7 of 192), and a school that fires its coach changes the offense. After that an academy finds few names to call.
- **An academy has no way back but a coach who already knows it.** Real ones had another: Army's Jim Young went 2-9 with his own offense in 1983 and [put the wishbone in](https://vault.si.com/vault/1984/12/10/the-cadets-have-honed-the-bone), and Stan Brock went 3-9 in 2007 and [changed to the option](https://en.wikipedia.org/wiki/2008_Army_Black_Knights_football_team). That is 2 of the 14 springs since 1982 in which an academy coach came back from a losing season with an offense of his own. No coach in the game does it.
- Neither is built. Proposed, not confirmed: at an academy, a head coach with an offense of his own puts the option in with a chance of 1 in 7 in the spring after a losing season, and he and his staff learn it as an older save's do (`option_staff::after_load`). The firing rate below the FBS is a matter of every small school, not of the option.

A fourth world with full squads and its last three seasons on the match engine (seed 883, `academy_check option build 883 3 0.05 2023`):

| | 2023 | 2024 | 2025 | Real, 2022-26 |
|---|---|---|---|---|
| Air Force, passes | 15.8% | 18.3% | 20.4% | 16% |
| Army, passes | 17.0% | 16.3% | 15.3% | 18% |
| Navy, passes | 14.2% | 14.9% | 17.6% | 23% |
| The three, rushing yards a game | 262 to 323 | 288 to 331 | 238 to 316 | 241 to 328 |

Navy's real 23% holds one season at 30% (2023). Kennesaw State came up to the FBS in 2024 with the offense, passed on 16% of its plays and ran for 318 yards a game, and gave the option up the next spring.

An older save (a world from before this build, seed 827) loads, and at the next spring install all three academies put the option in, knowing 0.40, 0.40 and 0.30 of it. No other FBS school in it does.

**Picks made along the way (proposed, not confirmed).**

- A coach comes from the option when he taught offense at a school that ran it, played offense in it (half of them), started out on such a staff (half), or coached it so long that he knows it best (about seven years).
- He keeps it only while he uses it. At a school that runs something else that offense becomes his after 3 to 7 years.
- Elsewhere the school says yes or no once, when he comes: yes 45% of the time at the smallest college, 10% at the biggest.
- To its own coach the option is worth 6 points a game in the spring install, as much as a firm guideline.
- An academy's head search gives an option coach 6 points and calls the 12 best-regarded of them, but not a man who led one of the other two academies. None of the 16 since 1981 had.
- Another school that runs it gives him 4 points and calls the same names when its head coach left on his own, and nothing after a firing. A school that doesn't run it takes 1.5 off him.
- An academy's head coach from defense or special teams leaves the offense to the option's men, as Navy's did in 2023, also while his coordinator's job is open.
- The gun came in between 2005 and 2023. A staff today plays 15% to 90% of its snaps from it, by its coach.
- A fifth of the option coaches mix in the Wing-T, on 20% to 45% of their snaps. Navy's staff since 2024 does on 35%.
- To a recruit's eye the option shows a back off (+0.5), and hides a receiver (-1.0), a tight end (-0.6), a tackle (-0.5), a quarterback (-0.3) and an inside lineman (-0.2), on the scale the other offenses use.
- At your own academy the option goes in only when you say so, at the install meeting or by a guideline.

### OP3. The screens

- The option on the identity and install screens at college and high school. Today they refuse the wing-T outside high school (`afm-game/src/lane_gameplan/identity.rs`).
- The call sheet and live calls: the option, or an ordered give, keep or pitch.
- The play log and the 2D view: who was read, what he did, and whether the read was right.
- The opponent page and your staff's week, when an option team is next.
- The needs map on your roster boards (`world/needs.rs`, `SPOTS`). It draws one back, a slot receiver and a tight end whatever you run. An option team needs its fullback, two slotbacks and two split ends there.
- Already in place from OP2: the identity page and the install meeting offer the option at a college and a high school, the depth chart counts three starting backs, and a staff's gun and Wing-T shares are on its coach (`option_staff::mix`).

### OP3 built (2026-12-25)

Built overnight under Cain's proxy; every pick and size below is proposed, not confirmed.

**Your order (`game/option.rs`, `Order`, `orders`; `OffCall::order`).** On an option you can leave the read to him or order the ball: give, keep or pitch on the triple option, give or keep on the midline and the zone read, keep or pitch on the speed option.
- On an order he reads nobody. The ball goes where you said, whatever the defense does. The order has no bonus and no penalty of its own: it pays when you know what the defense will do, and costs you the read when you don't.
- An ordered pitch goes as soon as the pitch man is 2.5 yards outside him (`PITCH_WIDE`). An ordered keep turns up where he would have read the pitch. On an ordered pitch he works down the line at 0.6 of his top speed (`option::string_out`, `STRING`) and the back leads him (`pitch_lead`), so the back who starts beside him in the gun gets outside: 298 of 298 ordered speed options are pitched, at 6.9 yards a play, against 6.0 for the read.
- Without an order nothing changes. AI staffs never order, so every other game plays the same.
- You order it on a live call (buttons beside the call, and a menu on the full sheet), on a call sheet line in the game plan, and on a training plan's sheet. A line you order is yours. A check at the line to another play leaves the order behind.
- The flexbone is on the live and the call sheet menus below the NFL. A play a group has nobody for is refused: the triple option needs a pitch man, the rocket toss a slotback (`calling::run_fits`).

**The read (`OptionRead`, kept on the play).** Who he read, what that man took, what the quarterback did, and whether it was the right answer to that man alone. On an order it says what the read would have been. A man a block took out of the play is nobody to read. It is only a record: no game changes.
- The play log and the game page say it in words. The film room's 2D view rings the man he read, says it under the play, marks the moment on the scrubber and has an "Option read" cut-up (right, wrong, nobody to read, ordered).

**An option team next (`afm-game/src/lane_gameday/option_week.rs`).** The Report tab of game day and the week's page of the game plan open with your staff's note: the three parts of the option, who of your starters has each, and how each is expected to hold it. The chance he leaves his part is the engine's own (`option::loses_job`) on your staff's reads of his Discipline and Play Recognition: 13% or more a worry with the reason, 7% or less steady.
- A college opponent shows it when his staff runs the option. Any opponent shows it when its film does: 6 option snaps or more, and 8% of its snaps.
- The scouting report on such a team opens with its option: how often, which plays, where the ball goes and for how many yards, and how often its quarterback reads it right, as well as your staff tags it.

**Identity and install.** The option was on both already below the NFL (OP2). The identity page's personnel row now has the flexbone when the option is in or asked for; the wish goes with the option.

**Left as it is.** A speed option nobody ordered is almost never pitched (4 of 296 on the test team): he runs down the line faster than the back beside him can get outside, and the tight end blocks the end he should read. Fixing the read changes every team that calls it, so it is its own lane.

**Found on the way.** The flexbone was missing from every list that reads a formation from words, so its snaps were lost from your self-scout and your tells, and your week had no answer to it. One list now (`playbook::LOOK_GROUPS`), and a fifth answer by personnel group when an option team is next (`calling::ANSWERS`).

## 5. Not part of this

- **High:** college offenses are too alike. The spread in pass share between teams is 4.3 points, real about 8, so there are no true pass-first teams such as Hawai'i (65% in 2026). Its own thread.
- **Medium:** computer-run high schools never install the Wing-T or the option, though many real ones do. Its own thread, after OP1.
