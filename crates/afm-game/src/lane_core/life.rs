//! The You page (coach life lane CS1, `docs/design/coach-life.md`, item 9):
//! your three readings as bars (you know yourself), your evenings this week
//! with tonight and your staff's offer to take it, your weeks as they
//! turned, your partner and children as cards in words (you read them, you
//! don't see their numbers), what is coming, your health, your family in
//! the program and your life as a timeline. And the strip on Home: your
//! energy and your next night at home.
//!
//! It reads CL1-CL7's one store and moves nothing but tonight
//! (`you::home_tonight`, lane CL1's command). Nothing here reads your
//! coach's ratings. The look and every word are Claude's, proposed, not
//! confirmed.

use afm_engine::calendar::{Date, date_words_year, short_text, short_text_from};
use afm_engine::same::Same;
use afm_engine::text::upper_first;
use afm_engine::world::World;
use afm_engine::world::coach::{Employer, Role};
use afm_engine::world::folk::dating::{self, Stage};
use afm_engine::world::folk::life_events;
use afm_engine::world::folk::program_family;
use afm_engine::world::folk::you::{self, Night};
use afm_engine::world::folk::your_people::{self as yp, Ended, Kin, Lives, Other, Tie};
use afm_engine::world::front_office::market;
use serde_json::{Value, json};

use super::links;
use crate::views::{self, date_text};

/// The weeks the page draws: a year.
const WEEKS: usize = 52;
/// How far ahead the next night at home is looked for.
const AHEAD: i32 = 21;
/// What she remembers that the partner's card shows: the newest.
const REMEMBERS: usize = 4;

// ---------------------------------------------------------------------------
// The Home strip.

/// Home's strip: your energy as a bar and in words, tonight, your next
/// night at home, and whether your staff can take tonight. Null before your
/// readings are set (a career's first evening) or without a career.
pub fn strip(w: &World) -> Value {
    let Some((_, energy, _)) = you::readings(w) else { return Value::Null };
    let (key, words) = night_words(w, you::tonight(w));
    json!({
        "energy": energy,
        "energy_words": you::energy_words(energy),
        "low": energy < LOW_ENERGY,
        "tonight": { "key": key, "words": words },
        "next_home": next_home(w),
        "free": you::can_go_home(w),
        "out": out_line(w),
    })
}

/// "Go home tonight": your staff takes tonight's work (lane CL1). The
/// line it gives, and the strip as it stands now.
pub fn go_home(w: &mut World) -> Result<Value, String> {
    let text = you::home_tonight(w)?;
    Ok(json!({ "text": text, "strip": strip(w) }))
}

/// Energy below this reads low on the page and the strip (amber).
const LOW_ENERGY: f32 = 0.4;
/// Stress at or past this reads high (amber): under strain or worse.
const HIGH_STRESS: f32 = 0.55;
/// Home below this reads low (amber): strained or hard, or lonely alone.
const LOW_HOME: f32 = 0.4;

// ---------------------------------------------------------------------------
// The page.

/// The You page's whole view. Null without a career.
pub fn page(w: &World) -> Value {
    let Some(c) = w.career.as_ref() else { return Value::Null };
    let today = w.today;
    let town = dating::your_town(w);
    let lives = town.words(w);
    json!({
        "name": c.you.name,
        "age": c.you.age_on(today),
        "title": crate::lane_frontoffice::setup::title_line(w),
        "status": yp::status(w),
        "town": lives,
        "readings": readings(w),
        "weeks": weeks(w),
        "week": week(w),
        "tonight": tonight(w),
        "next_home": next_home(w),
        "out": out_line(w),
        "health": health(w),
        "people": people(w),
        "coming": coming(w),
        "program": program(w),
        "timeline": timeline(w),
    })
}

/// A reading's line: its bar (0-1), its words, whether it reads low, which
/// way the week is taking it and why it sits where it does.
fn reading(k: &str, name: &str, v: f32, words: &str, low: bool, toward: &str, why: String) -> Value {
    json!({ "k": k, "name": name, "v": v, "words": words, "low": low, "toward": toward, "why": why })
}

