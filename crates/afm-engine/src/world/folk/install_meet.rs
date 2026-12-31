//! The spring install comes to you first (hands-on sanity check, lane J18).
//!
//! Before this, the season's systems went in on the morning spring practice
//! opened, from your guidelines as they stood: with none set, your staff's
//! choice went in, and no meeting, letter or date named that morning
//! (report 2.3). Now a staff meeting comes a week before each install, at
//! every seat before its own: a college's spring practice
//! (`systems::spring_install`), the NFL's new league year
//! (`systems::nfl_install`), a high school's summer camp
//! (`hs_year::camp_install`). Each coordinator says what he would put in
//! and why, from the same weighing the install runs (`systems::weigh`; at
//! the NFL and a high school, what the staff knows best), with his read of
//! your men as a range; each answer of yours says what it costs in fit, in
//! what he knows and in what your players already know. What you say goes
//! in as you said it (`call_for`), and a system you pick against his also
//! becomes your firm guideline, so Identity shows it.
//!
//! The meeting is set three weeks ahead, so its date is on the list of what
//! needs you (`decisions`) and among holiday's huge dates (`big_days`).
//! Handed to your staff or left alone, the install runs as before and the
//! morning report says what went in and why (`installed`). AI staffs choose
//! by the same functions as before; nothing of theirs changes.
//!
//! Sizes: the meeting a week before the install (pick 4 of the plan's part
//! 2) and set three weeks before that are proposed, not confirmed.

use super::scene::{self, Doc, DocRow, Kind as SceneKind, Scene, Who};
use crate::calendar::{Date, Level, date_text};
use crate::game::guide::{BaseFront, Firm, Guidelines, Want};
use crate::same::Same;
use crate::text::upper_first;
use crate::world::World;
use crate::world::front_office::report::{self, Door};
use crate::world::season::key_normal;
use crate::world::systems::{self, FRONTS, Installed, Kind, OFFENSES, SHELLS};

/// The meeting comes this many days before the install (the plan's pick
/// 4; proposed, not confirmed).
pub const MEET_AHEAD: i32 = 7;

/// It is set, and on your list, this many days before it is held
/// (proposed, not confirmed).
pub const SET_AHEAD: i32 = 21;

/// The first answer code of each kind: offense, front, coverage; a code is
/// the base plus the system's slot within its kind.
const CODE: [u32; 3] = [9600, 9610, 9620];

/// What you said at the install meeting: for one install day at one team,
/// each kind you decided (a slot within its kind). The install reads it on
/// its day (`call_for`) and clears it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Call {
    pub level: Level,
    pub team: usize,
    pub day: Date,
    pub pick: [Option<usize>; 3],
}

/// The kinds in meeting order.
const KINDS: [Kind; 3] = [Kind::Offense, Kind::Front, Kind::Shell];

/// The day an install runs at your seat in football year `season`: a
/// college's first day of spring practice, the NFL's new league year, a
/// high school's first day of August (summer camp).
pub fn install_day(w: &World, level: Level, season: i32) -> Option<Date> {
    match level {
        Level::College => Some(w.season_dates(season).spring_practice.0),
        Level::Nfl => Some(w.season_dates(season).league_year.date),
        Level::HighSchool => Some(Date::ymd(season, 8, 1)),
        _ => None,
    }
}

/// Your seat's next install after today.
pub fn next_install(w: &World) -> Option<Date> {
    let level = w.seat?.level;
    [w.year, w.year + 1].into_iter().filter_map(|s| install_day(w, level, s)).find(|&d| d > w.today)
}

/// Whether the install meeting is yours to hold: a head coach's seat with a
/// team (a coordinator's seat sits in his head coach's meeting).
fn yours(w: &World) -> bool {
    w.career.as_ref().is_some_and(|c| c.role.is_none()) && w.seat_head() && w.seat_team().is_some()
}

/// The day's step (the staff's planning hour): sets the meeting three weeks
/// before it is held, a week before the install. A career that starts
/// inside that week gets it today.
pub(crate) fn day(w: &mut World, d: Date) {
    if !yours(w) {
        return;
    }
    let Some(install) = next_install(w) else { return };
    let meet = install.add(-MEET_AHEAD);
    if d < meet.add(-SET_AHEAD) || w.plans.install_meet == Some(install) {
        return;
    }
    w.plans.install_meet = Some(install);
    let level = w.seat.map_or(Level::College, |s| s.level);
    let when = meet.max(d);
    let title = match level {
        Level::HighSchool => "Staff meeting: what goes in at summer camp",
        Level::Nfl => "Staff meeting: what goes in for the new league year",
        _ => "Staff meeting: what goes in this spring",
    };
    let mut s = Scene::new(SceneKind::InstallMeeting, when, title);
    s.place = format!("The staff room, {}", crate::calendar::clock(7 * 60));
    s.a = install.0 as u64;
    let me = w.career.as_ref().map(|c| c.coach);
    let mut who: Vec<usize> = KINDS.iter().filter_map(|&k| caller(w, k)).filter(|&c| Some(c) != me).collect();
    who.dedup();
    s.who = who.into_iter().map(Who::Coach).collect();
    scene::add(w, s);
}

