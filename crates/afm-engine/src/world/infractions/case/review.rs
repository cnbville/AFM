//! Old rulings heard again (the recruiting read of 22 December 2026, gap
//! 1): the first college desks (lane IF5, worlds built from 11 to 21
//! December 2026) punished far too often. Any lead could bring a
//! collective's every NIL deal into one Level I case, every Level I case
//! cost the postseason, and what was only pulled in on the thread counted as
//! proven. The rules were fixed on 21 and 22 December (PRs 1269, 1307 and
//! 1336), but a world keeps the penalties it was built with: 61 of 68 power
//! programs were out of the 2024 postseason in one of them.
//!
//! So a world from before those rules is reviewed once, when it is opened.
//! Each NCAA and Commission case is heard again on its own days, on its own
//! acts and leads, by the same functions and the same keyed draws the desks
//! use now, the oldest first:
//! - none of its leads would have opened a case, or nothing left in it can
//!   be proven: its finding is set aside;
//! - part of it stands: it keeps the level, the class and the penalties
//!   today's ranges give, never more than it was given;
//! - all of it stands: nothing changes.
//!
//! What is over stays: a season played without a postseason or with fewer
//! scholarships, a fine paid, wins vacated, a coach let go. Only what still
//! runs or is still to come is lifted. A case with your own part in it (at
//! your program while you were there, or over an act of yours) is never
//! touched. A world built under today's rules has nothing to review.

use std::collections::{HashMap, HashSet};

use super::super::{Case, knowers, office};
use super::*;

/// The rules a world's college cases are heard under, kept with its store:
/// 1 since the fixes of 22 December 2026. Raise it, and widen
/// `from_before`, only when an older world's rulings need another hearing.
pub const RULES: u8 = 1;

/// What the review made of one case.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Outcome {
    pub on: Date,
    /// The finding was set aside: it is no earlier case any more.
    pub set_aside: bool,
    /// The penalties as they were given; the case's own are what stands.
    pub given: Vec<Penalty>,
}

/// What the review of a world did.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Reviewed {
    pub on: Option<Date>,
    /// Decided cases heard again (Level III letters aside), those set
    /// aside, and those that stand for less.
    pub heard: u32,
    pub set_aside: u32,
    pub cut: u32,
    /// Cases still open that closed.
    pub closed: u32,
    /// Programs whose postseason opened again, whose scholarships came back
    /// and coaches whose show-cause orders ended.
    pub postseason: Vec<usize>,
    pub scholarships: Vec<usize>,
    pub show_causes: u32,
}

/// Reviews a world from before today's rules, once.
pub(crate) fn after_load(w: &mut World) {
    if w.infractions.rules >= RULES {
        return;
    }
    w.infractions.rules = RULES;
    if from_before(w) {
        review(w);
    }
}

// --- What today's desks would read ---------------------------------------------------

/// A lead today's world could turn up: a staff member's NIL arrangement and
/// tampering through a go-between are on no record and in no office's logs.
fn possible(a: &Act, l: &Lead) -> bool {
    let off_books = a.rule == R::NilInducement && a.willful || a.go_between;
    !(off_books && (l.channel == Channel::Paper || l.channel == Channel::Office && l.teller.is_none()))
}

/// A lead a body takes up today.
fn taken(w: &World, n: usize, l: &Lead) -> bool {
    l.to_body() && possible(&w.infractions.acts[l.act as usize], l) && knowers::taken_up(w, n, l)
}

/// A case at the college desks with nothing of yours in it.
fn theirs(w: &World, x: &Case) -> bool {
    matches!(x.forum, Forum::Rules(Body::Ncaa | Body::Commission))
        && matches!(x.at, Org::Program(_))
        && !x.yours
        && x.steps.as_ref().is_some_and(|s| s.yours.is_none())
        && !x.acts.iter().any(|&k| w.infractions.acts[k as usize].by == Party::You)
}

