//! Who tells a story (S3): one story told by everyone, each from his own
//! angle and in his own voice. The facts come from the story's record; the
//! angle from who speaks and what he knows. Beat writers report from their
//! sources (a reporter's accuracy decides whether his report holds), the
//! national columnists take the big picture, the radio and the fans are
//! loud and split, players post, parents call in, rival coaches use it,
//! your staff tells you what is really going on. Lines come from the story
//! bank (`data/lines/stories/storylines.txt`), keyed by kind, family and
//! beat, and know the story's history ("for the third week running");
//! quotes come from the people bank (`data/lines/storylines.txt`) in the
//! speaker's own voice.

use super::{Beat, BeatKind, Family, K, Part, RULE, Story, Voice, Who, add_beat, go_public};
use crate::calendar::{Event, Kind, Level, Link, Loudness};
use crate::world::World;
use crate::world::folk::cast::{self, Role};
use crate::world::folk::voice::{Facts, Pen, Speaker};
use crate::world::stories::lines::Fill;
use crate::world::stories::{TeamKey, short_name, team_fill, team_in_text};

/// A name and its last word, and the player's position.
struct Name {
    full: String,
    last: String,
    first: String,
    pos: Option<&'static str>,
}

fn split(full: String, pos: Option<&'static str>) -> Name {
    let parts: Vec<&str> = full.split_whitespace().collect();
    let last = match parts.as_slice() {
        [.., l, s] if matches!(*s, "Jr." | "Sr." | "II" | "III" | "IV") => format!("{l} {s}"),
        [.., l] => l.to_string(),
        _ => full.clone(),
    };
    let first = parts.first().map_or_else(String::new, |s| s.to_string());
    Name { full: full.clone(), last, first, pos }
}

/// A cast member's name, from the world or, once he has left it, from the
/// names the story kept when it ended.
fn name_in(w: &World, s: &Story, who: Who) -> Option<Name> {
    name_of(w, who).or_else(|| s.names.iter().find(|x| x.0 == who).map(|x| split(x.1.clone(), None)))
}

fn name_of(w: &World, who: Who) -> Option<Name> {
    match who {
        Who::Player(id) => {
            let i = super::pi(w, id)?;
            let p = &w.people[i];
            Some(split(p.name.clone(), Some(p.player.position.name())))
        }
        Who::Coach(c) => w.coaches.get(c as usize).map(|c| split(c.name.clone(), None)),
        Who::Team(t) => Some(split(team_in_text(w, t), None)),
        Who::Boss(t) => {
            let b = crate::world::folk::boss::boss(w, super::folk_team(t));
            Some(split(b.name.clone(), None))
        }
        Who::Parent(id) => {
            let i = super::pi(w, id)?;
            let p = &w.people[i];
            let last = crate::world::names::surname_of(&p.name).to_string();
            Some(Name {
                full: format!("{} father", crate::world::pro::possessive(&last)),
                last: last.clone(),
                first: String::new(),
                pos: None,
            })
        }
    }
}

/// Position words for lines ("quarterback").
pub(crate) fn pos_word(p: &str) -> &'static str {
    match p {
        "QB" => "quarterback",
        "RB" => "running back",
        "WR" => "receiver",
        "TE" => "tight end",
        "OT" => "tackle",
        "IOL" => "guard",
        "EDGE" => "edge rusher",
        "DT" => "defensive tackle",
        "LB" => "linebacker",
        "CB" => "cornerback",
        "S" => "safety",
        "K" => "kicker",
        "P" => "punter",
        _ => "long snapper",
    }
}

