//! The case (infractions lane IS2, `docs/design/infractions.md` IN14): one
//! case at your program, your high school or your club, on one page: its timeline, the
//! allegations, the people, your choices, the factors and the penalties
//! with where each one lands.
//!
//! - `compliance_case {}`: your cases, open ones first: every case at your
//!   seat's place you would know of, and any case elsewhere over a break of
//!   your own once it is public.
//! - `compliance_case {id}`: the case.
//!
//! It reads only what you would know, the same way the Compliance screen
//! does. A head coach knows his place's cases from the day they open; an
//! assistant from the notice of allegations, which is news; a decided case
//! is public unless it was a Level III letter. Before the notice the NCAA
//! names only the kinds of breaks it is looking into; from the notice the
//! school sees the record (who told, what each man said, how firm each
//! allegation is), as a real school's counsel does in the NCAA's secure
//! file. A high school sees the complaint from the day the association
//! asks for its answer. The College Sports Commission names the deal when
//! it asks, so the school sees it from the first day; who told, and how
//! firm it is, come with its finding, and the finding stays between it and
//! the school until the ruling or the arbiter. The NFL's league office tells
//! a club what it is asking about on the first day, as a state association
//! does, and its rulings are public.

use afm_engine::calendar::infractions::{self as book, Body, Grade};
use afm_engine::calendar::{Date, iso, short_text_from, short_text_year};
use afm_engine::text::{lower_first, upper_first};
use afm_engine::world::World;
use afm_engine::world::folk::claims::words::list as inf_list;
use afm_engine::world::folk::persona::makeup;
use afm_engine::world::folk::persona::talk::channels;
use afm_engine::world::folk::scene::{Kind as Meet, Scene};
use afm_engine::world::infractions::case::{self, Stage};
use afm_engine::world::infractions::office;
use afm_engine::world::infractions::yours::{self, Firm, Said, Word};
use afm_engine::world::infractions::{
    self as inf, Act, Case, Channel, Forum, Org, Part, Party, Penalty, club_seat, commission_seat, knowers, league,
    school_seat, suspension,
};
use afm_engine::world::people::Who;
use serde_json::{Value, json};

use super::{doing, noun, party};
use crate::Reply;
use crate::lane_core::links;
use crate::views::TeamRef;

pub(crate) fn view(w: &World, args: &Value) -> Reply {
    let Some((at, head)) = seat(w) else {
        return Ok(
            json!({ "none": "Cases come before a college, a high school or an NFL club. You don't coach at one." }),
        );
    };
    let place = place_name(w, at);
    match args.get("id").and_then(Value::as_u64) {
        None => Ok(json!({ "place": place, "level": level_key(at), "cases": list(w, at, head) })),
        Some(id) => {
            let c = id as u32;
            if !visible(w, c, at, head) {
                return Err("You don't know of that case.".into());
            }
            Ok(page(w, c, at, head, place))
        }
    }
}

/// Your seat's place and whether you run it.
fn seat(w: &World) -> Option<(Org, bool)> {
    Some((inf::your_org(w)?, w.seat_head()))
}

pub(super) fn level_key(at: Org) -> &'static str {
    match at {
        Org::Program(_) => "college",
        Org::School(_) => "hs",
        Org::Club(_) => "nfl",
    }
}

pub(super) fn place_name(w: &World, at: Org) -> String {
    match at {
        Org::Program(j) => w.program_name(j).to_string(),
        Org::School(h) => w.school_name(h).to_string(),
        Org::Club(t) => w.nfl[t].name.to_string(),
    }
}

fn place_link(w: &World, at: Org) -> String {
    match at {
        Org::Program(j) => links::team(w, TeamRef::College(j)),
        Org::School(h) => links::team(w, TeamRef::HighSchool(h)),
        Org::Club(t) => links::team(w, TeamRef::Nfl(t)),
    }
}

fn steps(c: &Case) -> Option<&case::Steps> {
    c.steps.as_deref()
}

fn stage(c: &Case) -> Option<Stage> {
    steps(c).map(|s| s.stage)
}

/// Whether it is the College Sports Commission's.
fn commission(c: &Case) -> bool {
    c.forum == Forum::Rules(Body::Commission)
}

fn at_school(c: &Case) -> bool {
    matches!(c.at, Org::School(_))
}

fn at_club(c: &Case) -> bool {
    matches!(c.at, Org::Club(_))
}

/// A Level III or secondary letter, or the Commission's warning letter: the
/// school's own business.
fn letter(c: &Case) -> bool {
    stage(c) == Some(Stage::Letter)
        || c.penalties.contains(&Penalty::Warning)
        || steps(c).is_some_and(|s| matches!(s.grade, Some(Grade::LevelIII | Grade::Secondary)))
}

/// Whether the case is out in the open: past the notice of allegations, or
/// ruled (a letter stays the school's own). A state association's and
/// the league office's rulings are public. The world's cases (lane IS3) are
/// these.
pub(super) fn public(c: &Case) -> bool {
    match stage(c) {
        None => c.ruled,
        // The Commission's finding is the school's to answer first; the
        // arbiter's is out in the open.
        Some(Stage::Allegations) if commission(c) => false,
        Some(Stage::Resolution) if commission(c) => steps(c).is_some_and(|s| s.path == Some(case::Path::Arbiter)),
        Some(Stage::Allegations | Stage::Resolution) => true,
        Some(Stage::Decided) => !matches!(c.at, Org::Program(_)) || !letter(c),
        Some(Stage::Investigation | Stage::Letter | Stage::Closed) => false,
    }
}