/// The leads at each place, by day.
fn by_place(w: &World) -> HashMap<Org, Vec<u32>> {
    let mut m: HashMap<Org, Vec<u32>> = HashMap::new();
    for (n, l) in w.infractions.leads.iter().enumerate() {
        let a = &w.infractions.acts[l.act as usize];
        if college_rule(a) {
            m.entry(a.at).or_default().push(n as u32);
        }
    }
    m
}

/// Whether a world's cases were heard under the first rules: a case that no
/// lead of its day opens today. Today's desk opens a case the morning it
/// takes a lead up, so a world built on it has none.
fn from_before(w: &World) -> bool {
    let places = by_place(w);
    w.infractions.cases.iter().any(|x| {
        theirs(w, x)
            && x.channel != Channel::Enforcement
            && !places.get(&x.at).is_some_and(|v| {
                v.iter().any(|&n| {
                    let l = &w.infractions.leads[n as usize];
                    Some(l.day) == x.opened && taken(w, n as usize, l)
                })
            })
    })
}

// --- The review ------------------------------------------------------------------------

/// What every hearing reads.
struct Desk {
    places: HashMap<Org, Vec<u32>>,
    /// Each act's leads that stand today.
    leads: HashMap<u32, Vec<u32>>,
    /// Whether a body takes each lead up today.
    taken: Vec<bool>,
}

impl Desk {
    fn new(w: &World) -> Desk {
        let mut leads: HashMap<u32, Vec<u32>> = HashMap::new();
        let mut up = vec![false; w.infractions.leads.len()];
        let (mut asks, cut) = (knowers::Inquiries::new(w), knowers::cut_off(w));
        for (n, l) in w.infractions.leads.iter().enumerate() {
            let a = &w.infractions.acts[l.act as usize];
            // A break that landed a man is reported at a fifth of the odds
            // now, so most of the old reports of one were never made. And
            // an investigation asks about the men in it, where the first
            // one had everyone at the place telling everything, five to ten
            // times as often.
            if !college_rule(a)
                || !possible(a, l)
                || (l.to_body() && !office::still_reported(w, n, l, a))
                || !knowers::still_told(w, l, asks.ask(a, l.day), &cut)
            {
                continue;
            }
            leads.entry(l.act).or_default().push(n as u32);
            up[n] = l.to_body() && knowers::taken_up(w, n, l);
            if up[n] {
                asks.took(a, l.day);
            }
        }
        Desk { places: by_place(w), leads, taken: up }
    }

    /// The acts whose leads would bring a case at `at` between two days.
    fn roots(&self, w: &World, at: Org, from: Date, to: Date) -> Vec<u32> {
        let mut v: Vec<u32> = Vec::new();
        for &n in self.places.get(&at).into_iter().flatten() {
            let l = &w.infractions.leads[n as usize];
            if self.taken[n as usize] && from <= l.day && l.day <= to && !v.contains(&l.act) {
                v.push(l.act);
            }
        }
        v
    }

    /// What is left of a case's acts: those its own leads bring, what their
    /// cover-ups hid, and the same men's other breaks the body charges.
    fn charged(&self, w: &World, acts: &[u32], roots: &[u32], opened: Date) -> Vec<u32> {
        let x = |k: u32| &w.infractions.acts[k as usize];
        acts.iter()
            .copied()
            .filter(|&k| {
                let a = x(k);
                roots.contains(&k)
                    || roots.iter().any(|&r| {
                        let b = x(r);
                        b.covers == Some(k)
                            || (b.by == a.by
                                && (!matches!(a.by, Party::Collective(_)) || b.staff == a.staff)
                                && knowers::pursued(a, opened))
                    })
            })
            .collect()
    }

    /// Whether an act can be proven on the day the world stands at (the
    /// hearing's), by the leads known then.
    fn proven(&self, w: &World, k: u32) -> bool {
        let today = w.today;
        let record = |k: u32| {
            let known = self.leads.get(&k).into_iter().flatten().map(|&n| &w.infractions.leads[n as usize]);
            record_of(w, k, known.filter(|l| l.day <= today))
        };
        knowers::pursued(&w.infractions.acts[k as usize], today)
            && key_uniform(seed(w, 0x2), k as u64) < sure_on(w, k, record)
    }
}