const NUMBERS: [&str; 13] =
    ["no", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
const ORDINALS: [&str; 13] = [
    "", "first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth", "eleventh",
    "twelfth",
];

/// The lead's he or she: your own coach as you set it up, a boss as drawn,
/// everyone else he.
pub(crate) fn lead_pro(w: &World, s: &Story) -> crate::world::pronoun::Pro {
    match s.lead() {
        Some(Who::Coach(c)) => crate::world::pronoun::coach(w, c as usize),
        Some(Who::Boss(t)) => {
            crate::world::pronoun::Pro::of_she(crate::world::folk::boss::boss(w, super::folk_team(t)).she)
        }
        _ => crate::world::pronoun::Pro::HE,
    }
}

/// Every value a story's lines may name.
pub(crate) fn fill(w: &World, s: &Story) -> Fill {
    let mut f = Fill::new();
    // Where it is told: a line tagged {at_hs}, {at_college}, {at_pro},
    // {amateur} (high school or college) or {not_hs} fits only those
    // levels (each fills empty), and {gameday} is the day the games are
    // played (Friday nights in high school, a pro game's own day).
    let level = if s.level == Level::Recruiting { Level::Recruiting } else { s.team.map_or(s.level, |t| t.level()) };
    f = match level {
        Level::HighSchool => f.tag("at_hs").tag("amateur"),
        Level::College => f.tag("at_college").tag("amateur").tag("not_hs"),
        Level::Recruiting => f.tag("amateur"),
        _ => f.tag("at_pro").tag("not_hs"),
    };
    // When it is told: a line about a game or a week of practice needs its
    // level's season on ({in_season}).
    f = if super::detect::in_season(w, level) { f.tag("in_season") } else { f.tag("off_season") };
    let usual = match level {
        Level::HighSchool => "Friday",
        Level::Nfl | Level::Other => "Sunday",
        _ => "Saturday",
    };
    let gameday = match s.due.filter(|d| *d >= w.today && w.today.days_to(*d) <= 7).map(|d| d.weekday()) {
        Some(crate::calendar::Weekday::Mon) => "Monday night",
        Some(crate::calendar::Weekday::Thu) => "Thursday night",
        Some(crate::calendar::Weekday::Fri) => "Friday night",
        Some(crate::calendar::Weekday::Sat) => "Saturday",
        Some(crate::calendar::Weekday::Sun) => "Sunday",
        _ => usual,
    };
    f = f.set("gameday", gameday);
    if s.kind == K::FreshmanStarter.id() {
        // A rookie in the pros; in high school a ninth or tenth grader.
        let young = match level {
            Level::Nfl | Level::Other => "rookie",
            Level::HighSchool => match s.lead_player().and_then(|p| super::pi(w, p)) {
                Some(i) if w.people[i].class_of - s.season <= 3 => "sophomore",
                _ => "freshman",
            },
            _ => "freshman",
        };
        f = f.set("young", young);
    }
    if let Some(t) = s.team {
        f = team_fill(w, t, f);
        if let Some(c) = head_coach(w, t)
            && let Some(n) = name_of(w, Who::Coach(c as u32))
        {
            f = f.set("coach", n.full).set("coach_last", n.last);
        }
    }
    if let Some(o) = s.other {
        f = f.set("other", team_in_text(w, o)).set("other_short", short_name(w, o));
    }
    for (part, key, last, first, pos) in [
        (Part::Lead, "lead", "lead_last", "lead_first", "lead_pos"),
        (Part::Rival, "rival", "rival_last", "rival_first", "rival_pos"),
    ] {
        if let Some(m) = s.cast.iter().find(|m| m.part == part)
            && let Some(n) = name_in(w, s, m.who)
        {
            f = f.set(key, n.full).set(last, n.last).set(first, n.first);
            if let Some(p) = n.pos {
                f = f.set(pos, pos_word(p));
            }
        }
    }
    // The lead's he or she: {he} {him} {his} {He} {His} {himself} {man}. Your
    // own coach as you set it up, a boss as drawn, everyone else he.
    let pro = lead_pro(w, s);
    f = f
        .set("he", pro.he())
        .set("him", pro.him())
        .set("his", pro.his())
        .set("He", pro.he_cap())
        .set("His", pro.his_cap())
        .set("himself", pro.himself())
        .set("man", pro.man());
    if let Some(t) = s.team {
        let b = crate::world::folk::boss::boss(w, super::folk_team(t));
        f = f.set("boss", b.name.clone()).set("boss_title", crate::text::lower(&b.title));
        if s.kind == K::VoteOfConfidence.id() {
            f = f.set("other_name", b.name.clone());
        }
    }
    for (k, key) in ["n", "n2", "n3", "n4"].iter().enumerate() {
        if s.nums[k] != 0 {
            f = f.set(key, s.nums[k].to_string());
        }
    }
    if s.nums[0] > 0 && (s.nums[0] as usize) < NUMBERS.len() {
        f = f.set("n_words", NUMBERS[s.nums[0] as usize]);
    }
    f = numbers(w, s, f);
    // A Hall of Fame candidate long gone from the world's people.
    if f.get("lead").is_none() && !s.word.is_empty() && s.kind == K::HallCall.id() {
        let last = crate::world::names::surname_of(&s.word).to_string();
        f = f.set("lead", s.word.clone()).set("lead_last", last);
    }
    if let Some(t) = s.team {
        let (wn, l) = record_now(w, t);
        if wn + l > 0 {
            f = f.set("record", format!("{wn}-{l}"));
        }
    }
    let weeks = (s.age(w.today) / 7).max(0) as usize;
    if weeks >= 2 {
        f = f.set("weeks", if weeks < NUMBERS.len() { NUMBERS[weeks].to_string() } else { weeks.to_string() });
        if weeks < ORDINALS.len() {
            f = f.set("nth_week", ORDINALS[weeks]);
        }
    }
    if s.age(w.today) >= 20 {
        f = f.set("since", crate::calendar::month_name(s.opened.month()));
    }
    if !s.word.is_empty() {
        let key = match K::ALL.get(s.kind as usize) {
            Some(K::TrophyGame) => "trophy",
            Some(K::ConferenceRace | K::Realignment) => "conf",
            Some(K::RecordChase | K::CareerRecord) => "holder",
            Some(K::PositionSwitch) => "pos",
            Some(K::AwardRace) => "award",
            _ => "word",
        };
        f = f.set(key, s.word.clone()).set("word", s.word.clone());
        if s.kind == K::PositionSwitch.id() {
            f = f.set("pos", pos_word(&s.word));
        }
    }
    // An ambition said out loud is asked about in its own terms.
    if s.kind == K::YourAmbition.id()
        && let Some(a) = crate::world::legacy::ambitions::of_story(w, s)
    {
        f = f.set("goal", crate::world::legacy::ambitions::goal(w, a));
    }
    f = f.set("season", s.season.to_string()).set("year", w.year.to_string());
    let q = question_with(s, &f);
    f.set("question", q)
}

/// A count in words up to twelve ("three"), digits above.
fn count(n: i32) -> String {
    if (0..NUMBERS.len() as i32).contains(&n) { NUMBERS[n as usize].to_string() } else { n.to_string() }
}

fn stars(n: i32) -> String {
    match n {
        1..=5 => format!("{}-star", NUMBERS[n as usize]),
        _ => "unrated".to_string(),
    }
}

/// Named numbers by kind, so lines read "$12 million", "8 of 13" and
/// "No. 4 in the country" instead of bare numbers.
fn numbers(w: &World, s: &Story, mut f: Fill) -> Fill {
    use crate::world::folk::facts::thousands;
    let n = s.nums;
    let Some(&kind) = K::ALL.get(s.kind as usize) else { return f };
    match kind {
        K::BuyoutWatch if n[0] > 0 => f = f.set("money", crate::numbers::money_said(n[0] as f64 * 1e6)),
        K::HotSeat if n[3] > 0 => f = f.set("money", crate::numbers::money_said(n[3] as f64 * 1e6)),
        _ => {}
    }
    match kind {
        K::HotSeat | K::ExtensionTalks | K::YourContract if n[2] > 2000 => f = f.set("through", n[2].to_string()),
        K::KickerSlump if n[1] > 0 => f = f.set("made", n[0].to_string()).set("tried", n[1].to_string()),
        K::CareerRecord | K::RecordChase if n[1] > 0 => {
            let stat = super::detect::weekly::stat_name(n[2]);
            if !stat.is_empty() {
                f = f
                    .set("stat", stat)
                    .set("mark", thousands(n[0].max(0) as u32))
                    .set("record_mark", thousands(n[1] as u32))
                    .set("to_go", thousands((n[1] - n[0]).max(0) as u32))
                    .set("scope", super::detect::weekly::record_scope(n[2]));
            }
        }
        // A rise names his place at his spot (developer loop DL8), and a
        // late pick how many times every club passed on him.
        K::Breakout | K::FreshmanStar | K::WalkOnStar | K::LateRoundGem if n[1] > 0 && n[1] < 99 => {
            if let Some(pos) = super::detect::rises::story_pos(s) {
                let pro = s.team.is_some_and(|t| matches!(t.level(), Level::Nfl | Level::Other));
                f = f.set("spot_rank", super::detect::rises::spot_rank(pos, n[1], pro));
            }
            if kind == K::LateRoundGem
                && let Some(i) = s.lead_player().and_then(|id| super::pi(w, id))
                && let Some(p) = super::detect::rises::passed_on(w, i)
            {
                f = f.set("passed", p);
            }
        }
        K::Turnaround if n[2] + n[3] > 0 => f = f.set("last_record", format!("{}-{}", n[2], n[3])),
        K::Drought if n[0] > 1900 => {
            f = f.set("since_year", n[0].to_string()).set("years", count(w.year - n[0]));
        }
        K::LateRiser if n[1] > 0 => f = f.set("stars_was", stars(n[0])).set("stars_now", stars(n[1])),
        K::PortalExodus if n[0] > 0 => f = f.set("gone", count(n[0])).set("starters", count(n[1])),
        K::LeagueSuspension | K::SuspensionReturn if n[0] > 0 => {
            f = f.set("games", if n[0] == 1 { "one game".to_string() } else { format!("{} games", count(n[0])) });
        }
        K::CoordinatorHeat if n[1] > 0 => {
            f = f
                .set("unit", if n[2] == 1 { "offense" } else { "defense" })
                .set("rank_of", format!("{} of {}", n[0], n[1]));
        }
        K::Unbeaten | K::LosingStreak | K::RivalryStreak | K::Dynasty | K::Graveyard | K::CantBeatRival if n[0] > 0 => {
            // The run after this week's game, for its ending.
            f = f.set("count", count(n[0])).set("count_next", count(n[0] + 1));
        }
        K::CoachMilestone | K::YourMilestone if n[0] > 0 => f = f.set("milestone", n[0].to_string()),
        _ => {}
    }
    f
}

/// The story's question with its names filled.
pub fn question(w: &World, s: &Story) -> String {
    let f = fill(w, s);
    question_with(s, &f)
}

/// The question a story asks, as its fill allows: a coach wanted elsewhere
/// with no team of his own to leave is asked about the job alone.
fn asked(s: &Story, f: &Fill) -> &'static str {
    let q = s.def().question;
    if f.get("team").is_none() && q.contains("leave {team} for {other}") {
        return "Will {lead} take the {other_short} job?";
    }
    if f.get("goal").is_some() && s.kind == K::YourAmbition.id() {
        return "Can {lead} {goal}?";
    }
    q
}

