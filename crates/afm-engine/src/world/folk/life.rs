//! Life away from football (people topics 6 and 13, the build 9 leftovers),
//! medical second opinions and disputes (final build P3) and star player
//! power (P4).
//!
//! Pros' life events run weekly at real rates by age (births, weddings, a
//! parent's illness, deaths, divorce, money trouble, community work), and
//! your own players' at every level. A birth in season can cost a game; a
//! funeral a few days. Each event moves the life part of his mood and his
//! stability.
//!
//! Coaches' families are drawn from the coach (never stored): a spouse,
//! children and their ages. Their stress and health run on your own rules
//! since coach life lane CL7 (`coach_life`): stress from the job, the
//! season, losing, the seat and home, and a weekly roll on the stress
//! carried, his age and his temper: exhaustion, a medical leave with his
//! staff's best man coaching, or his doctor's warning. A serious event
//! moves him toward retiring.
//!
//! Rates no source publishes are Claude's picks (proposed, not confirmed).

use super::persona::office::doctor;
use super::scene::{self, Doc, DocRow, Kind, Pick, Scene, Who};
use super::talks::{self, Reason};
use super::{Team, coach_link, player_link};
use crate::calendar::{Date, Level, Loudness, Weekday};
use crate::game::sim::InjuryKind;
use crate::player::{PlayingTime, Trait};
use crate::world::{Stage, World};

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Event {
    Birth,
    Wedding,
    ParentIll,
    Death,
    Divorce,
    MoneyTrouble,
    Community,
    Homesick,
    Graduation,
}

impl Event {
    pub fn words(self) -> &'static str {
        match self {
            Event::Birth => "became a father",
            Event::Wedding => "got married",
            Event::ParentIll => "has a parent who is seriously ill",
            Event::Death => "lost someone close to him",
            Event::Divorce => "is going through a divorce",
            Event::MoneyTrouble => "lost money to a bad adviser",
            Event::Community => "started a youth camp back home",
            Event::Homesick => "is homesick",
            Event::Graduation => "finished his degree",
        }
    }
    /// Good news (a birth, a wedding, his degree, his camp back home).
    pub fn good(self) -> bool {
        self.mood() > 0.0
    }

    /// The mood it brings (topic 6), before his personality.
    fn mood(self) -> f32 {
        match self {
            Event::Birth | Event::Wedding | Event::Graduation => 0.12,
            Event::Community => 0.05,
            Event::ParentIll => -0.18,
            Event::Death => -0.25,
            Event::Divorce => -0.2,
            Event::MoneyTrouble => -0.15,
            Event::Homesick => -0.12,
        }
    }
}

/// A life event for a player, kept while it still weighs (about four months).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Happening {
    pub id: u32,
    pub event: Event,
    pub date: Date,
    /// He told you (a player who trusts you tells you; topic 6).
    pub told: bool,
}

/// A coach's health episode (topic 13): leave until a day, or stepping away.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Episode {
    pub coach: usize,
    pub date: Date,
    pub what: String,
    pub back: Option<Date>,
    /// Moves him toward retiring at the season's end.
    pub serious: bool,
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Lives {
    pub events: Vec<Happening>,
    pub health: Vec<Episode>,
    /// The year's counts: (year, births, deaths, coach health episodes).
    pub years: Vec<(i32, u32, u32, u32)>,
    /// Second opinions sought this year, league-wide (P3).
    pub opinions: Vec<(i32, u32)>,
    /// Your own life: the last family moment and how you answered it.
    pub home: Vec<(Date, String)>,
    /// AI coaches out on their doctor's orders and the day each is back
    /// (coach life lane CL7): his staff's best man has his games
    /// (`you::head_for`) and his head coach calls a coordinator's side
    /// (`season::play_caller`).
    pub out: Vec<(u32, Date)>,
}

/// A coach's family (topic 13), drawn from his id: a spouse or not, his
/// children's birth years.
pub fn family(w: &World, c: usize) -> (bool, Vec<i32>) {
    let co = &w.coaches[c];
    let k = 0xFA111 ^ c as u64;
    let married = super::roll(w, k, 1) < if co.age >= 30 { 0.84 } else { 0.45 };
    let n = if co.age < 28 {
        0
    } else {
        let u = super::roll(w, k, 2);
        if u < 0.15 {
            0
        } else if u < 0.35 {
            1
        } else if u < 0.7 {
            2
        } else if u < 0.9 {
            3
        } else {
            4
        }
    };
    let born_self = w.year - co.age as i32;
    let kids =
        (0..n).map(|j| born_self + 27 + (super::roll(w, k, 3 + j) * 12.0) as i32).filter(|&y| y <= w.year).collect();
    (married, kids)
}

/// His family in words for his page.
pub fn family_words(w: &World, c: usize) -> String {
    let (married, kids) = family(w, c);
    let ages: Vec<String> = kids.iter().map(|y| (w.year - y).to_string()).collect();
    match (married, kids.len()) {
        (false, 0) => "Single, no children.".into(),
        (true, 0) => "Married, no children.".into(),
        (m, _) => format!("{}{} children ({}).", if m { "Married, " } else { "" }, kids.len(), ages.join(", ")),
    }
}

/// His open life event, in words, when he has told you (talks' concern).
pub fn open_event(w: &World, id: u32) -> Option<String> {
    w.folk
        .life
        .events
        .iter()
        .rev()
        .find(|e| e.id == id && e.event.mood() < 0.0 && e.date.days_to(w.today) < 90)
        .map(|e| format!("he {}", e.event.words()))
}

