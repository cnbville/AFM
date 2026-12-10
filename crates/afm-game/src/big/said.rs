//! What each big command does, in words (big actions, lane A1): what
//! happens, to whom, what it costs and whether it can be taken back. The
//! numbers are the ones the screens already show beside the move (the cap
//! sheet's dead money, the trainer's word on injured reserve, a cut's
//! cost), read from the same functions, so the confirm and the screen
//! never disagree. Wording is proposed, not confirmed.

use afm_engine::world::folk::{self, scene, talks};
use afm_engine::world::front_office::college::{self as fc, VisitKind};
use afm_engine::world::front_office::{finder, market, nfl, redshirt, reserve, walk_ons};
use afm_engine::world::scouting::{live, own};
use afm_engine::world::{Stage, World};
use serde_json::Value;

/// One confirm's words.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Said {
    /// The question: "Cut Jake Moore?"
    pub title: String,
    /// What happens, to whom.
    pub what: String,
    /// What it costs (money, a pick, trust), or empty.
    pub cost: String,
    /// Whether it can be taken back.
    pub back: String,
    /// The button's words.
    pub ok: String,
    /// The promises it would break, each in words (custom promises PW1,
    /// `folk::parts::warn`): "It breaks your word to Marcus Hill: ...".
    pub word: Vec<String>,
}

fn said(title: String, what: impl Into<String>, cost: impl Into<String>, back: &str, ok: &str) -> Option<Said> {
    Some(Said { title, what: what.into(), cost: cost.into(), back: back.into(), ok: ok.into(), word: Vec::new() })
}

const FINAL: &str = "It can't be taken back.";

fn num(a: &Value, k: &str) -> Option<u64> {
    a.get(k).and_then(|v| v.as_u64().or_else(|| v.as_str().and_then(|s| s.parse().ok())))
}

fn id(a: &Value) -> Option<u32> {
    num(a, "id").map(|v| v as u32)
}

fn flag(a: &Value, k: &str) -> bool {
    a.get(k).and_then(Value::as_bool).unwrap_or(false)
}

fn ids(a: &Value) -> Vec<u32> {
    a.get("ids")
        .and_then(Value::as_array)
        .map_or(Vec::new(), |v| v.iter().filter_map(Value::as_u64).map(|x| x as u32).collect())
}

/// A player's name, or "him" when the id names nobody (the command then
/// says why on its own).
fn name(w: &World, id: Option<u32>) -> String {
    id.and_then(|id| folk::person(w, id)).map_or_else(|| "him".into(), |i| w.people[i].name.clone())
}

fn coach(w: &World, c: Option<u64>) -> String {
    c.and_then(|c| w.coaches.get(c as usize)).map_or_else(|| "him".into(), |c| c.name.clone())
}

fn club(w: &World, t: Option<u64>) -> String {
    t.and_then(|t| w.nfl.get(t as usize)).map_or_else(|| "other club".into(), |c| c.name.to_string())
}

/// Money in the screens' words: $1.2M, $350k.
fn money(v: f64) -> String {
    let a = v.abs();
    let s = if a >= 1e6 { format!("${:.1}M", a / 1e6) } else { format!("${}k", (a / 1e3).round()) };
    if v < 0.0 { format!("-{s}") } else { s }
}

