//! The Compliance screen at a high school and at an NFL club: your own
//! suspension, what waits for you, the cases, what earlier rulings hold you
//! to, what you know that isn't out, and the rules with how a case runs.
//!
//! A high school has no office of its own (its athletic office does the
//! job) and its association's penalties are its state's. A club keeps an
//! office, which reports whatever it hears to the league by itself. Neither
//! has the college's backing, calendar or record for the NCAA to weigh, so
//! those parts stay the college's.

use afm_engine::calendar::infractions::Body;
use afm_engine::calendar::{iso, short_text_from, short_text_year};
use afm_engine::text::{lower_first, upper_first};
use afm_engine::training::rules::Block;
use afm_engine::world::World;
use afm_engine::world::data::{HsBan, HsForfeits, HsOut, hs_penalties};
use afm_engine::world::folk::persona::makeup;
use afm_engine::world::front_office::dollars;
use afm_engine::world::infractions::{self as inf, Org, Party, Penalty, association, league, office};
use afm_engine::world::people::Who;
use serde_json::{Value, json};

use super::{case_page, known, noun, party, person, reports, rules, sits, waiting};
use crate::lane_core::links;

pub(super) fn view(w: &World, at: Org) -> Value {
    let head = w.seat_head();
    let nfl = matches!(at, Org::Club(_));
    let body = if nfl { Body::League } else { Body::Association };
    json!({
        "level": case_page::level_key(at),
        "program": case_page::place_name(w, at),
        "body": if nfl { "The league office".to_string() } else { format!("The {} association", state_of(w, at)) },
        "today": iso(w.today),
        "head": head,
        "suspension": sits::view(w),
        "office": club_office(w, at),
        "reports": reports(w, at),
        "waiting": waiting(w),
        "open": open_cases(w, at, head),
        "known": known(w),
        "limits": limits(w, at),
        "past": super::past(w, at),
        "penalties": state_penalties(w, at),
        "rules": rules(w, &[body]),
        "runs": if nfl { league_runs() } else { association_runs() },
    })
}

fn state_of(w: &World, at: Org) -> &'static str {
    match at {
        Org::School(h) => afm_engine::world::folk::facts::state_name(&w.states[w.high_schools[h].state].code),
        _ => "state",
    }
}

// --- The club's office --------------------------------------------------------------

/// A club's compliance office: its people, and where its size stands among
/// the clubs.
fn club_office(w: &World, at: Org) -> Value {
    let Org::Club(t) = at else { return Value::Null };
    let o = office::of(w, Who::Club(t));
    if o.director.rating == 0 {
        return Value::Null;
    }
    let size = |k: usize| office::of(w, Who::Club(k)).people();
    let clubs: Vec<usize> = (0..w.clubs.len()).filter(|&k| size(k) > 0.0).collect();
    let ahead = clubs.iter().filter(|&&k| size(k) > size(t)).count();
    let level = clubs.iter().filter(|&&k| k != t && size(k) == size(t)).count();
    json!({
        "director": person(w, &o.director),
        "staff": o.staff.iter().map(|s| person(w, s)).collect::<Vec<_>>(),
        "people": 1 + o.staff.len(),
        "standing": { "rank": ahead + 1, "tied": level > 0, "of": clubs.len(), "conference": "NFL" },
    })
}

// --- Cases ------------------------------------------------------------------------------

/// The cases still running that you would know of. An association and the
/// league keep theirs private until they rule, so an assistant sees none.
fn open_cases(w: &World, at: Org, head: bool) -> Vec<Value> {
    inf::cases_at(w, at)
        .filter(|(k, c)| case_page::stage_key(c) == "open" && case_page::visible(w, *k, at, head))
        .map(|(k, c)| {
            let (stands, next) = case_page::stands(w, c);
            json!({
                "id": k,
                "forum": case_page::body_name(w, c),
                "into": case_page::into_words(w, k, c),
                "opened": c.opened.map(short_text_year),
                "stands": format!("{stands}. {}", next.unwrap_or_default()).trim_end(),
            })
        })
        .collect()
}

// --- What holds you today ---------------------------------------------------------------

/// What earlier rulings hold the team to today. Your own suspension has its
/// own place.
fn limits(w: &World, at: Org) -> Vec<Value> {
    match at {
        Org::School(h) => school_limits(w, h),
        Org::Club(t) => club_limits(w, t),
        Org::Program(_) => Vec::new(),
    }
}

fn row(what: String, until: String, why: &str) -> Value {
    json!({ "what": what, "until": until, "why": why })
}

/// The practices a ruling took that are still ahead or under way.
fn practices(w: &World, at: Org, v: &mut Vec<Value>) {
    for (_, c) in inf::cases_at(w, at) {
        for p in &c.penalties {
            let Penalty::Practices { block, season, lost } = *p else { continue };
            let now = w.training_team().map(|t| (t.frame.season, t.frame.block(w.today)));
            if now.is_none_or(|(y, b)| (y, in_year(b)) > (season, in_year(block))) {
                continue;
            }
            v.push(row(
                format!("{} taken away", noun(lost as usize, "practice", "practices")),
                String::new(),
                &format!("From {season}'s {}.", block_words(block)),
            ));
        }
    }
}