/// What runs at your seat now.
fn current(w: &World) -> Option<Installed> {
    let (level, t) = w.seat_team()?;
    Some(match level {
        Level::College => w.programs[t].installed,
        Level::Nfl => w.clubs.get(t)?.installed,
        Level::HighSchool => {
            w.plans.hs_install.map(|x| x.1).unwrap_or_else(|| crate::world::hs_year::school_install(w, t, false))
        }
        _ => return None,
    })
}

/// Who installs a kind at your seat: the coordinator on its side, else the
/// head coach, or an AI head coach whose system it is
/// (`staff::calls::installer`); at a high school the head coach calls both.
fn caller(w: &World, kind: Kind) -> Option<usize> {
    let (level, t) = w.seat_team()?;
    let off = kind == Kind::Offense;
    let who = |oc, dc, head, by| crate::world::staff::calls::installer(w, if off { oc } else { dc }, head, by, kind);
    match level {
        Level::College => {
            let p = &w.programs[t];
            who(p.oc, p.dc, p.head_coach, &p.installed.by)
        }
        Level::Nfl => {
            let tm = w.nfl.get(t)?;
            who(tm.oc, tm.dc, tm.head_coach, &w.clubs.get(t)?.installed.by)
        }
        Level::HighSchool => w.high_schools[t].coach,
        _ => None,
    }
}

/// How many of a kind's systems the meeting puts on the table at a level,
/// in the order of the kind's list: every one, but no option in the pros.
fn offered(level: Level, kind: Kind) -> usize {
    if matches!(level, Level::College | Level::HighSchool) { kind.slots().len() } else { kind.common().len() }
}

/// Your staff's read of one kind: what its caller would put in, what runs
/// now, each system's read worth for these men in points a game, and how
/// far off the read can be.
pub(crate) fn read(w: &World, kind: Kind) -> Option<systems::Weighed> {
    let (level, t) = w.seat_team()?;
    let c = caller(w, kind)?;
    let inst = current(w)?;
    let cur = inst.at(kind);
    let n = offered(level, kind);
    if level == Level::College {
        let prog = &w.programs[t];
        let value = systems::program_value(w, prog);
        // His own case: what he would install with nothing asked of him.
        return systems::weigh(w, prog, &inst, kind, c, &value, &Guidelines::default(), systems::install_seed(w)).or(
            Some(systems::Weighed {
                pick: cur,
                cur,
                read: (0..n).map(|i| (i, value[kind.slot(i)])).collect(),
                read_sd: 0.0,
            }),
        );
    }
    // The NFL's staffs and a high school's install what they know best of
    // the common systems (`nfl_install`, `school_install`); the read of your
    // men is the staff's advice beside it, blurred by the caller's scheme
    // sense.
    let value = systems::roster_fit(w, w.seat_roster());
    let coach = &w.coaches[c];
    let read_sd = 0.8 * (20.0 - coach.measured().scheme).max(1.0) / 10.0;
    let seed = systems::install_seed(w) ^ (t as u64) << 4 ^ 0x4A18;
    let know = &coach.systems.know;
    let pick =
        (0..kind.common().len()).max_by(|&a, &b| know[kind.slot(a)].same_cmp(&know[kind.slot(b)])).unwrap_or(cur);
    let read = (0..n)
        .map(|i| (i, kind.slot(i)))
        .map(|(i, s)| (i, value[s] + read_sd * key_normal(seed, (c as u64) << 8 | s as u64)))
        .collect();
    Some(systems::Weighed { pick, cur, read, read_sd })
}

/// A system's name, by kind and slot.
pub fn name(kind: Kind, i: usize) -> String {
    match kind {
        Kind::Offense => format!("{} offense", upper_first(OFFENSES[i].name())),
        Kind::Front => format!("{} front", ["4-3", "3-4"][i.min(FRONTS.len() - 1)]),
        Kind::Shell => ["Cover 3", "quarters", "man and pressure", "Cover 2"][i.min(SHELLS.len() - 1)].to_string(),
    }
}