/// Runs `f` with the world's day at `d`: the rules read the day.
fn on<T>(w: &mut World, d: Date, f: impl FnOnce(&World) -> T) -> T {
    let now = std::mem::replace(&mut w.today, d);
    let out = f(w);
    w.today = now;
    out
}

fn review(w: &mut World) {
    // First the acts themselves, as today's world keeps them.
    super::super::acts::off_the_books(w);
    knowers::kept_from_coaches(w);
    let desk = Desk::new(w);
    let now = w.today;
    let mut log = Reviewed { on: Some(now), ..Default::default() };
    let mut order: Vec<u32> = (0..w.infractions.cases.len() as u32)
        .filter(|&c| {
            let x = &w.infractions.cases[c as usize];
            let paper = x.steps.as_ref().is_some_and(|s| matches!(s.grade, Some(Grade::LevelIII | Grade::Secondary)));
            x.ruled && !paper && theirs(w, x)
        })
        .collect();
    order.sort_by_key(|&c| (w.infractions.cases[c as usize].decided, c));
    let mut touched: Vec<u32> = Vec::new();
    for c in order {
        log.heard += 1;
        let given = w.infractions.cases[c as usize].penalties.clone();
        let Some(stands) = heard(w, &desk, c) else { continue };
        let set_aside = stands.is_none();
        let left = standing(w, c, &given, stands.as_ref());
        // Fewer acts, and the same ruling all the same.
        let s = w.infractions.cases[c as usize].steps.as_deref();
        if left == given
            && stands.as_ref().is_some_and(|v| {
                s.is_some_and(|s| s.grade == Some(v.grade) && s.class == v.class_named.then_some(v.class))
            })
        {
            continue;
        }
        if set_aside {
            log.set_aside += 1;
        } else {
            log.cut += 1;
        }
        let x = &mut w.infractions.cases[c as usize];
        x.penalties = left;
        x.review = Some(Box::new(Outcome { on: now, set_aside, given }));
        let s = x.steps.as_mut().expect("a desk's case");
        if let Some(v) = stands {
            s.grade = Some(v.grade);
            s.class = v.class_named.then_some(v.class);
            s.factors = v.factors;
            s.charges = v.charges;
        }
        s.probation = x.penalties.iter().find_map(|p| match p {
            Penalty::Probation { until } => Some(*until),
            _ => None,
        });
        touched.push(c);
    }
    still_open(w, &desk, &mut log);
    lift(w, &touched, &mut log);
    words(w, &touched, &log);
    w.infractions.reviewed = Some(log);
}

/// A decided case heard again. None: it stands as it was ruled. Otherwise
/// what stands of it today: nothing (`None`), or the verdict of the acts
/// left.
#[allow(clippy::option_option)]
fn heard(w: &mut World, desk: &Desk, c: u32) -> Option<Option<Verdict>> {
    let x = &w.infractions.cases[c as usize];
    let Org::Program(j) = x.at else { return None };
    let (Some(opened), Some(decided)) = (x.opened, x.decided) else { return None };
    let acts = x.acts.clone();
    let s = x.steps.as_deref()?.clone();
    let commission = x.forum == Forum::Rules(Body::Commission);
    // The investigation ends with the notice; what the Commission looked
    // into, and a case it referred, on its own day.
    let referred = x.channel == Channel::Enforcement;
    let (from, to) = match referred {
        true => (referral(w, c)?, opened),
        false => (opened, s.notice.unwrap_or(decided)),
    };
    let at = x.at;
    let roots = desk.roots(w, at, from, to);
    let charged = desk.charged(w, &acts, &roots, from);
    let left = on(w, to, |w| charged.iter().copied().filter(|&k| desk.proven(w, k)).collect::<Vec<u32>>());
    let left = on(w, decided, |w| {
        left.iter()
            .copied()
            .filter(|&k| knowers::pursued(&w.infractions.acts[k as usize], w.today))
            .collect::<Vec<u32>>()
    });
    if left.is_empty() {
        return Some(None);
    }
    if commission {
        return None;
    }
    let (minor, v) = on(w, decided, |w| {
        let minor = left.iter().all(|&k| level(w, k, &left) == Weight::Minor);
        (minor, verdict(w, c, j, &left, &School::then(&s)))
    });
    // Slips alone are a letter: no finding of the committee's.
    Some((!minor).then_some(v))
}