/// Your three readings, once set: stress (high is the worry), energy and
/// home (low is).
fn readings(w: &World) -> Value {
    let Some((s, e, h)) = you::readings(w) else { return Value::Null };
    let alone = !you::lives_with(w);
    let why = you::stress_why(w);
    let ahead = you::week_ahead(w);
    // Which way: where the week is taking it, against where it is.
    let way = |now: f32, then: f32, up: &'static str, down: &'static str| {
        if then > now + 0.015 {
            up
        } else if then < now - 0.015 {
            down
        } else {
            "Holding"
        }
    };
    let stress_toward = way(s, why.target, "Climbing", "Easing");
    let (energy_toward, home_toward) = match &ahead {
        Some((_, t)) => {
            (way(e, t.week.energy, "Coming back", "Wearing down"), way(h, t.week.at_home, "Getting better", "Slipping"))
        }
        None => ("Holding", "Holding"),
    };
    json!([
        reading(
            "stress",
            "Stress",
            s,
            you::stress_words(s),
            s >= HIGH_STRESS,
            stress_toward,
            stress_why_words(w, &why)
        ),
        reading("energy", "Energy", e, you::energy_words(e), e < LOW_ENERGY, energy_toward, energy_why(w, &ahead)),
        reading("home", "Home", h, you::home_words(h, alone), h < LOW_HOME, home_toward, home_why(w, alone, &ahead)),
    ])
}

/// What puts your stress where it settles, largest first, in words.
fn stress_why_words(w: &World, why: &you::StressWhy) -> String {
    if why.between {
        let mut s = "Between jobs: the job hunt is what weighs.".to_string();
        if why.home > 0.0 {
            s.push_str(" Home weighs on you too.");
        }
        return s;
    }
    let mut parts: Vec<(f32, String)> = vec![(why.job, job_words(w))];
    if why.season > 0.0 {
        parts.push((why.season, "the season".into()));
    }
    if why.losing > 0.0 {
        let you = w.career.as_ref().map(|c| c.coach);
        let rec = afm_engine::world::folk::Team::seat(w)
            .zip(you)
            .map(|(t, c)| afm_engine::world::folk::facts::coach_record(w, t, c))
            .map_or(String::new(), |(a, b)| format!(" ({a}-{b})"));
        parts.push((why.losing, format!("losing{rec}")));
    }
    if why.boss > 0.0 {
        let boss = views::mine(w).map(|t| afm_engine::text::lower(super::people::boss(w, t).1));
        let who = boss.map_or("your boss".to_string(), |b| format!("your {b}"));
        parts.push((why.boss, if why.hot { "a seat gone hot".into() } else { format!("{who} losing faith") }));
    }
    if why.home > 0.0 {
        let alone = !you::lives_with(w);
        parts.push((why.home, if alone { "the dates going badly".into() } else { "a strained home".into() }));
    }
    parts.sort_by(|a, b| b.0.same_cmp(&a.0));
    let list: Vec<String> = parts.into_iter().map(|p| p.1).collect();
    let mut s = format!("What weighs: {}.", join(&list));
    if why.out {
        s.push_str(" Out resting, you carry half of it.");
    }
    s
}

/// The job's own weight, in words: "the job itself" by its level.
fn job_words(w: &World) -> String {
    let Some(j) = market::your_job(w) else { return "the job itself".into() };
    let level = match j.employer {
        Employer::Nfl(_) => "an NFL",
        Employer::College(p) => match w.programs[p].division {
            afm_engine::world::data::Division::FBS => "an FBS",
            afm_engine::world::data::Division::FCS => "an FCS",
            _ => "a college",
        },
        Employer::Other(_) => "a pro",
        Employer::HighSchool(_) => "a high school",
    };
    let role = match j.role {
        Role::HeadCoach => "head coach's",
        Role::OffensiveCoordinator | Role::DefensiveCoordinator => "coordinator's",
        Role::PositionCoach(_) => "position coach's",
    };
    format!("{level} {role} job")
}

/// The week behind your energy: its hours and where its nights go.
fn energy_why(w: &World, ahead: &Option<(Vec<(Date, Night)>, you::Turn)>) -> String {
    let Some((_, t)) = ahead.as_ref().filter(|_| you::readings(w).is_some()) else { return String::new() };
    let wk = t.week;
    let mut nights = vec![count(wk.office as u32, "late night", "late nights")];
    nights.push(count(wk.home as u32, "night at home", "nights at home"));
    if wk.road > 0 {
        nights.push(count(wk.road as u32, "night on the road", "nights on the road"));
    }
    if wk.team > 0 {
        nights.push(count(wk.team as u32, "night with the team", "nights with the team"));
    }
    if wk.out > 0 {
        nights.push(count(wk.out as u32, "night out", "nights out"));
    }
    format!("This week: {:.0} hours in the building, {}.", wk.hours, join(&nights))
}

