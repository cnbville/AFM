# Infractions: how it works today

Checked against main at d8be953 on 2026-12-09, with lane IF0 (the rule book, the real targets and the measure) before it merged. Lane IF1 (one store) checked over main ab2c1eb on 2026-12-09, before it merged. C15's paid exits in the store checked over main df71c5a on 2026-12-09, before it merged.

Paths are relative to `crates/afm-engine/src/` unless they start with `crates/`, `data/` or `docs/`.

The design is `docs/design/infractions.md` (lanes IF0-IF9). Lanes IF0 and IF1 are built. IF0's rule book states every rule by level and era. IF1's one store keeps every rule broken (an act) and every time one came out (a case) at every level, and the built pieces write and read it; they still roll their own flat odds and penalties, so no game, case or penalty changed, until IF2-IF9 replace each roll.

## Quick answers

- Where are the rules? One table, `RULES`, in `calendar/infractions.rs`: 31 rules, 18 the NCAA's, 2 the College Sports Commission's, 4 a state association's and 7 the NFL league office's.
- What does a rule say? Its body, plain name, bylaw or policy, what it covers, who it binds, its usual weight (minor, middle, serious), what moves a case up, the day it starts, the day it ends, the day enforcement stopped if it did, the pending changes that would change it, what a finding usually costs from the real record, and its source (`Rule`).
- Does a rule hold on a day? `Rule::in_force(d)`: from its first day to the day before `until`. `Rule::enforced(d)` also needs the day before `unenforced_from` (`calendar/infractions.rs`).
- What level is a break? `grade`: at the NCAA before 1 August 2013 a serious or middle weight is major and a minor one secondary; from that day serious is Level I, middle Level II, minor Level III. The Commission, a state association and the league each rule on their own scale (`Grade::Commission`, `State`, `Policy`).
- Is paying a recruit in 1995 a case? Yes, a major one (`RuleId::RecruitInducement`, in force always).
- Is an NIL inducement in 2022 a case? Yes, Level II, from 1 July 2021. In force but not enforced from 23 February 2024 (the injunction); gone from 1 July 2025, when the Commission's rules take over (`RuleId::NilInducement`).
- When does the ghost transfer penalty start? 25 February 2026 (`RuleId::GhostTransfer`).
- How does a case run at the NCAA on a day? `process(d)` gives a `Process`: levels and classes from August 2013, negotiated resolutions from 2019, the selection step until October 2026, a show-cause that follows the man (January 2024), suspensions that cover the days between games (June 2024), cooperation that lifts a postseason ban (August 2024), scholarships and bans turned into fines and the Commission's desk (1 July 2025), resolutions that guide later ones and a neutral administrator (October 2026), and the four-year limit.
- Which days change the book? `era_days()`: every rule's start, end and unenforced day and every process change, in order.
- What are the pending changes? `Pending`: items 13 to 15 of calendar topic 11's fixed list (the Commission's agreement, an engagement period, the reasonable-person standard). Each is named on the rules it would change; nothing sets their chance yet (IF2 and IF5).
- Does anything read the book? Only the store's rule ids (`RuleId`) and bodies (`Body`). No roll reads a rule's grade or era yet. `infractions_check` prints it.
- Where is a broken rule kept? In the one store, `World::infractions` (`world/infractions.rs`, `Infractions`): `acts` and `cases`, never removed, so a number is a place in its list.
- What does the world find today? What the built pieces keep in the store: rogue boosters' payments and their NCAA cases at FBS before NIL (`world/ncaa.rs`, `keep_payment`, `enforcement`, `ncaa_case`), C15's tampering and ghost transfers and what came of them, the paid exits that break a rule (a collective's premium before the portal, yours and the AI's), C18's steered transfers and the association's rulings, C19's tampering and the league's June rulings (`world/folk/backchannel.rs`), and your practice cases (`training/seat.rs`, `practice_case`, through `keep_practice`). Show-cause orders also stay on the coach (`Coach.show_cause`), C15's sales, C18's steered list and C19's first words on the backchannel. `infractions_check world` reads them.