/// Whether one of the acts is yours.
fn has_yours(w: &World, c: &Case) -> bool {
    c.acts.iter().any(|&k| w.infractions.acts[k as usize].by == Party::You)
}

/// Whether you would know of a case: your place's as its head coach, any
/// public one there, and a public one elsewhere over a break of yours.
pub(super) fn visible(w: &World, k: u32, at: Org, head: bool) -> bool {
    let Some(c) = w.infractions.cases.get(k as usize) else { return false };
    if c.at == at {
        return head || public(c);
    }
    has_yours(w, c) && public(c)
}

/// Whether a case has a page for you: your seat's place has one and you
/// would know of the case.
pub(super) fn yours_to_open(w: &World, k: u32) -> bool {
    seat(w).is_some_and(|(at, head)| visible(w, k, at, head))
}

/// The case a compliance meeting is about, once you would know of it: the
/// one it was called for, or the one the break it brought you went into.
pub(crate) fn of_scene(w: &World, s: &Scene) -> Option<u32> {
    called_for(w, s).filter(|&k| yours_to_open(w, k))
}

/// Whether the school sees the record: the allegations, who told and what
/// each man said. A college from the notice; a high school and a club from
/// the day the association or the league asks for an answer; a deal the Commission asks about
/// from the day it asks.
fn record_open(c: &Case) -> bool {
    match stage(c) {
        None => true,
        Some(Stage::Investigation) => at_school(c) || at_club(c) || commission(c),
        Some(_) => true,
    }
}

/// Whether the school knows who told and can weigh the proof: with the
/// record, but at the Commission only from its finding.
fn proof_open(c: &Case) -> bool {
    record_open(c) && !(commission(c) && stage(c) == Some(Stage::Investigation))
}

// --- Words ----------------------------------------------------------------------------

pub(super) fn body_name(w: &World, c: &Case) -> String {
    match c.forum {
        Forum::Rules(Body::Association) => match c.at {
            Org::School(h) => format!(
                "The {} association",
                afm_engine::world::folk::facts::state_name(&w.states[w.high_schools[h].state].code)
            ),
            _ => "The state association".into(),
        },
        Forum::Rules(Body::Ncaa) => "The NCAA".into(),
        Forum::Rules(Body::League) => "The league office".into(),
        Forum::Rules(b) => format!("The {}", b.name()),
        Forum::Court => "The court".into(),
    }
}

/// Where the case stands, in a line, and what comes next.
pub(super) fn stands(w: &World, c: &Case) -> (String, Option<String>) {
    let Some(s) = steps(c) else {
        return (if c.ruled { "Ruled".into() } else { "Open".into() }, None);
    };
    let month = |d: Date| short_text_year(Date::ymd(d.year(), d.month(), 1)).replace(" 1,", "");
    let school = at_school(c);
    let (club, commission) = (at_club(c), commission(c));
    match s.stage {
        Stage::Investigation if school => (
            "The association is looking into it".into(),
            Some("It asks for the school's answer and rules in weeks.".into()),
        ),
        Stage::Investigation if club => (
            "The league office is looking into it".into(),
            Some("Its investigators talk to the men involved. A ruling takes weeks to months.".into()),
        ),
        Stage::Investigation if commission => {
            ("The Commission is looking into it".into(), Some("It says what it can prove within months.".into()))
        }
        Stage::Allegations if commission => (
            "The Commission's finding is in".into(),
            Some(format!("The school accepts it or goes to the arbiter by {}.", short_text_from(s.next, w.today))),
        ),
        Stage::Resolution if commission => (
            match s.path {
                Some(case::Path::Arbiter) => "Before the neutral arbiter".into(),
                _ => "The school accepted the finding".into(),
            },
            Some(format!("The ruling is expected about {}.", short_text_from(s.next, w.today))),
        ),
        Stage::Investigation => (
            "Under investigation".into(),
            Some("Investigators interview people and ask for records. Most investigations run 4 to 20 months; most end with nothing proven.".into()),
        ),
        Stage::Allegations => (
            "The notice of allegations is out".into(),
            Some(format!("The school settles on its path by about {}.", month(s.next))),
        ),
        Stage::Resolution => (
            match s.path {
                Some(p) => format!("On its way to a decision through {}", p.words()),
                None => "On its way to a decision".into(),
            },
            Some(format!("A decision is expected about {}.", month(s.next))),
        ),
        Stage::Letter => ("Handled on paper".into(), Some("A letter comes back within weeks.".into())),
        Stage::Closed => ("Closed: nothing could be proven".into(), None),
        Stage::Decided => {
            let appeal = s.appeal.filter(|a| a.cut.is_none());
            (
                "Decided".into(),
                appeal.map(|a| {
                    format!("{} hears the appeal on {}.", upper_first(board(c)), short_text_from(a.hearing, w.today))
                }),
            )
        }
    }
}

/// Who hears an appeal: the board at an association, the commissioner
/// himself at a club.
fn board(c: &Case) -> &'static str {
    if at_club(c) { "the commissioner" } else { "the board" }
}

pub(super) fn stage_key(c: &Case) -> &'static str {
    match stage(c) {
        None if c.ruled => "decided",
        None => "open",
        Some(Stage::Decided) => "decided",
        Some(Stage::Closed) => "closed",
        Some(_) => "open",
    }
}