/// Home's why: how the household feels and the nights you give it against
/// what it needs (two in season, four out); living alone, how it's going
/// with the person you're seeing.
fn home_why(w: &World, alone: bool, ahead: &Option<(Vec<(Date, Night)>, you::Turn)>) -> String {
    if alone {
        return match dating::seeing(w) {
            Some(s) if s.stage != Stage::Met => {
                format!("You live alone, and you're seeing {}. {}.", s.her.first, dating::feel_words(s))
            }
            _ => "You live alone.".into(),
        };
    }
    let mood = w.career.as_ref().map_or("", |c| market::family_mood_words(c.family.mood));
    let mut s = format!("The family: {}.", afm_engine::text::lower_first(mood));
    if let Some((_, t)) = ahead {
        let need = t.need.round() as u32;
        s.push_str(&format!(
            " This week: {}; home needs {need}.",
            count(t.week.home as u32, "night at home", "nights at home")
        ));
    }
    s
}

/// Your weeks as they turned, the newest `WEEKS`, oldest first: the
/// readings for the lines, the hours and nights for the table.
fn weeks(w: &World) -> Value {
    let Some(c) = w.career.as_ref() else { return json!([]) };
    let alone = !you::lives_with(w);
    let l = &c.life;
    let from = l.weeks.len().saturating_sub(WEEKS);
    let today = w.today;
    let rows: Vec<Value> = l.weeks[from..]
        .iter()
        .map(|x| {
            json!({
                "week": short_text_from(x.monday, today),
                "short": short_text(x.monday),
                "stress": x.stress,
                "energy": x.energy,
                "home": x.at_home,
                "stress_words": you::stress_words(x.stress),
                "energy_words": you::energy_words(x.energy),
                "home_words": you::home_words(x.at_home, alone),
                "hours": x.hours.round(),
                "late": x.office,
                "at_home": x.home,
                "road": x.road,
                "team": x.team,
                "out": x.out,
            })
        })
        .collect();
    json!(rows)
}

/// This week's nights, Monday to Sunday: kept, tonight and as they stand
/// to come, with the week's hours and late nights.
fn week(w: &World) -> Value {
    let Some((nights, t)) = you::week_ahead(w) else { return Value::Null };
    let today = w.today;
    let days: Vec<Value> = nights
        .iter()
        .map(|&(d, n)| {
            let (key, words) = night_words(w, n);
            json!({
                "day": d.weekday().short(),
                "date": short_text(d),
                "key": key,
                "words": words,
                "home": n.home(),
                "past": d < today,
                "today": d == today,
            })
        })
        .collect();
    json!({
        "days": days,
        "hours": t.week.hours.round(),
        "late": t.week.office,
        "at_home": t.week.home,
        "need": if you::lives_with(w) { Some(t.need.round() as u32) } else { None },
    })
}

/// A night's key and words: a date night names her.
fn night_words(w: &World, n: Night) -> (&'static str, String) {
    let words = match n {
        Night::Date => match dating::seeing(w) {
            Some(s) => format!("Out with {}", s.her.first),
            None => match yp::spouse(w) {
                Some(p) => format!("Out with {}", p.first),
                None => n.words().to_string(),
            },
        },
        _ => n.words().to_string(),
    };
    (n.key(), words)
}

/// Tonight: where it goes, and whether your staff can take its work.
fn tonight(w: &World) -> Value {
    if you::readings(w).is_none() {
        return Value::Null;
    }
    let (key, words) = night_words(w, you::tonight(w));
    json!({
        "key": key,
        "words": words,
        "free": you::can_go_home(w),
        "cost": format!("Your staff takes the night's work: {:.0} hours off this week's film.", you::NIGHT_HOURS),
    })
}

/// Your next night at home, as the nights ahead stand: "Tonight",
/// "Tomorrow", a weekday this week or next, or a day further on.
fn next_home(w: &World) -> Value {
    if you::readings(w).is_none() {
        return Value::Null;
    }
    let today = w.today;
    match you::ahead(w, AHEAD).into_iter().find(|x| x.1.home()) {
        Some((d, _)) => {
            let k = today.days_to(d);
            let when = match k {
                0 => "Tonight".to_string(),
                1 => "Tomorrow".to_string(),
                2..=6 => d.weekday().name().to_string(),
                _ => short_text_from(d, today),
            };
            json!({ "when": when, "date": date_text(d), "in": k })
        }
        None => {
            json!({ "when": format!("Not in the next {} weeks", AHEAD / 7), "date": Value::Null, "in": Value::Null })
        }
    }
}

/// Out on your doctor's orders (or for your family): back on the day, and
/// who has your team's games.
fn out_line(w: &World) -> Value {
    let Some(o) = you::out_now(w) else { return Value::Null };
    let back = date_text(o.back);
    let mut text = if o.family {
        format!("You're home with your family. Back at work {back}.")
    } else {
        format!("You're out on your doctor's orders. Back at work {back}.")
    };
    if let Some(s) = you::your_stand_in(w) {
        text.push_str(&format!(" {} has the team's games.", links::coach(s, &w.coaches[s].name)));
    }
    json!({ "text": text, "back": back })
}

