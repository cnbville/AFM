# Infractions: how it works today

Checked against main at d8be953 on 2026-12-09, with lane IF0 (the rule book, the real targets and the measure) before it merged.

Paths are relative to `crates/afm-engine/src/` unless they start with `crates/`, `data/` or `docs/`.

The design is `docs/design/infractions.md` (lanes IF0-IF9). Today only lane IF0 is built: the rule book states every rule by level and era, but nothing in the world reads it yet, so no game, case or penalty changes. The built pieces that already punish a broken rule keep their own flat odds and penalties until IF1-IF9 move them onto the book.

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
- Does anything read the book? Not yet. `infractions_check` prints it.
- What does the world find today? Only what the built pieces store: rogue boosters' NCAA cases at FBS before NIL (`world/ncaa.rs`, `enforcement`, `ncaa_case`), show-cause orders (`Coach.show_cause`), C15's sales and ghost transfer suspensions, C18's steered transfers, C19's agent calls and leaked cases (`world/folk/backchannel.rs`), and your practice cases (`training/seat.rs`, `SeatTraining.cases`). `infractions_check world` reads them.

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

## The measure

- `cargo run --release --bin infractions_check -- book [YYYY-MM-DD]` prints every body's rules in force on a day with their grade, the NCAA's process and the pending changes; `eras` prints each day the book changes and what changes; `real` prints the real targets; `world <file>` or `world new [scale] [history_years] [seed]` reads a world's found cases beside them (`crates/afm-tools/src/infractions.rs`, `measure`, `world_text`).
- The world read: NCAA cases by era (before the levels, the levels before NIL, NIL before House, the House era), money, scholarships, bans and show-causes a case, programs with a case and repeat cases, rogue boosters paying now, coaches shown cause, C15, C18, C19 and your practice cases. Beside real: football's Level I and II decisions a year, FBS programs with a case in 2001-2010, show-cause years and Level III a year.
- The real targets are `data/real-world/infractions.json`: the NCAA's 2023-24 and 2024-25 annual reports, the 2025 calendar-year figures, the Level III standard penalties (August 2026) and the real cases at every level. Football's cases by year from the NCAA's database are not in it yet (the site is blocked from the cloud; the file's `holes`).

## Where the knobs are

- `calendar/infractions.rs`: `RULES` (the table), `LEVELS_FROM`, `NEGOTIATED_FROM`, `SHOW_CAUSE_FOLLOWS_FROM`, `SUSPENSION_BETWEEN_FROM`, `COOPERATION_LIFTS_BAN_FROM`, `HOUSE_FROM`, `OCTOBER_2026`. Each is a real date; where a source gives only the month or year, the day is proposed, not confirmed.

## Related pages

- [recruiting.md](recruiting.md)
- [staff-and-coaches.md](staff-and-coaches.md)
- [training.md](training.md)
- [nfl.md](nfl.md)
- [inbox.md](inbox.md)