fn channel_words(w: &World, ch: Channel, teller: Option<Party>, named: bool, c: &Case) -> String {
    let school = at_school(c);
    let body = match c.forum {
        _ if school => "the association",
        Forum::Rules(Body::Commission) => "the Commission",
        Forum::Rules(Body::League) => "the league",
        _ => "the NCAA",
    };
    let who = |p: Party| if named { party(w, p) } else { "Someone".into() };
    match (ch, teller) {
        (Channel::Office, _) if school => "The athletic office reported it".into(),
        (Channel::Office, _) => "The compliance office reported it".into(),
        (Channel::Enforcement, _) => format!("{}'s own people found it", upper_first(body)),
        (Channel::Knower, Some(p)) => format!("{} who knew told {body}", who(p)),
        (Channel::Knower, None) => format!("Someone who knew told {body}"),
        (Channel::Rival, Some(p)) if named => format!("{} reported it", party(w, p)),
        (Channel::Rival, _) => "A rival reported it".into(),
        (Channel::Press, _) => "A story in the press".into(),
        (Channel::Paper, _) => "A record showed it".into(),
        (Channel::Law, _) => "Law enforcement found it".into(),
    }
}

/// The body whose rules the case is under.
fn rules_body(c: &Case) -> Option<Body> {
    match c.forum {
        Forum::Rules(b) => Some(b),
        Forum::Court => None,
    }
}

fn part_words(p: Part) -> &'static str {
    match p {
        Part::Did => "did it",
        Part::Gained => "the other side of it",
        Part::There => "was there",
        Part::Knew => "knew of it",
        Part::Rival => "on the side it was done against",
    }
}

fn said_words(s: Said) -> &'static str {
    match s {
        Said::Truth => "Told the truth",
        Said::Denied => "Denied it",
        Said::Refused => "Refused to answer",
    }
}

fn firm_words(f: Firm, body: Option<Body>) -> (&'static str, &'static str) {
    let commission = body == Some(Body::Commission);
    let league = body == Some(Body::League);
    match f {
        Firm::Firm if commission => ("Firm", "The record backs it. The arbiter would keep it."),
        Firm::Fair if commission => ("Fair", "The arbiter could drop it."),
        Firm::Thin if commission => ("Thin", "The arbiter would likely drop it."),
        Firm::Firm if league => ("Firm", "The league can prove it."),
        Firm::Fair if league => ("Fair", "The league may not be able to prove it."),
        Firm::Thin if league => ("Thin", "The league would struggle to prove it."),
        Firm::Told => ("Stands", "You told the investigators yourself."),
        Firm::OnRecord => ("Stands", "It is on the record of the case itself."),
        Firm::WithHidden => ("With what it hid", "It stands or falls with the break it covered."),
        Firm::Firm => ("Firm", "The record backs it. A hearing would keep it."),
        Firm::Fair => ("Fair", "A hearing could drop it."),
        Firm::Thin => ("Thin", "A hearing would likely drop it."),
    }
}

// --- The list ----------------------------------------------------------------------------

fn list(w: &World, at: Org, head: bool) -> Vec<Value> {
    let mut v: Vec<(bool, Date, Value)> = (0..w.infractions.cases.len() as u32)
        .filter(|&k| visible(w, k, at, head))
        .map(|k| {
            let c = &w.infractions.cases[k as usize];
            let day = c.decided.or(c.opened).unwrap_or_else(|| Date::ymd(c.year, 12, 1));
            let open = stage_key(c) == "open";
            let (now, _) = stands(w, c);
            (
                open,
                day,
                json!({
                    "id": k,
                    "forum": body_name(w, c),
                    "into": into_words(w, k, c),
                    "at": place_name(w, c.at),
                    "here": c.at == at,
                    "stands": now,
                    "state": stage_key(c),
                    "when": short_text_year(day),
                    "day": iso(day),
                    "grade": steps(c).and_then(|s| s.grade).map(|g| upper_first(g.name())),
                }),
            )
        })
        .collect();
    v.sort_by_key(|x| (!x.0, std::cmp::Reverse(x.1)));
    v.into_iter().map(|x| x.2).collect()
}

/// What a case is about, by its rules: its acts', or its ruling's words
/// when nothing is left in it.
pub(super) fn into_words(w: &World, k: u32, c: &Case) -> String {
    let t = yours::case_words(w, k);
    if !t.is_empty() {
        return upper_first(&t);
    }
    if stage(c) == Some(Stage::Closed) { "Nothing that could be proven".into() } else { "Rules violations".into() }
}

// --- The page ------------------------------------------------------------------------------

fn page(w: &World, k: u32, at: Org, head: bool, place: String) -> Value {
    let c = &w.infractions.cases[k as usize];
    let open = record_open(c);
    let (now, next) = stands(w, c);
    let s = steps(c);
    json!({
        "id": k,
        "place": place,
        "at": place_link(w, c.at),
        "here": c.at == at,
        "head": head,
        "level": level_key(c.at),
        "forum": body_name(w, c),
        "into": into_words(w, k, c),
        "stands": now,
        "next": next,
        "state": stage_key(c),
        "opened": c.opened.map(|d| short_text_from(d, w.today)),
        "decided": c.decided.filter(|_| c.ruled).map(|d| short_text_from(d, w.today)),
        "grade": s.and_then(|s| s.grade).map(|g| upper_first(g.name())),
        "class": s.and_then(|s| s.class).map(|x| x.words()),
        "path": s.and_then(|s| s.path).map(|p| upper_first(p.words())),
        "ruling": (c.ruled && !c.ruling.is_empty()).then(|| c.ruling.clone()),
        "how": (!c.how.is_empty() && proof_open(c)).then(|| upper_first(&c.how)),
        "record": open,
        "timeline": timeline(w, k, c, open),
        "allegations": allegations(w, k, c, open),
        "charges": s.map(|s| s.charges.iter().map(|&r| book::rule(r).name).collect::<Vec<_>>()).unwrap_or_default(),
        "people": people(w, k, c, open),
        "choices": choices(w, k, c),
        "meetings": meetings(w, k, c),
        "factors": factors(c),
        "penalties": penalties(w, c),
    })
}