/// The question as it reads inside a line ("It comes to a head this week:
/// will Alabama ..."): the story's own first word in lower case, a name
/// that opens it as written.
pub fn question_inside(w: &World, s: &Story) -> String {
    let f = fill(w, s);
    question_from(s, &f, true)
}

fn question_with(s: &Story, f: &Fill) -> String {
    question_from(s, f, false)
}

fn question_from(s: &Story, f: &Fill, inside: bool) -> String {
    let lowered;
    let q = if inside && !asked(s, f).starts_with('{') {
        lowered = crate::text::lower_first(asked(s, f));
        lowered.as_str()
    } else {
        asked(s, f)
    };
    let mut out = String::with_capacity(q.len() + 24);
    let mut rest = q;
    while let Some(a) = rest.find('{') {
        out.push_str(&rest[..a]);
        let after = &rest[a + 1..];
        let Some(z) = after.find('}') else { break };
        let key = &after[..z];
        let v = f.get(key).map(str::to_string).unwrap_or_else(|| match key {
            // Someone gone from the world: named by what he was in it.
            "lead" | "rival" => {
                let part = if key == "lead" { Part::Lead } else { Part::Rival };
                match s.cast.iter().find(|m| m.part == part).map(|m| m.who) {
                    Some(Who::Coach(_)) => "the coach",
                    Some(Who::Team(_)) => "the team",
                    _ if s.family() == Family::Recruiting => "the recruit",
                    _ => "the player",
                }
                .to_string()
            }
            "other" | "other_name" => "the other side".to_string(),
            "team" => "the team".to_string(),
            "n" => "the next one".to_string(),
            "money" => "the buyout".to_string(),
            _ => "it".to_string(),
        });
        out.push_str(&v);
        rest = &after[z + 1..];
    }
    out.push_str(rest);
    if inside { crate::world::stories::lines::tidy_inside(&out) } else { crate::world::stories::lines::tidy(&out) }
}