/// He tells you what is going on at home (a one-on-one where he opened up;
/// talk facts lane L4): the event he raised is known to you from now on.
/// `ev` is the one he named; none is what weighs on him (`open_event`: his
/// newest hard one of the last 90 days).
pub fn tell(w: &mut World, id: u32, ev: Option<Event>) {
    let today = w.today;
    if let Some(e) = w.folk.life.events.iter_mut().rev().find(|e| {
        e.id == id
            && e.date.days_to(today) < 90
            && match ev {
                Some(x) => e.event == x,
                None => e.event.mood() < 0.0,
            }
    }) {
        e.told = true;
    }
}

/// The life event a talking point is about.
pub fn event_of(k: super::claims::Kind) -> Option<Event> {
    use super::claims::Kind as K;
    Some(match k {
        K::Birth => Event::Birth,
        K::Wedding => Event::Wedding,
        K::SickParent => Event::ParentIll,
        K::Death => Event::Death,
        K::Divorce => Event::Divorce,
        K::MoneyLost => Event::MoneyTrouble,
        K::Homesick => Event::Homesick,
        _ => return None,
    })
}

/// Time away you gave him (talks: "your family comes first"): a week out.
pub fn grant_leave(w: &mut World, id: u32) {
    let until = w.today.add(6);
    w.folk.out.retain(|x| x.0 != id);
    w.folk.out.push((id, until, "away with his family".into()));
    talks::mood_event(w, id, Reason::LifeEvent, 0.1);
    if let Some(e) = w.folk.life.events.iter_mut().rev().find(|e| e.id == id) {
        e.told = true;
    }
}

/// Yearly chances (proposed, not confirmed, from US rates by age for young
/// men, raised for pros' marriage and birth rates): births 9% a year past 24,
/// weddings 5%, a parent's serious illness 3%, a death in the family 5%,
/// divorce 1.5% past 26, money lost to an adviser 1% for pros, community
/// work 6% for pros with a name.
fn chance(e: Event, age: u32, pro: bool) -> f64 {
    let a = age as f64;
    match e {
        Event::Birth => {
            if a >= 24.0 {
                0.09
            } else if a >= 21.0 {
                0.03
            } else {
                0.005
            }
        }
        Event::Wedding => {
            if a >= 24.0 {
                0.05
            } else {
                0.01
            }
        }
        Event::ParentIll => 0.03,
        Event::Death => 0.05,
        Event::Divorce => {
            if a >= 26.0 {
                0.015
            } else {
                0.0
            }
        }
        Event::MoneyTrouble => {
            if pro {
                0.01
            } else {
                0.0
            }
        }
        Event::Community => {
            if pro {
                0.06
            } else {
                0.0
            }
        }
        Event::Homesick => {
            if !pro && a <= 19.0 {
                0.08
            } else {
                0.0
            }
        }
        Event::Graduation => 0.0,
    }
}

/// Whether his story allows the event (minor bug 116: weddings while
/// married, a second youth camp, the same event twice at one age): a
/// wedding only while single and a divorce only while married (his story
/// keeps both), one youth camp of his own, and no event twice at one age.
fn can_happen(notes: &[String], e: Event, line: &str) -> bool {
    let wed = format!(" he {}.", Event::Wedding.words());
    let split = format!(" he {}.", Event::Divorce.words());
    let married =
        notes.iter().rev().find(|n| n.ends_with(&wed) || n.ends_with(&split)).is_some_and(|n| n.ends_with(&wed));
    let camp = format!(" he {}.", Event::Community.words());
    match e {
        Event::Wedding if married => false,
        Event::Divorce if !married => false,
        Event::Community if notes.iter().any(|n| n.ends_with(&camp)) => false,
        _ => !notes.iter().any(|n| n == line),
    }
}