/// Where a block sits in its year, the pros' beside the schools'.
fn in_year(b: Block) -> usize {
    use Block::*;
    [Winter, Phase1, Phase2, Otas, Spring, Quiet, Summer, Break, Camp, Season, Postseason]
        .iter()
        .position(|&x| x == b)
        .unwrap_or(0)
}

fn block_words(b: Block) -> &'static str {
    match b {
        Block::Winter => "winter lifting",
        Block::Spring => "spring ball",
        Block::Quiet => "weeks after spring",
        Block::Summer => "summer program",
        Block::Camp => "fall camp",
        Block::Season => "season",
        Block::Postseason => "postseason",
        Block::Phase1 | Block::Phase2 => "offseason program",
        Block::Otas => "OTAs",
        Block::Break => "summer break",
    }
}

fn school_limits(w: &World, h: usize) -> Vec<Value> {
    let today = w.today;
    let held = &w.infractions.held;
    let mut v = Vec::new();
    if let Some(d) = association::on_probation(w, h) {
        v.push(row(
            "Probation".into(),
            short_text_year(d),
            "A new break by the staff inside it is ruled on as a repeat.",
        ));
    }
    let mut out: Vec<i32> =
        held.banned.iter().filter(|x| x.school == h && x.season >= w.dates.season).map(|x| x.season).collect();
    out.sort_unstable();
    if let Some(&last) = out.last() {
        v.push(row("No playoffs".into(), format!("the {last} season"), "The school is left out of the bracket."));
    }
    let you = makeup::your_coach(w);
    for x in held.coaches.iter().filter(|x| x.from <= today && today < x.until && Some(x.coach) != you) {
        let s = &w.high_schools[h];
        if [s.coach, s.oc, s.dc].contains(&Some(x.coach)) {
            let who = links::coach(x.coach, &w.coaches[x.coach].name);
            v.push(row(
                format!("{who} is suspended"),
                short_text_year(x.until.add(-1)),
                "Off the sideline on game days.",
            ));
        }
    }
    for x in held.staff.iter().filter(|x| x.from <= today && today < x.until) {
        let Some(a) = w.hs_assistant(x.who) else { continue };
        let why = if x.barred() {
            "No practice and no games: the rest of the staff covers his room."
        } else {
            "Off the sideline on game days."
        };
        v.push(row(format!("{} is suspended", a.name), short_text_year(x.until.add(-1)), why));
    }
    for b in held.boys.iter().filter(|b| b.at == h && today < b.until) {
        let who = party(w, Party::Player(b.player));
        v.push(if b.good {
            row(format!("{who} can't play for you"), String::new(), "For good: he can play at another school.")
        } else {
            row(format!("{who} can't play"), short_text_year(b.until.add(-1)), "Ruled ineligible.")
        });
    }
    practices(w, Org::School(h), &mut v);
    v
}

fn club_limits(w: &World, t: usize) -> Vec<Value> {
    let today = w.today;
    let you = makeup::your_coach(w);
    let mut v = Vec::new();
    if let Some(c) = w.nfl[t].head_coach.filter(|&c| Some(c) != you)
        && let Some(x) = w.infractions.held.coaches.iter().find(|x| x.coach == c && x.from <= today && today < x.until)
    {
        let who = links::coach(c, &w.coaches[c].name);
        v.push(row(format!("{who} is suspended"), short_text_year(x.until.add(-1)), "Off the sideline on game days."));
    }
    for (_, c) in inf::cases_at(w, Org::Club(t)) {
        for p in &c.penalties {
            match *p {
                Penalty::Pick { year, round } if year >= league::next_draft(w) => v.push(row(
                    format!("No {year} {} pick", league::round_words(round)),
                    String::new(),
                    "Forfeited: the club doesn't pick there.",
                )),
                // His own: it follows him, so only while he is yours.
                Penalty::Ineligible { player, games, through } if today <= through => {
                    let here = w
                        .person_at(player)
                        .is_some_and(|i| w.people[i].pro.as_ref().is_some_and(|x| x.team == Some(t)));
                    if here {
                        v.push(row(
                            format!(
                                "{} is suspended {}",
                                party(w, Party::Player(player)),
                                noun(games as usize, "game", "games")
                            ),
                            short_text_year(through),
                            "He can't play until then.",
                        ));
                    }
                }
                _ => {}
            }
        }
    }
    practices(w, Org::Club(t), &mut v);
    v
}

// --- The rules ----------------------------------------------------------------------------