## The rule book

- Bodies: `Body::Ncaa`, `Commission` (from 1 July 2025), `Association` (each state writes its own; lane IF7 adds them by state to `hs_states.csv`), `League`.
- Weight is the break's usual size before its facts. Factors that move a case up: money, intent, a pattern, a cover-up, the head coach involved, a repeat case, several people (`Factor`).
- Who a rule binds is a bit set: school, head coach, staff, player, recruit, family, booster, collective, agent, club, owner, executive (`binds`).
- A rule that has always held starts on `ALWAYS` (1 January 1900), before any world's history.
- The NCAA's rules: paying a recruit, extra benefits, NIL as an inducement (2021-2025), an agent's money, contact outside the calendar, tampering, a ghost transfer (2026), too many coaches, practice past the hours (from August 1991), scouting an opponent in person (from August 1994), playing an ineligible man, academic fraud, betting, lying to investigators, refusing to cooperate, head coach responsibility (from August 2013), failure to monitor, lack of institutional control.
- The Commission's: a deal NIL Go didn't clear, evading the cap (both from 1 July 2025).
- A state association's: undue influence, false residency, playing an ineligible boy, practice outside the state's dates.
- The NFL's: tampering, the cap and contract filing (from March 1994), practice past the CBA's limits (from 4 August 2011), the integrity of the game, the injury report, gambling, personal conduct (from 10 April 2007).
- What it does not hold: penalty sizes by level and class (IF5), each state's own rules (IF7), how often anyone breaks a rule (IF2) or tells (IF3).

## The one store (lane IF1)