/// Weekly: life happens to every pro, and to your own players at every level.
fn players_week(w: &mut World, d: Date) {
    let in_season_nfl = d > w.dates.nfl_kickoff && d <= w.dates.super_bowl;
    let offseason = !in_season_nfl;
    let seat = Team::seat(w);
    let mut mine: Vec<usize> = seat.map_or(Vec::new(), |t| t.roster(w));
    mine.sort_unstable();
    let all = [
        Event::Birth,
        Event::Wedding,
        Event::ParentIll,
        Event::Death,
        Event::Divorce,
        Event::MoneyTrouble,
        Event::Community,
        Event::Homesick,
    ];
    // Keyed rolls: found on all cores, in person order (world speed lane).
    use rayon::prelude::*;
    let hits: Vec<(usize, Event)> = (0..w.people.len())
        .into_par_iter()
        .with_min_len(4096)
        .filter_map(|i| {
            let p = &w.people[i];
            let pro = p.stage == Stage::Pro && p.pro.as_ref().is_some_and(|c| c.team.is_some());
            if !pro && mine.binary_search(&i).is_err() {
                return None;
            }
            let id = p.player.id as u64;
            for (k, &e) in all.iter().enumerate() {
                if e == Event::Wedding && !offseason {
                    continue;
                }
                let c = chance(e, p.player.age, pro) / 52.0;
                if c > 0.0 && super::roll(w, 0x11FE ^ (d.0 as u64) << 8 ^ k as u64, id) < c {
                    return Some((i, e));
                }
            }
            None
        })
        .collect();
    let year = w.year;
    for (i, e) in hits {
        let line = format!("At {} he {}.", w.people[i].player.age, e.words());
        if !can_happen(&w.people[i].notes, e, &line) {
            continue;
        }
        let id = w.people[i].player.id;
        let st = w.people[i].bg.stability;
        let swing = (1.0 + 0.05 * (10.0 - st) as f32).clamp(0.6, 1.5);
        talks::mood_event(w, id, Reason::LifeEvent, e.mood() * swing);
        // A death or a sick parent: the hard moment of every bond he has
        // with a coach working with him.
        super::bonds::life_event(w, id, e);
        let tells = super::bonds::tells_you(w, id);
        let p = &mut w.people[i];
        if e.mood() < 0.0 {
            p.bg.stability = (p.bg.stability - 0.5).max(1.0);
        } else if matches!(e, Event::Wedding | Event::Birth) {
            p.bg.stability = (p.bg.stability + 0.4).min(20.0);
        }
        p.note(line);
        // A player who trusts you tells you (topic 6), and so does one
        // whose bond with you is at "Trusts you" or more, whatever his
        // trust (coach and player bonds, section 7).
        let told = p.trust >= 0.55 || tells;
        w.folk.life.events.push(Happening { id, event: e, date: d, told });
        // Absences: a birth in season can cost a game; a funeral a few days.
        let away = match e {
            Event::Birth if in_season_nfl && super::roll(w, 0xB127, id as u64) < 0.35 => Some(6),
            Event::Death => Some(3),
            _ => None,
        };
        if let Some(days) = away {
            w.folk.out.push((id, d.add(days), format!("away: he {}", e.words())));
        }
        if mine.binary_search(&i).is_ok() && (told || matches!(e, Event::Birth | Event::Wedding | Event::Death)) {
            let text = format!("{} {}.", w.people[i].name, e.words());
            super::post_mine(w, d, Loudness::Small, false, "people: life", &text);
            super::note(w, "talk", player_link(w, i), format!("He {}.", e.words()), None);
        }
        match w.folk.life.years.iter_mut().find(|y| y.0 == year) {
            Some(y) => {
                y.1 += (e == Event::Birth) as u32;
                y.2 += (e == Event::Death) as u32;
            }
            None => w.folk.life.years.push((year, (e == Event::Birth) as u32, (e == Event::Death) as u32, 0)),
        }
    }
    let today = w.today;
    if w.logging() {
        w.log_dropped("life events", w.folk.life.events.iter().filter(|e| e.date.days_to(today) >= 150));
    }
    w.folk.life.events.retain(|e| e.date.days_to(today) < 150);
    if w.folk.life.events.len() > 1500 {
        let n = w.folk.life.events.len() - 1500;
        if w.logging() {
            w.log_dropped("life events", w.folk.life.events[..n].iter());
        }
        w.folk.life.events.drain(..n);
    }
}

/// Weekly: coaches' health (topic 13): the roll on your rules for every AI
/// head coach and coordinator (coach life lane CL7, `coach_life`), then
/// the old episodes leave the log.
fn coaches_week(w: &mut World, d: Date) {
    super::coach_life::health_week(w, d);
    let today = w.today;
    if w.logging() {
        w.log_dropped("health", w.folk.life.health.iter().filter(|e| e.date.days_to(today) >= 400));
    }
    w.folk.life.health.retain(|e| e.date.days_to(today) < 400);
}

/// How much his health pushes a coach toward retiring this winter (read by
/// the coaching carousel): a serious episode this year.
pub fn retire_push(w: &World, c: usize) -> f64 {
    w.folk.life.health.iter().filter(|e| e.coach == c && e.serious && e.date.year() >= w.year - 1).count().min(1) as f64
        * 0.6
}

/// A coach on leave today (the interim runs the team).
pub fn on_leave(w: &World, c: usize) -> Option<String> {
    w.folk
        .life
        .health
        .iter()
        .rev()
        .find(|e| e.coach == c && e.back.is_some_and(|b| b > w.today))
        .map(|e| e.what.clone())
}

// ---------------------------------------------------------------------------
// P3: second opinions and medical disputes.

/// A long injury to one of your players: he (or his agent or family) wants
/// a second opinion, or disputes the timeline (P3). The scans come in the
/// days after it happens, so only an injury of `FRESH_DAYS` or less that
/// keeps him out four weeks or more asks for a ruling, at every level: the
/// training room's own record of it (`doctor::chart`, `training.healing`).
/// It used to read only a pro's weeks out, and at a school a major injury
/// on last season's record near fall camp, long healed or not. World-wide,
/// the year's count of second opinions is kept for the league's story.
fn opinions_week(w: &mut World, d: Date) {
    let Some(team) = Team::run(w) else { return };
    let roster = team.roster(w);
    let year = w.year;
    for i in roster {
        let p = &w.people[i];
        let id = p.player.id;
        let fresh = w.training.healing.get(&id).is_some_and(|h| h.back > d && h.from.days_to(d) <= FRESH_DAYS);
        if !fresh {
            continue;
        }
        let days = doctor::chart(w, i).days;
        if days < 28 {
            continue;
        }
        if w.folk.scenes.iter().any(|s| s.kind == Kind::SecondOpinion && s.a == id as u64 && s.date.days_to(d) < 120) {
            continue;
        }
        let greed = p.player.personality.traits.z(Trait::Ego) + 0.5 * (1.0 - p.trust as f64);
        if super::roll(w, 0x2A0B ^ d.0 as u64, id as u64) > 0.35 + 0.25 * greed {
            continue;
        }
        let mut s = Scene::new(Kind::SecondOpinion, d, format!("{}'s injury", p.name));
        s.a = id as u64;
        s.c = days.div_ceil(7) as i64;
        s.stops = false;
        s.team = Some(team);
        s.place = "The training room".into();
        scene::add(w, s);
        match w.folk.life.opinions.iter_mut().find(|x| x.0 == year) {
            Some(x) => x.1 += 1,
            None => w.folk.life.opinions.push((year, 1)),
        }
    }
}