/// The names a story's question asks for that its fill doesn't have (its
/// lead gone from the world, a team story asking for a person): the
/// scripted seasons list them.
pub fn question_gaps(w: &World, s: &Story) -> Vec<String> {
    let f = fill(w, s);
    let mut gaps = Vec::new();
    let mut rest = asked(s, &f);
    while let Some(a) = rest.find('{') {
        let after = &rest[a + 1..];
        let Some(z) = after.find('}') else { break };
        if f.get(&after[..z]).is_none() {
            gaps.push(after[..z].to_string());
        }
        rest = &after[z + 1..];
    }
    gaps
}

pub(crate) fn head_coach(w: &World, t: TeamKey) -> Option<usize> {
    crate::world::folk::Team::head_coach(super::folk_team(t), w)
}

/// A team's record this season so far.
pub(crate) fn record_now(w: &World, t: TeamKey) -> (u32, u32) {
    crate::world::folk::facts::record_now(w, super::folk_team(t))
}

/// Whose lines a story may borrow past its own kind's.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shared {
    /// Its family's, then any story's.
    Family,
    /// Any story's only: off the field, but nobody did anything wrong.
    Any,
    /// None but its own kind's: a death in the family.
    Own,
}

/// The off-field family holds both the men in trouble and the men who are
/// not. Its shared lines were written for the first (callers who want him
/// gone, an apology, discipline), so the others never borrow them.
fn shared(s: &Story) -> Shared {
    match K::ALL.get(s.kind as usize) {
        Some(K::FamilyLoss) => Shared::Own,
        Some(K::Academics | K::PublicFeud | K::NilDispute | K::SecondOpinion | K::RoomRift) => Shared::Any,
        _ => Shared::Family,
    }
}

/// The keys a beat's line is looked for under, most specific first.
fn keys(s: &Story, what: BeatKind, extra: Option<&str>) -> Vec<String> {
    let def = s.def();
    let fam = def.family.key();
    let (family, any) = match shared(s) {
        Shared::Family => (true, true),
        Shared::Any => (false, true),
        Shared::Own => (false, false),
    };
    let b = what.key();
    let mut v = Vec::with_capacity(6);
    match what {
        BeatKind::Resolve => {
            let e = def.ending_key(s.ending);
            v.push(format!("sl.{}.end.{e}", def.key));
            // An ending any kind can have (he left the team, sanity check
            // J4) before the kind's own general end line.
            v.push(format!("sl.any.end.{e}"));
            v.push(format!("sl.{}.end", def.key));
            v.push(format!("sl.{fam}.end"));
            v.push("sl.any.end".to_string());
        }
        _ => {
            if let Some(x) = extra {
                v.push(format!("sl.{}.{b}.{x}", def.key));
                if family {
                    v.push(format!("sl.{fam}.{b}.{x}"));
                }
                if any {
                    v.push(format!("sl.any.{b}.{x}"));
                }
            }
            v.push(format!("sl.{}.{b}", def.key));
            if family {
                v.push(format!("sl.{fam}.{b}"));
            }
            if any {
                v.push(format!("sl.any.{b}"));
            }
        }
    }
    v
}

/// A beat's line from the bank, with the story's names and history.
/// The lines another story told that a story must not tell again: all of
/// them from its own season, else those told this season (`line`).
fn told_lines(
    o: &Story,
    season: i32,
    now: std::ops::Range<crate::calendar::Date>,
) -> impl Iterator<Item = String> + '_ {
    let same = o.season == season;
    o.beats.iter().filter(move |b| !b.text.is_empty() && (same || now.contains(&b.date))).map(|b| b.text.clone())
}