/// How well he knows a system, in words.
pub fn knows(k: f64) -> &'static str {
    if k >= 0.85 {
        "inside out"
    } else if k >= 0.65 {
        "well"
    } else if k >= 0.5 {
        "well enough to run it"
    } else if k >= 0.25 {
        "only a little"
    } else {
        "barely"
    }
}

/// A read against his pick, in points a game, as a range.
fn against(d: f64, sd: f64, pick: &str) -> String {
    let lo = (d - sd).round() as i64;
    let hi = (d + sd).round() as i64;
    if lo >= 1 {
        format!("{lo} to {hi} points a game better than the {pick}")
    } else if hi <= -1 {
        format!("{} to {} points a game worse than the {pick}", -hi, -lo)
    } else if lo == 0 && hi == 0 {
        format!("about even with the {pick}")
    } else {
        format!("within {} points a game of the {pick}, either way", lo.abs().max(hi.abs()))
    }
}

/// How much of the playbook carries over from what runs now, in words.
fn carry(kind: Kind, cur: usize, i: usize) -> String {
    let ov = systems::overlap(kind, cur, i);
    if (ov - 1.0).abs() < 1e-9 {
        "Nothing new to learn: it is what runs now.".to_string()
    } else {
        format!(
            "About {:.0}% of the playbook carries over from the {}; the rest is new learning this spring, and the call sheet thins until it goes in.",
            100.0 * ov,
            name(kind, cur)
        )
    }
}

fn you(w: &World) -> Option<usize> {
    w.career.as_ref().map(|c| c.coach)
}

/// Puts one kind on the table: his case, the staff's table and your
/// answers.
fn present(w: &World, s: &mut Scene, k: usize) {
    let kind = KINDS[k];
    let Some(c) = caller(w, kind) else {
        next(w, s, k);
        return;
    };
    let Some(x) = read(w, kind) else {
        next(w, s, k);
        return;
    };
    let mine = you(w) == Some(c);
    let his = name(kind, x.pick);
    let coach = &w.coaches[c];
    let n = w.seat.map_or(0, |s| offered(s.level, kind));
    let known = |i: usize| knows(coach.systems.know[kind.slot(i)]);
    let at = |i: usize| x.read.iter().find(|r| r.0 == i).map_or(0.0, |r| r.1);
    let new_option = kind == Kind::Offense && x.pick == systems::OPTION && x.cur != systems::OPTION;
    let side = match kind {
        Kind::Offense => "the offense",
        Kind::Front => "the front",
        Kind::Shell => "the base coverage",
    };
    let why = if x.pick == x.cur {
        "These men know it, and nothing else reads a clear point a game better once you count the learning.".to_string()
    } else if new_option {
        format!(
            "It's the offense I come from, and I know it {}. My read of our men has it {}. It means a quarterback who runs, more backs and fewer receivers, and it goes in only if you say so.",
            known(x.pick),
            against(at(x.pick) - at(x.cur), x.read_sd, &name(kind, x.cur))
        )
    } else if x.read_sd > 0.0 && w.seat.is_some_and(|s| s.level == Level::College) {
        format!(
            "My read of our men has it {}, and I know it {}.",
            against(at(x.pick) - at(x.cur), x.read_sd, &name(kind, x.cur)),
            known(x.pick)
        )
    } else {
        format!("It's what I know best: I know it {}.", known(x.pick))
    };
    if mine {
        s.narrate(format!(
            "You call {side} yourself. Your staff lays out what each system asks of these men: the {his} reads best to them."
        ));
    } else {
        if k == 2 && caller(w, Kind::Front) == Some(c) {
            s.narrate(format!("{} turns to the coverage.", super::coach_link(w, c)));
        } else {
            s.narrate(format!("{} has the floor for {side}.", super::coach_link(w, c)));
        }
        let verb = if x.pick == x.cur { "stay with" } else { "put in" };
        s.them(&coach.name, format!("\"I'd {verb} the {his}. {why}\""), None);
    }
    let rows: Vec<DocRow> = (0..n)
        .map(|i| DocRow {
            pid: None,
            cells: vec![
                upper_first(&name(kind, i)),
                if i == x.pick { "His pick".to_string() } else { against(at(i) - at(x.pick), x.read_sd, &his) },
                known(i).to_string(),
                format!("{:.0}%", 100.0 * systems::overlap(kind, x.cur, i)),
            ],
        })
        .collect();
    s.docs.push(Doc {
        title: format!("What could go in: {side}"),
        note: format!(
            "The staff's read of your men in points a game (a range: the read can be off), what {} knows of each, and how much of the playbook carries over from the {}.",
            if mine { "you".to_string() } else { coach.name.clone() },
            name(kind, x.cur)
        ),
        cols: vec!["System".into(), "Fit for your men".into(), "Known".into(), "Carries over".into()],
        rows,
    });
    let who = if mine { "You".to_string() } else { coach.name.clone() };
    for i in 0..n {
        let n = name(kind, i);
        let known = format!("{who} {} it {}.", if mine { "know" } else { "knows" }, known(i));
        if i == x.pick {
            s.pick(
                CODE[k] + i as u32,
                if mine { format!("\"The {n}.\"") } else { format!("\"Go with the {n}.\"") },
                if mine { "Your call" } else { "Agree" },
                "calm",
                &format!("The {n} goes in. {known} {}", carry(kind, x.cur, i)),
            );
        } else {
            s.pick(
                CODE[k] + i as u32,
                if mine { format!("\"The {n}.\"") } else { format!("\"No. Put in the {n}.\"") },
                "Your own call",
                "firm",
                &format!(
                    "The {n} goes in: your staff reads it {}. {known} {}",
                    against(at(i) - at(x.pick), x.read_sd, &his),
                    carry(kind, x.cur, i)
                ),
            );
        }
    }
}