/// Days after an injury that its scans are still fresh enough for a ruling
/// on a second opinion. Proposed, not confirmed.
const FRESH_DAYS: i32 = 14;

/// The specialist's read (P3's sizes, unchanged): a quicker path on
/// `SPECIALIST_QUICKER` of looks (a week sooner), more than the scans showed
/// on the next `SPECIALIST_MORE` (two weeks longer), else he agrees.
const SPECIALIST_QUICKER: f64 = 0.2;
const SPECIALIST_MORE: f64 = 0.15;
const SPECIALIST_SOONER_WEEKS: i32 = 1;
const SPECIALIST_LONGER_WEEKS: i32 = 2;

/// A man rushed back is out this share of the days he has left (P3).
const RUSH_SHARE: (u32, u32) = (3, 4);

/// The days he is out if rushed back, from the days he has left.
fn rushed_days(days: u32) -> u32 {
    (days * RUSH_SHARE.0 / RUSH_SHARE.1).max(1)
}

/// His time out from today, at every level: a pro's days out
/// (`ProCareer.out_days`) and a school's training room (`training.hurt`,
/// which sits him out of practice and games). With `heal` the part itself
/// heals on the new day (`training.healing`, a specialist's new read);
/// without it he only plays again sooner, on a part not yet healed, which
/// goes again more easily (engine gaps item 17). Before, the second opinion
/// and rushing a man back changed only a pro's days, so at a school neither
/// moved his return.
fn set_out(w: &mut World, i: usize, days: u32, heal: bool) {
    let id = w.people[i].player.id;
    let today = w.today;
    let back = today.add(days.max(1) as i32);
    if let Some(c) = w.people[i].pro.as_mut() {
        c.out_for(days.max(1));
    }
    for h in w.training.hurt.iter_mut().filter(|h| h.id == id && h.until > today && h.kind.is_some()) {
        h.until = back;
    }
    if heal && let Some(h) = w.training.healing.get_mut(&id).filter(|h| h.back > today) {
        h.back = back;
    }
}

/// How likely the part is to go again on the day he plays again `days`
/// from today, in words: from the training room's own healing record
/// (`sim::Weak::healing`, engine gaps item 17).
fn return_risk(w: &World, id: u32, days: u32) -> String {
    let Some(h) = w.training.healing.get(&id) else { return "no record of the part".into() };
    let on = w.today.add(days as i32);
    match crate::game::sim::Weak::healing(h.kind, h.from.0, h.back.0, on.0) {
        Some(k) if k.rr >= 1.5 => {
            format!("about {} times as likely to go again as a healed one", (k.rr as f64).round() as u32)
        }
        Some(_) => "a little likelier to go again than a healed one".into(),
        None => "healed sound".into(),
    }
}

/// Who starts in his place while he is out: the man the game-day depth
/// chart (built without him) puts in a starting spot at his position who
/// wasn't a starter last season. None when he wasn't starting.
fn in_his_place(w: &World, i: usize) -> Option<String> {
    let p = &w.people[i];
    let pos = p.player.position;
    if p.last_role != Some(PlayingTime::Starter) {
        return Some(format!("He wasn't starting at {}, so the lineup stays as it is.", pos.name()));
    }
    let depth = w.seat_game_depth()?;
    let ids = &depth.iter().find(|(q, _)| *q == pos)?.1;
    let n = crate::game::roster::starters(pos).min(ids.len());
    let top: Vec<usize> = ids[..n].iter().filter(|&&x| x != p.player.id).filter_map(|&x| super::person(w, x)).collect();
    let next =
        top.iter().copied().find(|&j| w.people[j].last_role != Some(PlayingTime::Starter)).or(top.last().copied())?;
    Some(format!("While he is out, {} starts at {}.", player_link(w, next), pos.name()))
}