/// The acts in a case, in the order they happened.
fn acts_of<'a>(w: &'a World, c: &Case) -> Vec<(u32, &'a Act)> {
    let mut v: Vec<(u32, &Act)> = c.acts.iter().map(|&k| (k, &w.infractions.acts[k as usize])).collect();
    v.sort_by_key(|(k, a)| (knowers::when(a), *k));
    v
}

/// The first lead on each act in the case, in the order they came.
fn leads_of<'a>(w: &'a World, c: &Case) -> Vec<&'a inf::Lead> {
    let mut v: Vec<&inf::Lead> = Vec::new();
    for l in &w.infractions.leads {
        if c.acts.contains(&l.act) && !v.iter().any(|x| x.act == l.act) {
            v.push(l);
        }
    }
    v.sort_by_key(|l| (l.day, l.act));
    v
}

/// A lead the school would know of before the record opens: its own
/// office's report.
fn own_report(l: &inf::Lead) -> bool {
    l.channel == Channel::Office && office::to_body(l)
}

// --- Timeline ---------------------------------------------------------------------------------

fn timeline(w: &World, k: u32, c: &Case, open: bool) -> Vec<Value> {
    let school = at_school(c);
    let body = body_name(w, c);
    let mut v: Vec<(Date, u8, String, &'static str)> = Vec::new();
    let acts = acts_of(w, c);
    let known: Vec<&(u32, &Act)> = acts.iter().filter(|(_, a)| open || yours::you_knew(a)).collect();
    if let Some((_, a)) = known.first() {
        let first = if known.len() > 1 { "The first break on the record" } else { "The break" };
        v.push((knowers::when(a), 0, format!("{first}: {}", yours::act_words(w, a)), "act"));
    }
    if known.len() > 1
        && let Some((_, a)) = known.last()
    {
        v.push((knowers::when(a), 0, format!("The last: {}", yours::act_words(w, a)), "act"));
    }
    for l in leads_of(w, c).into_iter().filter(|l| open || own_report(l)).take(4) {
        v.push((l.day, 1, format!("It came out: {}", channel_words(w, l.channel, l.teller, proof_open(c), c)), "out"));
    }
    if let Some(d) = c.opened {
        let what = match (c.forum, stage(c)) {
            (Forum::Rules(Body::Association), _) => format!("{body} opens a case"),
            (Forum::Rules(Body::Commission), _) => format!("{body} looks into it"),
            (Forum::Rules(Body::League), Some(Stage::Letter)) => format!("{body} asks the club about it in writing"),
            (Forum::Rules(Body::League), _) => format!("{body} opens an investigation"),
            (_, Some(Stage::Letter)) => format!("{body} takes up the school's report"),
            (Forum::Rules(Body::Ncaa), Some(_)) => format!("{body} opens an investigation (its notice of inquiry)"),
            _ => format!("{body} takes it up"),
        };
        v.push((d, 2, what, "step"));
    }
    let y = yours::yours(w, k);
    if let Some(y) = y {
        if let Some(d) = y.inherited {
            v.push((d, 3, "You take the job, and the case with it".into(), "you"));
        }
        if let Some(d) = y.interview {
            let what = match y.said {
                Some(s) => format!("Your interview with the investigator: {}", lower_first(said_words(s))),
                None => "Your interview with the investigator".into(),
            };
            v.push((d, 3, what, if d > w.today { "ahead" } else { "you" }));
        }
        if let Some(d) = y.sat {
            let who = if school {
                "You held the boy out until the ruling".into()
            } else {
                format!("{} out until it's settled", held(w, k))
            };
            v.push((d, 3, who, "you"));
        }
    }
    if let Some(s) = steps(c) {
        if let Some(d) = s.notice {
            let what = if commission(c) { "The Commission's finding" } else { "The notice of allegations" };
            v.push((d, 4, what.into(), "step"));
        }
        match s.stage {
            Stage::Closed if commission(c) || at_club(c) => {
                v.push((s.next, 6, "Closed: nothing could be proven".into(), "step"))
            }
            Stage::Closed => v.push((s.next, 6, "Closed without allegations: nothing could be proven".into(), "step")),
            Stage::Decided if c.ruled => {
                let what = match s.grade {
                    Some(g) if matches!(c.at, Org::Program(_)) => format!("The decision: {}", g.name()),
                    _ => "The ruling".into(),
                };
                v.push((c.decided.unwrap_or(s.next), 6, what, "step"));
            }
            Stage::Letter if c.ruled => v.push((c.decided.unwrap_or(s.next), 6, "The letter".into(), "step")),
            _ => {}
        }
        if let Some(a) = s.appeal {
            v.push((
                a.filed,
                7,
                format!("The {} appeals to {}", if at_club(c) { "club" } else { "school" }, board(c)),
                "you",
            ));
            let does = match a.cut {
                Some(true) => "cuts the penalty",
                Some(false) => "upholds it",
                None => "hears the appeal",
            };
            let what = format!("{} {does}", upper_first(board(c)));
            v.push((a.hearing, 8, what, if a.cut.is_none() { "ahead" } else { "step" }));
        }
    } else if c.ruled
        && let Some(d) = c.decided
    {
        v.push((d, 6, "The ruling".into(), "step"));
    }
    if let Some(y) = y
        && let Some(d) = y.fired
    {
        v.push((d, 9, "Your athletic director lets you go for cause".into(), "you"));
    }
    v.sort_by_key(|x| (x.0, x.1));
    v.into_iter()
        .map(|(d, _, what, kind)| {
            json!({ "day": iso(d), "when": short_text_from(d, w.today), "what": what, "kind": kind })
        })
        .collect()
}

// --- Allegations --------------------------------------------------------------------------

fn allegations(w: &World, k: u32, c: &Case, open: bool) -> Value {
    let decided = c.ruled;
    // Counsel's read matters while a path or an appeal is ahead.
    let weigh = !decided && proof_open(c) && !matches!(stage(c), Some(Stage::Letter | Stage::Closed));
    let leads = leads_of(w, c);
    let rows: Vec<Value> = acts_of(w, c)
        .into_iter()
        .filter(|(_, a)| open || yours::you_knew(a))
        .map(|(n, a)| {
            let r = book::rule(a.rule);
            let day = knowers::when(a);
            let came = leads
                .iter()
                .find(|l| l.act == n)
                .filter(|l| open || own_report(l))
                .map(|l| channel_words(w, l.channel, l.teller, proof_open(c), c));
            let firm = weigh.then(|| {
                let (word, note) = firm_words(yours::firm(w, k, n), rules_body(c));
                json!({ "word": word, "note": note })
            });
            json!({
                "who": if a.by == Party::You { "You".to_string() } else { party(w, a.by) },
                "yours": a.by == Party::You,
                "what": doing(w, a),
                "rule": r.name,
                "grade": upper_first(r.grade(day).name()),
                "when": short_text_year(day),
                "day": iso(day),
                "meant": a.willful,
                "dollars": (a.dollars >= 1.0).then(|| afm_engine::world::front_office::dollars(a.dollars)),
                "came": came,
                "firm": firm,
                "found": decided,
            })
        })
        .collect();
    let hidden = c.acts.len().saturating_sub(rows.len());
    json!({
        "rows": rows,
        // Before the record opens: the kinds of breaks the notice of
        // inquiry names, and how many matters it holds you don't know of.
        "kinds": (!open).then(|| into_words(w, k, c)),
        "unseen": hidden,
        "decided": decided,
    })
}

// --- People ----------------------------------------------------------------------------------

fn people(w: &World, k: u32, c: &Case, open: bool) -> Value {
    let mut across: Vec<Value> = Vec::new();
    match c.at {
        Org::Program(j) => {
            // The Commission sends one only when it sits down with you.
            let sits = commission(c) && yours::yours(w, k).is_some_and(|y| y.interview.is_some());
            if sits || c.forum == Forum::Rules(Body::Ncaa) && steps(c).is_some() && !letter(c) {
                let who = yours::investigator(k);
                let role = if sits { "The Commission's investigator" } else { "NCAA investigator on the case" };
                if let Some(name) = yours::investigator_name(w, who) {
                    across.push(json!({ "name": name, "role": role }));
                }
            }
            let o = office::of(w, Who::Prog(j));
            across.push(json!({ "name": o.director.name, "role": "Your director of compliance" }));
        }
        Org::School(_) => {
            across.push(json!({ "name": body_name(w, c), "role": "Rules on the case" }));
            if let Some(s) = meeting_scenes(w, k, c).first()
                && let Some(them) = yours::across(w, s)
            {
                across.push(json!({ "name": channels::name(w, them), "role": "Your principal" }));
            }
        }
        Org::Club(t) => {
            across.push(json!({ "name": body_name(w, c), "role": "Rules on the case" }));
            if let Some(s) = meeting_scenes(w, k, c).first()
                && let Some(them) = yours::across(w, s)
            {
                across.push(json!({ "name": channels::name(w, them), "role": "Your owner" }));
            }
            let o = office::of(w, Who::Club(t));
            if o.director.rating > 0 {
                across.push(json!({ "name": o.director.name, "role": "The club's director of compliance" }));
            }
        }
    }
    // The men in it: who did each act, the other side, who was there and
    // the coaches over it. Before the record opens, only acts you knew of.
    let mut men: Vec<(Party, String)> = Vec::new();
    let mut add = |p: Party, what: String| {
        if p == Party::You {
            return;
        }
        if let Some(x) = men.iter_mut().find(|x| x.0 == p) {
            if !x.1.contains(&what) {
                x.1 = format!("{}; {what}", x.1);
            }
        } else {
            men.push((p, what));
        }
    };
    for (_, a) in acts_of(w, c).into_iter().filter(|(_, a)| open || yours::you_knew(a)) {
        let rule = lower_first(book::rule(a.rule).name);
        add(a.by, format!("did it ({rule})"));
        if let Some(o) = a.other {
            add(o, format!("the other side ({rule})"));
        }
        for &t in &a.there {
            add(t, format!("was there ({rule})"));
        }
        if let Some(h) = a.head
            && Some(h) != makeup::your_coach(w)
            && a.by != Party::Coach(h)
        {
            add(Party::Coach(h), "the head coach then".into());
        }
        if let Some(s) = a.staff
            && a.by != Party::Coach(s)
        {
            add(Party::Coach(s), format!("on the staff over it ({rule})"));
        }
    }
    let involved: Vec<Value> = men.into_iter().map(|(p, what)| json!({ "who": party(w, p), "part": what })).collect();
    let y = yours::yours(w, k);
    let interviews: Vec<Value> = match y {
        Some(y) if open && y.drawn => y
            .men
            .iter()
            .map(|m| {
                let a = &w.infractions.acts[m.act as usize];
                json!({
                    "who": party(w, m.who),
                    "part": part_words(m.part),
                    "about": lower_first(book::rule(a.rule).name),
                    "inside": m.inside,
                    "said": said_words(m.said),
                    "true": m.said == Said::Truth,
                })
            })
            .collect(),
        _ => Vec::new(),
    };
    let you = y.and_then(|y| {
        let said = y.said.map(said_words)?;
        Some(json!({ "said": said, "when": y.interview.map(|d| short_text_from(d, w.today)) }))
    });
    json!({ "across": across, "involved": involved, "interviews": interviews, "you": you, "drawn": y.is_some_and(|y| y.drawn) })
}

// --- Your choices ----------------------------------------------------------------------------

/// What you did in the case, from your part on its steps.
fn choices(w: &World, k: u32, c: &Case) -> Vec<Value> {
    let Some(y) = yours::yours(w, k) else { return Vec::new() };
    let mut v: Vec<Value> = Vec::new();
    let mut add = |what: &str, why: String| v.push(json!({ "what": what, "why": why }));
    let school = at_school(c);
    match y.word {
        Some(Word::Cooperate) => add("Your word to the staff", "Everyone cooperates and tells the truth.".into()),
        Some(Word::Straight) => add(
            "Your word to the staff",
            "Get the story straight first. If it comes out, it is its own violation.".into(),
        ),
        None => {}
    }
    if let Some(s) = y.said {
        let who = if school {
            "the association"
        } else if at_club(c) {
            "the league"
        } else {
            "the investigator"
        };
        add(
            if school { "Your answer" } else { "Your interview" },
            format!(
                "You {} {who}.",
                match s {
                    Said::Truth => "told the truth to",
                    Said::Denied => "denied it to",
                    Said::Refused => "refused to answer",
                }
            ),
        );
    }
    if let Some(p) = y.path {
        add("Your path", format!("{}.", upper_first(p.words())));
    }
    if !y.repaid.is_empty() {
        let who: Vec<String> = y.repaid.iter().map(|&id| party(w, Party::Player(id))).collect();
        add("The money", format!("You asked for it back, and {} gave it back.", inf_list(&who)));
    }
    if let Some(d) = y.sat {
        let day = short_text_from(d, w.today);
        if school {
            add("The boy", format!("You held him out from {day} until the ruling."));
        } else {
            add("The player", format!("{} out from {day} until it's settled.", held(w, k)));
        }
    }
    if steps(c).and_then(|s| s.appeal).is_some() {
        add("The ruling", format!("You appealed it to {}.", board(c)));
    }
    if y.gave_back {
        add("Your pay", "You gave back a tenth of your pay for the rest of your deal.".into());
    }
    for p in &c.penalties {
        if let Penalty::Suspension { interim: Some(i), .. } = *p {
            let when = if suspension::holds(w, c, p) {
                "coaches your games while you sit"
            } else {
                "coached your games while you sat"
            };
            add("Your interim", format!("{} {when}.", links::coach(i, &w.coaches[i].name)));
        }
    }
    if y.fired.is_some() {
        add(
            "Your job",
            if y.out { "You were let go for cause." } else { "You coach out the season, then you're out for cause." }
                .into(),
        );
    }
    v
}

/// "You sit <the man a Commission case is about>".
fn held(w: &World, k: u32) -> String {
    let repaid = yours::yours(w, k).map_or(Vec::new(), |y| y.repaid.clone());
    let mut who: Vec<String> = Vec::new();
    for &a in &w.infractions.cases[k as usize].acts {
        if let Some(p @ Party::Player(id)) = w.infractions.acts[a as usize].other
            && !repaid.contains(&id)
        {
            let name = party(w, p);
            if !who.contains(&name) {
                who.push(name);
            }
        }
    }
    format!("You sit {}", if who.is_empty() { "the player".into() } else { inf_list(&who) })
}

/// The case a compliance meeting was called for. The notice, the interview,
/// the allegations and the rulings carry its number; a break your director
/// or your principal brought you is in a case once a body took it up.
fn called_for(w: &World, s: &Scene) -> Option<u32> {
    if s.kind != Meet::Compliance {
        return None;
    }
    match s.b {
        yours::INQUIRY
        | yours::INTERVIEW
        | yours::ALLEGATIONS
        | yours::DECISION
        | commission_seat::ASK
        | commission_seat::FINDING
        | school_seat::ANSWER
        | school_seat::RULING
        | club_seat::ANSWER
        | club_seat::RULING => u32::try_from(s.a).ok(),
        _ => w.infractions.acts[brought(w, s)? as usize].case,
    }
}

/// The break your director or your principal brought you in a meeting.
fn brought(w: &World, s: &Scene) -> Option<u32> {
    let bring = s.kind == Meet::Compliance && matches!(s.b, yours::BRING | school_seat::BRING);
    bring.then(|| w.infractions.leads.get(s.a as usize).map(|l| l.act)).flatten()
}

/// The compliance meetings this case brought you: your director bringing
/// its break, the notice, the interview, the allegations, the decision,
/// your principal at a high school.
fn meeting_scenes<'a>(w: &'a World, k: u32, c: &Case) -> Vec<&'a Scene> {
    let its = |s: &&Scene| match brought(w, s) {
        Some(act) => c.acts.contains(&act),
        None => called_for(w, s) == Some(k),
    };
    let mut v: Vec<&Scene> = w.folk.scenes.iter().filter(its).collect();
    v.sort_by_key(|s| (s.date, s.id));
    v
}