fn noun(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

// --- The college desk ------------------------------------------------------------------------

pub fn recruit_offer(w: &World, a: &Value) -> Option<Said> {
    said(
        format!("Offer {} a scholarship?", name(w, id(a))),
        "The offer goes out today. He and his family hear it, and so do the schools after him.",
        short(w, id(a)).unwrap_or_default(),
        "You can pull it later, but a pulled offer costs you with him and his high school coach.",
        "Offer him",
    )
}

/// Your staff's word on a recruit who can't sign with you as things stand
/// (hands-on lane J17), or None.
fn short(w: &World, id: Option<u32>) -> Option<String> {
    let i = id.and_then(|id| folk::person(w, id))?;
    crate::lane_frontoffice::college::cant_sign(w, i)
}

/// What you give a recruit who can't sign with you as things stand: your
/// staff say so first, and nothing is asked for anyone else (hands-on lane
/// J17). `title` is the question, `what` what happens.
fn heed(w: &World, id: Option<u32>, title: String, what: &str, ok: &str) -> Option<Said> {
    let why = short(w, id)?;
    said(title, what, why, "You can change it later.", ok)
}

/// A visit set for a recruit under the academic line.
pub fn visit_set(w: &World, a: &Value) -> Option<Said> {
    let (k, _) = visit_words(a, None);
    heed(
        w,
        id(a),
        format!("Set {}'s {k}?", name(w, id(a))),
        "He and his family come on the date you picked, and your staff's time goes with it.",
        "Set it",
    )
}

/// An NIL promise to a recruit under the academic line (a promise cleared
/// asks nothing).
pub fn recruit_promise(w: &World, a: &Value) -> Option<Said> {
    if a.get("nil").is_none_or(Value::is_null) && a.get("coll").is_none_or(Value::is_null) {
        return None;
    }
    heed(
        w,
        id(a),
        format!("Promise {} NIL money?", name(w, id(a))),
        "He and his family weigh your number from today.",
        "Promise it",
    )
}

/// Your own time on a recruit under the academic line (taking it back asks
/// nothing).
pub fn recruit_priority(w: &World, a: &Value) -> Option<Said> {
    if !a.get("on").and_then(Value::as_bool).unwrap_or(true) {
        return None;
    }
    heed(
        w,
        id(a),
        format!("Give {} your own time?", name(w, id(a))),
        "You recruit him yourself from today, and that time comes out of your week.",
        "Give it",
    )
}

pub fn recruit_offer_many(w: &World, a: &Value) -> Option<Said> {
    let n = ids(a).len();
    if n == 1 {
        return recruit_offer(w, &serde_json::json!({ "id": ids(a)[0] }));
    }
    // Those of them your staff say can't sign as things stand (lane J17).
    let under: Vec<String> =
        ids(a).into_iter().filter(|&id| short(w, Some(id)).is_some()).map(|id| name(w, Some(id))).collect();
    let cost = match under.len() {
        0 => String::new(),
        1 => format!(
            "Your staff: {} is under the NCAA's academic line today. As things stand he can't sign with you.",
            under[0]
        ),
        k => format!(
            "Your staff: {k} of them are under the NCAA's academic line today ({}). As things stand they can't sign with you.",
            under.join(", ")
        ),
    };
    said(
        format!("Offer {} a scholarship?", noun(n, "recruit", "recruits")),
        "Each offer goes out today. The recruits and their families hear it, and so do the schools after them.",
        cost,
        "You can pull them later, but a pulled offer costs you with him and his high school coach.",
        "Offer them",
    )
}

/// Whether an offer you'd pull is the old staff's, free in your fresh start.
fn free(w: &World, id: u32) -> bool {
    w.front_office.college.board.iter().find(|t| t.id == id).is_some_and(|t| fc::free_pull(w, t))
}

/// The pull's words, as the screens had them (`pullWords`).
fn pull_words(free: bool, n: usize) -> (String, &'static str) {
    if free {
        (
            if n == 1 { "Pull the old staff's offer?".into() } else { format!("Pull {n} of the old staff's offers?") },
            "Your fresh start is on: a new staff resets the board it inherits, so it costs you nothing with the recruit, his family or his high school coach. A commitment goes with its offer.",
        )
    } else {
        (
            if n == 1 { "Pull the offer?".into() } else { format!("Pull {n} offers?") },
            "A committed recruit's commitment goes with it, and his high school coach remembers.",
        )
    }
}

pub fn recruit_pull(w: &World, a: &Value) -> Option<Said> {
    let id = id(a)?;
    // A commitment your class has no place for (J16): pulling his offer is
    // telling him so.
    if !free(w, id) && afm_engine::world::front_office::class_places::over(w).contains(&id) {
        return said(
            format!("Tell {} there's no place for him?", name(w, Some(id))),
            "You call him and his family: the class has no place left for him, his commitment ends and he is free to sign elsewhere. Heard from you now, with time to find another school, it costs you half what it would on signing day with his family and his high school coach.",
            "",
            FINAL,
            "Tell him",
        );
    }
    let (title, what) = pull_words(free(w, id), 1);
    let title = title.replace("offer?", &format!("offer to {}?", name(w, Some(id))));
    said(title, what, "", FINAL, "Pull it")
}

pub fn recruit_pull_many(w: &World, a: &Value) -> Option<Said> {
    let ids = ids(a);
    if ids.is_empty() {
        return None;
    }
    let (title, what) = pull_words(ids.iter().all(|&id| free(w, id)), ids.len());
    said(title, what, "", FINAL, if ids.len() == 1 { "Pull it" } else { "Pull them" })
}

pub fn recruit_reset(w: &World, a: &Value) -> Option<Said> {
    let keep = flag(a, "keep_commits");
    let out = fc::inherited_out(w);
    let commits = out.iter().filter(|x| x.1).count();
    let n = if keep { out.len() - commits } else { out.len() };
    let commit_words = if keep {
        "The commitments stay. ".to_string()
    } else if commits > 0 {
        format!(
            "{} with {}. ",
            noun(commits, "commitment goes", "commitments go"),
            if commits == 1 { "its offer" } else { "their offers" }
        )
    } else {
        String::new()
    };
    said(
        if n == 1 { "Pull the old staff's offer?".into() } else { format!("Pull the old staff's {n} offers?") },
        format!(
            "{commit_words}Your fresh start is on: a new staff resets the board, so it costs you nothing. They leave your board; Find recruits still has every one of them."
        ),
        "",
        FINAL,
        "Pull them",
    )
}

pub fn chain_sign(w: &World, a: &Value) -> Option<Said> {
    let id = id(a)?;
    let r = w.front_office.chain.recs.iter().find(|r| r.id == id)?;
    let who = name(w, Some(id));
    if r.pull {
        let (_, what) = pull_words(free(w, id), 1);
        said(format!("Sign off on pulling {who}'s offer?"), what, "", FINAL, "Pull it")
    } else {
        said(
            format!("Sign off on an offer to {who}?"),
            format!(
                "{} recommended him. The offer goes out today, and he and his family hear it.",
                coach(w, Some(r.coach as u64))
            ),
            short(w, Some(id)).unwrap_or_default(),
            "You can pull it later, but a pulled offer costs you with him and his high school coach.",
            "Offer him",
        )
    }
}

pub fn chain_sign_all(w: &World, _: &Value) -> Option<Said> {
    let today = w.today;
    let waiting: Vec<_> = w
        .front_office
        .chain
        .recs
        .iter()
        .filter(|r| r.answer == afm_engine::world::front_office::chain::Answer::Waiting && r.ready <= today)
        .collect();
    let pulls = waiting.iter().filter(|r| r.pull).count();
    let offers = waiting.len() - pulls;
    let what = match (offers, pulls) {
        (o, 0) => format!("{} go out today.", noun(o, "offer", "offers")),
        (0, p) => format!("{} pulled today.", noun(p, "offer is", "offers are")),
        (o, p) => format!("{} go out and {} pulled today.", noun(o, "offer", "offers"), noun(p, "is", "are")),
    };
    said(
        "Sign the whole list?".into(),
        what,
        "",
        "An offer can be pulled later, at a cost with the recruit; a pull can't be taken back.",
        "Sign them all",
    )
}

/// A visit you set: its kind's name and its day.
fn visit_words(a: &Value, set: Option<afm_engine::calendar::Date>) -> (String, String) {
    let kind = a.get("kind").and_then(Value::as_str).and_then(VisitKind::from_key);
    let k = kind.map_or("visit".to_string(), |k| afm_engine::text::lower(k.name()));
    (k, set.map_or(String::new(), |d| format!(" on {}", afm_engine::calendar::date_words(d))))
}

pub fn visit_cancel(w: &World, a: &Value) -> Option<Said> {
    let id = id(a)?;
    let kind = a.get("kind").and_then(Value::as_str).and_then(VisitKind::from_key);
    let set = w.front_office.college.visits.iter().find(|v| v.id == id && Some(v.kind) == kind).map(|v| v.date);
    let (k, on) = visit_words(a, set);
    said(
        format!("Call off {}'s {k}?", name(w, Some(id))),
        format!("The {k}{on} is off, and he and his family hear it today."),
        "",
        "To see him again you set a new one, if the calendar still allows it.",
        "Call it off",
    )
}

pub fn portal_offer(w: &World, a: &Value) -> Option<Said> {
    said(
        format!("Offer {} a spot?", name(w, id(a))),
        "The offer goes out today. He hears it, and so does every school after him.",
        "",
        "You can pull it later, but a pulled offer costs you with him.",
        "Offer him",
    )
}

pub fn portal_pull(w: &World, a: &Value) -> Option<Said> {
    said(
        format!("Pull your offer to {}?", name(w, id(a))),
        "He hears it today. If he committed to you, his commitment goes with it.",
        "",
        FINAL,
        "Pull it",
    )
}

pub fn portal_visit_cancel(w: &World, a: &Value) -> Option<Said> {
    let (k, _) = visit_words(a, None);
    said(
        format!("Call off {}'s {k}?", name(w, id(a))),
        format!("The {k} is off, and he hears it today."),
        "",
        "To see him again you set a new one, if the calendar still allows it.",
        "Call it off",
    )
}

pub fn college_cut(w: &World, a: &Value) -> Option<Said> {
    let id = id(a)?;
    let what = fc::cut_words(w, id).unwrap_or_else(|_| "He's off your roster today.".into());
    said(format!("Cut {}?", name(w, Some(id))), what, "", FINAL, "Cut him")
}

/// Seeing a man today asks only when his hour is another man's: that man's
/// talk moves to a later day (the portal's opening day, J8).
pub fn portal_day_see(w: &World, a: &Value) -> Option<Said> {
    let id = id(a)?;
    let how = afm_engine::world::portal_day::seeing(w, id).ok()?;
    let other = how.bumps?;
    let when = afm_engine::world::portal_day::talk_day(w, id)?;
    said(
        format!("See {} today?", name(w, Some(id))),
        format!(
            "He takes the {} hour. {}'s talk moves to {}.",
            afm_engine::calendar::zone::clock(how.at),
            name(w, Some(other)),
            afm_engine::calendar::date_text(when)
        ),
        "Your six hours today are all held.",
        "You can move either man back the same way.",
        "See him today",
    )
}

/// Letting a man go: no talk, and he decides tomorrow.
pub fn portal_day_go(w: &World, a: &Value) -> Option<Said> {
    let id = id(a)?;
    let who = name(w, Some(id));
    said(
        format!("Let {who} go?"),
        "You won't hold his talk. He decides tomorrow morning, and nothing you could have said will reach him.",
        "He asked for your time and had none of it: a little of his trust.",
        "It can't be taken back.",
        "Let him go",
    )
}

pub fn college_scholarship(w: &World, a: &Value) -> Option<Said> {
    let id = id(a)?;
    let what = walk_ons::scholarship_words(w, id).unwrap_or_else(|_| "He goes on scholarship today.".into());
    said(format!("Put {} on scholarship?", name(w, Some(id))), what, "", FINAL, "Put him on scholarship")
}

pub fn tryout_keep(w: &World, a: &Value) -> Option<Said> {
    said(
        format!("Keep {} as a walk-on?", name(w, id(a))),
        "He joins your roster today as a walk-on.",
        "",
        "Letting him go later is a cut.",
        "Keep him",
    )
}

pub fn redshirt_set(w: &World, a: &Value) -> Option<Said> {
    let id = id(a)?;
    let on = a.get("on").and_then(Value::as_bool).unwrap_or(true);
    let who = name(w, Some(id));
    let r = redshirt::read(w, id).ok();
    let (games, four) = r.as_ref().map_or((0, false), |r| (r.games, r.four));
    let what = if on {
        let played = if games > 0 {
            format!("He has played {}. ", noun(games as usize, "game", "games"))
        } else {
            String::new()
        };
        format!(
            "{played}{}",
            if four { "He can play four games in all and keep the year." } else { "Any game now costs him the year." }
        )
    } else if four {
        "Four games or fewer and he still keeps his redshirt year; a fifth costs it.".to_string()
    } else {
        "His first game costs his redshirt year.".to_string()
    };
    if on {
        said(format!("Redshirt {who}?"), what, "", "You can play him later, on the same rule.", "Redshirt him")
    } else {
        said(format!("Play {who}?"), what, "", "Once the year is spent it can't be taken back.", "Play him")
    }
}

pub fn hs_pitch(w: &World, a: &Value) -> Option<Said> {
    said(
        format!("Talk to {}'s family about your school?", name(w, id(a))),
        "They decide by the June transfer season.",
        "Most state associations bar recruiting. In Texas an athletic transfer sits out a year. If it comes out, your school forfeits the games he played and you are suspended for a year.",
        "What you said can't be unsaid.",
        "Make the pitch",
    )
}

pub fn eval_athlete(w: &World, a: &Value) -> Option<Said> {
    let key = num(a, "key")?;
    let who = own::athletes(w).into_iter().find(|x| x.key == key);
    let (n, sport) = who.map_or(("him".to_string(), "his sport".to_string()), |x| {
        (x.name.clone(), afm_engine::text::lower(own::SPORTS[x.sport].0))
    });
    said(
        format!("Ask {n} to come out for football?"),
        format!("If he says yes, he joins your roster today and plays less {sport}."),
        "",
        "You ask each athlete once a year.",
        "Ask him",
    )
}

pub fn outside_sign(w: &World, a: &Value) -> Option<Said> {
    let key = num(a, "key")?;
    let n = afm_engine::world::scouting::outside::list(w)
        .into_iter()
        .find(|x| x.key == key)
        .map_or_else(|| "him".to_string(), |x| x.name);
    let club = w.seat.and_then(|s| s.nfl_team).is_some();
    said(
        format!("Sign {n}?"),
        if club {
            "He signs to your practice squad today."
        } else {
            "He signs with you today and joins your roster as a freshman."
        },
        "",
        "Letting him go later is a release.",
        "Sign him",
    )
}

// --- The NFL desk -----------------------------------------------------------------------------

fn pro_index(w: &World, a: &Value) -> Option<usize> {
    id(a).and_then(|id| folk::person(w, id)).filter(|&i| w.people[i].stage == Stage::Pro)
}

pub fn fo_offer(w: &World, a: &Value) -> Option<Said> {
    let who = name(w, id(a));
    let years = num(a, "years");
    let total = a.get("total").and_then(Value::as_f64);
    let cost = match (years, total) {
        (Some(y), Some(t)) => {
            format!("{} over {}, on your cap from the day he signs.", money(t), noun(y as usize, "year", "years"))
        }
        _ => "His money goes on your cap from the day he signs.".into(),
    };
    said(
        format!("Make {who} this offer?"),
        "If he says yes, he signs today on these terms.",
        cost,
        "A signed deal can't be taken back: cutting him later leaves dead money.",
        "Make the offer",
    )
}

pub fn fo_tag(w: &World, a: &Value) -> Option<Said> {
    let what = a.get("kind").and_then(Value::as_str).unwrap_or("franchise");
    let i = pro_index(w, a);
    let price = i.map(|i| nfl::tag_prices(w, i)).map(|(f, e, t)| match what {
        "exclusive" => e,
        "transition" => t,
        _ => f,
    });
    let tag = if what == "exclusive" { "exclusive franchise".to_string() } else { what.to_string() };
    said(
        format!("Put the {tag} tag on {}?", name(w, id(a))),
        match what {
            "transition" => {
                "He's yours for one more year at the tag's price. Another club can sign him to an offer sheet; you get the right to match it, and no picks if you don't."
            }
            "exclusive" => "He's yours for one more year at the tag's price, and no other club can talk to him.",
            _ => {
                "He's yours for one more year at the tag's price. Another club can sign him to an offer sheet; you can match it or take two first-round picks."
            }
        },
        price.map_or(String::new(), |p| format!("About {} on this year's cap, in full.", money(p))),
        "You can rescind it: before the new league year it's withdrawn; after, he's a free agent.",
        "Tag him",
    )
}

pub fn fo_tender(w: &World, a: &Value) -> Option<Said> {
    use afm_engine::world::pro::money::{self as pm, Tender};
    let level = a.get("level").and_then(Value::as_str).unwrap_or("original");
    let who = name(w, id(a));
    let c = pro_index(w, a).and_then(|i| w.people[i].pro.as_deref());
    let year = w.year;
    let own = c.and_then(|c| c.contract.as_ref()).map_or(0.0, |k| k.cap_hit(year - 1));
    let erfa = level == "erfa" || c.is_some_and(|c| c.accrued < 3);
    let (price, what) = if erfa {
        (
            c.map(|c| pm::minimum(year, c.credited)),
            "An exclusive-rights tender: he can't talk to other clubs, and he's yours for one more year.",
        )
    } else {
        let tend = match level {
            "first" => Tender::First,
            "second" => Tender::Second,
            "original" if c.is_some_and(|c| c.draft.is_some()) => Tender::Original,
            _ => Tender::RightOfFirstRefusal,
        };
        (
            Some(pm::tender_price(year, tend).max(own * 1.1)),
            match tend {
                Tender::First => {
                    "A one-year tender. Another club can sign him to an offer sheet; you can match it or take its first-round pick."
                }
                Tender::Second => {
                    "A one-year tender. Another club can sign him to an offer sheet; you can match it or take its second-round pick."
                }
                Tender::Original => {
                    "A one-year tender. Another club can sign him to an offer sheet; you can match it or take a pick in the round he was drafted."
                }
                _ => {
                    "A one-year tender. Another club can sign him to an offer sheet; you can match it, and if you don't you get nothing."
                }
            },
        )
    };
    said(
        format!("Tender {who}?"),
        what,
        price.map_or(String::new(), |p| format!("{} on your cap the moment it's placed.", money(p))),
        "You can rescind it: before the new league year it's withdrawn; after, he's a free agent.",
        "Tender him",
    )
}

pub fn fo_rescind(w: &World, a: &Value) -> Option<Said> {
    let before = w.today < w.dates.league_year.date;
    said(
        format!("Rescind {}'s tag or tender?", name(w, id(a))),
        if before {
            "It's withdrawn today, before the new league year opens."
        } else {
            "He's off your roster today: an unrestricted free agent any club can sign."
        },
        "",
        FINAL,
        "Rescind it",
    )
}

pub fn fo_restructure(w: &World, a: &Value) -> Option<Said> {
    let voids = num(a, "voids").unwrap_or(0);
    said(
        format!("Restructure {}'s deal?", name(w, id(a))),
        format!(
            "His base salary above the minimum becomes a signing bonus spread over the years left{}.",
            if voids > 0 { format!(" and {} void years", voids) } else { String::new() }
        ),
        "Room on this year's cap; more on later caps.",
        FINAL,
        "Restructure",
    )
}

pub fn fo_release(w: &World, a: &Value) -> Option<Said> {
    let june1 = flag(a, "june1");
    let cap = pro_index(w, a).and_then(|i| crate::lane_frontoffice::nfl::cap_moves(w, i));
    let f = |k: &str| cap.as_ref().and_then(|c| c[k].as_f64()).unwrap_or(0.0);
    let cost = if cap.is_none() {
        String::new()
    } else if june1 {
        format!(
            "{} dead now, {} next year. Saves {} this year once June 1 passes.",
            money(f("dj")),
            money(f("dj2")),
            money(f("sj"))
        )
    } else {
        let s = f("saves");
        format!(
            "{} dead money; {} {} this year.",
            money(f("dead")),
            if s >= 0.0 { "saves" } else { "costs" },
            money(s.abs())
        )
    };
    said(
        format!("Release {}{}?", name(w, id(a)), if june1 { " with the post-June 1 designation" } else { "" }),
        "He's off your roster today, free to sign with any club.",
        cost,
        FINAL,
        "Release him",
    )
}

/// One side of a trade in words: its players and picks.
fn side(w: &World, a: &Value, players: &str, picks: &str) -> String {
    let mut out: Vec<String> = a
        .get(players)
        .and_then(Value::as_array)
        .map_or(Vec::new(), |v| v.iter().filter_map(Value::as_u64).map(|id| name(w, Some(id as u32))).collect());
    if let Some(v) = a.get(picks).and_then(Value::as_array) {
        for p in v {
            let (y, r) = (p.get("year").and_then(Value::as_i64), p.get("round").and_then(Value::as_u64));
            if let (Some(y), Some(r)) = (y, r) {
                out.push(format!("a {y} round {r} pick"));
            }
        }
    }
    if out.is_empty() { "nothing".into() } else { out.join(", ") }
}

pub fn fo_trade_propose(w: &World, a: &Value) -> Option<Said> {
    let other = club(w, num(a, "team"));
    said(
        format!("Propose this trade to the {other}?"),
        format!(
            "If they say yes, it's done today: you give {} and get {}.",
            side(w, a, "give_players", "give_picks"),
            side(w, a, "get_players", "get_picks")
        ),
        "Every player in it comes with his contract and its cap money.",
        "A trade can't be taken back.",
        "Propose it",
    )
}

pub fn fo_call(w: &World, a: &Value) -> Option<Said> {
    if !flag(a, "yes") {
        return None;
    }
    let call = w.front_office.trades.calls.get(num(a, "k")? as usize)?;
    let picks: Vec<String> = call.picks.iter().map(|p| format!("a {} round {} pick", p.year, p.round)).collect();
    said(
        format!("Trade {} to the {}?", name(w, Some(call.player)), w.nfl[call.buyer].name),
        format!(
            "It's done today: he goes with his contract, and you get {}.",
            if picks.is_empty() { "what they offered".into() } else { picks.join(", ") }
        ),
        "",
        "A trade can't be taken back.",
        "Make the trade",
    )
}

pub fn tf_accept(w: &World, a: &Value) -> Option<Said> {
    said(
        format!("Take the {}'s offer?", club(w, num(a, "club"))),
        "The deal closes: your player goes to them with his contract, and their package comes to you.",
        "",
        "A trade can't be taken back.",
        "Take it",
    )
}

/// New terms after the physical: taking them closes the deal; walking
/// away moves nothing.
pub fn tf_revised(w: &World, a: &Value) -> Option<Said> {
    if !flag(a, "yes") {
        return None;
    }
    let shop = w.front_office.trades.shop.as_ref();
    let who = name(w, shop.map(|s| s.player));
    let to = club(w, shop.and_then(|s| s.closing.as_ref()).map(|c| c.club as u64));
    said(
        format!("Take the {to}'s new terms for {who}?"),
        format!(
            "The deal closes today on the terms they set after his physical: {who} goes to them with his contract."
        ),
        "",
        "A trade can't be taken back.",
        "Take the terms",
    )
}

/// A salary dump: priced at the other club's walk-away, so it is done on
/// the spot, with what you send along and what it does to your cap.
pub fn tf_dump(w: &World, a: &Value) -> Option<Said> {
    let who = name(w, id(a));
    let to = club(w, num(a, "club"));
    let d = id(a)
        .and_then(|i| finder::dumps(w, i).ok())
        .and_then(|(_, ds)| ds.into_iter().find(|d| Some(d.club as u64) == num(a, "club")));
    let mut with: Vec<String> = Vec::new();
    let mut cost = String::new();
    if let Some(d) = &d {
        with.extend(d.picks.iter().map(|p| format!("a {} round {} pick", p.year, p.round)));
        if d.paydown > 0.0 {
            with.push(format!("{} of his pay", money(d.paydown)));
        }
        if let Some(b) = d.back {
            with.push(format!("{} comes back to you with his deal", name(w, Some(b))));
        }
        cost = format!("{} in dead money this year, and {} off your cap.", money(d.dead), money(d.saved));
    }
    let with = if with.is_empty() { String::new() } else { format!("; with him: {}", with.join(", ")) };
    said(
        format!("Trade {who} to the {to}?"),
        format!("They said yes at this price, so it's done today: {who} goes to them with his contract{with}."),
        cost,
        "A trade can't be taken back.",
        "Make the trade",
    )
}

/// A club's picks tonight for one of your players, during the draft.
pub fn tf_night(w: &World, a: &Value) -> Option<Said> {
    let who = name(w, id(a));
    let to = club(w, num(a, "club"));
    let o = id(a)
        .and_then(|i| finder::night_offers(w, i).ok())
        .and_then(|os| os.into_iter().find(|o| Some(o.club as u64) == num(a, "club")));
    let slots = o.map_or_else(
        || "their picks".to_string(),
        |o| o.slots.iter().map(|s| format!("pick {}", s + 1)).collect::<Vec<_>>().join(" and "),
    );
    said(
        format!("Trade {who} to the {to} for {slots}?"),
        format!("It's done tonight: {who} joins them with his contract, and {slots} in this draft are yours."),
        "",
        "A trade can't be taken back.",
        "Make the trade",
    )
}

pub fn fo_sign_squad(w: &World, a: &Value) -> Option<Said> {
    said(
        format!("Sign {} to your practice squad?", name(w, id(a))),
        "He joins your practice squad today at the squad's weekly pay.",
        "",
        "Letting him go later is a release.",
        "Sign him",
    )
}

pub fn fo_sign_up(w: &World, a: &Value) -> Option<Said> {
    said(
        format!("Sign {} to your active roster?", name(w, id(a))),
        "He moves up from your practice squad today on a contract of his own.",
        "His pay counts on your cap from today.",
        "Sending him back down means waivers, where any club can claim him.",
        "Sign him up",
    )
}

pub fn ir_place(w: &World, a: &Value) -> Option<Said> {
    let id = id(a)?;
    let what = reserve::place_words(w, id).unwrap_or_default();
    said(format!("Put {} on injured reserve?", name(w, Some(id))), what, "", "", "Place him")
}

pub fn ir_back(w: &World, a: &Value) -> Option<Said> {
    let id = id(a)?;
    let what = reserve::activate_words(w, id).unwrap_or_default();
    said(format!("Bring {} back from injured reserve?", name(w, Some(id))), what, "", "", "Bring him back")
}

// --- The draft rooms -------------------------------------------------------------------------

fn pick_no(w: &World) -> String {
    w.scouting.live.as_ref().map_or(String::new(), |l| format!(" with pick {}", l.run.next))
}

pub fn draft_pick(w: &World, a: &Value) -> Option<Said> {
    said(
        format!("Draft {}{}?", name(w, id(a)), pick_no(w)),
        "The pick is in: his rights are your club's, and the league hears it now.",
        "",
        "A pick can't be taken back.",
        "Make the pick",
    )
}

pub fn draft_auto(w: &World, _: &Value) -> Option<Said> {
    let l = w.scouting.live.as_ref()?;
    let who = live::staff_choice(w, l).map(|id| name(w, Some(id)));
    said(
        format!("Let your staff make the pick{}?", pick_no(w)),
        match who {
            Some(n) => format!("They take {n}, the top man left on your board."),
            None => "They take the top man left on their board.".into(),
        },
        "",
        "A pick can't be taken back.",
        "Let them pick",
    )
}

pub fn draft_accept(w: &World, a: &Value) -> Option<Said> {
    let l = w.scouting.live.as_ref()?;
    let o = l.offers.get(num(a, "offer").unwrap_or(0) as usize)?;
    let mut get = vec![format!("pick {}", o.their_slot + 1)];
    if let Some(x) = o.slot_extra {
        get.push(format!("pick {}", x + 1));
    }
    if let Some(r) = o.future {
        get.push(format!("next year's round {r} pick"));
    }
    said(
        format!("Trade pick {} to the {}?", l.run.next, w.nfl[o.from].name),
        format!("You move down and get {}.", get.join(" and ")),
        "",
        "A trade can't be taken back.",
        "Make the trade",
    )
}

pub fn draft_trade_up(w: &World, a: &Value) -> Option<Said> {
    let l = w.scouting.live.as_ref()?;
    let slot = num(a, "slot")? as usize;
    let o = live::quote(w, l, slot);
    let mut give = vec![format!("pick {}", l.run.next)];
    if let Some(o) = o.as_ref() {
        if let Some(x) = o.slot_extra {
            give.push(format!("pick {}", x + 1));
        }
        if let Some(r) = o.future {
            give.push(format!("next year's round {r} pick"));
        }
    }
    said(
        format!("Trade up to pick {}?", slot + 1),
        format!("You give {}.", give.join(" and ")),
        "",
        "A trade can't be taken back.",
        "Trade up",
    )
}

pub fn draft_rush(w: &World, _: &Value) -> Option<Said> {
    let rush = w.scouting.live.as_ref().is_some_and(|l| l.rush);
    said(
        "Go to the undrafted rush?".into(),
        if rush {
            "The rush opens: your staff signs the undrafted men it wants most."
        } else {
            "Your staff makes every pick you have left from your board, then the rush opens and it signs the undrafted men it wants most."
        },
        "",
        "Picks and signings can't be taken back.",
        "Go to the rush",
    )
}

pub fn cfl_pick(w: &World, a: &Value) -> Option<Said> {
    said(
        format!("Draft {}?", name(w, id(a))),
        "The pick is in: his rights are your club's.",
        "",
        "A pick can't be taken back.",
        "Make the pick",
    )
}

pub fn cfl_auto(_: &World, _: &Value) -> Option<Said> {
    said(
        "Let your staff make the pick?".into(),
        "They take the top man left on their board.",
        "",
        "A pick can't be taken back.",
        "Let them pick",
    )
}

pub fn cfl_offer(_: &World, a: &Value) -> Option<Said> {
    if a.get("say").and_then(Value::as_str) != Some("take") {
        return None;
    }
    said(
        "Take their offer for your pick?".into(),
        "The trade is done today.",
        "",
        "A trade can't be taken back.",
        "Take it",
    )
}

// --- Your staff -------------------------------------------------------------------------------

pub fn staff_offer(w: &World, a: &Value) -> Option<Said> {
    let c = num(a, "coach");
    let role = crate::lane_people::role_arg(a)
        .map_or("the job".to_string(), |r| format!("the {} job", afm_engine::text::lower(r.name())));
    let t = crate::lane_hiring::terms(a).ok();
    let cost = t.map_or(String::new(), |t| {
        format!("{} a year for {}.", money(t.salary), noun(t.years.clamp(1, 5) as usize, "year", "years"))
    });
    said(
        format!("Offer {} {role}?", coach(w, c)),
        "If he says yes, he joins your staff today on these terms.",
        cost,
        "Letting him go later means paying out what's left of his deal.",
        "Make the offer",
    )
}

pub fn people_raise(w: &World, a: &Value) -> Option<Said> {
    let share = a.get("share").and_then(Value::as_f64).unwrap_or(0.1);
    said(
        format!("Give {} a {}% raise?", coach(w, num(a, "coach")), (share * 100.0).round()),
        "His pay goes up today for the rest of his deal.",
        "",
        "A raise can't be taken back.",
        "Give the raise",
    )
}

pub fn junior_hire(w: &World, a: &Value) -> Option<Said> {
    let who = match (num(a, "coach"), num(a, "former")) {
        (Some(c), _) => coach(w, Some(c)),
        (_, Some(f)) => w
            .formers
            .list
            .binary_search_by_key(&(f as u32), |x| x.id)
            .ok()
            .map_or_else(|| "him".into(), |k| w.formers.list[k].name.clone()),
        _ => "him".into(),
    };
    said(
        format!("Hire {who}?"),
        "He takes the post at its pay, and the call takes an hour of your week.",
        "",
        "His post is year to year: letting him go later costs nothing owed.",
        "Hire him",
    )
}

pub fn junior_pick(_: &World, _: &Value) -> Option<Said> {
    said(
        "Let the room's coach bring in his own man?".into(),
        "He hires the man he wants for the post, at its pay, today.",
        "",
        "His post is year to year: letting him go later costs nothing owed.",
        "Let him hire",
    )
}

pub fn eval_sign(w: &World, a: &Value) -> Option<Said> {
    let s = w.scouting.market.get(num(a, "k")? as usize)?;
    said(
        format!("Sign {} to your scouting staff?", s.name),
        "He joins your staff today on the market's terms.",
        "",
        "Letting him go later is your call at the next May review.",
        "Sign him",
    )
}

pub fn eval_hire(w: &World, a: &Value) -> Option<Said> {
    let key = num(a, "key")?;
    let n = own::personnel_market(w).into_iter().find(|h| h.key == key).map_or_else(|| "him".into(), |h| h.name);
    said(
        format!("Hire {n} for your personnel staff?"),
        "He joins your staff today at the post's pay.",
        "",
        "Letting him go later is your call.",
        "Hire him",
    )
}

pub fn eval_let_go(w: &World, a: &Value) -> Option<Said> {
    let post = num(a, "post")? as usize;
    let n =
        w.scouting.own.personnel.get(post).and_then(|h| h.as_ref()).map_or_else(|| "him".into(), |h| h.name.clone());
    said(format!("Let {n} go?"), "He leaves your staff today.", "", FINAL, "Let him go")
}

/// Your May review closes today instead of June 1 (SK8): your calls on
/// your scouts take hold.
pub fn eval_review_close(w: &World, _: &Value) -> Option<Said> {
    let r = w.scouting.own.review.as_ref()?;
    let count = |c: own::Call| r.calls.iter().filter(|x| x.1 == c).count();
    let (go, up, raise) = (count(own::Call::LetGo), count(own::Call::Promote), count(own::Call::Raise));
    let mut calls = Vec::new();
    if go > 0 {
        calls.push(format!("{} let go", noun(go, "scout", "scouts")));
    }
    if up > 0 {
        calls.push(format!("{} promoted", noun(up, "scout", "scouts")));
    }
    if raise > 0 {
        calls.push(format!("{} raised", noun(raise, "scout", "scouts")));
    }
    said(
        "Close your scouting review now?".into(),
        format!(
            "Your calls take hold today{}. The good men you didn't raise may take another club's offer, and empty posts are filled from the market.",
            if calls.is_empty() { String::new() } else { format!(": {}", calls.join(", ")) }
        ),
        "",
        FINAL,
        "Close it",
    )
}

pub fn market_accept(w: &World, a: &Value) -> Option<Said> {
    let o = w.career.as_ref()?.market.offers.get(num(a, "k")? as usize)?;
    said(
        format!("Take the {} job at {}?", afm_engine::text::lower(o.role.name()), market::employer_name(w, o.employer)),
        "You leave your job today, and every other offer on the table goes.",
        format!("{} a year for {}.", money(o.pay), noun(o.years as usize, "year", "years")),
        FINAL,
        "Take the job",
    )
}

// --- Meetings ---------------------------------------------------------------------------------

/// A meeting's answer: only one that can't be undone asks first (the
/// talks' own list, `folk::finals`, and the picks marked final).
pub fn people_answer(w: &World, a: &Value) -> Option<Said> {
    let (sid, code) = (num(a, "id")? as u32, num(a, "code")? as u32);
    let s = w.folk.scenes.iter().find(|s| s.id == sid && !s.done)?;
    let p = scene::options(s).into_iter().find(|p| p.code == code)?;
    if !scene::asks_first(s, p) {
        return None;
    }
    let line = folk::plain(&p.label);
    let (what, cost) = answer_words(w, s, p);
    said(
        if line.is_empty() { "Say it?".into() } else { format!("Say it: \u{201c}{line}\u{201d}?") },
        what,
        cost,
        "Once it's said, it can't be taken back.",
        "Say it",
    )
}

/// What a final answer does, and what it costs: an answer that lets a
/// coach go names him, his post and what his deal still owes (the sum his
/// meeting and the books use, `staffing::owed`); a one-on-one's move gets
/// your staff's read of how he'll take it (`talks::expect`); every other
/// meeting's answer its own words for the pick, which say what it does.
fn answer_words(w: &World, s: &scene::Scene, p: &scene::Pick) -> (String, String) {
    let hint = folk::plain(&p.hint);
    let gone = |c: usize| {
        let post = match w.coaches[c].junior_now() {
            Some(j) if w.coaches[c].job.is_none() => format!("{} with the {}", j.post.name(), j.group.name()),
            _ => folk::facts::coach_role(w, c),
        };
        let what = format!("{} is let go as your {post} today.", w.coaches[c].name);
        (if hint.is_empty() { what } else { format!("{what} {hint}") }, folk::staffing::owed_words(w, c))
    };
    match (s.kind, p.code) {
        // Letting a coach go, and a holdover told you're bringing your own man.
        (scene::Kind::Firing, 70..=72) | (scene::Kind::Holdover, 22) => gone(s.a as usize),
        _ => {
            let read = talks::expect(w, s, p.code).map(|e| e.0).filter(|x| !x.is_empty());
            (read.unwrap_or(hint), String::new())
        }
    }
}

// --- Time --------------------------------------------------------------------------------------

/// "Finish the day" (lane T5 of the seed 402 sanity check): the rest of
/// today plays without you, to tomorrow's first section, so it names what
/// that skips first, each with what happens instead (the open-decisions
/// list's `if_not`) and what it costs (`cost`): the postgame press
/// conference, a meeting of tonight, a letter or a calendar call due
/// today. When nothing lapses tonight it asks nothing and plays at once.
pub fn finish_day(w: &World, _: &Value) -> Option<Said> {
    let skips = afm_engine::world::decisions::tonight(w);
    if skips.is_empty() {
        return None;
    }
    let items: Vec<String> = skips.iter().map(|d| format!("{}: {}", d.what, d.if_not)).collect();
    let cost: Vec<&str> = skips.iter().map(|d| d.cost.as_str()).filter(|c| !c.is_empty()).collect();
    said(
        "Finish the day?".into(),
        format!(
            "It skips {} tonight. {}",
            if skips.len() == 1 { "one thing".to_string() } else { noun(skips.len(), "thing", "things") },
            items.join(" ")
        ),
        cost.join(" "),
        "What it skips can't be held later.",
        "Finish the day",
    )
}