/// The day the Commission's case behind a referral opened.
fn referral(w: &World, c: u32) -> Option<Date> {
    let x = &w.infractions.cases[c as usize];
    w.infractions
        .cases
        .iter()
        .find(|o| {
            o.at == x.at
                && o.forum == Forum::Rules(Body::Commission)
                && o.decided == x.opened
                && o.penalties.iter().any(|p| matches!(p, Penalty::Referral))
        })
        .and_then(|o| o.opened)
}

impl School {
    /// The school as the ruling's own factors and charges had it: its staff
    /// and its office have changed since.
    fn then(s: &Steps) -> School {
        let had = |f: Factor| s.factors.contains(&f);
        School {
            head: s.charges.contains(&R::HeadCoachResponsibility),
            rebutted: false,
            weak: s.charges.contains(&R::FailureToMonitor) || !had(Factor::Cooperation) && !had(Factor::CoverUp),
            monitors: had(Factor::Monitoring),
            self_report: had(Factor::SelfReport),
            slips: had(Factor::LevelThreeHistory),
            let_go: Some(had(Factor::Corrective)),
        }
    }
}

/// What stands of the penalties a case was given: each no more than what
/// today's ruling (`v`; none when the finding was set aside) gives by the
/// same draws, and what is over as it was.
fn standing(w: &mut World, c: u32, given: &[Penalty], v: Option<&Verdict>) -> Vec<Penalty> {
    let now = w.today;
    let year = w.year;
    let (season, postseason) = (next_season(w), next_postseason(w));
    let decided = w.infractions.cases[c as usize].decided.unwrap_or(now);
    let lifts_ban = book::process(decided).cooperation_lifts_ban;
    let was = w.infractions.cases[c as usize].steps.as_deref().map(|s| {
        let one = matches!(s.grade, Some(Grade::LevelI | Grade::Major));
        range(one, s.class.unwrap_or(Class::Standard))
    });
    let new = v.map(|v| range(v.level_one, v.class));
    let u = |salt: u64, (lo, hi): (f64, f64)| pick(w, c, salt, (lo, hi));
    let years = |r: &Range| u(0x1, r.probation).round().max(1.0);
    let mut out = Vec::new();
    for p in given {
        let kept = match p.clone() {
            Penalty::Probation { until } => {
                let to = new.as_ref().map_or(decided, |r| decided.add((years(r) * 365.25) as i32));
                Some(Penalty::Probation { until: to.max(now.add(-1)).min(until) })
            }
            Penalty::Scholarships { total, a_season, until } => {
                let seasons = was.as_ref().map_or(1, |o| (years(o) as i32).clamp(1, 5));
                let first = until - seasons + 1;
                // Today's cut on the same draw, against the old one.
                let share = |r: &Range| u(0x3, r.scholarships);
                let (n, to) = match (&new, &was) {
                    (Some(r), Some(o)) if share(r) > 0.005 && share(o) > 0.005 => (
                        (a_season as f64 * (share(r) / share(o)).min(1.0)).ceil() as u32,
                        first + (years(r) as i32).clamp(1, 5) - 1,
                    ),
                    _ => (0, first - 1),
                };
                // The seasons served stand at what they cost.
                let served = until.min(season - 1);
                let to = to.min(until);
                if to > served {
                    let kept = a_season * (served - first + 1).max(0) as u32 + n * (to - served.max(first - 1)) as u32;
                    Some(Penalty::Scholarships { total: kept.min(total), a_season: n, until: to })
                } else {
                    (served >= first).then_some(Penalty::Scholarships {
                        total: (a_season * (served - first + 1) as u32).min(total),
                        a_season,
                        until: served,
                    })
                }
            }
            Penalty::Postseason { years, until } => {
                let first = until - years as i32 + 1;
                let to = match (v, &new) {
                    (Some(v), Some(r))
                        if v.level_one
                            && v.worst
                            && (v.class == Class::Aggravated || v.repeat || !(v.exemplary && lifts_ban)) =>
                    {
                        first + u(0x4, r.postseason).round() as i32 - 1
                    }
                    _ => first - 1,
                };
                let to = to.max(postseason - 1).min(until);
                (to >= first).then_some(Penalty::Postseason { years: (to - first + 1) as u32, until: to })
            }
            Penalty::Visits { cut, cap, from, until } if until > now => {
                let n = new.as_ref().map_or(0.0, |r| u(0x5, r.visits)).min(cut as f64);
                if n >= 0.01 {
                    let cap = ((cap as f64 / (1.0 - cut as f64)) * (1.0 - n)).floor() as u32;
                    Some(Penalty::Visits { cut: n as f32, cap, from, until })
                } else {
                    (from < now).then_some(Penalty::Visits { cut, cap, from, until: now })
                }
            }
            Penalty::Calls { from, until } if until > now => {
                let to = from.add(7 * new.as_ref().map_or(0, |r| u(0x6, r.calls).round() as i32));
                let to = to.max(now).min(until);
                (to > from).then_some(Penalty::Calls { from, until: to })
            }
            Penalty::ShowCause { coach, years, until, head } if until >= year => {
                let from = until - years as i32;
                let his = v.and_then(|v| his_years(w, c, v, coach)).unwrap_or(0);
                let to = (from + his as i32).max(year - 1).min(until);
                (to > from).then_some(Penalty::ShowCause { coach, years: (to - from) as u32, until: to, head })
            }
            // Out for games of a season not begun.
            Penalty::Suspension { program, season: s, interim, games, coach, from, served, by }
                if now < Date::ymd(s, 9, 1) =>
            {
                let n = match (v, &new) {
                    (Some(v), Some(r)) if v.hc_charged.is_some() => {
                        (u(0x8, r.suspension) * SEASON_GAMES).round().clamp(1.0, SEASON_GAMES) as u8
                    }
                    _ => 0,
                };
                let games = n.min(games);
                (n > 0).then_some(Penalty::Suspension { program, season: s, interim, games, coach, from, served, by })
            }
            Penalty::Ineligible { player, through, .. } if through >= now => {
                let held =
                    v.is_some_and(|v| v.levels.iter().any(|&(k, _)| player_sits(w, k).is_some_and(|x| x.0 == player)));
                held.then(|| p.clone())
            }
            other => Some(other),
        };
        out.extend(kept);
    }
    out
}