pub(crate) fn line(w: &mut World, s: &Story, what: BeatKind, extra: Option<&str>, f: &Fill) -> Option<String> {
    let seed = w.options.seed;
    let year = w.year;
    // Never a line this story already told, nor one his other stories told
    // this season (the same story come back included): a person hears a
    // line once. A story opened after the Super Bowl belongs to the next
    // football year, so the lines of the weeks before count by their dates.
    let lead = s.lead();
    // The days of this football year (sanity check O2).
    let now = w.season_days(w.season_now());
    let kin = |o: &Story| {
        o.id != s.id && ((o.kind == s.kind && o.subject == s.subject) || lead.is_some() && o.lead() == lead)
    };
    let (open, ended) = (&w.storylines.open, &w.storylines.ended);
    // A long list of stories is walked on all cores, in the same order
    // (world speed lane).
    let others: Vec<String> = if open.len() + ended.len() >= 2048 {
        use rayon::prelude::*;
        open.par_iter()
            .chain(ended.par_iter())
            .filter(|o| kin(o))
            .flat_map_iter(|o| told_lines(o, s.season, now.clone()))
            .collect()
    } else {
        open.iter().chain(ended).filter(|o| kin(o)).flat_map(|o| told_lines(o, s.season, now.clone())).collect()
    };
    let said: Vec<&str> = s
        .beats
        .iter()
        .filter(|b| !b.text.is_empty())
        .map(|b| b.text.as_str())
        .chain(others.iter().map(String::as_str))
        .collect();
    for k in keys(s, what, extra) {
        if let Some(t) = w.storylines.line(seed, &k, f, year, &said) {
            return Some(t);
        }
    }
    None
}

/// The text of a beat by a voice (a plain line when the bank has none).
pub(crate) fn text(w: &mut World, id: u32, what: BeatKind, by: Voice) -> String {
    let Some(s) = w.storylines.get(id).cloned() else { return String::new() };
    let f = fill(w, &s);
    if let Some(t) = line(w, &s, what, None, &f) {
        return t;
    }
    plain(&s, what, by, &f)
}

/// The fallback when the bank has nothing for a beat.
fn plain(s: &Story, what: BeatKind, _by: Voice, f: &Fill) -> String {
    let q = f.get("question").unwrap_or("").to_string();
    let team = f.get("team").unwrap_or("the team");
    if shared(s) == Shared::Own {
        return format!("{} and his family are still getting through it.", f.get("lead").unwrap_or("He"));
    }
    match what {
        BeatKind::Spark | BeatKind::Seed => format!("{q} The question is out in the open now."),
        BeatKind::Peak => format!("It comes to a head this week: {}", question_from(s, f, true)),
        BeatKind::Resolve => {
            let e = s.def().ending_key(s.ending).replace('_', " ");
            format!("{} has its answer ({e}).", s.kind_name())
        }
        BeatKind::Fizzle => format!("The talk around {team} has moved on."),
        _ => q,
    }
}

/// How loud a beat is on the calendar; None keeps it off the feed.
/// Whether a beat of this kind in this story reaches the calendar.
pub(crate) fn loud(s: &Story, what: BeatKind) -> bool {
    loudness(s, what).is_some()
}

fn loudness(s: &Story, what: BeatKind) -> Option<Loudness> {
    let key = matches!(what, BeatKind::Peak | BeatKind::Resolve | BeatKind::Spark);
    if s.you.is_some() {
        Some(if key || s.heat >= 45.0 { Loudness::Medium } else { Loudness::Small })
    } else if s.near {
        Some(if key && s.heat >= 50.0 { Loudness::Medium } else { Loudness::Small })
    } else if s.heat >= 75.0 && key {
        Some(Loudness::Medium)
    } else if s.heat >= 50.0 || (key && s.heat >= 38.0) {
        Some(Loudness::Small)
    } else {
        None
    }
}

/// A beat's text as the news carries it. On the story's own page the title
/// says whose story it is; on the feed the line stands alone, so one that
/// names nobody in the story carries its question, which does.
pub(crate) fn on_feed(w: &World, s: &Story, text: &str) -> String {
    let names = s.cast.iter().filter_map(|m| name_in(w, s, m.who)).any(|n| text.contains(&n.last));
    let teams = [s.team, s.other].into_iter().flatten().any(|t| text.contains(&short_name(w, t)));
    if names || teams {
        return text.to_string();
    }
    let q = question(w, s);
    if q.is_empty() || text.contains(&q) { text.to_string() } else { format!("{q} {text}") }
}

/// Posts the story's newest beat on the calendar, with its names linked.
pub(crate) fn post_beat(w: &mut World, id: u32) {
    let Some(s) = w.storylines.get(id).cloned() else { return };
    let Some(b) = s.beats.last().cloned() else { return };
    if b.text.is_empty() || !b.what.public() {
        return;
    }
    let Some(loud) = loudness(&s, b.what) else { return };
    let level =
        if s.level == Level::Recruiting || s.family() == Family::Recruiting { Level::Recruiting } else { s.level };
    let rumor =
        matches!(b.what, BeatKind::Leak) || (!s.def().public && matches!(b.what, BeatKind::Spark | BeatKind::Report));
    let mut e =
        Event::new(w.today, level, if rumor { Kind::Whisper } else { Kind::News }, loud, on_feed(w, &s, &b.text))
            .rule(RULE);
    e = link_names(w, &s, e);
    if b.what == BeatKind::Resolve && s.peak_heat >= 85.0 {
        e = e.memorable();
    }
    w.calendar.post(e);
}

