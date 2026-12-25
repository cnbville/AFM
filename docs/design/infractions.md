# Infractions: rules broken, found out and punished (logic gap lane L9)

Design round, 2026-12-09, thread "Design the NCAA infractions layer" (logic gap lane L9; Cain said yes to lanes L1-L9 on 2026-12-08 and asked not to be asked what real life settles). Everything below is how rules are really broken, found and punished at each level as of December 2026, and in each era of the hidden history. Every size is proposed, not confirmed, until the measure (IF0, IF9) lands it. Lane IF0 (the rule book, the real targets and `infractions_check`) built 2026-12-09 (`calendar/infractions.rs`, `crates/afm-tools/src/infractions.rs`, `data/real-world/infractions.json`; how it works in `docs/reference/how-it-works/infractions.md`); nothing in the world reads the book yet, so no result changed.

## What it does in the game

Anyone in the world can break a rule: you, your assistants, a booster, a player, a parent, an agent, a rival's staff, an NFL front office. Whether they do depends on who they are and the pressure they're under. Whether it comes out depends on who knows and whether they would tell. What happens next is each level's real process, and the real penalties land in the world's own systems.

What you see, seat by seat:

**College**
- Your recruiting coordinator calls a receiver at another school who hasn't entered the portal. You don't know. The kid mentions it to his position coach, that school's compliance office calls yours, and your director asks whether you'll self-report. Months later the NCAA's negotiated resolution: a year of probation, a $25,000 fine, a one-week ban on calls in the January window, fewer official visits, and a one-game suspension and one-year show-cause for him. You aren't charged, because your office can show you taught the rules and watched (North Dakota, June 2026).
- A booster offers a five-star's family money outside NIL Go. You can take it, turn it down, or tell compliance. If he pays anyway and it comes out, it's your program's case too.
- An investigator sits down with you and your staff. What each man says is weighed against what she already has. A lie she can prove is its own Level I violation (Ohio State's Jim Tressel, 2011: a five-year show-cause).
- A big case costs the athletics budget a fine, cuts official visits by a quarter, sits the head coach for games and shows cause to coaches for years (Michigan, August 2025).
- Rivals' cases reach you as rumors first, then as news. Recruits hear rivals use yours against you.

**High school**
- A volunteer assistant talks a boy from across town into transferring. A rival coach files a complaint. The state association rules within weeks: the opener forfeited, the head coach suspended for games and fined $500, the volunteer banned for a year (Millard South, Nebraska, 2025).
- Falsified residency forms cost a Texas school its seven wins and its coach two years (W.W. Samuell, 2025).
- Practice outside the state's dates costs practices (built).

**NFL**
- Your general manager's people talk terms with a free agent before the negotiating window. A leaked call costs a fifth-round pick and fines (Falcons, 2024). Courting a star under contract costs a first-rounder and the owner's suspension (Dolphins, 2022).
- Bounties (Saints, 2012: the head coach out a season), filming signals (Patriots, 2007: a first-round pick), a payroll error (49ers, 2024: a fifth-round pick), practice over the CBA's limits (built), betting (a receiver out a season, 2022).

## Why: what's built and the root cause

| What's built | Where | How it's found | What it costs |
|---|---|---|---|
| Rogue boosters pay recruits (FBS, before July 2021 only) | `world/ncaa.rs` | a yearly roll on four years of payments (`DETECTION_SCALE`: $500,000 found 6% of years) | one scholarship per $15,000 (3 to 30, over three seasons), a bowl ban from $100,000, a show-cause by dollars, the head coach named one time in four |
| Practice outside the rules (your seat) | `training/offseason.rs`, `found_out`, `penalty` | 30%, 20% or 15% a week by level | practices lost, fines by level |
| A star bought before the portal (C15) | `world/folk/backchannel.rs` | leaks one time in eight; a ghost transfer found one time in three | a lawsuit settlement from 2025; the 2026 ghost transfer penalty |
| A transfer steered to your high school (C18) | same | ruled two times in five | a year's sit-out, your standing |
| An agent's first word (C19) | same | leaks one time in ten | a fifth-round pick and fines |
| The compliance director | `persona/office/rules.rs` | none | answers in talks; no department, acts on nothing |
| Show-cause orders | `world/coach.rs`, `world/staff.rs` | none | ends a coach's college job |
| Letters and a story | `lane_core/mail/compliance.rs`, `storylines/catalogue.rs` | none | none |

The cause: every feature that touches a rule made up its own flat odds and its own penalty. Nothing reads who knows about a break or whether they would tell. There is no shared record of acts, cases or process. Cases happen only at FBS, and from July 2021 nobody in the world breaks a rule at all. In real life, 2025 brought the NCAA 348 leads, 75 Division I cases, 44 Level I and II resolutions and 2,233 Division I Level III cases.

The same missing layer shows up elsewhere:
- Custom promises: a promise the era forbids carries no risk (`custom-promises.md`).
- Ground: money outside the rules is "a rules case" once found (`ground/race.md`); a forbidden ask "becomes a case" (`ground/placement.md`).
- People: coaches' NCAA cases and cover-ups (`people.md`, trouble).
- GAPS, "Rivals on your own men before they enter": the tampering every staff does before a window.

## Decided before

- **World topics 2 and 8 (October 2026):** "No consequences for powerhouses" (Raichel: "no, it's gonna be too hard to regulate") and tampering "never punished". Later builds already punish both in part (C15, C18, C19, the rogue boosters). This layer replaces both, since state associations and the NCAA really do punish both (Cain agreed 2026-12-09).
- **World topic 8's warning:** "Yes, but give clear warnings in game". Every act you choose comes with one.
- **Calendar topic 11:** off-field changes come only from a fixed list, and adding to it needs Cain's OK. The layer starts from December 2026's real rules. Cain added three pending changes to the list on 2026-12-09 ("Cain's answer" at the end); nothing else changes.
- **People (section 6):** NCAA cases and cover-ups for coaches; show-cause orders are built.
- **Ground:** rivals pay too, and you hear it as rumors you can't prove; found out, it's a case.
- **Custom promises:** a forbidden promise is still a promise to him; the card says it's against the rules.
- **Sandbox** (`world/sandbox.rs`): a rule you switched off for yourself is not a violation, and no-fire still holds.

## How it really works (December 2026)

### College: the NCAA

**Levels.** Since August 2013:
- **Level I:** a serious threat to integrity: cash or benefits for recruiting, booster involvement the staff knew of, academic fraud, unethical conduct (lying), failure to cooperate, lack of institutional control, intentional acts.
- **Level II:** more than a minimal advantage: failure to monitor, impermissible contact, several recruiting or eligibility violations.
- **Level III:** inadvertent, isolated, minimal: a bump, an extra call, a contact in a dead period.

Before 2013 cases were major or secondary. A repeat major case within five years could bring the "death penalty" (SMU football, 1987, the only one).

**Who and what (2025).** Assistant coaches 31% of the people involved, sport staff 21%, players 16%, head coaches 15%, administrators 7%. Betting 33% of Level I and II violations, recruiting 32%, academics 10%, financial aid 8%. Football 9% of those cases (men's basketball 26%). A fifth of all possible violations were self-reported.

**The process.**

| Step | What happens | Real size |
|---|---|---|
| Lead | a self-report, a tip, a rival school, the press, a paper trail | 348 leads in 2025 |
| Investigation | enforcement interviews people and asks for records; refusing is failure to cooperate (Bylaw 19.2; players too in tampering cases since June 2026) | 75 Division I cases opened in 2025, about 6 months each; 63 closed without allegations |
| Allegations | a notice of allegations, then about 5 months to agree on the path | |
| Resolution | negotiated resolution (facts and penalties agreed; no appeal, no precedent), summary disposition, written record or a contested hearing; the selection step ended in October 2026 (Proposal 2026-69) | 2025: 39 negotiated (about 1 month), 1 summary (7), 1 written record (6), 3 hearings (10 months) |
| Decision | level, then classification (aggravated, standard, mitigated) from the factors, then penalties from the guidelines' table | 2024-25: 30 Division I decisions; Level I 6 (2 aggravated, 4 mitigated), Level II 24 (2, 8 and 14) |
| Appeal | to the Infractions Appeals Committee, contested cases only | none decided in 2024-25 |
| Probation | a monitor and yearly reports; a new case inside it is a repeat case | Level I 3.2 years on average, Level II 1.4 |
| Level III | the NCAA staff, with the conference; a letter in weeks | 2,233 Division I cases in 2025 (3,284 in all three divisions), with 95 coaching suspensions, 56 of them head coaches |

**Head coach responsibility** (Bylaw 11.1.1.1): a head coach is presumed responsible for his staff's violations unless he shows he promoted compliance and monitored them. North Dakota's head coach was not penalized in 2026 for that reason.

**Penalties.**

| Penalty | The rule now | Real cases |
|---|---|---|
| Fine | $25,000 to $50,000 plus up to 10% of the sport's budget (2024) | Tennessee 2023: $8 million; Michigan 2025: over $20 million with the conversions |
| Postseason ban | exemplary cooperation removes it in most cases (August 2024); none in 2024-25; since House, converted into a fine of the lost postseason revenue | USC 2010: two years; Ohio State: the 2012 season |
| Scholarships | cut over several years before July 2025; since, a fine of the scholarships' cost | USC 2010: 30; Tennessee 2023: 28 over five years; Michigan 2025: 10% of a year's scholarship cost |
| Recruiting limits | official visits, unofficial visit bans, call and text bans, fewer evaluation days or coaches on the road | Michigan 2025: official visits down 25%, a 14-week ban on recruiting calls; North Dakota 2026: one week of the January window |
| Show-cause | 1 to 10 years or more; since January 2024 a school that hires him takes restrictions of its own | average 6.1 years at Level I, 1.9 at Level II; Pruitt 6, Stalions 8, Harbaugh 10 |
| Suspension | games, and since 2024 the activities between them | Michigan's Moore three games; a ghost transfer half a season |
| Vacated wins | when ineligible men played (every such case in 2024-25) | USC's 2005 Orange Bowl, Ohio State's 2010 season, Tennessee's 11 wins |
| Disassociation | a booster or collective cut off | Florida State 2024: the booster three years, the collective one |
| Probation | 1 to 5 years | Tennessee 5, Michigan 4, Florida State 2, North Dakota 1 |
| Players | sit games and repay; betting on your own team ends a college career | the NCAA's reinstatement guidelines (2023) |

**The House era (from July 1, 2025).**
- Schools pay players directly under a cap. Third-party deals over $600 go through NIL Go, the College Sports Commission's clearinghouse (built: `nil_go_reviews`). A deal not cleared and paid anyway can cost a player his eligibility. Since August 2026, refusing to give the Commission enough information is grounds to refuse the deal (Proposal 2026-63).
- The Commission investigates cap evasion and pay disguised as NIL, and sends warning letters. It has opened investigations into several power programs over alleged cap evasion.
- The agreement that would bind schools to the Commission's rulings needs all 68 power schools to sign. The Big 12 was the first conference to sign in full; as of December 2026 the agreement isn't in force, and the Commission works without it. Postseason bans for the worst NIL breaches were agreed in principle and still wait on NCAA bylaws.

**2026's other changes.**
- Ghost transfers (enrolling without entering the portal) bring an automatic penalty for transfers from February 25, 2026: the head coach sits half a season and the school pays 20% of the sport's budget.
- In January the Board told enforcement to charge impermissible contact with significant penalties and to publish the count of cases.
- A tampering "engagement period" (talks with contactable players in a set window before each portal window) went back to the task force in August.
- The reasonable-person standard for tampering cases (Proposal 2026-39) was tabled in October.
- In October: a neutral administrator for disputes during an investigation (2026-70), and approved negotiated resolutions usable as a guide for later ones (2026-71).
- Betting stays banned for players and staff. A change letting them bet on pro sports passed in October 2025 and was rescinded in November.

**Time limit.** Four years before the notice of inquiry, except a pattern, a willful act, or a violation still going on.

### High school: the state associations

- Each state's association (UIL, CIF, FHSAA, GHSA, NSAA and the rest) writes its own rules: transfers and sit-outs (in `data/real-world/hs_states.csv`), undue influence (recruiting a boy to transfer), residency forms, practice dates and limits, NIL where it's allowed (built), ineligible players.
- A case starts with a complaint: a rival coach, a parent, the old school. The association asks the school, and its director or board rules within weeks. Appeals go to the board, and some families go to court.
- 2025's cases:

| School | What | Penalty |
|---|---|---|
| Millard South (Neb.) | a volunteer assistant's undue influence | the opener forfeited; head coach games and $500; the volunteer a year |
| Turlock (Calif.) | undue influence (CIF Bylaw 510) | five players out for the season; an assistant suspended |
| The First Academy (Fla.) | players who weren't enrolled | every win forfeited; the coach banned a season and docked $5,000 |
| W.W. Samuell (Tex.) | falsified forms | the coach two years and probation; seven 2024 wins forfeited |
| Roosevelt (Wash.) | ineligible players | a postseason ban; games in 2023 and 2024 vacated |

### NFL: the league office

- The commissioner disciplines clubs, coaches, executives, owners and players. League investigators interview people; rulings come in weeks or months; appeals go to the commissioner (players under the CBA's Article 46).
- The rules: anti-tampering (the negotiating window opens two days before free agency), the cap and contract filing, the CBA's practice limits (built), the integrity of the game (video, bounties, the ball, injury reports), gambling, personal conduct.

| Club | What | Penalty |
|---|---|---|
| Patriots 2007 | filming signals | a 2008 first-round pick; $500,000 for Belichick, $250,000 for the club |
| Saints 2012 | bounties | Payton out a season, the coordinator indefinitely; two second-round picks; $500,000 |
| Patriots 2015 | footballs below pressure | Brady four games; a first- and a fourth-round pick; $1 million |
| Dolphins 2022 | tampering with Brady and Payton | a 2023 first and a 2024 third; Ross suspended to October and fined $1.5 million |
| Falcons 2024 | Cousins and two others, before the window | a 2025 fifth; $250,000; the GM $50,000 |
| 49ers 2024 | a payroll accounting error | a 2025 fifth forfeited; a fourth moved back |
| Calvin Ridley 2022 | betting on NFL games | suspended a season |

## The design

### IN1. One rule book for every level and era
- One table of rules. Each rule has its level, its era (the day it starts and ends), what it covers, who it binds (school or club, staff, player, booster, agent, family), its usual level (I, II or III; a state's or a league policy's own scale), and what moves it up or down (money, intent, a pattern, a cover-up).
- It joins the calendar's rule books by era (`calendar/rules.rs`), so the hidden history runs its own era's book. Pay to a recruit is a major case in 1995. An NIL inducement in 2022 is a violation, but its enforcement stops with the February 2024 injunction. Pay outside NIL Go is the Commission's matter from July 2025.
- High school rules come by state: `hs_states.csv` gains undue influence, residency and penalty ranges, with a source on each (IF7).

### IN2. Acts come from people
- An act is a rule broken by a person, stored once: who, which rule, when, the other party, who was there, what it gained (dollars, a recruit, hours), and whether it goes on.
- **You** break a rule only by your own choice. Every pick that breaks one says so first: the rule, what it risks and who would know. The built ones (C15, C18, C19, practice past the limits, the outside-the-rules picks) become acts.
- **Everyone else** acts by makeup, pressure and chance:
  - Makeup: honesty and professionalism hold a man back; greed and ambition push him (`persona/makeup.rs`).
  - Pressure: a hot seat, a recruiting race lost to a school that pays, a contract year, a booster's money waiting.
  - Chance: what the era's money and rules allow (a booster with cash before 2021, a collective near the cap after 2025, a portal window coming).
- Who does what follows the real record: assistants and recruiting staff most (contacts, inducements, tampering), boosters (pay, a job for a parent), players (betting, extra benefits, selling gear, an agent's money), families and handlers (asking for money or a job), head coaches less often but in the biggest cases, NFL front offices (tampering) and coaches (practice, injury reports).
- Level III acts are mostly mistakes. A weak compliance office means more of them.
- The rogue boosters' yearly roll becomes donors' own acts (Capital's donors already carry honesty and meddling). The NIL era gets its own acts (pay outside NIL Go, revenue share disguised as NIL, tampering), so the world doesn't stop cheating in 2021.
- **Built in IF2 (2026-12-09):** `world/infractions/acts.rs`; how it works in `docs/reference/how-it-works/infractions.md`, "The acts (lane IF2)". A man's lean reads his makeup (honesty and professionalism hold, greed and ambition push; mistakes read professionalism alone); pressure is a hot seat, conference rivals who pay and a family's need; the era is cash before NIL, none in 2021-25, half under the cap and NIL Go, legal betting from May 2018, tampering by the portal and the one-time transfer. Donors who pay replace the rogue booster roll at the FBS and FCS (the only act that changes who signs where). Each December: Level III slips by division and office, assistants' and head coaches' own contacts and payments, an FBS signal-stealing scheme that goes on, players' benefits and bets, the NFL's practice, injury report, cap and gambling, high school practice dates. Events: a signee's 2021-25 collective deal (an NIL inducement) and his family's ask, a transfer reached before he entered, a deal NIL Go refused and a payer covers, an agent's money, a free agent's first-day deal, a high school transfer talked into it or at a false address. Nothing acts for you or for your seat's own choices. Every act is hidden until IF3-IF5. A transfer sold through C15 keeps the backchannel's own acts, never a tampering roll here. Pending items 14 and 15 pass by a yearly vote from 2027 (35% and 30%); the engagement period halves a transfer's tampering acts; item 15's effect waits for IF5. Every size proposed, not confirmed. Not run on a world (no world runs without Cain's cost yes); left over in `GAPS.md`.

### IN3. Who knows, and who tells
- Every act has knowers: the man who did it, the other side (the recruit, his family, the booster), anyone there, anyone told later. Each carries it like a secret in the people stores (`persona/memory.rs`, `Secret`, `Unseen`) and passes it on by his makeup (`persona/stores.rs`, `spread`).
- A knower tells when a reason outweighs his ties. Reasons: honesty, a grudge (fired, benched, the recruit who went elsewhere, the booster cut off, a divorce), his own exposure (telling first to save himself), money (a book, a lawsuit), and time and distance (Miami's booster Nevin Shapiro told it all from prison in 2011). Loyalty and his own part in it hold him.
- Where it surfaces, each its own channel:
  - your compliance office (self-reports)
  - a knower who goes to the NCAA, the league or the association
  - a rival school whose player was contacted
  - the press (an investigation, a leaked call)
  - a paper trail: NIL Go flags a deal, a transcript sent to compliance (how North Dakota's came out), a contract filed with the league, eligibility certification, a betting monitor's alert
  - law enforcement (the FBI's basketball case, 2017)
- More knowers and a longer run make it likelier to come out. A ghost transfer from February 2026 is on the portal's record, so it always comes out.
- **Built in IF3 (2026-12-10):** `world/infractions/knowers.rs`; how it works in `docs/reference/how-it-works/infractions.md`, "Who knows, and who tells (lane IF3)". Every act keeps its knowers: the man who did it, the other side and his family, anyone there, and those drawn when it's kept (the head coach or position coach who knew, the rival who heard, three men in the room, a donor's circle, and whoever they told, by the grapevine's own listeners and odds). On the first of each month each keeps it or tells by his part, his stand (inside, outside, gone, sour), how long it ran, an investigation at the place, money for the story and his makeup; the paper trail, the press, the law and a rival find some with no one telling. What comes out is a lead with its day, channel and teller. A press report of a serious break at an FBS program or an NFL club is news. Only the NCAA's booster case reads leads yet: it opens on a lead it takes up, in place of the roll by the money found. A ghost transfer from 25 February 2026 always comes out. Picks taken under the night proxy (proposed, not confirmed):
  - The people stores (`Secret`, `Unseen`, the grapevine) keep only your seat's people, at most 600 rows trimmed each year, so an act's knowers are kept on the act in the one store and read the same makeup, listeners and odds.
  - A lead is not a case: every other lead waits for its body's lane (IF4, IF5, IF7, IF8).
  - Most leads die: a body takes a lead up by where it came from (the school's own report 90%, a record or the law 75%, a man in it telling 60%, a story with no source 30%, a man who heard 25%, a rival's complaint 15%), until IF5's investigation. One on a Level I or II break taken up starts a year of investigation at the place, when everyone there talks more and to the investigators; a Level III slip is handled on paper.
  - A lead to an AI program's compliance office reaches the NCAA as its self-report; one to yours waits for you (IF4, IF6).
  - Your coach is never a knower, and your own acts keep the built pieces' discovery until IF6; their knowers are drawn now.
  - Nothing is taken up under a rule no longer enforced (NIL in recruiting after February 2024) or eight years past an act's last day.
  - Sizes aim at about half of willful Level I and II acts out within four years. Not run on a world (no world runs without Cain's cost yes). On a tiny world's own acts with nobody moving on, 15% came out within four years: its acts have one to three knowers, so IF9's world measure sets the sizes.

### IN4. Your compliance office
- A department beside the other support departments (`support-departments.md`): a director and staff by level and money (proposed, not confirmed: Power 4 6 to 12 people, Group of 5 3 to 6, FCS 1 to 3; at high school the athletic director; in the NFL the club's football administration and cap office).
- It **teaches**: fewer Level III mistakes by your staff.
- It **watches**: it logs calls, visits, deals and hours, and catches an act before it becomes a pattern.
- It **reports**: Level III right away; anything bigger after asking you.
- In a case it carries your cooperation: records kept, people made available. Exemplary cooperation lifts a postseason ban in most cases, and a record of teaching and watching rebuts head coach responsibility.
- You choose how much to back it (money and your staff's time) and whether to listen to it.
- **Built in IF4 (2026-12-10):** `world/infractions/office.rs`; how it works in `docs/reference/how-it-works/infractions.md`, "The compliance office (lane IF4)". Every college and NFL club keeps an office on its support staff: a director and staff by level and athletic budget (Power 4 6 to 12, Group of 5 3 to 6, FCS 1 to 3, Division II 1 to 2, Division III one at half time, an NFL club's football administration 3 to 6), by era, hired and lost each year at the support market on keyed draws, with eight years' record kept for IF5. Your director of compliance in talks and on screens is its director. It teaches (fewer Level III mistakes and payroll errors with a stronger office, in place of IF2's stand-in by level), watches (a fifth eye that finds acts at its own place, half the staff's mistakes a year at a typical office) and reports: a Level III slip right away; anything bigger to the head coach, who reports it by his part and makeup (nine in ten with no part, one in ten when he did it) or sits on it, which hides the act again, lets the director know, and makes his yearly certification its own Level I act (`UnethicalConduct`, `Act::covers`). A reported lead reaches the NCAA as the school's self-report (`Lead::to_body`). Yours waits for you (IF6). Your backing (lean, standard, full) moves your office's size; its screen comes with IS1. Picks taken under the night proxy (proposed, not confirmed): a high school's office is its athletic director, whom the world doesn't keep, so its leads are heard by the same rule with no office to teach or watch; a club's office reports only the payroll errors its review finds; the office's pay is kept on its people and not yet in the athletic budget's books. Every size proposed, not confirmed; not run on a world (no world runs without Cain's cost yes).

### IN5. The case
- One store of cases at every level: the acts in it, its stage and dates, the people, the evidence, the path, the findings and the penalties.
- College follows the real steps and sizes above, by era: major and secondary before August 2013, levels after; negotiated resolutions from 2019; the Commission's own desk for NIL and the cap from July 2025.
- Most leads die, most cases end in a negotiated resolution, and Level III ends in a letter within weeks.
- The factors come from what happened. Aggravating: a pattern, a cover-up, the head coach involved, a repeat case inside probation. Mitigating: a self-report, quick action (the man let go), exemplary cooperation, a working compliance office.
- The four-year limit holds, except for a pattern or a willful act.
- **Built in IF5 (2026-12-10):** `world/infractions/case.rs`; how it works in `docs/reference/how-it-works/infractions.md`, "The college case (lane IF5)". Every college lead that reaches the NCAA or the Commission and is taken up opens a case, or joins the open investigation at its place. A case of Level III slips gets a letter in 8 to 36 days (a fine, a game's suspension 3% of the time). Anything else is investigated 4 to 20 months (about 6 at the middle); each act is proven by its leads' strength, one more knower to interview and, once item 15 passes, the reasonable-person standard for tampering; nothing proven closes it. Then the notice, the path (from 2019 negotiated 92%; a working coach facing Level I contests a third of the time), the level (a willful break moved up by its rule's factors), head coach responsibility, failure to monitor and lack of control, the class from the factors that happened (IN5), and the penalties from the ranges by level and class (IN7). The Commission's desk holds the player out, warns or refers until item 13 binds (a yearly vote from 2027, 20%), then fines and bans. Your program's case runs as the AI's would, without your choices (IF6). The two era fixes below are in. Picks taken under the night proxy (proposed, not confirmed): the guidelines' Figure 19-1 table couldn't be read from the cloud, so the ranges are anchored on real decisions (Michigan 2025, Ohio State 2022, Iowa 2026, the annual reports' show-cause and probation averages); a show-cause in season takes effect at December's sweep, so no AI staff loses a coach mid-season; your own official visits aren't cut until IF6 shows you the limit; the Commission's fine ($50,000 plus the deal) and its ban ($500,000 evaded or a repeat inside two years). Every size proposed, not confirmed; not run on a world (IF9).

- **The NIL years, after IF9 (2026-12-21):** tampering and a staff member's NIL arrangement go off the school's books, through a collective, an agent, a trainer or a former teammate (30% of tampering before NIL, 85% after), so no paper trail or compliance office finds them and, before item 15, a player's, a rival's or a story's word on a go-between the NCAA can't interview proves nothing of the staff's part (`Act::go_between`, `case::hearsay`). On seed 689 Division I football's 2023-25 decisions fell from 47, 36 and 35 to 27, 20 and 20, FBS bans from 5 a season to 0 or 1; how it works in `docs/reference/how-it-works/infractions.md`, "The world measure (lane IF9)". Sizes proposed, not confirmed.

### IN6. Your part
- **Before:** the warning on every pick that breaks a rule.
- **When you learn of a break** (your office, a player, a rumor): self-report, handle it inside (let the man go, suspend him), or sit on it. Sitting on it is a choice the case can find later, and a cover-up is its own Level I (Tressel 2011; Michigan 2025, where the committee found "overwhelming" evidence of one).
- **In the case:** the investigators' interviews are live talks, each person played as himself (live talks v3). Your men answer by their makeup and what they know, and you can ask them to cooperate. Lying about what she can prove is unethical conduct; refusing is failure to cooperate. You pick the path: agree or contest.
- **After:** who serves a suspension, how the fine is paid, how to recruit through the limits.
- **Your job:** the decision reaches your athletic director, president, donors and the press. A Level I or II finding is cause in most head coach contracts. A show-cause shuts college jobs for its years, not high school or NFL ones (Harbaugh went to the Chargers).
- **Built in IF6 (2026-12-11):** `world/infractions/yours.rs`; how it works in `docs/reference/how-it-works/infractions.md`, "Your part (lane IF6)". Every pick that breaks a rule (C15, C18, C19) names the rule, how its body grades it today and who would know. Your director of compliance brings you what the office found (IF4's `Verdict::Yours`) in a meeting played as a live talk: report it, report it and act on the man (let a coach go, sit a player, cut a booster off), handle it inside, or sit on it; handled inside or sat on, your yearly certification is its own Level I, as an AI head coach's is. Your own college acts are on the knowers like anyone's: C15's tampering leak roll and the old one-in-three ghost transfer roll are gone, and from 2025 his school sues when your tampering is out. In the case: your word to the staff (cooperate, get the story straight, or nothing), the investigator's interview with you (the truth, a denial, a refusal), your men's interviews by their part, makeup, tie and your word, lies and refusals as acts of their own, and the path (agree, or contest at a hearing where thin proof can fall). After a Level I or II finding: your boss's trust and the donors by your part, your athletic director's read of cause (a give-back of a tenth of your pay softens it), and the interim you name while you sit. A show-cause on you ends your college job as it does an AI coach's and shuts college jobs while it runs, not high school or NFL ones. The case's visit and call limits hold for you. This replaces "yours waits for you" in the IF3 to IF5 notes above. Picks taken under the night proxy (proposed, not confirmed): you learn of a break through your office (a man inside telling it, a mistake owned up or its own find), not straight from a player or a rumor; not answered in a week, your director takes it to the athletic director, who reports it; a coach let go over it leaves on bad terms; the investigator sits down with you 40% of the way through; a lie is charged only about an act that's proven (Pearl, 2011); at a hearing an act proven less than 0.8 can fall; the athletic director's read is sized on Tressel, Pearl, Sampson and Harbaugh; the give-back is a tenth of your pay (Tennessee cut Pearl's in 2010); a call ban stops calls, not messages; a Commission matter at your program ran without your part until 2026-12-24 (IN9's built note), and a case it refers to the NCAA brings you its notice; your high school and NFL acts (C18, C19) keep their own discovery until IF7 and IF8, and your practice past the rules its weekly roll. Every size proposed, not confirmed; not run on a world (IF9).

- **A case open when you take the job (built 2026-12-23, screen gap 4; proposed, not confirmed):** `world/infractions/arrive.rs`, `heard.rs`; how it works in the reference page, "A case open when you take the job". Claude's picks: the case is yours from the day you start, its meetings two days in, after your boss's own; an assistant hears of it and doesn't answer it; a school tells the man it wants about an open investigation, but a boss with honesty under 7 calls one nobody has written about routine; an opening on the market shows only what is public; nothing before your time costs you trust, and a head coach's suspension is the man's, never his successor's; the postseason goals come off the day it is closed and a clean program takes their place; an opened case, a notice, an NCAA ruling and a closed postseason stop the clock, a fine or a closed case is a letter.

### IN7. Penalties through the world's systems

| Penalty | Lands in |
|---|---|
| Fine | the athletics budget (`world/finance`), and the donors' mood in the drive |
| Postseason ban | bowl and playoff selection; in the eras that allowed it, upperclassmen may transfer without sitting (USC 2010, Penn State 2012) |
| Scholarships or their cost | each era's limits (`scholarship_rules`, `roster_limits`), or a fine from July 2025 |
| Recruiting limits | visits, contact and evaluation days, calls in the portal windows, Ground's weeks |
| Show-cause | coach hiring; a school that hires him takes restrictions |
| Suspension | game day (the interim calls it), and talks and practice in between |
| Vacated wins | the record books (the games stay played; the wins come off) |
| Probation | the program's record; a new case inside it is a repeat case |
| Disassociation | Capital's donors and the NIL collective |
| Player penalties | eligibility and the depth chart |
| High school forfeits, bans, fines | the schedule, standings, playoffs and your seat |
| NFL picks, fines, suspensions | the draft order, club money, the sideline |

### IN8. Ripples
- Recruits and families weigh probation, the head coach's future and what rivals say about it.
- Staff leave before a decision; a show-caused man's college job ends.
- Donors split: some close their wallets, some rally against the NCAA; a booster cut off stops giving.
- Bosses and the press react through people and the case's story (`storylines`, the `ncaa_case` story; since IF5 the notice and the decision are news, `case.rs`, `notice_news`, `decision_news`).
- A coach's name carries his cases (`coach.reputation`), and hiring reads it.

### IN9. The Commission (from July 2025)
- NIL Go clears deals (built). The layer adds what happens to a deal not cleared and paid anyway, the Commission's investigations into cap evasion and disguised pay, its warning letters, and its referrals to NCAA enforcement.
- Its powers stay as they are in December 2026 until its participation agreement takes effect, one of the three changes Cain added to the calendar's fixed list ("Cain's answer").
- **Built: your part (2026-12-24; proposed, not confirmed):** `world/infractions/commission_seat.rs`; how it works in the reference page, "The Commission at your program". The cause: the desk decided proof and ruling in one step and `yours::plays` counted only the NCAA's cases, so there was no step to ask you at. Now it asks, finds and rules, and at your program you answer the first two.
  - What it stands on: the Commission's inquiries go through the school's compliance office; a player who cancels the deal and pays it back keeps his eligibility; a school that reports, cooperates, puts it right and accepts responsibility can expect less; disputes go to the House settlement's neutral arbiters, whose first ruling (Nebraska's deals, May 2026) went the Commission's way.
  - Claude's picks: 14 days to answer a finding, 5 from accepting to the ruling, 45 at the arbiter; about three in four players give the money back when asked; a man you sit has those games counted; each of a self-report, a staff that cooperated and the money back takes a quarter off a fine, and two of them keep a repeat at the lighter ruling; its investigator sits down with you only when a coach was in it, it's about the cap, or you knew; lies and refusals go to the NCAA, since the Commission rules on deals; other schools accepted its finding (until the same day's next build, below).
- **Built: what brings a case about (2026-12-24; proposed, not confirmed):** `world/infractions/refused.rs`; how it works in the reference page, "A deal NIL Go refused". The cause: a refused deal had nobody who still wanted it paid. The part NIL Go refused simply vanished (a Power 4 school has no room under the cap to take it over), only two of the four places that refuse a deal passed it on, only to a donor already paying recruits and never at your program, nothing in the world ever made an act of cap evasion, and nobody appealed. Now the people around the deal decide: the staff, a donor, the player.
  - What is really known (December 2026; `data/real-world/infractions.json`, `commission`): all 68 power schools are at or within 5% of the cap and none has been penalized for going over it. Five to ten Power 4 programs are under long investigations over pay dressed as third parties' deals, none finished. More than twenty schools got letters over unreported deals, most with no discipline. Of the first 1,153 refused deals 21 went to the arbiter (18 of them one Nebraska case), and of two published rulings one went the athletes' way. No simple overspend is known, so none is modelled.
  - Claude's picks: going around the cap is the head coach's decision, one temperament for him at a school and not a new roll each year; the staff does it for its biggest refused deals, about three men a year; a donor who pays a refused deal is his own temperament and stops at what he can pay in a year; a player asks the arbiter by the money, his greed and his ambition; an appeal has the Commission reading the school's other deals; a look at the cap runs 8 to 16 months; a school takes a finding to the arbiter only when it costs more than a warning, by how thin the proof is.
  - Measured on one full-size world (seed 661, July 2025 to October 2027, games on the stand-in): 227 deals refused in 2026 and 209 in 2027. In 2026 donors paid 27 of them at 10 schools ($1.9M), and in 2027 21 at 11 ($1.7M). 9 of 436 went to the arbiter (2.1%, real 1.8%) and 4 were won. The Commission opened 13 cases over deals in 2026 and 14 in 2027, 18 of them warned and 2 closed with nothing proven so far.
  - Going around the cap: at the first size (0.12) no school did it in 2026, because only about one power school in three has a deal of $25,000 or more refused in a year. At 0.3 (`HIDES`) 7 power schools did it in July 2027 for 25 men ($14.0M), and one cap case was open by late October. The real count is 5 to 10 schools under a long look over 16 months. One world and one July at the new size, so the count of cap cases a year isn't known yet.
  - The same read found a second cause: `ncaa::share_room` set next year's higher cap against this year's share, so every power school seemed to have $0.86M of room each winter. A power school shares to the cap, so it has none.
  - At your program: your director of compliance brings you the deals NIL Go refused on July 1 (leave it, go to the arbiter, or have the school's marketing partner pay the rest, your own act of cap evasion with the warning on the pick). A donor of yours can pay behind your back, and a player of yours can appeal on his own.

### IN10. High school
- State associations by state: complaints from rivals and parents, rulings within weeks, penalties by state (forfeits, coach suspensions, fines, postseason bans, a boy ruled ineligible).
- C18 and the high school practice cases move onto it.
- The AI's high schools play by the same rules, so a powerhouse that pulls transfers through undue influence faces its association (replaces world topic 2; Cain agreed 2026-12-09).
- **Built in IF7 (2026-12-22; every size proposed, not confirmed):** `world/infractions/association.rs` and `school_seat.rs`; how it works in `docs/reference/how-it-works/infractions.md`, "The state associations (lane IF7)". Picks taken in the build, his to change:
  - Each state's penalties come from its handbook or a real ruling (`hs_states.csv`, 49 of 51 with a source; DC and Vermont use the usual range).
  - A new rule in the book, a false report to the association (`HsFalseReport`), stands for a school's cover-up or a false answer.
  - The boy is ruled out at the new school only, so he can go back and play at his old one.
  - Forfeited games flip in this season's standings; last season's wins come off its record, and the coach's review still reads the season as it was played.
  - A school's flat chance of a forfeit for an ineligible boy (calendar A39) became a boy found, a letter and the games he played.
  - Your athletic director finds breaks and your principal brings them to you; the association asks for one written answer rather than sworn interviews.
  - An appeal can cut only what is still ahead. Courts stay out (`GAPS.md`).
  - Your own assistants sit by name (2026-12-22, a follow-up): a few games cost his side its in-game adjustments, a year takes his room's teaching too. Sizes proposed, not confirmed.

### IN11. The NFL
- The league office by policy: tampering (C19 moves onto it), the cap and contracts, practice (built), the integrity of the game, injury reports, gambling and conduct.
- Investigations, the commissioner's ruling and appeals to him; penalties in picks, fines and suspensions at their real sizes.

### IN12. The AI on the same rules
- Every program's, club's and high school's people act, know and tell by the same rules, and their cases run the same process. You hear rivals' cases first as rumors (Ground's rule), then as news.

### IN13. History
- The hidden years run each era's rule book and process, so a world has its own past: a program on probation in 2026, a coach whose show-cause is still running. Real cases are never copied.
- The world's found cases by year and level sit at the real counts from the NCAA's database (LSDBi), and repeat cases are as rare as real.

### IN14. Screens
- **IS1, Compliance:** your office's director and staff, what they watch, the calendar's dead and quiet periods, Level III reports, the risks you carry, and your era's rules in plain words.
  - **Built in IS1 (2026-12-22), the college seat:** `crates/afm-game/src/lane_compliance.rs`, `app/ui/screens/compliance.js`; how it works in `docs/reference/how-it-works/infractions.md`, "The Compliance screen (lane IS1)". The backing choice (IN4) is on it and its money is on the college's books. Claude's picks, proposed, not confirmed: three tabs (The office, Your risks, The rules); the office's strength in five words and never a rating; the share of breaks it finds in words; an assistant coach sees everything but can't set the backing; every self-report in the list, not only Level III; the calendar a year ahead. Not on it yet: a high school's association and the NFL's league office (they follow IF7 and IF8), and your staff's own time spent on compliance (IN4), which no system reads.
- **IS2, the case:** its timeline, the allegations, the people, your choices, the penalties and where each one lands.
  - **Built in IS2 (2026-12-23), college and high school seats:** `crates/afm-game/src/lane_compliance/case_page.rs`, the screen `compliance_case` in `app/ui/screens/compliance.js`; how it works in `docs/reference/how-it-works/infractions.md`, "The case page (lane IS2)". Claude's picks under the proxy, proposed, not confirmed: a page reached from Compliance, the School office and the search rather than a sidebar line; one list of your cases with open ones first; before the notice of allegations the school sees only the kinds of breaks the notice of inquiry names, from it the whole record (who told, each man's answer), as in the NCAA's secure file; how firm each allegation is in words (stands, firm, fair, thin) from the hearing's own reading, shown only before the decision; the timeline keeps the first and last break, not every payment; a high school's case on the same page, since your school's case is "the case" too. The NFL's league office comes with IF8.
- **High school and NFL seats on IS1 and IS2 (2026-12-25):** the Compliance line, the page and the case page at both, and your own suspension on top at every seat; how it works in `docs/reference/how-it-works/infractions.md`, "Compliance at a high school and an NFL club, and your own suspension". Claude's picks under the proxy, proposed, not confirmed: it opens on Where you stand; a club's office shows but its size isn't the coach's to set; the state's own penalties are listed in words with their ranges; a served suspension stays a year as one line; Game day names the man who has the game.
- **IS3, the world's cases** in the Data section: every case by year, level, school and penalty, the NFL's rulings and the states' rulings.
  - **Built in IS3 (2026-12-23), every seat:** `crates/afm-game/src/lane_compliance/world_cases.rs`, the screen `infractions` in `app/ui/screens/compliance.js`; how it works in `docs/reference/how-it-works/infractions.md`, "The world's cases (lane IS3)". Claude's picks under the proxy, proposed, not confirmed: it opens on your own level and division (at a high school your state); a college case shows from its notice of allegations, a state's or the league's once ruled, as in real life; the Commission's warning letter stays the school's own, like a Level III letter; a penalty still running reads bright and one that is over dim; how a case came out shows once it is ruled, never who told by name; the newest 400 rows, with the year and the state for the rest. With it, a compliance meeting links to its case.
- Letters (`mail/compliance.rs`), news and talks carry the rest.

## What it replaces (IF1)

Each built piece moves onto the one store first, with a test that the world plays the same on every seed. Then its own lane replaces the flat roll.

| Built piece | Becomes |
|---|---|
| Rogue boosters (`world/ncaa.rs`) | donors' acts (IF2), knowers (IF3, built: the case opens on a lead), the case and each era's penalties (IF5) |
| Practice cases (`training/offseason.rs`) | your acts, found by knowers and your office |
| C15's leak and ghost transfer | tampering acts; a ghost transfer always found from February 2026 (built in IF3) |
| C18's ruling | the association's case (IF7) |
| C19's leak | the league's case (IF8) |
| The compliance director | the head of the office (IF4) |
| Show-cause orders | case penalties, with the 2024 rule for a school that hires him |
| Letters and the story | the case's letters and story |

- **Built in IF1 (2026-12-09):** the one store, `World::infractions` (`world/infractions.rs`: acts, cases and penalties at every level, with where each penalty lands), and every piece in the table above except the compliance director (IF4) and the letters and story (they read the store or the systems as before) moved onto it: the rogue boosters' payments are acts and the NCAA finds them there; C15's tampering and ghost transfers, C18's steered transfers and C19's tampering are acts, with their cases when they come out; your practice cases are kept there; a file from before loads into it. No roll, key or size changed: the same drives on main and the branch printed the same lines (`tests/infractions_store.rs`). How it works: `docs/reference/how-it-works/infractions.md`, "The one store".

- **C15's paid exits (2026-12-09, Cain's yes to recording them):** only the premium a collective puts on his NIL deal before the portal breaks a rule, NIL used to land a transfer until 1 July 2025 and a deal NIL Go never cleared after (`backchannel::exit_rule`); yours and the AI's sales are acts at the buyer, hidden until IF3's knowers. The buyout (the school he goes to pays it under its cap), the first call once he is in the portal and the release before October 2018 break none. No result changed. How it works: the same page.

Two era fixes come with IF5: a case decided after July 2025 turns a scholarship cut into a fine of the scholarships' cost, and a postseason ban follows each era's rule. Both built in IF5 (`case.rs`, `penalties`); the old booster roll (`ncaa_case`) is gone.

## The measure (IF0)

- `infractions_check` on a small world: acts by kind, level and era; the share found and how; leads, cases, paths and time; decisions by level and class; penalties and their sizes; show-causes; repeat cases; coaches let go for cause; yours and the AI's apart.
- Real targets in `data/real-world/infractions.json`, each with its source: the 2025 enforcement figures and the 2024-25 annual report above, plus football's major, Level I and Level II cases by year from the NCAA's database (LSDBi), pulled in IF0.
- **Built in IF0 (2026-12-09):** the book (`calendar/infractions.rs`: 31 rules, 18 NCAA, 2 Commission, 4 association, 7 NFL; `grade` by era; `process` by date; `era_days`; the pending changes 13-15 named on the rules they'd change), the targets and `infractions_check` (`book`, `eras`, `real`, `world`). The targets came from the NCAA's own annual reports for 2023-24 and 2024-25 and the August 2026 Level III standard penalties. LSDBi itself (web.ncaa.org, web3.ncaa.org) is blocked from the cloud, so football's cases by year are not in the file; in their place, football's share of the two years' decisions (about 6 to 7 a year in all divisions, computed) and a decade's FBS count read through a search summary (53 of 120 FBS schools with a major case in 2001-2010, every sport). The days the process changed are real to the month; a day the sources don't give is proposed, not confirmed. Not run on a world in this lane (no world runs without Cain's cost yes).
- Acts never found can't be counted in real life. Proposed, not confirmed: about half of Level I and II acts come out within the four years, and most Level III mistakes are caught by an office. The act rates are then set so the found counts land on the real ones.

## Lanes (proposed, not confirmed; each in its own thread)

| Lane | What | Results change |
|---|---|---|
| IF0 | the rule book table, the real targets and the measure | no |
| IF1 | one store; the built pieces moved onto it | no (a same-results test) |
| IF2 | acts from people | yes |
| IF3 | knowers and leaks | yes |
| IF4 | the compliance office | yes |
| IF5 | the case and penalties at college, with the Commission's desk | yes |
| IF6 | your part: warnings, interviews as live talks, choices, your job | yes, your seat |
| IF7 | high school associations | built 2026-12-22 |
| IF8 | the NFL league office | built 2026-12-22 |
| IF9 | history and the world measure | built 2026-12-21 (the measure and the sizes; the history by era is the world's own) |
| IS1 | the Compliance screen (college seat) | yes, 2026-12-22 |
| IS2 | the case page (college and high school seats) | no, 2026-12-23 |
| IS3 | the world's cases | no, 2026-12-23 |

- Order: IF0 and IF1 first; IF2 and IF3 together; IF4; IF5; then IF6, IF7 and IF8 side by side; IF9 last. Each screen comes after the lane it shows.
- Saves: a save keeps the cases its history recorded. New acts start the day the lanes land.

## Sizes to set (all proposed, not confirmed)

| Size | Set by |
|---|---|
| Act rates by makeup, pressure and chance | the found counts against real (IF0, IF9) |
| A knower's chance to tell, by reason | the share found and how it surfaces (self-reports a fifth) |
| Office sizes and catch rates | real staff counts by level; Level III counts |
| The share never found | about half of Level I and II (above) |
| Penalty sizes | inside the real ranges above, by level and class |
| Time for each step | the real averages above |

**Postseason bans and NIL cases (2026-12-20, from the program bar measure; proposed, not confirmed).** In a small world (seed 677) the FBS postseason emptied from 2023: postseason bans covered about 20 FBS programs a season to 2022, then 143 in 2023, 233 in 2024 and 226 in 2025, against about one a season in real life, and a banned program plays no title game, bowl or playoff. Two causes, both fixed where they start: every collective's NIL deal tied to a signing in 2021-24 was a break that one lead pulled into a single case with all of the collective's other deals, graded Level I-Aggravated by its money and pattern; and every Level I case got a ban. Now an NIL inducement stays Level II unless the head coach's part was covered up, as both real decisions were (Miami 2023, Florida State 2024), and the NCAA takes one up only where a staff member set it up (or a booster's money waited on a named recruit, asked for by the head coach); a ban comes only with a lack of institutional control or a cover-up (USC 2010, Ohio State 2011, Ole Miss 2017), never for an aggravated case alone (Tennessee 2023, Michigan 2025). Measured on the same world (seed 677, scale 0.02, 14 years on the stand-in, before and after): FBS programs out of the postseason went from 19, 27, 108, 127 and 126 in 2019 and 2021-2025 to 4, 10, 28, 47 and 51, and from 15 to 20 a season in 2014-2018 to 6 to 10. That is still far above real (about one a season), because the world finds far more football cases than real life: 64 FBS and FCS Level I and II decisions in 2019 and 169 in 2023, against six or seven a year in all divisions, with 18% of investigations closed without allegations against the real 84% (63 of 75 Division I cases in 2025). Sizing the acts, the leads and the proof against those counts is IF9's measure.

**Built in IF9 (2026-12-21, thread "Bring NCAA infraction cases to real"; proposed, not confirmed).** The world measure (`infractions_check world`, Division I football year by year, the rows as CSV, `.github/workflows/infractions-check.yml` for a full-size world) and five root causes fixed where they start: an act pulled in on the thread needs proof of its own (only the interviews) and what a cover-up hid comes out with it; a player's own benefit, bet or agent's money no staff member knew of goes to reinstatement, never an investigation, and an inadvertent slip is Level III unless money or a pattern holds it (Bylaw 19.1.3); an investigation asks about the men in it, not everyone at the place; a body takes up about one outside lead in five (the NCAA's 2025 count) and a head coach reports a break that landed him a man at a fifth of the odds; the NIL recruiting cases stop at the February 2024 injunction, open ones too; a collective's deals come in on the thread only with the staffer who set them up, and tampering on hearsay counts half before item 15. On seed 689 (scale 0.02, 14 years): FBS and FCS Level I and II decisions 103 a year to 22; Division I football in 2014-2021 about 26 investigations and 9.5 decisions a year with 0 to 2 FBS programs banned a season (real about 7 to 13, 6 to 7 in all divisions, about 1). On the full-size world (seed 691, scale 1.0, 16 years, on GitHub, with the tampering interviews' half): Division I football in 2014-2021 about 36 investigations and 16 Level I and II decisions a year, 0 to 1 FBS program banned a season; in 2023-2025 80 to 127 investigations, 40 to 46 decisions and 3 to 10 programs banned (10 in 2025). The full-size world finds about twice the small one's cases before NIL, since its rosters are full: it is the one to read. What is left: before NIL about two and a half times real decisions, the NIL and portal years six to seven times, mostly tampering and staff-arranged NIL deals, and too few investigations close without allegations (54% against 84%). Details in `docs/reference/how-it-works/infractions.md`, "The world measure (lane IF9)".

**Built in IF8 (2026-12-22, thread "Add NFL league office discipline"; proposed, not confirmed).** The league office's desk, rulings by policy, the commissioner's appeal and your part at a club (`world/infractions/league.rs`, `club_seat.rs`). Its picks:

- One tenth rule in the league's book: a false answer to its investigators (`NflFalseAnswer`), what a lie was in New Orleans in 2012.
- A club has no meeting where its office brings you a break: a club reports what its cap office finds, as the 49ers did.
- C19's one-in-ten leak, its June 1 ruling and the NFL practice week's 30% roll are gone: both are acts on the knowers.
- Gambling has one source, the store's bets; the daily trouble roll skips it, so the other kinds keep their real share.
- Personal conduct stays ruled in `people.rs` and is kept in the store as well.
- Game day past the rules and talks with a man under contract have actors now (the real cases, 2007-2024, weigh each kind).
- A forfeited pick belongs to nobody, so no trade, offer sheet or supplemental bid can spend it. Before, one could still be traded.
- Not carried: an owner's or a general manager's suspension, and an AI club's lost OTA days (they are ruled and told, and change nothing on the field).

**A stand-in's games are his (2026-12-23, thread "Credit stand-in coaches with their games"; proposed, not confirmed).** Until now nothing recorded who led a game: a season's whole record went at its end to whoever sat in the head coach's chair, so a suspended coach got his stand-in's wins and losses, and his boss judged him on them. Each game is now credited once, to the man who led it (`world/led.rs`), at the NFL, in college and at high schools, your own suspensions included.

- **The NFL** credits the man who coached: the Saints' 2012 season is [Aaron Kromer's 2-4](https://en.wikipedia.org/wiki/Aaron_Kromer) and Joe Vitt's 5-5, none of it the suspended Sean Payton's.
- **The NCAA's** statistics policies always credit the interim when its own committee suspends the head coach, which is every suspension in the game; a suspension by the school or its conference is the school's choice ([Michigan in 2023](https://www.cbssports.com/college-football/news/jim-harbaughs-win-loss-record-being-credited-with-michigan-results-during-three-game-big-ten-suspension) gave three games to its acting coaches and three to Harbaugh).
- **A coach out sick keeps his games**: [Chuck Pagano's 2012 Colts](https://en.wikipedia.org/wiki/Chuck_Pagano), 9-3 under Bruce Arians, and [Jerry Kill's 2013 Minnesota](https://en.wikipedia.org/wiki/Jerry_Kill). The game did this already.
- **High schools**: no source found, so the same rule.
- **What the boss does with it** (Claude's pick): the games a man didn't lead count as what his roster should have done in them, so they neither help nor hurt him. The team's own record, its bar and the goals your boss sets stay the team's.

How it works: `docs/reference/how-it-works/staff-and-coaches.md`, "Who led the games".

Measured on one small world (seed 739, 14 years): tampering, practice and betting come out near the real count a year; cap cases came at twice it, so the errors were halved (`NFL_CAP`); the injury report runs a little over and game day under, both inside luck at that size. The table is in `docs/reference/how-it-works/infractions.md`, "The league office".

**Suspensions served in games (2026-12-24, thread "Serve coach suspensions on the right games"; proposed, not confirmed).** `world/infractions/suspension.rs`; how it works in `docs/reference/how-it-works/infractions.md`, "Head coach suspensions, game by game". A college suspension was a date, weeks from 1 September, so a late August opener was missed and an open week counted; it is now a count of games. What Claude picked:

- **It waits for him.** A man out of college head coaching owes it for as long as his show-cause order runs, else the probation. Pruitt's and Harbaugh's orders say the first season a school hires him.
- **A school's own**: three in ten when the notice charges the head coach still there, two thirds of the games expected. Real cases: Michigan three games of Harbaugh's in 2023, credited to the men who coached them ([SI](https://www.si.com/college/2023/11/13/michigan-histrionics-jim-harbaugh-suspension-embarrassing-new-heights)).
- **A conference's**: only in-person scouting caught during the season, three games, 23 days after the case opens. One real case, so the size is that case.
- **The Commission's refusal**: the school sits him until he answers, once item 13 passes. No real case yet: the agreement isn't in force.
- **A high school without a coordinator**: the assistant who led takes the empty chair, or at your school keeps the games on his own record. No source.
- Not carried: a school that suspends its head coach over his own conduct ([Kyle Flood](https://www.nfl.com/news/rutgers-suspends-head-coach-kyle-flood-for-three-games-0ap3000000531926), 2015; [Urban Meyer](https://www.cbsnews.com/video/ohio-state-suspends-urban-meyer-three-games-for-mishandling-abuse-allegations/), 2018), and a college assistant's suspension.

## Left out, in `GAPS.md`

- **Courts that stop a case.** The February 2024 injunction is in the era's rule book as history, but new suits, state attorneys general and families going to court against an association's ruling aren't modelled.
- **Criminal cases.** Law enforcement is a channel that finds an act, but charges, trials and sentences (the FBI's 2017 basketball case) aren't modelled.

## The question asked

**Which pending real changes can happen in a career after 2026?** Calendar topic 11 keeps off-field rules fixed unless Cain adds a change to the list. Three are pending in real life as of December 2026:

| Change | Where it stands | What it would change | Pick |
|---|---|---|---|
| The Commission's agreement takes effect | needs all 68 power schools to sign; the Big 12 was the first to sign in full | its rulings bind schools; postseason bans for the worst NIL breaches | yes, a small yearly chance |
| An engagement period before each portal window | sent back to the task force, August 2026 | talks with contactable players become legal in a set window; earlier contact stays a case | yes |
| The reasonable-person standard for tampering | tabled, October 2026 | enforcement can charge tampering on circumstantial evidence, so more cases are found | yes |

Each comes through its real process (signatures, a Board or Cabinet vote), with the yearly chance set when its lane is built.

## Cain's answer

2026-12-09, 12:43 UTC: "agree", to the reply that asked this question with the pick "yes to all three" and told him the layer replaces world topics 2 and 8.

- **Yes to all three pending changes.** They join calendar topic 11's fixed list as items 13, 14 and 15 (`docs/design/calendar.md`). Each yearly chance is proposed, not confirmed, and set when its lane is built (IF5 for the Commission's agreement, IF2 and IF5 for the engagement period and the tampering standard).
- **World topics 2 and 8 are replaced.** High school powerhouses face their state association's cases (IF7), and tampering is a case at every level (IF2, IF5, IF8). `docs/design/world.md` marks both.
- **Still proposed, not confirmed:** every size in this doc, the lane cut and the order.

## Sources

- NCAA, "Inside the Infractions Process", calendar year 2025 (January 2026), and the Divisions I, II and III 2024-25 Infractions Annual Report.
- NCAA Division I Board of Directors reports (January, June and August 2026) and the Division I Cabinet report (October 2026).
- North Dakota decision, June 2026: [NCAA](https://ncaaorg.s3.amazonaws.com/infractions/decisions/Jun2026INF_FinalNRNorthDakota.pdf), [Fox Sports](https://www.foxsports.com/articles/cfb/ncaa-hands-north-dakota-1year-probation-for-tampering-violations-by-assistant-coach-travis-stepps).
- Michigan, August 2025: [Michigan Athletics](https://mgoblue.com/news/2025/8/15/football-ncaa-makes-ruling-on-michigan-scouting-and-recruiting-case), [CBS Sports](https://www.cbssports.com/college-football/news/michigan-sign-stealing-penalties-jim-harbaugh-10-year-show-cause-hefty-fines-among-ncaa-punishments).
- Tennessee, July 2023: [Sports Illustrated](https://www.si.com/college/2023/07/14/tennessee-football-fined-8-million-jeremy-pruitt-200-violations).
- Florida State, January 2024: [CBS Sports](https://www.cbssports.com/college-football/news/ncaa-imposes-significant-sanctions-on-florida-state-for-nil-related-recruiting-violations).
- 2024 penalty changes: [January](https://www.ncaa.org/news/2024/1/10/media-center-division-i-council-approves-changes-to-infractions-penalties), [June](https://www.ncaa.org/news/2024/6/26/media-center-division-i-council-adopts-changes-to-infractions-penalties.aspx).
- Ghost transfers, 2026: [NCAA](https://www.ncaa.org/news/media-center-di-cabinet-adopts-new-rules-to-address-ghost-transfers-for-all-sports/), [Fox Sports](https://www.foxsports.com/articles/cfb/ncaa-approves-suspensions-for-coaches-and-fines-for-schools-that-take-ghost-transfers).
- The College Sports Commission: [On3, the Big 12 signs](https://www.on3.com/news/big-12-becomes-first-power-four-conference-to-sign-csc-participation-agreement/), [CBS Sports, cap evasion investigations](https://www.cbssports.com/college-football/news/multiple-power-four-programs-face-college-sports-commission-investigations-over-alleged-nil-cap-evasion/), [Front Office Sports](https://frontofficesports.com/article/college-sports-commission-enforce-nil-rules-without-legal-backing/).
- Betting on pro sports: [Front Office Sports, approved](https://frontofficesports.com/ncaa-approves-plan-to-let-d-i-college-athletes-bet-on-pro-sports/), [SwimSwam, rescinded](https://swimswam.com/?p=971654).
- High school, 2025: [Millard South](https://www.on3.com/high-school/news/nsaa-penalized-millard-south-neb-due-to-act-of-undue-influence), [Turlock](https://www.aol.com/news/players-ineligible-coach-suspended-latest-152717459.html), [The First Academy](https://www.on3.com/high-school/news/florida-high-school-football-coach-suspended-for-2025-season), [W.W. Samuell](https://www.on3.com/high-school/news/texas-high-school-football-coach-receives-two-year-suspension-for-falsifying-players-residency-documents), [Roosevelt](https://www.on3.com/high-school/news/washington-high-school-football-team-punished-for-recruiting-violations).
- NFL: [Falcons 2024](https://www.nfl.com/news/nfl-docks-falcons-2025-fifth-round-pick-fines-club-250k-for-violating-anti-tampering-policy), [Dolphins 2022](https://www.cbssports.com/nfl/news/2024-nfl-draft-dolphins-still-being-punished-for-tom-brady-tampering-and-it-will-cost-them-a-pick-this-year); the Patriots (2007, 2015), Saints (2012), 49ers (2024) and Ridley (2022) rulings from the league's announcements.