fn opinion_open(w: &mut World, s: &mut Scene) {
    let id = s.a as u32;
    let Some(i) = super::person(w, id) else {
        s.end();
        return;
    };
    s.who.push(Who::Player(id));
    let team = s.team.unwrap_or(Team::College(0));
    let chart = doctor::chart(w, i);
    if !chart.hurt() {
        s.narrate(format!("{} is cleared. There's nothing left to rule on.", player_link(w, i)));
        s.end();
        return;
    }
    let p = &w.people[i];
    let who =
        if p.pro.as_ref().is_some_and(|c| c.agent.is_some()) { "His agent" } else { super::talks::parent_word(w, i) };
    let trainer = super::cast::get(w, super::cast::CastRef::new(team, super::cast::Role::Trainer, 0));
    s.who.push(Who::Cast(trainer.r.token()));
    let est = doctor::estimate(w, team, id, chart.days);
    let rushed = rushed_days(est);
    let what = chart.kind.map_or("an injury".to_string(), |k| format!("a {}", k.name()));
    let operate = matches!(chart.kind, Some(InjuryKind::Acl | InjuryKind::Achilles));
    let plan = if operate { "The team's doctors want to operate now" } else { "The team's doctors have their plan" };
    let out = |d: u32| crate::game::sim::out_for(d as i32);
    let on = |d: u32| crate::calendar::date_text(w.today.add(d as i32));
    s.narrate(format!(
        "{} has the scans: {what} for {}, your {}. {plan}: out {}, back about {}. {who} wants an outside specialist to look at it first.",
        trainer.link(),
        player_link(w, i),
        p.player.position.name(),
        out(est),
        on(est),
    ));
    if let Some(line) = in_his_place(w, i) {
        s.narrate(line);
    }
    s.them(&trainer.name, "Our doctors are as good as anyone's. But if it buys his trust, I won't fight it.", None);
    let sooner = (est as i32 - 7 * SPECIALIST_SOONER_WEEKS).max(1) as u32;
    let longer = est + 7 * SPECIALIST_LONGER_WEEKS as u32;
    let plan_risk = return_risk(w, id, chart.days);
    let rush_risk = return_risk(w, id, rushed_days(chart.days));
    s.docs.push(Doc {
        title: "Your call".into(),
        note: "Time out is the medical staff's estimate. The risk is for the part on the day he plays again.".into(),
        cols: vec!["Choice".into(), "Out".into(), "Back about".into(), "When he returns".into(), "And".into()],
        rows: vec![
            DocRow {
                pid: None,
                cells: vec![
                    "Second opinion".into(),
                    format!("{}, or {} less or {} more", out(est), out(7), out(14)),
                    on(est),
                    plan_risk.clone(),
                    "His trust in you grows.".into(),
                ],
            },
            DocRow {
                pid: None,
                cells: vec![
                    "Our doctors' plan".into(),
                    out(est),
                    on(est),
                    plan_risk.clone(),
                    "He and his camp take it as a no.".into(),
                ],
            },
            DocRow {
                pid: None,
                cells: vec![
                    "Back early".into(),
                    out(rushed),
                    on(rushed),
                    rush_risk.clone(),
                    "Only if the trainer clears it. A second injury keeps him out longer than the first.".into(),
                ],
            },
        ],
    });
    s.pick(
        700,
        "Support the second opinion",
        "Second opinion",
        "warm",
        &format!(
            "His trust in you grows. Most often the specialist agrees: out {}. He may see a quicker path ({}) or find more ({}).",
            out(est),
            out(sooner),
            out(longer)
        ),
    );
    s.pick(
        701,
        "Our doctors make the call",
        "Our doctors' plan",
        "firm",
        &format!(
            "Out {}, back about {}; then the part is {plan_risk}. He and his camp take it as a no.",
            out(est),
            on(est)
        ),
    );
    s.pick(
        702,
        "Ask the trainer to bring him back early",
        "Back early",
        "fiery",
        &format!(
            "Out {}, back about {}, on a part {rush_risk}. A trainer with good judgment refuses.",
            out(rushed),
            on(rushed)
        ),
    );
}

fn opinion_answer(w: &mut World, s: &mut Scene, code: u32) {
    let id = s.a as u32;
    if super::person(w, id).is_none() {
        s.end();
        return;
    }
    let team = s.team.unwrap_or(Team::College(0));
    let line = match code {
        700 => second_opinion(w, id),
        701 => {
            let i = super::person(w, id).unwrap_or(0);
            let name = w.people[i].name.clone();
            w.people[i].trust = (w.people[i].trust - 0.06).max(0.0);
            talks::mood_event(w, id, Reason::Talk, -0.05);
            format!("{name} stays with the team's doctors, and isn't happy about it.")
        }
        _ => {
            let (cleared, line) = rush_back(w, team, id);
            if !cleared {
                let trainer = super::cast::get(w, super::cast::CastRef::new(team, super::cast::Role::Trainer, 0));
                s.them(&trainer.name, "No. Not with this injury. Put it on me if anyone asks.", None);
            }
            line
        }
    };
    s.outcome.push(line);
    s.end();
}

/// The outside specialist looks at him (P3's "support the second opinion";
/// live talks lane N5c asks it of the team doctor in words): his trust
/// grows, and the specialist may see a quicker path or more than the scans
/// showed. Returns the outcome in words.
pub(crate) fn second_opinion(w: &mut World, id: u32) -> String {
    let Some(i) = super::person(w, id) else { return String::new() };
    let name = w.people[i].name.clone();
    let u = super::roll(w, 0x2A0C, id as u64);
    w.people[i].trust = (w.people[i].trust + 0.08).min(1.0);
    let change = if u < SPECIALIST_QUICKER {
        -SPECIALIST_SOONER_WEEKS
    } else if u < SPECIALIST_QUICKER + SPECIALIST_MORE {
        SPECIALIST_LONGER_WEEKS
    } else {
        0
    };
    let days = doctor::chart(w, i).days;
    if days > 0 && change != 0 {
        set_out(w, i, (days as i32 + 7 * change).max(1) as u32, true);
    }
    match change {
        c if c < 0 => {
            format!("The specialist agreed and saw a quicker path: {name} is a week ahead of the first estimate.")
        }
        c if c > 0 => format!("The specialist found more than the scans showed: {name} needs another two weeks."),
        _ => format!("The specialist agreed with your doctors. {name} trusts the plan now."),
    }
}