/// Links the people and teams a line names.
fn link_names(w: &World, s: &Story, mut e: Event) -> Event {
    for m in &s.cast {
        match m.who {
            Who::Player(id) => {
                if let Some(i) = super::pi(w, id) {
                    let name = w.people[i].name.clone();
                    e = e.person(id, &name);
                }
            }
            Who::Coach(c) => {
                if let Some(co) = w.coaches.get(c as usize) {
                    let name = co.name.clone();
                    e = e.coach_link(c as usize, &name);
                }
            }
            _ => {}
        }
    }
    for t in [s.team, s.other].into_iter().flatten() {
        let name = short_name(w, t);
        e = match t {
            TeamKey::College(p) => e.school_link(p as usize, &name),
            TeamKey::Nfl(n) => e.club_link(n as usize, &name),
            TeamKey::Hs(h) => e.hs_link(h as usize, &name),
            TeamKey::Other(f) => e.link(Link::League(f as u32), &name),
        };
    }
    match s.team {
        Some(TeamKey::College(p)) => e.program(p as usize),
        Some(TeamKey::Nfl(n)) => e.team(n as usize),
        _ => e,
    }
}

/// The team's reporters, best known first (none drawn for far stories
/// that don't need a name).
fn reporters(w: &World, t: TeamKey) -> Vec<cast::Cast> {
    cast::all(w, super::folk_team(t), Role::Reporter)
}

/// A private story's daily chance to go public, and through whom: a
/// reporter with a source in the building, a player's post, a parent on
/// the radio, a rival coach. A leaky building sparks more.
pub(crate) fn maybe_spark(w: &mut World, id: u32) {
    let Some(s) = w.storylines.get(id).cloned() else { return };
    let seed = w.options.seed;
    // The building: its reporters' habits (only drawn when it matters).
    let (leaky, writer) = match s.team {
        Some(t) if s.near || s.stakes >= 50 || s.fame >= 0.5 => {
            let rs = reporters(w, t);
            let leaky = rs.iter().filter(|r| r.reporter.as_ref().is_some_and(|i| i.leaks)).count();
            (leaky as f32, rs.into_iter().next())
        }
        _ => (0.0, None),
    };
    let p = 0.009
        * (0.6 + s.stakes as f32 / 60.0)
        * (0.6 + 0.8 * s.fame)
        * (0.7 + 0.6 * s.market)
        * (1.0 + 0.45 * leaky)
        * super::slow_news(w.today);
    let r = w.storylines.rng(seed).next() as f32;
    if r >= p {
        return;
    }
    // Through whom: a reporter most often; a player with an ego or a loud
    // parent sometimes; a rival coach in a rivalry or recruiting story.
    let lead_i = s.lead_player().and_then(|id| super::pi(w, id));
    let ego = lead_i.map_or(0.0, |i| w.people[i].player.personality.traits.get(crate::player::Trait::Ego) as f32);
    let loud_parent = lead_i.is_some_and(|i| {
        matches!(
            w.people[i].family.parent_style,
            crate::world::background::ParentStyle::LoudAtGames | crate::world::background::ParentStyle::SocialMedia
        )
    });
    let social = w.year >= 2008;
    let mut choices: Vec<(u8, f64)> = vec![(0, 3.0 + leaky as f64)];
    if lead_i.is_some() && social {
        choices.push((1, ((ego - 8.0).max(0.0) / 4.0) as f64));
    }
    if loud_parent {
        choices.push((2, 0.8));
    }
    if s.other.is_some() && matches!(s.family(), Family::Rivalry | Family::Recruiting | Family::Wanted) {
        choices.push((3, 0.8));
    }
    let pick = w.storylines.rng(seed).weighted(&choices);
    let (by, extra) = match pick {
        1 => (Voice::Player, Some("post")),
        2 => (Voice::Parent, Some("parent")),
        3 => (Voice::Rival, Some("rival")),
        _ => (if s.family() == Family::Recruiting { Voice::Insider } else { Voice::Beat }, None),
    };
    go_public(w, id, w.today);
    let mut f = fill(w, &s);
    if let Some(r) = &writer {
        f = f.set("writer", r.name.clone());
        if let Some(info) = &r.reporter {
            f = f.set("outlet", info.outlet.clone());
        }
    }
    let t = line(w, &s, BeatKind::Spark, extra, &f).unwrap_or_else(|| plain(&s, BeatKind::Spark, by, &f));
    // A reporter's first report moves the public toward what he heard.
    if let Some(k) = w.storylines.idx(id) {
        let acc = writer.as_ref().and_then(|r| r.reporter.as_ref()).map_or(0.6, |i| i.accuracy) as f32;
        let st = &mut w.storylines.open[k];
        st.belief = if acc > 0.55 { st.truth * acc } else { -0.3 * st.truth };
        st.sure = 0.25 + 0.3 * acc;
    }
    add_beat(w, id, BeatKind::Spark, by, 255, BeatKind::Spark.heat(), t);
    post_beat(w, id);
}