fn meetings(w: &World, k: u32, c: &Case) -> Vec<Value> {
    meeting_scenes(w, k, c)
        .into_iter()
        .map(|s| {
            let waiting = !s.done && s.handed.is_none();
            json!({
                "scene": s.id,
                "title": s.title,
                "when": short_text_from(s.date, w.today),
                "day": iso(s.date),
                "waiting": waiting,
                "due": waiting && s.date <= w.today,
                "handed": s.handed.is_some(),
                "outcome": s.outcome.first(),
            })
        })
        .collect()
}

// --- Factors ------------------------------------------------------------------------------

fn factors(c: &Case) -> Value {
    let Some(s) = steps(c).filter(|s| !s.factors.is_empty()) else { return Value::Null };
    let (against, held): (Vec<_>, Vec<_>) = s.factors.iter().partition(|f| f.aggravating());
    let words = |v: Vec<&case::Factor>| v.into_iter().map(|f| upper_first(f.words())).collect::<Vec<_>>();
    json!({ "for": words(held), "against": words(against) })
}

// --- Penalties ------------------------------------------------------------------------------

/// Where a penalty stands today: running, ahead or done.
fn state(w: &World, from: Option<Date>, until: Option<Date>) -> &'static str {
    match (from, until) {
        (Some(f), _) if f > w.today => "ahead",
        (_, Some(u)) if u > w.today => "now",
        (_, Some(_)) => "done",
        _ => "done",
    }
}