/// Your health, newest first: what happened, and what you told your
/// doctor when he warned you.
fn health(w: &World) -> Value {
    let Some(c) = w.career.as_ref() else { return json!([]) };
    let rows: Vec<Value> = c
        .life
        .health
        .iter()
        .rev()
        .map(|e| {
            let answer = match e.answer.as_deref() {
                Some("rest") => Some("You did as he said."),
                Some("coach") => Some("You told him you're coaching."),
                Some("step down") => Some("You stepped away for your health."),
                Some("none") => Some("You never gave him an answer."),
                _ if e.kind == 2 => Some("He's waiting on your answer."),
                _ => None,
            };
            json!({ "date": date_text(e.date), "what": e.what, "answer": answer })
        })
        .collect();
    json!(rows)
}

// ---------------------------------------------------------------------------
// Your people, in words.

/// Your people as cards: your partner or the person you're seeing, your
/// children, your parents and hers, old friends, and the people before.
fn people(w: &World) -> Value {
    let Some(p) = yp::people(w) else { return Value::Null };
    let today = w.today;
    let year = today.year();
    let mut cards: Vec<Value> = Vec::new();
    if let Some(s) = &p.partner {
        cards.push(partner_card(w, s));
    } else if let Some(s) = &p.seeing {
        cards.push(seeing_card(w, s));
    }
    // Your son on a roster (lane CL6): his place among your children.
    let son = w.career.as_ref().and(w.legacy.hs.son);
    for (k, ch) in p.children.iter().enumerate() {
        let age = ch.age_in(year).max(0);
        let parent = match ch.other {
            Other::Former(i) => p.formers.get(i as usize).map(|x| (x.first.clone(), x.she)),
            Other::Partner => None,
        };
        let lives = match ch.lives {
            Lives::Home if age > 18 => None,
            Lives::Home => Some("Lives with you.".to_string()),
            Lives::Shared => Some("Half the time with you.".to_string()),
            Lives::Away => Some(match &parent {
                Some((n, _)) => format!("Lives with {n}; with you on visits."),
                None => "Lives with the other parent; with you on visits.".to_string(),
            }),
        };
        let mut lines = vec![school_words(age).to_string()];
        lines.extend(lives);
        if let Some((_, id)) = son.filter(|x| x.0 as usize == k) {
            lines.extend(plays_at(w, id));
        }
        if let Some(b) = next_birthday(ch.born, today).filter(|d| today.days_to(*d) <= 30) {
            lines.push(format!("Turns {} on {}.", b.year() - ch.born.year(), short_text(b)));
        }
        cards.push(json!({
            "kind": "child",
            "who": if ch.she { "Your daughter" } else { "Your son" },
            "name": format!("{} {}", ch.first, ch.last),
            "age": age,
            "lines": lines,
        }));
    }
    let elders = |yours: bool| -> Vec<Value> {
        p.elders
            .iter()
            .filter(|e| e.yours == yours)
            .map(|e| {
                let line = match e.died {
                    Some(d) => format!("Died in {}.", d.year()),
                    None => {
                        let age = afm_engine::calendar::born::age_on(e.born, today);
                        let mut s = format!("{age}, in {}.", e.place.words(w));
                        if e.failing.is_some() {
                            s.push_str(" In failing health.");
                        }
                        s
                    }
                };
                json!({ "who": upper_first(e.kin.words()), "name": format!("{} {}", e.first, e.last), "line": line, "alive": e.died.is_none() })
            })
            .collect()
    };
    let mine = elders(true);
    if !mine.is_empty() {
        let raised = p.elders.iter().any(|e| e.yours && !matches!(e.kin, Kin::Mother | Kin::Father));
        cards.push(json!({ "kind": "elders", "who": if raised { "The people who raised you" } else { "Your parents" }, "list": mine }));
    }
    let hers = elders(false);
    if !hers.is_empty() {
        let first = p
            .partner
            .as_ref()
            .map(|s| s.first.clone())
            .or_else(|| p.formers.last().map(|f| f.first.clone()))
            .unwrap_or_default();
        cards.push(json!({ "kind": "elders", "who": format!("{first}'s parents"), "list": hers }));
    }
    if !p.friends.is_empty() {
        let list: Vec<Value> = p
            .friends
            .iter()
            .map(|x| {
                let who = match x.tie {
                    Tie::Teammate => "Old teammate",
                    Tie::Home => "Friend from home",
                };
                let now = match x.record.and_then(|id| w.formers.get(id)) {
                    Some(f) => format!("{}.", f.now(w)),
                    None => x.work.map_or(String::new(), |j| format!("{} {}.", x.first, j.words())),
                };
                let line = [format!("{}.", upper_first(&x.how)), format!("Lives in {}.", x.place.words(w)), now]
                    .into_iter()
                    .filter(|s| !s.is_empty() && s != ".")
                    .collect::<Vec<_>>()
                    .join(" ");
                json!({ "who": who, "name": format!("{} {}", x.first, x.last), "line": line, "alive": true })
            })
            .collect();
        cards.push(json!({ "kind": "friends", "who": "Old friends", "list": list }));
    }
    let mut before: Vec<Value> = p
        .formers
        .iter()
        .map(|f| {
            let line = match (f.how, f.married) {
                (Ended::Died, Some(m)) => format!("Married in {}. {} died in {}.", m.year(), upper_first(yp::she_he(f.she)), f.ended.year()),
                (Ended::Divorced, Some(m)) => format!("Married in {}, divorced in {}.", m.year(), f.ended.year()),
                (_, _) => format!("Together until {}.", f.ended.year()),
            };
            json!({ "who": if f.married.is_some() { if f.she { "Your former wife" } else { "Your former husband" } } else { "A partner before" }, "name": format!("{} {}", f.first, f.last), "line": line, "alive": f.how != Ended::Died })
        })
        .collect();
    before.extend(p.dated.iter().rev().take(4).map(|x| {
        let line = format!(
            "{} {} to {}. {}.",
            if x.together { "Together from" } else { "Dated from" },
            short_text_from(x.met, today),
            short_text_from(x.ended, today),
            upper_first(&x.why)
        );
        json!({ "who": if x.engaged { "Engaged once" } else { "Dated" }, "name": format!("{} {}", x.first, x.last), "line": line, "alive": true })
    }));
    if !before.is_empty() {
        cards.push(json!({ "kind": "before", "who": "Before", "list": before }));
    }
    json!({ "status": yp::status(w), "cards": cards })
}