/// The voices on a public story today: the beat writer, a leak, a column,
/// the radio, the fans, a rival's jab, a post from someone in it, the boss.
pub(crate) fn voice_beat(w: &mut World, id: u32, attended: bool) {
    let Some(s) = w.storylines.get(id).cloned() else { return };
    let seed = w.options.seed;
    let fam = s.family();
    let social = w.year >= 2008;
    let mut choices: Vec<(u8, f64)> = vec![(0, 3.0), (5, 2.0)];
    if matches!(fam, Family::Seat | Family::Wanted | Family::Leaving | Family::Recruiting | Family::Battle) {
        choices.push((1, 1.5));
    }
    if s.heat >= 55.0 && attended {
        choices.push((2, 2.0));
    }
    if matches!(s.level, Level::College | Level::Nfl) {
        choices.push((3, 1.2));
    }
    if s.other.is_some() && matches!(fam, Family::Rivalry | Family::Streak | Family::Recruiting) {
        choices.push((4, 1.0));
    }
    if s.lead_player().is_some()
        && matches!(
            fam,
            Family::Battle | Family::Leaving | Family::OffField | Family::Rise | Family::Comeback | Family::Recruiting
        )
    {
        choices.push((6, if social { 1.6 } else { 0.6 }));
    }
    if matches!(fam, Family::Seat | Family::You) && s.team.is_some() {
        choices.push((7, 0.8));
    }
    let pick = w.storylines.rng(seed).weighted(&choices);
    let (what, by, extra) = match pick {
        1 => (BeatKind::Leak, if fam == Family::Recruiting { Voice::Insider } else { Voice::Beat }, None),
        2 => (BeatKind::Column, Voice::National, None),
        3 => (BeatKind::Radio, Voice::Radio, None),
        4 => (BeatKind::Jab, Voice::Rival, None),
        5 => (BeatKind::Fans, Voice::Fans, Some(if s.sides[1] >= 0.5 { "for" } else { "against" })),
        6 => (
            BeatKind::Post,
            if fam == Family::Recruiting { Voice::Recruit } else { Voice::Player },
            if social { None } else { Some("paper") },
        ),
        7 => (BeatKind::Quote, Voice::Boss, Some("boss")),
        _ => (BeatKind::Report, if fam == Family::Recruiting { Voice::Insider } else { Voice::Beat }, None),
    };
    let writer = match (what, s.team) {
        (BeatKind::Report | BeatKind::Leak, Some(t)) if s.near || s.heat >= 50.0 => reporters(w, t).into_iter().next(),
        _ => None,
    };
    let mut f = fill(w, &s);
    if let Some(r) = &writer {
        f = f.set("writer", r.name.clone());
        if let Some(info) = &r.reporter {
            f = f.set("outlet", info.outlet.clone());
        }
    }
    let Some(mut t) = line(w, &s, what, extra, &f).or_else(|| line(w, &s, what, None, &f)) else { return };
    // A beat story carries a quote from the people in it.
    if what == BeatKind::Report && s.near && w.storylines.rng(seed).chance(0.55) {
        let pick = if s.rival().is_some() && w.storylines.rng(seed).chance(0.4) { Part::Rival } else { Part::Lead };
        if let Some(q) = quote(w, &s, pick) {
            t = format!("{t} {q}");
        }
    }
    // What it does to the public's belief and the sides.
    if let Some(k) = w.storylines.idx(id) {
        let acc = writer.as_ref().and_then(|r| r.reporter.as_ref()).map_or(0.62, |i| i.accuracy) as f32;
        let hit = w.storylines.rng(seed).next() < acc as f64;
        let st = &mut w.storylines.open[k];
        match what {
            BeatKind::Report | BeatKind::Leak => {
                let toward = if hit { st.truth } else { -st.truth * 0.5 };
                st.belief += 0.35 * (toward - st.belief);
                st.sure = (st.sure + if what == BeatKind::Leak { 0.1 } else { 0.06 }).min(0.95);
                st.sides[2] = (st.sides[2] + 0.08 * (0.5 - st.belief * 0.5 - st.sides[2])).clamp(0.05, 0.95);
            }
            BeatKind::Fans => {
                st.sides[1] = (st.sides[1] + if extra == Some("for") { 0.02 } else { -0.02 }).clamp(0.05, 0.95);
            }
            BeatKind::Jab => {
                st.sides[0] = (st.sides[0] + 0.02).clamp(0.05, 0.95);
            }
            _ => {}
        }
    }
    let heat = what.heat();
    add_beat(w, id, what, by, 255, heat, t);
    post_beat(w, id);
}

/// A quote from a cast member in his own voice, with who said it:
/// "\"We'll see,\" Smith said." A story with no lead (a team's run, a
/// class race, a portal exodus) quotes its decider, the head coach, in the
/// lead's words, as beat writers quote him (minor bug 91).
pub(crate) fn quote(w: &mut World, s: &Story, part: Part) -> Option<String> {
    let m = s
        .cast
        .iter()
        .find(|m| m.part == part)
        .or_else(|| (part == Part::Lead).then(|| s.cast.iter().find(|m| m.part == Part::Decider)).flatten())?;
    let fam = s.family().key();
    let (speaker, who) = match m.who {
        Who::Player(id) => {
            let i = super::pi(w, id)?;
            (Speaker::player(w, i), name_of(w, m.who)?.last)
        }
        Who::Coach(c) => (Speaker::coach(w, c as usize), name_of(w, m.who)?.last),
        Who::Boss(t) => {
            let b = crate::world::folk::boss::boss(w, super::folk_team(t));
            (Speaker::cast(w, &b), b.last().to_string())
        }
        Who::Parent(id) => {
            let i = super::pi(w, id)?;
            (Speaker::parent(w, i), name_of(w, m.who)?.full)
        }
        Who::Team(_) => return None,
    };
    let f = fill(w, s);
    let mut facts = Facts::new();
    for k in ["team", "rival", "rival_last", "lead", "lead_last", "other", "coach", "n", "record", "since"] {
        if let Some(v) = f.get(k) {
            facts.set(k, v.to_string());
        }
    }
    // He or she for the lead and the team's head coach ({lead_he}, {coach_he}).
    facts.lead(lead_pro(w, s));
    if let Some(c) = s.team.and_then(|t| head_coach(w, t)) {
        facts.coach(crate::world::pronoun::coach(w, c));
    }
    let part_key = match part {
        Part::Lead => "lead",
        Part::Rival => "rival",
        Part::Boss => "boss",
        Part::Parent => "parent",
        _ => "decider",
    };
    let tone = if s.def().tone < 0 { "down" } else { "up" };
    let any = format!("story.quote.any.{part_key}");
    let mut keys = match shared(s) {
        Shared::Own => vec![format!("story.quote.{}.{part_key}", s.def().key)],
        Shared::Any => vec![any],
        Shared::Family => {
            vec![format!("story.quote.{fam}.{part_key}.{tone}"), format!("story.quote.{fam}.{part_key}"), any]
        }
    };
    if let (Part::Lead, Who::Player(id)) = (part, m.who)
        && let Some(k) = declare_key(w, s, id)
    {
        keys.insert(0, k);
    }
    let seed = (w.folk.base as u64) << 16 ^ (s.id as u64) << 4 ^ s.beats.len() as u64;
    let mut pen = Pen::take(w, seed);
    let mut said = String::new();
    for k in &keys {
        if let Some(t) = pen.part(k, &speaker, &facts) {
            said = t;
            break;
        }
    }
    pen.put(w);
    if said.is_empty() {
        return None;
    }
    let said = said.trim_end_matches(['.', ',']).to_string();
    let end = if said.ends_with('?') || said.ends_with('!') { "" } else { "," };
    Some(format!("\"{said}{end}\" {who} said."))
}