/// Whether the team's medical staff would clear him early: a head trainer
/// with good judgment (14+) never rushes a man back (P3's rule).
pub fn would_rush(w: &World, team: Team) -> bool {
    super::cast::get(w, super::cast::CastRef::new(team, super::cast::Role::Trainer, 0)).judgement < 14.0
}

/// You push the medical staff to bring him back early (P3's "bring him
/// back early"; live talks lane N5c's pressure to clear a man). A trainer
/// with good judgment refuses and holds it against you a little; else he's
/// back in three quarters of the time, on a part not yet healed that goes
/// again more easily and for longer (engine gaps item 17, `sim::Weak`; the
/// story in `rushed_week`), and his mood follows his competitiveness.
/// Returns whether he was cleared and the outcome in words.
pub(crate) fn rush_back(w: &mut World, team: Team, id: u32) -> (bool, String) {
    let Some(i) = super::person(w, id) else { return (false, String::new()) };
    let name = w.people[i].name.clone();
    let trainer = super::cast::get(w, super::cast::CastRef::new(team, super::cast::Role::Trainer, 0));
    if !would_rush(w, team) {
        w.folk.mine.nudge(trainer.key(), -0.05);
        return (false, format!("{} refused to rush {name}. The timeline holds.", trainer.name));
    }
    let days = doctor::chart(w, i).days;
    if days > 0 {
        set_out(w, i, rushed_days(days), false);
    }
    w.folk.rushed.push((id, w.today));
    let comp = w.people[i].player.personality.competitiveness;
    talks::mood_event(w, id, Reason::Talk, if comp >= 14.0 { 0.04 } else { -0.08 });
    (true, format!("{name} will be back sooner than the doctors wanted. The risk is his, and yours."))
}

// ---------------------------------------------------------------------------
// P4: star player power.

/// A star on your team pushes for something (P4): the ball, a coordinator
/// out, a friend kept, a new deal. How hard he pushes reads his ego and his
/// mood; how much weight it carries reads his standing.
fn star_week(w: &mut World, d: Date) {
    let Some(team) = Team::run(w) else { return };
    if w.folk.scenes.iter().any(|s| s.kind == Kind::StarPower && s.date.days_to(d) < 45) {
        return;
    }
    let roster = team.roster(w);
    let star = roster
        .iter()
        .copied()
        .filter(|&i| {
            let p = &w.people[i];
            p.last_role == Some(PlayingTime::Starter)
                && p.player.personality.traits.get(Trait::Ego) >= 14.0
                && p.mood < -0.15
                && (p.stars >= 5
                    || p.pro.as_ref().is_some_and(|c| c.seasons.iter().any(|s| s.pro_bowl || s.all_pro > 0))
                    || p.player.position == crate::positions::Position::QB)
        })
        .max_by(|&a, &b| w.people[a].player.overall().total_cmp(&w.people[b].player.overall()));
    let Some(i) = star else { return };
    if super::roll(w, 0x57A2 ^ d.0 as u64, i as u64) > 0.3 {
        return;
    }
    let p = &w.people[i];
    let want = match crate::world::people::Why::from_u8(p.mood_why) {
        crate::world::people::Why::Money => 3,
        crate::world::people::Why::Role => 0,
        crate::world::people::Why::Coach | crate::world::people::Why::Losing => 1,
        _ => 0,
    };
    let mut s = Scene::new(Kind::StarPower, d, format!("{} wants a word", p.name));
    s.a = p.player.id as u64;
    s.b = want;
    s.stops = false;
    s.team = Some(team);
    s.place = "Your office, door closed".into();
    scene::add(w, s);
}

fn star_open(w: &mut World, s: &mut Scene) {
    let id = s.a as u32;
    let Some(i) = super::person(w, id) else {
        s.end();
        return;
    };
    s.who.push(Who::Player(id));
    let name = w.people[i].name.clone();
    let team = s.team.unwrap_or(Team::College(0));
    let oc = match team {
        Team::College(p) => w.programs[p].oc,
        Team::Nfl(t) => w.nfl[t].oc,
        Team::Other(f) => crate::world::pro::other::slot(w, f, crate::world::coach::Role::OffensiveCoordinator),
        Team::High(_) => None,
    };
    let (ask, line) = match s.b {
        1 => (
            match oc {
                Some(c) => format!("He wants {} gone, and he says the room agrees.", coach_link(w, c)),
                None => "He wants the offense changed, and he says the room agrees.".into(),
            },
            "With respect, Coach, this scheme isn't working and everybody in that room knows it.",
        ),
        3 => (
            "He wants a new deal, or he wants out.".into(),
            if matches!(team, Team::College(_)) {
                "I know what some guys in this room make, and I know what I make. Fix it, or I'll go somewhere that will."
            } else {
                "I've outplayed this contract. Either they pay me or I'd like to play somewhere that will."
            },
        ),
        _ => (
            "He wants the ball more, and a say in the game plan.".into(),
            "I'm the best player on this team. I need the ball in my hands when it matters.",
        ),
    };
    s.narrate(format!("{} closes the door behind him. {ask}", player_link(w, i)));
    s.them(&name, line, Some("He's said this to someone else first. You can tell.".into()));
    s.pick(
        800,
        "Give him what he wants",
        "Promise",
        "warm",
        "He's happy; the room sees one rule for the star and one for everyone else.",
    );
    s.pick(
        801,
        "Meet him halfway: a voice, not a veto",
        "Give something",
        "calm",
        "Some of what he wants, on your terms. Most stars take it.",
    );
    s.pick(
        802,
        "Tell him the team doesn't work that way",
        "Tell it straight",
        "firm",
        "The room respects it if you're consistent; he may go public or ask out.",
    );
}