/// Where your son plays, with his page: his college once he has one,
/// else his high school.
fn plays_at(w: &World, id: u32) -> Option<String> {
    let p = &w.people[w.person_at(id)?];
    let team = match p.college {
        Some(c) => w.program_name(c).to_string(),
        None => w.school_name(p.hs).to_string(),
    };
    Some(format!("Plays at {team}: {}.", links::player(id, &p.name)))
}

/// Your partner's card: who she is, where she's from, how you met, the
/// wedding, her work, what's on the way, a hard stretch, and what she
/// remembers of you lately, in her words.
fn partner_card(w: &World, s: &yp::Partner) -> Value {
    let today = w.today;
    let who = match (s.married.is_some(), s.engaged.is_some(), s.she) {
        (true, _, true) => "Your wife",
        (true, _, false) => "Your husband",
        (false, true, true) => "Your fiancée",
        (false, true, false) => "Your fiancé",
        _ => "Your partner",
    };
    let mut lines = vec![format!("From {}. You met {}, in {}.", s.from.words(w), s.how.words(), s.met.year())];
    match (s.married, life_events::wedding(w)) {
        (Some(m), _) => lines.push(format!("Married {}.", date_words_year(m))),
        (None, Some(d)) if d >= today => lines.push(format!("The wedding is {}.", date_words_year(d))),
        _ => {}
    }
    lines.push(match s.work {
        Some(j) => format!("{} {}.", s.first, j.words()),
        None => format!("{} doesn't work outside the home.", s.first),
    });
    if let Some(e) = life_events::expecting(w) {
        let who = if e.you { "You're".to_string() } else { format!("{} is", s.first) };
        let twins = if e.twins { " Twins." } else { "" };
        lines.push(format!("{who} expecting. The baby is due {}.{twins}", date_words_year(e.due)));
    }
    if let Some(r) = yp::people(w).and_then(|p| p.events.rough).filter(|r| r.judge >= today) {
        let what = match r.answer {
            1 => " You're going to counseling together.",
            2 => " You promised to be home more.",
            3 => " You told her it's the job.",
            _ => "",
        };
        lines.push(format!("A hard stretch at home since {}.{what}", short_text_from(r.from, today)));
    }
    let remembers: Vec<Value> = s
        .memory
        .iter()
        .rev()
        .take(REMEMBERS)
        .map(
            |m| json!({ "date": short_text_from(m.date, today), "text": m.saw.words(w), "warm": m.saw.weight() > 0.0 }),
        )
        .collect();
    json!({
        "kind": "partner",
        "who": who,
        "name": s.full(),
        "age": s.age_on(today),
        "lines": lines,
        "remembers": remembers,
        "her": yp::her_his(s.she),
    })
}