pub(super) fn season_state(w: &World, first: i32, last: i32) -> &'static str {
    let s = w.dates.season;
    if first > s {
        "ahead"
    } else if last >= s {
        "now"
    } else {
        "done"
    }
}

fn penalties(w: &World, c: &Case) -> Vec<Value> {
    let school = at_school(c);
    let decided = c.decided.unwrap_or(w.today);
    let first = w.season_of(decided) + i32::from(!school);
    let you = makeup::your_coach(w);
    let coach = |k: usize| if Some(k) == you { "You".to_string() } else { links::coach(k, &w.coaches[k].name) };
    let player = |id: u32| party(w, Party::Player(id));
    let mut v: Vec<Value> = Vec::new();
    let mut add = |what: String, lands: String, when: String, st: &str| {
        v.push(json!({ "what": what, "lands": lands, "when": when, "state": st }));
    };
    for p in &c.penalties {
        match *p {
            Penalty::Probation { until } => add(
                "Probation".into(),
                "The program's record: a new case before it ends counts as a repeat.".into(),
                format!("Through {}", short_text_year(until)),
                state(w, None, Some(until)),
            ),
            Penalty::Fine { dollars, who } => {
                let to = match who {
                    Some(p) if inf::coach_of(w, p) == you && you.is_some() => "You pay it.".into(),
                    Some(p) => format!("{} pays it.", party(w, p)),
                    None if at_club(c) => "The club pays it.".into(),
                    None if school => "Paid from the school's game-day money.".into(),
                    None => "Paid from the football budget.".into(),
                };
                add(
                    format!("A {} fine", afm_engine::world::front_office::dollars(dollars)),
                    to,
                    short_text_year(decided),
                    "done",
                )
            }
            Penalty::Scholarships { total, a_season, until } => add(
                noun(total as usize, "scholarship", "scholarships"),
                format!("Off the roster's scholarship room: {a_season} a season."),
                format!("Through the {until} season"),
                season_state(w, first, until),
            ),
            Penalty::Postseason { years, until } => add(
                if years > 1 { format!("No postseason for {}", noun(years as usize, "season", "seasons")) } else { "No postseason".into() },
                if school {
                    "The playoffs: the school is left out of the bracket.".into()
                } else {
                    "No bowl, playoff or title game.".into()
                },
                format!("Through the {until} season"),
                season_state(w, until + 1 - years as i32, until),
            ),
            Penalty::Visits { cut, cap, from, until } => add(
                format!("Official visits down {:.0}%", cut * 100.0),
                format!("The recruiting board: at most {cap} official visitors a year."),
                format!("{} to {}", short_text_year(from), short_text_year(until)),
                state(w, Some(from), Some(until)),
            ),
            Penalty::Calls { from, until } => add(
                format!("{} without recruiting calls", noun((from.days_to(until) / 7) as usize, "week", "weeks")),
                "Your staff's calls to recruits stop. Messages still go.".into(),
                format!("{} to {}", short_text_year(from), short_text_year(until)),
                state(w, Some(from), Some(until)),
            ),
            Penalty::ShowCause { coach: k, years, until, .. } => add(
                format!("{}: a {years}-year show-cause order", coach(k)),
                "College jobs: none while it runs, and a school that hires him takes on his limits. High school and NFL jobs stay open.".into(),
                format!("Through {until}"),
                if until >= w.year { "now" } else { "done" },
            ),
            Penalty::Suspension { season, interim, games, coach: man, from, served, by, .. } => {
                use suspension::{By, UNTIL_HE_ANSWERS};
                let Some(span) = suspension::span(w, c, p) else { continue };
                let who = match interim {
                    Some(i) if span.over => format!("{} coached the games.", links::coach(i, &w.coaches[i].name)),
                    Some(i) => format!("{} coaches the games.", links::coach(i, &w.coaches[i].name)),
                    None if span.waits.is_some() => "He sits them wherever he is next a college head coach.".into(),
                    None => "The interim on the sideline is named the week of the first game he misses.".into(),
                };
                let whose = match by {
                    By::Ruling => "",
                    By::School if games == UNTIL_HE_ANSWERS => " The Commission's agreement asks it of the school.",
                    By::School => " The school's own call, and the NCAA counts these games toward its own.",
                    By::Conference => " The conference's call: the games stay on his record.",
                };
                let sat = match (served, games) {
                    (0, _) => String::new(),
                    (n, UNTIL_HE_ANSWERS) => format!(" {} so far.", noun(n as usize, "game", "games")),
                    (n, all) => format!(" {n} of {all} served."),
                };
                let what = if games == UNTIL_HE_ANSWERS {
                    "until he answers".to_string()
                } else {
                    format!("{} {}", if from.is_some() { "for" } else { "the first" }, noun(games as usize, "game", "games"))
                };
                let when = match (span.waits, span.back) {
                    (Some(y), _) => format!("Runs through the {y} season"),
                    (_, Some(d)) => format!("The {season} season, back {}", short_text_year(d)),
                    _ => format!("The {season} season"),
                };
                let mut now = state(w, Some(span.from), span.back);
                if span.over {
                    now = "done";
                } else if now == "done" {
                    now = "now";
                }
                add(
                    format!("{} out {what}", man.map_or("The head coach".to_string(), &coach)),
                    format!("Game day: {who} Practice and talks in between count too.{whose}{sat}"),
                    when,
                    now,
                )
            }
            Penalty::Vacated { season, wins } => add(
                format!("{} vacated from {season}", noun(wins as usize, "win", "wins")),
                "The record books: the games stay played, the wins come off.".into(),
                short_text_year(decided),
                "done",
            ),
            Penalty::Forfeits { season, wins } => add(
                format!("{} forfeited", noun(wins as usize, "win", "wins")),
                format!("The {season} standings: each a loss, and a win for the school beaten."),
                format!("The {season} season"),
                "done",
            ),
            Penalty::Ineligible { player: id, games, through } => add(
                format!("{} out {}", player(id), noun(games as usize, "game", "games")),
                if at_club(c) { "The depth chart.".into() } else { "His eligibility and the depth chart.".into() },
                format!("Through {}", short_text_year(through)),
                state(w, None, Some(through)),
            ),
            Penalty::CoachOut { coach: p, games, until } => {
                let who = match inf::coach_of(w, p) {
                    Some(k) => coach(k),
                    None => party(w, p),
                };
                let mine = who == "You";
                let who = if mine { "You are".to_string() } else { who };
                let what = match (at_club(c), games) {
                    (false, 20..) => format!("{who} suspended two years"),
                    (false, 10..) => format!("{who} suspended a year"),
                    (true, 17..) => format!("{who} suspended for a season"),
                    (_, n) => format!("{who} suspended {}", noun(n as usize, "game", "games")),
                };
                add(
                    what,
                    if mine {
                        "Game day: your staff has the games. The week stays yours.".into()
                    } else {
                        "Game day: the staff coaches without him, wherever he coaches.".into()
                    },
                    format!("Through {}", short_text_year(until)),
                    state(w, None, Some(until)),
                )
            }
            Penalty::Practices { lost, season, .. } => add(
                format!("{} taken away", noun(lost as usize, "practice", "practices")),
                "Training: the practice weeks of that block.".into(),
                format!("The {season} season"),
                season_state(w, season, season),
            ),
            Penalty::SitOut { player: id } => {
                add(format!("{} sits out", player(id)), "His eligibility.".into(), short_text_year(decided), "done")
            }
            Penalty::Disassociation => add(
                "The booster cut off".into(),
                "Capital's donors and the collective: no more money from him to the program.".into(),
                short_text_year(decided),
                "now",
            ),
            Penalty::Warning => add(
                "A warning letter".into(),
                "Nothing lands yet. A repeat inside two years goes to the NCAA.".into(),
                short_text_year(decided),
                "done",
            ),
            Penalty::Referral => add(
                "Sent to NCAA enforcement".into(),
                if commission(c) && c.penalties.iter().any(|p| matches!(p, Penalty::Warning | Penalty::Fine { .. })) {
                    "An NCAA case over how the Commission's questions were answered.".into()
                } else {
                    "An NCAA case, opened at its allegations.".into()
                },
                short_text_year(decided),
                "done",
            ),
            Penalty::Standing { coach: p, .. } => add(
                if inf::coach_of(w, p) == you && you.is_some() {
                    "Your name took a hit".into()
                } else {
                    format!("{}'s name took a hit", party(w, p))
                },
                "Hiring and recruiting read a coach's name.".into(),
                short_text_year(decided),
                "done",
            ),
            Penalty::Settlement { dollars } => add(
                format!("A {} settlement", afm_engine::world::front_office::dollars(dollars)),
                "Paid from the collective.".into(),
                short_text_year(decided),
                "done",
            ),
            Penalty::Sanction => add("Sanctioned".into(), "The school's record with its association.".into(), short_text_year(decided), "done"),
            Penalty::Pick { year, round } => add(
                format!("The {year} {} pick forfeited", league::round_words(round)),
                "The draft: the club has no pick there.".into(),
                format!("The {year} draft"),
                if year >= league::next_draft(w) { "ahead" } else { "done" },
            ),
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn firmness_reads_in_words() {
        assert_eq!(firm_words(Firm::Firm, None).0, "Firm");
        assert_eq!(firm_words(Firm::Thin, Some(Body::Commission)).0, "Thin");
        assert_eq!(said_words(Said::Denied), "Denied it");
        assert_eq!(lower_first("Told the truth"), "told the truth");
    }
}