fn star_answer(w: &mut World, s: &mut Scene, code: u32) {
    let id = s.a as u32;
    let Some(i) = super::person(w, id) else {
        s.end();
        return;
    };
    let team = s.team.or(Team::seat(w));
    let name = w.people[i].name.clone();
    let ego = w.people[i].player.personality.traits.z(Trait::Ego) as f32;
    match code {
        800 => {
            talks::mood_event(w, id, Reason::Talk, 0.25);
            w.people[i].trust = (w.people[i].trust + 0.1).min(1.0);
            if let Some(t) = team {
                for j in t.roster(w) {
                    if j != i {
                        w.people[j].trust = (w.people[j].trust - 0.012).max(0.0);
                    }
                }
            }
            if s.b == 3 {
                talks::promise(w, talks::PromiseTo::Player(id), talks::PromiseKind::Contract, 0);
            }
            w.folk.mine.hard = (w.folk.mine.hard - 0.1).max(-1.0);
            s.outcome.push(format!("{name} got his way. The room noticed."));
        }
        801 => {
            talks::mood_event(w, id, Reason::Talk, 0.1 - 0.05 * ego.max(0.0));
            w.people[i].trust = (w.people[i].trust + 0.04).min(1.0);
            s.outcome.push(format!("{name} took the middle ground, for now."));
        }
        _ => {
            talks::mood_event(w, id, Reason::Talk, -0.15 - 0.1 * ego.max(0.0));
            w.people[i].trust = (w.people[i].trust - 0.08).max(0.0);
            if let Some(t) = team {
                for j in t.roster(w) {
                    if j != i {
                        w.people[j].trust = (w.people[j].trust + 0.006).min(1.0);
                    }
                }
            }
            w.folk.mine.hard = (w.folk.mine.hard + 0.08).min(1.0);
            let public = super::roll(w, 0x57A3, id as u64) < 0.25 + 0.25 * ego.max(0.0) as f64;
            if public {
                let text =
                    format!("{name} went public with his frustration after a closed-door meeting with his head coach.");
                super::post_mine(w, w.today.add(2), Loudness::Medium, false, "people: star", &text);
                s.outcome.push(format!("You told {name} no. Two days later it was in the papers."));
            } else {
                s.outcome.push(format!("You told {name} no. He didn't like it, but he kept it in the building."));
            }
        }
    }
    s.end();
}

// ---------------------------------------------------------------------------
// Your own life (topic 13): family moments the calendar lands on.

fn home_week(w: &mut World, d: Date) {
    use super::your_people as yp;
    if w.career.is_none() || w.folk.life.home.last().is_some_and(|x| x.0.days_to(d) < 90) {
        return;
    }
    // Your people (lane CL2) in your game week: your anniversary when it
    // falls before the game (the stored wedding day), else a child's own
    // game the day before yours now and then.
    let Some(game) = crate::world::plans::next_game(w).map(|g| g.date).filter(|g| (1..=5).contains(&d.days_to(*g)))
    else {
        return;
    };
    let wed = yp::spouse(w).and_then(|s| s.married.map(|m| (s.first.clone(), m)));
    let anniversary = wed.and_then(|(name, m)| {
        let (_, mm, md) = m.parts();
        (1..=d.days_to(game)).map(|k| d.add(k)).find(|x| x.month() == mm && x.day() == md).map(|x| {
            let n = x.year() - m.year();
            let on = if x == game { "on game day".to_string() } else { format!("on {}", x.weekday().name()) };
            let years = if n == 1 { "one year".to_string() } else { format!("{n} years") };
            ("Your anniversary".to_string(), format!("You and {name} have been married {years} {on}, in game week."))
        })
    });
    let (title, about, b) = match anniversary {
        Some((t, a)) => (t, a, 1),
        None => {
            let Some(k) = yp::children(w).iter().find(|k| (8..=18).contains(&k.age_in(w.year))) else { return };
            let (name, age, his) = (k.first.clone(), k.age_in(w.year), yp::her_his(k.she));
            if super::roll(w, 0x40E3 ^ d.0 as u64, 1) > 0.06 {
                return;
            }
            let eve = game.add(-1);
            let when = if eve == d { "tonight".to_string() } else { format!("on {}", eve.weekday().name()) };
            (
                format!("{name}'s big night"),
                format!("{name} ({age}) has a game of {his} own {when}, the night before yours."),
                0,
            )
        }
    };
    let mut s = Scene::new(Kind::Family, d, title);
    s.stops = false;
    s.place = "At home".into();
    s.b = b;
    s.narrate(about);
    scene::add(w, s);
    w.folk.life.home.push((d, "asked".into()));
}

fn home_open(_w: &mut World, s: &mut Scene) {
    s.pick(
        850,
        "Be there. The staff can finish the game plan.",
        "Give something",
        "warm",
        "Four hours of your week go home. Your family remembers you came.",
    );
    s.pick(
        851,
        "Stay at the office. It's game week.",
        "Tell it straight",
        "calm",
        "The plan gets your eyes. Home gets a phone call.",
    );
}