/// The person you're seeing: where it stands and how it's going, in what
/// you can read from her.
fn seeing_card(w: &World, s: &dating::Seeing) -> Value {
    let today = w.today;
    let mut lines = vec![format!("From {}.", s.her.from.words(w)), format!("{}.", s.story)];
    if s.stage != Stage::Met {
        lines.push(format!("{}.", dating::feel_words(s)));
    }
    if s.dates > 0 {
        lines.push(count(u32::from(s.dates), "date so far", "dates so far").to_string() + ".");
    }
    if let Some(d) = s.next.filter(|d| *d >= today) {
        lines.push(format!("Next date: {}.", date_text(d)));
    }
    let remembers: Vec<Value> = s
        .her
        .memory
        .iter()
        .rev()
        .take(REMEMBERS)
        .map(
            |m| json!({ "date": short_text_from(m.date, today), "text": m.saw.words(w), "warm": m.saw.weight() > 0.0 }),
        )
        .collect();
    json!({
        "kind": "partner",
        "who": dating::stage_words(s),
        "name": s.her.full(),
        "age": s.her.age_on(today),
        "lines": lines,
        "remembers": remembers,
        "her": yp::her_his(s.her.she),
    })
}

// ---------------------------------------------------------------------------
// What's coming, the program, the timeline.

/// What's coming in your life, soonest first: the next date, the
/// wedding, the anniversary, your partner's and your children's birthdays
/// inside a month and a baby due.
fn coming(w: &World) -> Value {
    let today = w.today;
    let mut rows: Vec<(Date, String, &str)> = Vec::new();
    if let Some(s) = dating::seeing(w)
        && let Some(d) = s.next.filter(|d| *d >= today)
    {
        let first = if s.stage == Stage::Asked { "A first date" } else { "A date" };
        rows.push((d, format!("{first} with {}.", s.her.first), "date"));
    }
    if let Some(d) = life_events::wedding(w).filter(|d| *d >= today) {
        let her = yp::partner(w).map_or(String::new(), |p| format!(" to {}", p.first));
        rows.push((d, format!("Your wedding{her}."), "wedding"));
    }
    if let Some(m) = yp::spouse(w).and_then(|p| p.married) {
        let next = next_birthday(m, today);
        if let Some(d) = next {
            let n = d.year() - m.year();
            let night = if life_events::anniversary_night(w, d) {
                " The night is free for it."
            } else if you::ahead(w, today.days_to(d) + 1).last().is_some_and(|x| !x.1.rest()) {
                " The job has the night."
            } else {
                ""
            };
            rows.push((d, format!("Your {} anniversary.{night}", ordinal(n)), "anniversary"));
        }
    }
    if let Some(p) = yp::partner(w)
        && let Some(d) = next_birthday(p.born, today).filter(|d| today.days_to(*d) <= 30)
    {
        rows.push((d, format!("{}'s birthday.", p.first), "birthday"));
    }
    if let Some(e) = life_events::expecting(w).filter(|e| e.due >= today) {
        rows.push((e.due, if e.twins { "The twins are due.".into() } else { "The baby is due.".into() }, "baby"));
    }
    for ch in yp::children(w) {
        if let Some(d) = next_birthday(ch.born, today).filter(|d| today.days_to(*d) <= 30) {
            rows.push((d, format!("{} turns {}.", ch.first, d.year() - ch.born.year()), "birthday"));
        }
    }
    rows.sort_by_key(|x| x.0);
    let out: Vec<Value> = rows
        .into_iter()
        .map(|(d, text, kind)| json!({ "date": date_text(d), "in": today.days_to(d), "text": text, "kind": kind }))
        .collect();
    json!(out)
}