/// The show-cause years a coach's own part gets him.
fn his_years(w: &World, c: u32, v: &Verdict, man: usize) -> Option<u32> {
    let r = range(v.level_one, v.class);
    v.levels.iter().find_map(|&(k, wt)| {
        let a = &w.infractions.acts[k as usize];
        if super::super::coach_of(w, a.by) != Some(man) || !a.willful || wt == Weight::Minor {
            return None;
        }
        let own = if wt == Weight::Serious { range(true, Class::Aggravated).show_cause } else { r.show_cause };
        let y = pick(w, c, 0x7 ^ (man as u64) << 8, own).round();
        (y >= 1.0).then_some(y as u32)
    })
}

/// The cases still on their way: what today's desk would not have opened or
/// charged goes, and the rest runs on.
fn still_open(w: &mut World, desk: &Desk, log: &mut Reviewed) {
    let now = w.today;
    for c in w.infractions.open.clone() {
        let x = &w.infractions.cases[c as usize];
        if !theirs(w, x) {
            continue;
        }
        let (Some(opened), Some(s)) = (x.opened, x.steps.as_deref().cloned()) else { continue };
        let from = match x.channel {
            Channel::Enforcement => referral(w, c),
            _ => Some(opened),
        };
        let Some(from) = from else { continue };
        let to = if x.channel == Channel::Enforcement { opened } else { s.notice.unwrap_or(now) };
        let (at, acts) = (x.at, x.acts.clone());
        let roots = desk.roots(w, at, from, to);
        let mut left = desk.charged(w, &acts, &roots, from);
        // Past its notice, what it charged was proven the old way.
        if s.notice.is_some() {
            left = on(w, to, |w| left.iter().copied().filter(|&k| desk.proven(w, k)).collect());
        }
        if left.len() == acts.len() {
            continue;
        }
        for k in acts {
            if !left.contains(&k) {
                w.infractions.acts[k as usize].case = None;
            }
        }
        w.infractions.cases[c as usize].acts = left.clone();
        if left.is_empty() {
            closed(w, c);
            log.closed += 1;
        } else if s.notice.is_some() && left.iter().all(|&k| level(w, k, &left) == Weight::Minor) {
            let u = key_uniform(seed(w, 0x3), c as u64);
            let s = steps_mut(w, c);
            s.stage = Stage::Letter;
            s.next = now.add(letter_days(u));
        }
    }
}