- An act (`Act`): the rule (`RuleId`), the world's year and the day, the place (`Org`: a program, a high school, a club), who broke it (`Party`: you, a coach, a player, a booster, a contact from your network, a club's GM, a program's collective), the other side, who was there (the head coach and a staff man; anyone else), the dollars, what broke the rules in words, how it came out (`Channel`) and its case. `act` keeps one.
- A case (`Case`): who judges it (`Forum`: a rule book body or a court), the place, the year, the day opened and the day decided, whether it was ruled, its acts, how it came out, the words of how and of the ruling, the penalties and whether it is yours. `open` keeps one and marks its acts as out and in it.
- A penalty (`Penalty`) names where it lands: scholarships (`ProgramEra::cut`, read by `ncaa::roster_limits`), the postseason (`ProgramEra::ban_until`), a show-cause (`Coach::show_cause`), a half-season suspension (the program's sideline goes to the interim on 1 September; `suspensions`), a fine, a pick, practices (`SeatTraining::lost`), a sit-out, a sanction, standing (reputation), a settlement, disassociation. The case records the penalty; the system that carries it still holds what it reads.
- What each piece keeps:
  - A rogue booster's payment to a kid who signed: an act (`RuleId::RecruitInducement`, by `Party::Booster`), hidden. Each offseason the NCAA finds the program's payments inside the four-year limit and not yet in a case (`ncaa`, `findable`) with the same chance as before; the case holds them, with scholarships, a postseason ban when the money calls for one, the show-cause and disassociation.
  - C15, going around a school to its star: a tampering act; a leak comes out in the press, and from 2025 a court case with the settlement. A ghost transfer: its own act; found out, an open NCAA case that cost you a point of standing before 25 February 2026, a ruled one with the half-season suspension and the fine after.
  - C15's paid exits (`folk/backchannel.rs`, `exit_rule`, `keep_exit`): only the premium, a collective's money on his NIL deal before he is in the portal so his school steers him to the buyer, breaks a rule: NIL used to land a transfer (`RuleId::NilInducement`) until 1 July 2025, then a deal NIL Go never cleared (`RuleId::UnclearedDeal`), whichever the book holds on the day. The act is at the buyer, by you or the buying head coach (its collective while the job is open), with the player, the money, the collective and whoever sold him (the athletic director or head coach who called), kept hidden: nothing finds it until the knowers (IF3). Your deals and the AI's sales (`ai_head_starts`) are kept the same way. The other three break no rule: from 2025 the school he goes to pays his revenue-share buyout under its cap, as the House settlement's rules have it; from October 2018 anyone may call once he is in the portal, so a first call is a friend's tip; before that his school's permission to contact could name one school. The deal's pick says when it breaks the rule (`c15_open`).
  - C18, a transfer steered to your high school: an undue influence act with the trainer there; a ruling is the association's case with his sit-out, the sanction and your standing.
  - C19, talking terms before the window: a tampering act with the agent there; a leak is an open league case, ruled on 1 June of that year with the fifth-round pick, the club's $250,000 and the GM's $50,000 (`league_rulings`).
  - Your practice week found out: the breaches as one act under the level's practice rule and the case with how it came out, the ruling's words and the practices lost (`keep_practice`). A repeat case counts your practice cases in every seat you held (`your_practice_cases`).
- Who reads it: the NCAA's step, the backchannel's day (suspensions, rulings), the practice penalty, the storyline for an NCAA case (`world/storylines/detect/weekly.rs`, `is_booster_case`), the compliance office's practice notice and the training page's case list (`crates/afm-game/src/lane_core/mail/compliance.rs`, `lane_training.rs`), and `infractions_check`.
- A file from before the store loads into it: the rogue boosters' unfound payments and NCAA cases, your practice cases, C19's leaks waiting on the league and the ghost transfer suspensions move in, in the order they were kept (`ensure`, from `save::read_world`); the old lists are read and never written again.
- The same results: the lane changed no roll and no key. The same drives on main and the branch (two seeds of three signing days with rogue boosters, and C15, C18 and C19 in their seats) printed the same 1,677 lines; `tests/infractions_store.rs` holds each piece to the rule it had and an older file to the store.
- The paid exits changed no result either: one drive (each kind and answer on four days, then the AI's sales in four winters) printed the same 1,356 lines on main and the branch with the store's acts left out, main's 19 acts came out the same and in order, and the branch kept 12 more (`c15_a_paid_exit_is_an_act_where_its_era_s_rules_make_it_one` holds each kind to its rule).

## The measure

- `cargo run --release --bin infractions_check -- book [YYYY-MM-DD]` prints every body's rules in force on a day with their grade, the NCAA's process and the pending changes; `eras` prints each day the book changes and what changes; `real` prints the real targets; `world <file>` or `world new [scale] [history_years] [seed]` reads a world's found cases beside them (`crates/afm-tools/src/infractions.rs`, `measure`, `world_text`).
- The world read: the one store's acts, those that came out and its cases; NCAA cases by era (before the levels, the levels before NIL, NIL before House, the House era), money, scholarships, bans and show-causes a case, programs with a case and repeat cases, rogue boosters paying now, coaches shown cause, C15, C18, C19 and your practice cases. Beside real: football's Level I and II decisions a year, FBS programs with a case in 2001-2010, show-cause years and Level III a year.
- The real targets are `data/real-world/infractions.json`: the NCAA's 2023-24 and 2024-25 annual reports, the 2025 calendar-year figures, the Level III standard penalties (August 2026) and the real cases at every level. Football's cases by year from the NCAA's database are not in it yet (the site is blocked from the cloud; the file's `holes`).

## Where the knobs are

- `world/infractions.rs` holds no size: each piece's odds and penalties are still its own (`world/ncaa.rs`, `world/folk/backchannel.rs`, `training/offseason.rs`) until its lane replaces them.
- `calendar/infractions.rs`: `RULES` (the table), `LEVELS_FROM`, `NEGOTIATED_FROM`, `SHOW_CAUSE_FOLLOWS_FROM`, `SUSPENSION_BETWEEN_FROM`, `COOPERATION_LIFTS_BAN_FROM`, `HOUSE_FROM`, `OCTOBER_2026`. Each is a real date; where a source gives only the month or year, the day is proposed, not confirmed.

## Related pages

- [recruiting.md](recruiting.md)
- [staff-and-coaches.md](staff-and-coaches.md)
- [training.md](training.md)
- [nfl.md](nfl.md)
- [inbox.md](inbox.md)