/// "2 to 10 games", in words.
fn span((lo, hi): (f64, f64), words: impl Fn(f64) -> String, none: &str) -> String {
    match (lo, hi) {
        (_, h) if h <= 0.0 => none.into(),
        (l, h) if l == h => upper_first(&words(h)),
        (l, h) if l <= 0.0 => format!("Up to {}", words(h)),
        (l, h) => format!("{} to {}", upper_first(&words(l)), words(h)),
    }
}

fn games_or_years(n: f64) -> String {
    match n as usize {
        20.. => "two years".into(),
        10.. => "a year".into(),
        n => noun(n, "game", "games"),
    }
}

fn days(n: i32) -> String {
    match n {
        730.. => "two years".into(),
        365.. => "a year".into(),
        n => noun(n as usize, "day", "days"),
    }
}

/// What your state's association hands out for recruiting a boy and for
/// false papers (`hs_states.csv`, each state's own).
fn state_penalties(w: &World, at: Org) -> Value {
    let Org::School(h) = at else { return Value::Null };
    let p = hs_penalties(&w.states[w.high_schools[h].state].code);
    let years = noun(p.ban_years as usize, "season", "seasons");
    let rows = [
        (
            "The boy",
            match p.boy {
                HsOut::Days(0) => "Not ruled out himself, unless his papers were false".to_string(),
                HsOut::Days(n) => format!("Out {}", days(n)),
                HsOut::School => "Can't play for you, for good".into(),
            },
        ),
        ("The coach", format!("{} off the sideline", span(p.coach, games_or_years, "No games"))),
        (
            "The wins",
            match p.forfeits {
                HsForfeits::All => "Every game he played in is forfeited",
                HsForfeits::Last => "Only the last game he played in is forfeited",
                HsForfeits::Waived => "Mostly left alone when it was an honest mistake",
            }
            .into(),
        ),
        (
            "The playoffs",
            match p.ban {
                HsBan::Usual => format!("Usually none, for up to {years}"),
                HsBan::Grave => format!("None for up to {years}, for a repeat, several boys or a cover-up"),
                HsBan::None => "Not one of its penalties".into(),
            },
        ),
        (
            "The school",
            if p.fine.1 <= 0.0 {
                "No fine".to_string()
            } else {
                format!("A fine of {}", lower_first(&span(p.fine, dollars, "")))
            },
        ),
        (
            "Probation",
            if p.probation == 0 { "None".into() } else { upper_first(&noun(p.probation as usize, "year", "years")) },
        ),
        ("False papers", format!("The boy out {}", days(p.false_info))),
    ];
    json!(rows.into_iter().map(|(k, v)| json!({ "what": k, "how": v })).collect::<Vec<_>>())
}

/// How a case runs at a state association, a line a step
/// (`infractions::association`).
fn association_runs() -> Vec<&'static str> {
    vec![
        "Someone tells the association, or your own athletic office reports it. It can take a break up for two years.",
        "An honest mistake comes back as a letter in days. The rest it looks into for two to ten weeks.",
        "It wants the school's answer in writing, and that means yours. A denial it proves false is its own violation.",
        "A ruling can sit the boy and the coach, forfeit the games he played, fine the school, and put it on probation or out of the playoffs.",
        "You have 10 days to appeal. The board sits one to three weeks later, and upholds most rulings.",
        "A coach's games are your team's own, this season's and then the next. Ten games are a year.",
    ]
}

/// How a case runs at the league office (`infractions::league`).
fn league_runs() -> Vec<&'static str> {
    vec![
        "The club's own office reports what it hears. The rest comes from the men involved, other clubs, the press and the law.",
        "An injury report comes back as a letter in a few weeks. Practice film takes weeks, a bet or tampering months, the cap up to a year.",
        "The league's investigators sit down with you. A denial they prove false is its own violation, and costs you games.",
        "It can take a break up for four years. A ruling counts as a repeat for ten.",
        "Fines, draft picks and practices are the club's to pay. A head coach's games are rare: a pool for injuries, the worst of cheating, or a lie.",
        "The club has five days to appeal. The commissioner hears it himself within three weeks and upholds most of his own rulings.",
    ]
}

/// What came of a case in a few words, by the body that ruled.
pub(super) fn penalty_words(w: &World, c: &inf::Case) -> Vec<String> {
    match c.at {
        Org::School(_) => association::words(w, c),
        Org::Club(_) => league::words(w, c),
        Org::Program(_) => inf::case::penalty_words(w, c),
    }
}

/// The last day a break can still be charged, in words.
pub(super) fn until(w: &World, a: &inf::Act) -> Option<String> {
    let day = match a.at {
        Org::School(_) => association::last_day(a),
        Org::Club(_) => league::last_day(a),
        Org::Program(_) => return None,
    };
    let body = if matches!(a.at, Org::Club(_)) { "The league" } else { "The association" };
    (day >= w.today).then(|| format!("{body} can take it up until {}.", short_text_from(day, w.today)))
}