/// What a junior says about turning pro or coming back, by his own reason
/// (Open development careers): nothing decided while he can still choose.
fn declare_key(w: &World, s: &Story, id: u32) -> Option<String> {
    if !w.open_development() || !matches!(s.def().key, "declare_decision" | "early_entry") {
        return None;
    }
    let i = super::pi(w, id)?;
    let gone = w.people[i].stage == crate::world::Stage::Declared;
    if !gone && w.people[i].stage != crate::world::Stage::College {
        return None;
    }
    if !gone && crate::world::scouting::public::Window::of(w).undecided(w, i) {
        return Some("story.quote.leaving.lead".into());
    }
    let why = crate::world::early_entry::key(w, i).filter(|x| x.0 == gone)?.1;
    Some(format!("story.quote.declare.{}.{why}", if gone { "go" } else { "stay" }))
}

/// Your staff's memo on one of your stories, about once a week: what is
/// really going on (the truth, against what the public believes) and what
/// they would do.
pub(crate) fn maybe_memo(w: &mut World, id: u32) {
    let d = w.today;
    if d.weekday() != crate::calendar::Weekday::Tue {
        return;
    }
    let Some(s) = w.storylines.get(id).cloned() else { return };
    if s.heat < 18.0 || s.beats.iter().any(|b| b.what == BeatKind::Memo && b.date.days_to(d) < 13) {
        return;
    }
    let Some(team) = s.team.or_else(|| crate::world::stories::seat_team(w)) else { return };
    // Two memos a week at most, hottest first.
    let this_week =
        w.storylines.open.iter().filter(|o| o.beats.iter().any(|b| b.what == BeatKind::Memo && b.date == d)).count();
    if this_week >= 2 {
        return;
    }
    let lean = if s.truth > 0.25 {
        "up"
    } else if s.truth < -0.25 {
        "down"
    } else {
        "even"
    };
    let f = fill(w, &s);
    let read = line(w, &s, BeatKind::Memo, Some(lean), &f);
    let gap = (s.truth - s.belief).abs() > 0.45 && s.public;
    let gap_line = gap.then(|| line(w, &s, BeatKind::Memo, Some("gap"), &f)).flatten();
    let Some(read) = read else { return };
    let mut body = vec![read];
    if let Some(g) = gap_line {
        body.push(g);
    }
    body.push(format!(
        "Where it stands: {}, heat {} of 100{}.",
        crate::text::lower(s.phase.name()),
        s.heat.round(),
        if s.public { "" } else { ", still inside the building" }
    ));
    add_beat(w, id, BeatKind::Memo, Voice::Staff, 255, 0.0, body[0].clone());
    super::credit::memo(w, &s, team, body);
}

/// The callback line a story leaves behind ("the summer he lost the job").
pub(crate) fn legacy(w: &mut World, id: u32) {
    let Some(s) = w.storylines.get(id).cloned() else { return };
    let f = fill(w, &s);
    let def = s.def();
    let e = def.ending_key(s.ending);
    let seed = w.options.seed;
    let year = w.year;
    let mut out = None;
    for k in [
        format!("sl.{}.legacy.{e}", def.key),
        format!("sl.any.legacy.{e}"),
        format!("sl.{}.legacy", def.key),
        format!("sl.{}.legacy", def.family.key()),
    ] {
        if let Some(t) = w.storylines.line(seed, &k, &f, year, &[]) {
            out = Some(t);
            break;
        }
    }
    if let Some(k) = w.storylines.idx(id) {
        w.storylines.open[k].legacy = out.unwrap_or_default();
    }
}

/// The last beat with text, for the screens.
pub fn last_said(s: &Story) -> Option<&Beat> {
    s.beats.iter().rev().find(|b| !b.text.is_empty() && b.what.public())
}