/// Your family in the program (lane CL6): the spouses' circle, Thanksgiving,
/// the official visits' dinners at your house, your son on a roster.
fn program(w: &World) -> Value {
    let Some(p) = yp::people(w) else { return Value::Null };
    let today = w.today;
    let pr = &p.program;
    let her = program_family::at_home(w).map(|s| (s.first.clone(), s.she));
    // The circle's day only when the game lived it: one you came into
    // before the career (or before lane CL6) is dated a year back as
    // settled, a day nobody saw.
    let started = w.career.as_ref().map_or(today, |c| c.started);
    let circle = pr.circle.as_ref().map(|c| {
        let place = if c.town.is_empty() { "town".to_string() } else { c.town.clone() };
        let who = her.as_ref().map_or_else(|| "Your family".to_string(), |h| h.0.clone());
        let friend = match &her {
            Some((_, she)) if c.friend => format!(" {} has a friend there.", upper_first(yp::she_he(*she))),
            _ => String::new(),
        };
        if c.since >= started {
            format!(
                "{who} has been part of the staff families' circle in {place} since {}.{friend}",
                short_text_from(c.since, today)
            )
        } else {
            format!("{who} is part of the staff families' circle in {place}.{friend}")
        }
    });
    let table = pr.table.map(|(y, k)| {
        let where_ = match k {
            0 => "at your house",
            1 => "at your staff's homes",
            _ => "at the team meal",
        };
        format!("Thanksgiving {y}: the players who couldn't get home ate {where_}.")
    });
    let dinners: Vec<Value> = pr
        .dinners
        .iter()
        .rev()
        .take(6)
        .map(|d| {
            let name = w.person_at(d.kid).map_or("A recruit".to_string(), |i| links::player(d.kid, &w.people[i].name));
            let how = match d.share {
                s if s >= 0.2 => "A warm evening",
                s if s > -0.2 => "An easy evening",
                _ => "A stiff evening",
            };
            json!({ "date": short_text_from(d.day, today), "who": name, "how": how })
        })
        .collect();
    let son = program_family::son(w)
        .and_then(|id| plays_at(w, id))
        .map(|t| format!("Your son: {}", afm_engine::text::lower_first(&t)));
    if circle.is_none() && table.is_none() && dinners.is_empty() && son.is_none() {
        return Value::Null;
    }
    json!({ "circle": circle, "table": table, "dinners": dinners, "son": son })
}

/// Your life as a timeline, newest year first: what the family log kept
/// since your career began (moves, the engagement and the wedding, births,
/// losses, a hard stretch, Thanksgiving), your health, your first day and
/// each job you took, the people you dated, and from your people's own
/// dates what came before the career; each year with the job you held.
fn timeline(w: &World) -> Value {
    let Some(c) = w.career.as_ref() else { return json!([]) };
    let today = w.today;
    let started = c.started;
    let mut items: Vec<(Date, String, &str)> = c.family.log.iter().map(|(d, t)| (*d, t.clone(), "family")).collect();
    for e in &c.life.health {
        items.push((e.date, e.what.clone(), "health"));
    }
    let logged = |d: Date, items: &[(Date, String, &str)]| items.iter().any(|x| x.0 == d);
    let mut store: Vec<(Date, String, &str)> = Vec::new();
    if let Some(p) = yp::people(w) {
        if let Some(s) = &p.partner {
            store.push((s.met, format!("You met {} {}.", s.first, s.how.words()), "family"));
            if let Some(d) = s.engaged {
                store.push((d, format!("You and {} got engaged.", s.first), "family"));
            }
            if let Some(d) = s.married {
                store.push((d, format!("You married {}.", s.first), "family"));
            }
        }
        for f in &p.formers {
            if let Some(m) = f.married {
                store.push((m, format!("You married {}.", f.first), "family"));
            }
            store.push((
                f.ended,
                match f.how {
                    Ended::Died => format!("{} died.", f.first),
                    Ended::Divorced => format!("You and {} divorced.", f.first),
                    Ended::Parted => format!("You and {} parted.", f.first),
                },
                "family",
            ));
        }
        for ch in &p.children {
            store.push((ch.born, format!("{} was born.", ch.first), "family"));
        }
        // Her parents are your partner's, or the last partner before.
        let theirs = p.partner.as_ref().map(|s| s.she).or_else(|| p.formers.last().map(|f| f.she)).unwrap_or(true);
        for e in &p.elders {
            if let Some(d) = e.died {
                let whose = if e.yours {
                    "Your"
                } else if theirs {
                    "Her"
                } else {
                    "His"
                };
                store.push((d, format!("{whose} {} {} died.", e.kin.words(), e.first), "family"));
            }
        }
        // The people you dated since the career began: met and parted.
        for x in &p.dated {
            store.push((x.met, format!("You met {} {}.", x.first, x.how.words()), "dating"));
            store.push((
                x.ended,
                format!("It ended with {}: {}.", x.first, afm_engine::text::lower_first(&x.why)),
                "dating",
            ));
        }
        if let Some(s) = &p.seeing {
            store.push((s.her.met, format!("You met {} {}.", s.her.first, s.her.how.words()), "dating"));
            if let Some(d) = s.together {
                store.push((d, format!("You and {} said it's just the two of you.", s.her.first), "dating"));
            }
        }
    }
    // Before the career only the store knows; after it, the log has the day
    // in its own words, so the store adds only what it didn't keep.
    for x in store {
        if x.0 <= today && (x.0 < started || !logged(x.0, &items)) {
            items.push(x);
        }
    }
    // Your career's first day with the job you started in, and each job you
    // took after it on the day the job market's log kept.
    let jobs = jobs_held(w);
    let y0 = started.year();
    let first = jobs.iter().filter(|j| j.from <= y0 + 1 && j.to.is_none_or(|t| y0 <= t)).max_by_key(|j| j.from);
    if let Some(j) = first {
        let at = if j.team.is_empty() { String::new() } else { format!(" at {}", j.team) };
        items.push((started, format!("Your first day as {}{at}.", afm_engine::text::lower(&j.role)), "career"));
    }
    for (d, t) in &c.market.log {
        if let Some(rest) = t.strip_prefix("Took the ") {
            items.push((*d, format!("You took the {rest}"), "career"));
        }
    }
    items.retain(|x| x.0 <= today);
    items.sort_by_key(|x| std::cmp::Reverse(x.0));
    items.dedup_by(|a, b| a.0 == b.0 && a.1 == b.1);
    let mut years: Vec<Value> = Vec::new();
    let mut at = 0;
    while at < items.len() {
        let y = items[at].0.year();
        let mut rows = Vec::new();
        while at < items.len() && items[at].0.year() == y {
            let (d, t, k) = &items[at];
            rows.push(json!({ "date": short_text(*d), "text": t, "kind": k }));
            at += 1;
        }
        let job = jobs.iter().rev().find(|j| j.from <= y && j.to.is_none_or(|t| y <= t)).map(Held::line);
        years.push(json!({ "year": y, "job": job, "rows": rows }));
    }
    json!(years)
}