/// The lifted penalties end where they land: each program's postseason and
/// scholarships, each coach's order and each player's sit read again from
/// what stands.
fn lift(w: &mut World, touched: &[u32], log: &mut Reviewed) {
    let (year, season, postseason) = (w.year, next_season(w), next_postseason(w));
    let mut programs: Vec<usize> = Vec::new();
    let mut coaches: Vec<usize> = Vec::new();
    for &c in touched {
        let x = &w.infractions.cases[c as usize];
        let Org::Program(j) = x.at else { continue };
        let given = x.review.as_ref().map(|r| r.given.clone()).unwrap_or_default();
        let left = x.penalties.clone();
        if !programs.contains(&j) {
            programs.push(j);
        }
        for p in given.iter().filter(|p| !left.contains(p)) {
            match *p {
                Penalty::ShowCause { coach, .. } if !coaches.contains(&coach) => coaches.push(coach),
                Penalty::Ineligible { player, through, .. } => unsit(w, j, player, through),
                _ => {}
            }
        }
    }
    // Every penalty that still stands, whoever ruled it.
    let mut ban: HashMap<usize, i32> = HashMap::new();
    let mut cuts: HashMap<usize, Vec<(u32, i32)>> = HashMap::new();
    let mut orders: HashMap<usize, i32> = HashMap::new();
    for x in &w.infractions.cases {
        for p in &x.penalties {
            match (*p).clone() {
                Penalty::Postseason { until, .. } => {
                    if let Org::Program(j) = x.at {
                        let e = ban.entry(j).or_insert(until);
                        *e = until.max(*e);
                    }
                }
                Penalty::Scholarships { a_season, until, .. } => {
                    if let Org::Program(j) = x.at {
                        cuts.entry(j).or_default().push((a_season, until));
                    }
                }
                Penalty::ShowCause { coach, until, .. } => {
                    let e = orders.entry(coach).or_insert(until);
                    *e = until.max(*e);
                }
                _ => {}
            }
        }
    }
    for j in programs {
        let era = &mut w.programs[j].era;
        let to = era.ban_until.min(ban.get(&j).copied().unwrap_or(0));
        if era.ban_until >= postseason && to < postseason {
            log.postseason.push(j);
        }
        era.ban_until = to;
        let was = era.cut_in(season);
        let mine = cuts.get(&j).map_or(&[][..], |v| v);
        if era.cut_until >= season {
            era.cut_until = mine.iter().map(|x| x.1).max().unwrap_or(0).min(era.cut_until);
            era.cut = mine.iter().filter(|x| x.1 >= season).map(|x| x.0).max().unwrap_or(0).min(era.cut);
        }
        if era.cut_in(season) < was {
            log.scholarships.push(j);
        }
    }
    // The season on, when its postseason is still to come, reads who is
    // out from its own list.
    if let Some(cs) = w.college.as_mut().filter(|cs| cs.year >= postseason) {
        for (j, b) in cs.banned.iter_mut().enumerate() {
            *b = w.programs[j].era.banned(cs.year);
        }
    }
    for c in coaches {
        let to = orders.get(&c).copied();
        let co = &mut w.coaches[c];
        if co.show_cause.is_some_and(|u| u >= year) && to.is_none_or(|u| u < year) {
            log.show_causes += 1;
        }
        co.show_cause = to;
    }
}