fn home_answer(w: &mut World, s: &mut Scene, code: u32) {
    use super::your_people::{self as yp, Saw};
    let d = w.today;
    if code == 850 {
        let _ = talks::spend(w, 4.0);
        s.outcome.push(if s.b == 1 {
            "You were there. Nobody talked about football all night.".into()
        } else {
            "You were there. On the drive home nobody talked about football.".into()
        });
        w.folk.life.home.push((d, "went".into()));
        yp::remember(w, d, Saw::CameHome);
    } else {
        s.outcome.push(if s.b == 1 {
            "You called from the office. It wasn't the same.".into()
        } else {
            "You called from the office at halftime of their night. It wasn't the same.".into()
        });
        w.folk.life.home.push((d, "stayed".into()));
        yp::remember(w, d, Saw::StayedLate);
    }
    s.end();
}

// ---------------------------------------------------------------------------

pub(crate) fn open(w: &mut World, s: &mut Scene) {
    match s.kind {
        Kind::SecondOpinion => opinion_open(w, s),
        Kind::StarPower => star_open(w, s),
        // Your doctor's push (coach life CL1).
        Kind::Family if s.a == super::you::PUSH => super::you::push_open(w, s),
        // Your life's events (coach life CL4).
        Kind::Family if s.a == super::life_events::EVENT => super::life_events::open(w, s),
        // Your family in the program (coach life CL6).
        Kind::Family if s.a == super::program_family::TABLE => super::program_family::open(w, s),
        Kind::Family => home_open(w, s),
        _ => s.end(),
    }
}

pub(crate) fn answer(w: &mut World, s: &mut Scene, code: u32, _picked: &Pick) {
    match s.kind {
        Kind::SecondOpinion => opinion_answer(w, s, code),
        Kind::StarPower => star_answer(w, s, code),
        Kind::Family if s.a == super::you::PUSH => super::you::push_answer(w, s, code),
        Kind::Family if s.a == super::life_events::EVENT => super::life_events::answer(w, s, code),
        Kind::Family if s.a == super::program_family::TABLE => super::program_family::answer(w, s, code),
        Kind::Family => home_answer(w, s, code),
        _ => s.end(),
    }
}

pub(crate) fn hand(w: &mut World, s: &mut Scene) {
    match s.kind {
        Kind::SecondOpinion => {
            s.handed = Some("the medical staff".into());
            s.outcome.push("The medical staff arranged the second opinion. The timeline held.".into());
            if let Some(i) = super::person(w, s.a as u32) {
                w.people[i].trust = (w.people[i].trust + 0.03).min(1.0);
            }
        }
        Kind::StarPower => {
            s.handed = Some("nobody".into());
            s.outcome.push("You never got back to him. He took that as an answer.".into());
            talks::mood_event(w, s.a as u32, Reason::Talk, -0.12);
        }
        Kind::Family if s.a == super::you::PUSH => super::you::push_hand(w, s),
        Kind::Family if s.a == super::life_events::EVENT => super::life_events::hand(w, s),
        Kind::Family if s.a == super::program_family::TABLE => super::program_family::hand(w, s),
        Kind::Family => {
            s.handed = Some("nobody".into());
            s.outcome.push("The week got away from you.".into());
        }
        _ => {}
    }
}

/// Weekly: a player you brought back early who has since hurt the same
/// part again, told once: his note, his mood and the news. The re-injury
/// itself came in a game or a practice, since a part not yet healed goes
/// again more easily and for longer (engine gaps item 17, `sim::Weak`);
/// his time out came with it.
fn rushed_week(w: &mut World, d: Date) {
    let list = w.folk.rushed.clone();
    for (id, when) in list {
        let Some(h) = w.training.healing.get(&id).copied() else { continue };
        if !h.again || h.from < when || when.days_to(h.from) > 56 || h.from > d {
            continue;
        }
        let Some(i) = super::person(w, id) else { continue };
        w.folk.rushed.retain(|x| x.0 != id);
        let weeks = (h.from.days_to(h.back).max(1) as u32).div_ceil(7);
        let name = w.people[i].name.clone();
        let age = w.people[i].row_age();
        w.people[i].note(format!(
            "At {age} he was hurt again after coming back early ({weeks} {}).",
            super::noun(weeks, "week")
        ));
        talks::mood_event(w, id, Reason::Talk, -0.06);
        let link = player_link(w, i);
        super::post_mine(
            w,
            d,
            crate::calendar::Loudness::Medium,
            false,
            "Injury",
            &format!("{name} is hurt again after coming back early. He's out {weeks} more weeks."),
        );
        super::note(
            w,
            "injury",
            "Trainer".into(),
            format!("{link} re-injured the same area. Out {weeks} {}.", super::noun(weeks, "week")),
            None,
        );
    }
}

pub(crate) fn day(w: &mut World, d: Date) {
    match d.weekday() {
        Weekday::Thu => {
            players_week(w, d);
            rushed_week(w, d);
        }
        Weekday::Fri => coaches_week(w, d),
        // Sunday night: every AI head coach's and coordinator's week turns
        // on your rules (coach life lane CL7).
        Weekday::Sun => super::coach_life::week(w, d),
        Weekday::Wed if w.seat.is_some() => {
            opinions_week(w, d);
            star_week(w, d);
            home_week(w, d);
        }
        _ => {}
    }
    w.folk.rushed.retain(|x| x.1.days_to(d) < 120);
    w.folk.life.out.retain(|x| x.1 > d);
    let _ = Level::Nfl;
}