/// A job you held, for the timeline: its first and last season (none for
/// the one you hold), the role's title and the team's link.
struct Held {
    from: i32,
    to: Option<i32>,
    role: String,
    team: String,
}

impl Held {
    /// "Head coach, Oklahoma": a year's label.
    fn line(&self) -> String {
        if self.team.is_empty() { self.role.clone() } else { format!("{}, {}", self.role, self.team) }
    }
}

/// Your jobs, oldest first: the ones you finished and the one you hold.
fn jobs_held(w: &World) -> Vec<Held> {
    let Some(c) = w.career.as_ref() else { return Vec::new() };
    let co = &w.coaches[c.coach];
    let held = |from: i32, to: Option<i32>, e: Employer, role: String| Held {
        from,
        to,
        role,
        team: views::employer_ref(e).map_or_else(String::new, |t| links::team(w, t)),
    };
    let mut out: Vec<Held> =
        co.history.iter().map(|s| held(s.from, Some(s.to), s.employer, market::role_title(s.role))).collect();
    if let Some(j) = co.job {
        let title = market::title_of(w, c.coach).unwrap_or_else(|| market::role_title(j.role));
        out.push(held(j.first_season(), None, j.employer, title));
    }
    out
}

// ---------------------------------------------------------------------------
// Words.

fn count(n: u32, one: &str, many: &str) -> String {
    match n {
        0 => format!("no {many}"),
        1 => format!("1 {one}"),
        _ => format!("{n} {many}"),
    }
}

/// "a, b and c".
fn join(list: &[String]) -> String {
    match list {
        [] => String::new(),
        [a] => a.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

fn ordinal(n: i32) -> String {
    let suffix = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{suffix}")
}

/// The next time a day of the year comes round, today included (a birthday,
/// an anniversary); 29 February on the 28th in other years.
fn next_birthday(born: Date, today: Date) -> Option<Date> {
    let (_, m, d) = born.parts();
    let on = |y: i32| {
        let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
        if (m, d) == (2, 29) && !leap { Date::ymd(y, 2, 28) } else { Date::ymd(y, m, d) }
    };
    let this = on(today.year());
    let next = if this >= today { this } else { on(today.year() + 1) };
    (next > born).then_some(next)
}

/// A child's school in words, by age this calendar year (the setup page's
/// own words).
fn school_words(age: i32) -> &'static str {
    match age {
        i32::MIN..=4 => "Not in school yet.",
        5 => "In kindergarten.",
        6..=10 => "In elementary school.",
        11..=13 => "In middle school.",
        14 => "A freshman in high school.",
        15 => "A sophomore in high school.",
        16 => "A junior in high school.",
        17 => "A senior in high school.",
        18..=22 => "College age.",
        _ => "Grown up.",
    }
}

#[cfg(test)]
#[path = "life_tests.rs"]
mod tests;