/// Moves on from kind `k`: the next kind on the table, or the meeting's
/// end with what goes in.
fn next(w: &World, s: &mut Scene, k: usize) {
    if k + 1 < KINDS.len() {
        present(w, s, k + 1);
        return;
    }
    let call = w.plans.install_call;
    let inst = current(w).unwrap_or_default();
    let what = |k: usize| call.and_then(|c| c.pick[k]).unwrap_or_else(|| inst.at(KINDS[k]));
    let day = date_text(Date(s.a as i32));
    s.outcome.push(format!(
        "Going in on {day}: the {}, the {}, {} as the base coverage.",
        name(Kind::Offense, what(0)),
        name(Kind::Front, what(1)),
        name(Kind::Shell, what(2))
    ));
    s.end();
}

pub(crate) fn open(w: &mut World, s: &mut Scene) {
    let day = date_text(Date(s.a as i32));
    let when = match w.seat.map(|x| x.level) {
        Some(Level::HighSchool) => format!("Summer camp opens {day}"),
        Some(Level::Nfl) => format!("The new league year opens {day}"),
        _ => format!("Spring practice opens {day}"),
    };
    s.narrate(format!(
        "{when}. What goes in then is what the team plays all season. Your coordinators bring what they would install, and why."
    ));
    present(w, s, 0);
}

pub(crate) fn answer(w: &mut World, s: &mut Scene, code: u32, picked: &scene::Pick) {
    let Some(k) = CODE.iter().rposition(|&b| code >= b) else {
        s.end();
        return;
    };
    let kind = KINDS[k];
    let i = (code - CODE[k]) as usize;
    let his = read(w, kind).map(|x| x.pick);
    decide(w, s, kind, i);
    s.you(&scene::your_name(w), picked.label.trim_matches('"'));
    if let Some(c) = caller(w, kind).filter(|&c| you(w) != Some(c)) {
        let reply = if his == Some(i) {
            "\"Good. It'll be in by the first practice.\"".to_string()
        } else {
            let cur = current(w).map_or(i, |x| x.at(kind));
            if systems::overlap(kind, cur, i) < 1.0 {
                format!("\"Your call. It's a lot of new teaching, but the {} will be ready.\"", name(kind, i))
            } else {
                format!("\"Your call. We keep the {}.\"", name(kind, i))
            }
        };
        s.them(&w.coaches[c].name.clone(), reply, None);
    }
    next(w, s, k);
}