/// A player's sit over a ruling that no longer stands ends.
fn unsit(w: &mut World, j: usize, id: u32, through: Date) {
    let team = Team::College(j);
    let n = w.folk.leaving.sat.len();
    w.folk.leaving.sat.retain(|s| !(s.id == id && s.team == team && s.until == Some(through)));
    if w.folk.leaving.sat.len() < n && w.folk.ai_out.get(&id) == Some(&through) {
        w.folk.ai_out.remove(&id);
    }
}

/// The review in words: on each ruling, on each program's story where
/// something was lifted, and one report in the news.
fn words(w: &mut World, touched: &[u32], log: &Reviewed) {
    let day = crate::calendar::text::date_words_year(w.today);
    for &c in touched {
        let x = &w.infractions.cases[c as usize];
        let Some(r) = x.review.as_deref() else { continue };
        let lifted = r.given != x.penalties;
        let tail = match (r.set_aside, lifted) {
            (true, true) => format!("The NCAA set the finding aside on {day} and lifted what was left of it."),
            (true, false) => format!("The NCAA set the finding aside on {day}."),
            (false, _) => {
                let s = x.steps.as_ref().expect("a desk's case");
                let level = match (s.grade, s.class) {
                    (Some(g), Some(k)) => format!("{}-{}", g.name(), k.words()),
                    (Some(g), None) => g.name().to_string(),
                    _ => "a lesser case".into(),
                };
                let cut = if lifted { " and cut its penalties to match" } else { "" };
                format!("The NCAA reviewed it on {day}: it stands at {level}{cut}.")
            }
        };
        let x = &mut w.infractions.cases[c as usize];
        x.ruling = format!("{} {tail}", x.ruling);
    }
    let year = w.year;
    let both: HashSet<usize> = log.postseason.iter().chain(&log.scholarships).copied().collect();
    let mut all: Vec<usize> = both.into_iter().collect();
    all.sort_unstable();
    for &j in &all {
        let line = match (log.postseason.contains(&j), log.scholarships.contains(&j)) {
            (true, true) => "The NCAA reviewed its cases: the postseason is open again and the scholarships are back.",
            (true, false) => "The NCAA reviewed its cases: the postseason is open again.",
            _ => "The NCAA reviewed its cases: scholarships it had taken are back.",
        };
        w.programs[j].story.push((year, line.into()));
    }
    let fbs = |v: &[usize]| v.iter().filter(|&&j| w.programs[j].division == Division::FBS).count() as u32;
    let (open, back) = (fbs(&log.postseason), fbs(&log.scholarships));
    let mine = match Team::seat(w) {
        Some(Team::College(j)) => Some(j),
        _ => None,
    };
    if open + back > 0 {
        let text = match (open, back) {
            (0, n) => {
                format!("The NCAA reviews its old cases and gives scholarships back to {}.", counted(n, "program"))
            }
            (n, 0) => {
                format!("The NCAA reviews its old cases and lifts the postseason bans of {}.", counted(n, "program"))
            }
            (n, m) => format!(
                "The NCAA reviews its old cases: it lifts the postseason bans of {} and gives {m} their scholarships back.",
                counted(n, "program")
            ),
        };
        post(w, text, None);
    }
    if let Some(j) = mine.filter(|j| all.contains(j)) {
        let name = w.program_name(j).to_string();
        let what = match (log.postseason.contains(&j), log.scholarships.contains(&j)) {
            (true, true) => "its postseason ban is over and its scholarships are back",
            (true, false) => "its postseason ban is over",
            _ => "scholarships it had lost are back",
        };
        post(w, format!("The NCAA's review reaches {name}: {what}."), Some(j));
    }
}

fn post(w: &mut World, text: String, j: Option<usize>) {
    let mut e = Event::new(w.today, Level::College, Kind::News, Loudness::Big, text);
    if let Some(j) = j {
        e = e.program(j);
    }
    w.calendar.post(e);
}