/// Your answer on one kind: it goes in as you said (`call_for`), and a
/// system picked against his case becomes your firm guideline (the offense
/// and the front; coverage has no system guideline, only the man share).
/// Agreeing with him leaves your guideline unless it names another system.
fn decide(w: &mut World, s: &Scene, kind: Kind, i: usize) {
    let Some((level, team)) = w.seat_team() else { return };
    let day = Date(s.a as i32);
    let his = read(w, kind).map(|x| x.pick);
    let call = w.plans.install_call.filter(|c| c.day == day && c.team == team && c.level == level);
    let mut call = call.unwrap_or(Call { level, team, day, pick: [None; 3] });
    call.pick[kind as usize] = Some(i);
    w.plans.install_call = Some(call);
    let g = &mut w.plans.guide;
    let theirs = his == Some(i);
    match kind {
        Kind::Offense => {
            let want = OFFENSES[i];
            // The wing-T is a power gap install: asking for it stands.
            let same = g.system.to.is_some_and(|o| {
                o == want || (o == crate::game::OffScheme::WingT && want == crate::game::OffScheme::PowerGap)
            });
            if !theirs {
                g.system = Want::new(want, Firm::Firm);
            } else if g.system.to.is_some() && !same {
                g.system = Want::default();
            }
        }
        Kind::Front => {
            let want = FRONTS[i];
            let nickel = g.front.to.is_some_and(|b| b.nickel_base());
            let base = match (want == crate::game::Front::FourThree, nickel) {
                (true, false) => BaseFront::FourThree,
                (true, true) => BaseFront::FourTwoFive,
                (false, false) => BaseFront::ThreeFour,
                (false, true) => BaseFront::ThreeThreeFive,
            };
            let same = g.front.to.is_some_and(|b| b.front() == want);
            if !theirs {
                g.front = Want::new(base, Firm::Firm);
            } else if g.front.to.is_some() && !same {
                g.front = Want::new(base, g.front.firm);
            }
        }
        Kind::Shell => {}
    }
    if !theirs && kind != Kind::Shell {
        w.plans.guide_set = Some(w.today);
    }
}

pub(crate) fn hand(w: &mut World, s: &mut Scene) {
    let _ = w;
    s.handed = Some("your coordinators".into());
    s.outcome.push(
        "Your coordinators put in what they read best for these men, with your guidelines as they stand. The morning report will say what went in and why."
            .into(),
    );
}

/// Your answers for today's install at your seat at `level`, when you made
/// them: each kind you decided, by slot within its kind.
pub(crate) fn call_for(w: &World, level: Level) -> Option<[Option<usize>; 3]> {
    let (l, t) = w.seat_team()?;
    let c = w.plans.install_call?;
    (l == level && c.level == level && c.team == t && c.day <= w.today).then_some(c.pick)
}

/// The install has run at your seat: your answers are spent, and when they
/// didn't cover it, the morning report says what your staff put in and why.
pub(crate) fn installed(w: &mut World, old: Installed, new: Installed, called: bool) {
    let all = w.plans.install_call.is_some_and(|c| c.pick.iter().all(Option::is_some));
    if called {
        w.plans.install_call = None;
    }
    if called && all {
        return;
    }
    let guide = match w.seat_team() {
        Some((Level::College, p)) => crate::world::guide::program_guidelines(w, &w.programs[p]),
        Some((Level::Nfl, t)) => crate::world::guide::club_guidelines(w, t),
        _ => w.plans.guide,
    };
    let what = format!(
        "Your staff {} the {}, the {} and {} as the base coverage for the season",
        if (old.off, old.front, old.shell) == (new.off, new.front, new.shell) { "kept" } else { "installed" },
        name(Kind::Offense, new.off),
        name(Kind::Front, new.front),
        name(Kind::Shell, new.shell)
    );
    let college = w.seat.is_some_and(|s| s.level == Level::College);
    // The option your caller would put in waits for your word
    // (`systems::waits_for_you`).
    let waits =
        college && new.off != systems::OPTION && read(w, Kind::Offense).is_some_and(|x| x.pick == systems::OPTION);
    let why: Vec<String> = KINDS
        .iter()
        .map(|&kind| {
            let (o, n) = (old.at(kind), new.at(kind));
            let side = match kind {
                Kind::Offense => "the offense",
                Kind::Front => "the front",
                Kind::Shell => "the coverage",
            };
            let reason = if crate::world::guide::install_bonus(&guide, kind, n) >= 1.6 {
                "your guideline asked for it".to_string()
            } else if kind == Kind::Offense && waits {
                "your staff would run the triple option here; it goes in only when you say so".to_string()
            } else if o == n {
                "it stayed, since nothing read a clear point a game better once the learning is counted".to_string()
            } else if college {
                "its caller's read of your men put it first".to_string()
            } else {
                "it is what its caller knows best".to_string()
            };
            format!("{side}: {reason}")
        })
        .collect();
    let why = format!("{}.", why.join("; "));
    report::install(w, what, why, Door::to("plans", "See it on Identity; your answer comes at next year's meeting"));
}

/// Whether a scene is the install meeting, for the list of what needs you.
pub fn is_install(s: &Scene) -> bool {
    s.kind == SceneKind::InstallMeeting
}
