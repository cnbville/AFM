//! The screens' data (section 8, topic 5): each function builds one screen
//! as JSON from the world, showing only what your staff could know.

use afm_engine::attributes::Category;
use afm_engine::body::body_now;
use afm_engine::calendar::{Date, Level as CalLevel, Link, Loudness, Ref};
use afm_engine::player::{Level, PlayingTime};
use afm_engine::positions::Position;
use afm_engine::same::Same;
use afm_engine::text::upper_first;
use afm_engine::world::coach::{Employer, Group, Role};
use afm_engine::world::staff::place::Places;
use afm_engine::world::{Person, Stage, World};
use serde_json::{Value, json};

use crate::colors;
use crate::reads;

/// A team the screens are about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TeamRef {
    Nfl(usize),
    College(usize),
    HighSchool(usize),
    /// A club in another pro league, by franchise (`world::pro::other`).
    Other(usize),
}

impl TeamRef {
    /// From `{kind, id}`, or your own team when none is given.
    pub fn from_args(w: &World, args: &Value) -> Result<TeamRef, String> {
        let id = args.get("id").and_then(Value::as_u64).map(|v| v as usize);
        match (args.get("kind").and_then(Value::as_str), id) {
            (Some("nfl"), Some(i)) if i < w.nfl.len() => Ok(TeamRef::Nfl(i)),
            (Some("college"), Some(i)) if i < w.programs.len() => Ok(TeamRef::College(i)),
            (Some("hs"), Some(i)) if i < w.high_schools.len() => Ok(TeamRef::HighSchool(i)),
            (Some("other"), Some(i)) if i < afm_engine::world::pro::other::FRANCHISES => Ok(TeamRef::Other(i)),
            (Some(k), _) => Err(format!("No such team: {k} {id:?}")),
            (None, _) => mine(w).ok_or_else(|| "You have no team yet.".to_string()),
        }
    }

    /// Whether its season can end in a bowl (`folk::Team::plays_bowls`).
    pub fn plays_bowls(self, w: &World) -> bool {
        matches!(self, TeamRef::College(p) if afm_engine::world::folk::Team::College(p).plays_bowls(w))
    }

    pub fn json(self) -> Value {
        match self {
            TeamRef::Nfl(i) => json!({ "kind": "nfl", "id": i }),
            TeamRef::College(i) => json!({ "kind": "college", "id": i }),
            TeamRef::HighSchool(i) => json!({ "kind": "hs", "id": i }),
            TeamRef::Other(i) => json!({ "kind": "other", "id": i }),
        }
    }
}

/// Your team.
pub fn mine(w: &World) -> Option<TeamRef> {
    let s = w.seat?;
    Some(match s.level {
        CalLevel::Nfl => TeamRef::Nfl(s.nfl_team?),
        CalLevel::HighSchool => TeamRef::HighSchool(s.program?),
        CalLevel::Other => TeamRef::Other(s.other?),
        _ => TeamRef::College(s.program?),
    })
}

/// "Sat 5 Sep 2026": the engine's one date helper (`calendar::text`).
pub use afm_engine::calendar::date_text;

/// A team's level on the calendar's terms.
pub fn cal_level(t: TeamRef) -> CalLevel {
    match t {
        TeamRef::Nfl(_) => CalLevel::Nfl,
        TeamRef::College(_) => CalLevel::College,
        TeamRef::HighSchool(_) => CalLevel::HighSchool,
        TeamRef::Other(_) => CalLevel::Other,
    }
}

/// A stat book's tier on the calendar's terms.
pub fn tier_level(t: afm_engine::world::marks::Tier) -> CalLevel {
    use afm_engine::world::marks::Tier;
    match t {
        Tier::College => CalLevel::College,
        Tier::Nfl => CalLevel::Nfl,
        Tier::Hs => CalLevel::HighSchool,
    }
}

/// The season a page of what has been played opens on (sanity check O2):
/// the one asked for when the page holds it; else the season its level
/// shows today (`World::season_shown`: the one under way once its first
/// game there is played, else the one before) when the page holds it;
/// else the newest the page holds before that; else its newest. `years`
/// are the seasons the page holds, in any order. A page that holds none
/// opens on the one asked for, else on the season shown. No page keeps a
/// rule of its own.
pub fn open_season(w: &World, level: CalLevel, asked: Option<i32>, years: impl IntoIterator<Item = i32>) -> i32 {
    open_season_at(w.season_shown(level), asked, years)
}

/// `open_season` against a season already read (one state's high
/// schools, `World::season_shown_in`).
pub fn open_season_at(shown: i32, asked: Option<i32>, years: impl IntoIterator<Item = i32>) -> i32 {
    let (mut held, mut before, mut newest) = (false, None, None);
    for y in years {
        held |= Some(y) == asked;
        before = before.max(Some(y).filter(|&y| y <= shown));
        newest = newest.max(Some(y));
    }
    asked.filter(|_| held).or(before).or(newest).or(asked).unwrap_or(shown)
}

/// The year a page of things that happened opens on (awards, drafts,
/// signing classes, the coaching carousel, the magazines, your campaign
/// reports): the one asked for when the page holds it, else the newest it
/// holds. Such a page holds only years in which something happened, so its
/// newest is the latest that did. A page that holds none opens on the one
/// asked for, else on `none`.
pub fn newest_year(asked: Option<i32>, years: impl IntoIterator<Item = i32>, none: i32) -> i32 {
    let mut newest = None;
    for y in years {
        if Some(y) == asked {
            return y;
        }
        newest = newest.max(Some(y));
    }
    newest.or(asked).unwrap_or(none)
}

pub fn team_name(w: &World, t: TeamRef) -> String {
    match t {
        TeamRef::Nfl(i) => w.nfl_team_name(i),
        TeamRef::College(i) => w.program_name(i).to_string(),
        TeamRef::HighSchool(i) => w.school_name(i).to_string(),
        TeamRef::Other(i) => afm_engine::world::pro::other::name(i, w.year).to_string(),
    }
}

/// Each real school's and club's own letters (`data/real-world/team_abbreviations.csv`):
/// every FBS, FCS, Division II and Division III school as ESPN writes it, NFL
/// clubs as the league does, CFL and UFL clubs by their home.
const ABBREVIATIONS_CSV: &str = include_str!("../../../data/real-world/team_abbreviations.csv");

#[derive(Default)]
struct Abbreviations {
    college: std::collections::HashMap<&'static str, &'static str>,
    club: std::collections::HashMap<&'static str, &'static str>,
    city: std::collections::HashMap<&'static str, &'static str>,
}

static ABBREVIATIONS: std::sync::LazyLock<Abbreviations> = std::sync::LazyLock::new(|| {
    let mut a = Abbreviations::default();
    for line in ABBREVIATIONS_CSV.lines().skip(1) {
        let mut f = line.split(',');
        let (Some(kind), Some(name), Some(abbr)) = (f.next(), f.next(), f.next()) else { continue };
        let map = match kind {
            "college" => &mut a.college,
            "club" => &mut a.club,
            _ => &mut a.city,
        };
        map.insert(name, abbr);
    }
    a
});

/// A team's short name, the one every screen writes on a cap, a crest, a
/// chart's foot or a button ("LOU", "OSU", "KC"): its real letters where
/// the data has them (`ABBREVIATIONS`), so Ohio State is "OSU", Oklahoma
/// State "OKST" and Oregon State "ORST", Jacksonville "JAX" and St. Louis
/// "STL". A club goes by its home's letters, and New York's and Los
/// Angeles' clubs by their own ("NYG", "LAR"); a fictional club takes its
/// real home's. A name the data doesn't have (an NAIA school, a junior
/// college, a fictional school) takes the rule in `rule_short`.
pub fn short_name(name: &str, club: bool) -> String {
    let a = &*ABBREVIATIONS;
    if club {
        if let Some(s) = a.club.get(name) {
            return (*s).to_string();
        }
        let (place, _) = afm_engine::world::franchise::split_name(name);
        if let Some(s) = a.city.get(place) {
            return (*s).to_string();
        }
    } else if let Some(s) = a.college.get(name) {
        return (*s).to_string();
    }
    rule_short(name, club)
}

/// The short name by rule, for a team the data doesn't have. A club goes
/// by its city (`franchise::split_name`): the first three letters of a
/// one-word city ("DAL"), else its initials ("KC", "SF"), and New York's
/// and Los Angeles' clubs add their nickname's ("NYG", "LAR"). A school: a
/// name in capitals stays as it is ("UCLA", "TCU", "UConn" as "UCONN"),
/// and so does one of four letters or fewer ("IOWA"); a State takes its
/// initials and "SU" ("OSU", "SDSU", "NCSU") and an A&M its initials and
/// "AMU" ("TAMU"); two words or more their initials ("ND", "BC", "SFA");
/// one word its first three letters ("LOU", "HOW", "ALA"). A state in
/// brackets is left out ("Miami (FL)" is "MIA").
fn rule_short(name: &str, club: bool) -> String {
    let caps = |x: &str| x.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_uppercase();
    // A word in capitals gives all its letters ("NC", "UT", "A&M"), any
    // other its first.
    let initial = |x: &str| {
        if x.chars().any(char::is_lowercase) {
            x.chars().find(|c| c.is_alphanumeric()).map(|c| c.to_uppercase().collect()).unwrap_or_default()
        } else {
            caps(x)
        }
    };
    if club {
        let (place, nick) = afm_engine::world::franchise::split_name(name);
        let city: Vec<&str> = place.split_whitespace().collect();
        if let [one] = city.as_slice() {
            return caps(one).chars().take(3).collect();
        }
        if !city.is_empty() {
            let mut s: String = city.iter().map(|x| initial(x)).collect();
            if s == "NY" || s == "LA" {
                s.push_str(&initial(nick));
            }
            return s;
        }
    }
    let words: Vec<&str> = name
        .split(|c: char| c.is_whitespace() || c == '-')
        .filter(|x| !x.is_empty() && !x.starts_with('(') && !matches!(*x, "of" | "the" | "at" | "and" | "&"))
        .collect();
    match words.as_slice() {
        [] => String::new(),
        [one] => {
            let s = caps(one);
            let capitals = one.chars().take(2).all(char::is_uppercase);
            if capitals || s.chars().count() <= 4 { s } else { s.chars().take(3).collect() }
        }
        [rest @ .., "State"] => rest.iter().map(|x| initial(x)).collect::<String>() + "SU",
        [rest @ .., "A&M"] => rest.iter().map(|x| initial(x)).collect::<String>() + "AMU",
        _ => words.iter().map(|x| initial(x)).collect(),
    }
}

pub fn team_colors(w: &World, t: TeamRef) -> [String; 2] {
    match t {
        TeamRef::Nfl(i) => colors::nfl(&w.nfl_team_name(i), i),
        TeamRef::College(i) => colors::college(&w.programs[i].real_name, i),
        TeamRef::HighSchool(i) => colors::high_school(i),
        TeamRef::Other(i) => colors::other(afm_engine::world::pro::other::name(i, w.year), i),
    }
}

pub(crate) fn team_brief(w: &World, t: TeamRef) -> Value {
    let [c1, c2] = team_colors(w, t);
    json!({ "ref": t.json(), "name": team_name(w, t), "colors": [c1, c2], "mine": is_mine(w, t) })
}

/// The screens' team for an employer: none for a club in another league.
pub(crate) fn employer_ref(e: Employer) -> Option<TeamRef> {
    match e {
        Employer::HighSchool(s) => Some(TeamRef::HighSchool(s)),
        Employer::College(p) => Some(TeamRef::College(p)),
        Employer::Nfl(t) => Some(TeamRef::Nfl(t)),
        Employer::Other(f) => Some(TeamRef::Other(f)),
    }
}

/// A club in another league, as a team link: its name this year and
/// colours. The team screen opens its league page.
pub(crate) fn other_brief(w: &World, fr: usize) -> Value {
    let name = afm_engine::world::pro::other::name(fr, w.year);
    json!({ "ref": { "kind": "other", "id": fr }, "name": name, "colors": colors::other(name, fr), "mine": false })
}

/// Any employer as a team link.
pub(crate) fn employer_brief(w: &World, e: Employer) -> Value {
    match (employer_ref(e), e) {
        (Some(t), _) => team_brief(w, t),
        (None, Employer::Other(f)) => other_brief(w, f),
        (None, _) => Value::Null,
    }
}

/// An employer's name: the program, the club or the school.
pub(crate) fn employer_name(w: &World, e: Employer) -> String {
    match e {
        Employer::College(p) => w.program_name(p).to_string(),
        Employer::Nfl(t) => w.nfl_team_name(t),
        Employer::HighSchool(h) => w.school_name(h).to_string(),
        Employer::Other(f) => afm_engine::world::pro::other::name(f, w.year).to_string(),
    }
}

/// An employer's line under its name (conference, division, state, league).
pub(crate) fn employer_line(w: &World, e: Employer) -> String {
    match (employer_ref(e), e) {
        (Some(t), _) => team_line(w, t),
        (None, Employer::Other(f)) => {
            let k = afm_engine::world::pro::other::league_of(f);
            afm_engine::world::pro::other::league_name(k, w.year).to_string()
        }
        (None, _) => String::new(),
    }
}

/// A team's record and which season it is: this season's once it has
/// played, before that last season's ("9-8 in 2025"). On the new football
/// year's first day, before it plays, the season held is still last year's.
pub(crate) fn season_record(w: &World, t: TeamRef) -> (String, String) {
    let now = "this season".to_string();
    match t {
        TeamRef::Nfl(i) => {
            let (wi, l, ti) = w.nfl_record(i);
            let text = |wi: u32, l: u32, ti: u32| if ti > 0 { format!("{wi}-{l}-{ti}") } else { format!("{wi}-{l}") };
            match w.nfl_season_year() {
                Some(y) if y < w.year => (text(wi, l, ti), format!("in {y}")),
                _ if wi + l + ti == 0 => match w.nfl_seasons.iter().rev().find(|s| s.team == i) {
                    Some(s) => (text(s.wins, s.losses, s.ties), format!("in {}", s.year)),
                    None => (text(0, 0, 0), now),
                },
                _ => (text(wi, l, ti), now),
            }
        }
        TeamRef::College(i) => {
            let r = w.college_record(i);
            let text = format!("{}-{} ({}-{} conf)", r.wins, r.losses, r.conf_wins, r.conf_losses);
            match w.college_year() {
                Some(y) if y < w.year => (text, format!("in {y}")),
                _ if r.wins + r.losses == 0 => match w.programs[i].seasons.last() {
                    Some(s) => (format!("{}-{}", s.wins, s.losses), format!("in {}", s.year)),
                    None => (text, now),
                },
                _ => (text, now),
            }
        }
        TeamRef::HighSchool(i) => match w.hs_record(i) {
            // A high school season ends in December: in January and February
            // the record is last fall's.
            Some((wn, l)) if wn + l > 0 => {
                (format!("{wn}-{l}"), if w.today.year() > w.year { format!("in {}", w.year) } else { now })
            }
            _ => match w.high_schools[i].seasons.last() {
                Some(h) => (format!("{}-{}", h.wins, h.losses), format!("in {}", h.year)),
                None => ("0-0".to_string(), now),
            },
        },
        TeamRef::Other(i) => match afm_engine::world::pro::other::record_of(w, i) {
            Some((y, r)) => {
                let text = if r.t > 0 { format!("{}-{}-{}", r.w, r.l, r.t) } else { format!("{}-{}", r.w, r.l) };
                (text, if y < w.year { format!("in {y}") } else { now })
            }
            None => ("0-0".to_string(), now),
        },
    }
}

/// A high school's class in its state's own words, from the state
/// association's 2026 classes (`hs_states.csv`, biggest first): Texas's
/// twelve are 6A Division I down to 1A Division II (TAPPS for a private
/// school), Ohio plays Divisions I-VII, California Open and 1-AA to 7-A,
/// Nebraska A to D-6, the 8-man and 6-man classes are the smallest. Where
/// a state splits public and private schools (Alabama, Georgia, Louisiana,
/// New Jersey, Tennessee) a private school takes its own class's name.
/// The rest number their classes with A's, the biggest highest.
pub(crate) fn hs_class(w: &World, s: usize) -> String {
    let h = &w.high_schools[s];
    let st = &w.states[h.state];
    // The state's own class names (U-d), as its format lists them.
    if let Some(name) = afm_engine::world::hs_playoffs::format(&st.code).class_label(h.classification) {
        return name.to_string();
    }
    let n = st.schools.iter().map(|&k| w.high_schools[k].classification).max().unwrap_or(0) as usize + 1;
    let k = (h.classification as usize).min(n - 1);
    // Where the school's class falls in a list of `len` names, biggest first.
    let at = |len: usize| (k * len / n).min(len - 1);
    let pick = |names: &[&str]| names[at(names.len())].to_string();
    const ROMAN: [&str; 8] = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII"];
    let a = |len: usize| format!("{}A", len - at(len));
    match st.code.as_str() {
        "AK" | "VT" => format!("Division {}", ROMAN[at(3)]),
        "AL" if h.private => pick(&["Private AA", "Private A"]),
        "AL" | "FL" => a(6),
        "AZ" => pick(&["Open", "6A", "5A", "4A", "3A", "2A", "1A", "8-player"]),
        "AR" => pick(&["7A", "6A", "5A", "4A", "3A", "2A", "8-man"]),
        "CA" => pick(&[
            "Open Division",
            "Division 1-AA",
            "Division 1-A",
            "Division 2-AA",
            "Division 2-A",
            "Division 3-AA",
            "Division 3-A",
            "Division 4-AA",
            "Division 4-A",
            "Division 5-AA",
            "Division 5-A",
            "Division 6-AA",
            "Division 6-A",
            "Division 7-AA",
            "Division 7-A",
        ]),
        "CO" => pick(&["5A", "4A", "3A", "2A", "1A", "8-man", "6-man"]),
        "CT" => pick(&["Class LL", "Class L", "Class MM", "Class M", "Class SS", "Class S"]),
        "GA" if h.private => "A Private".into(),
        "GA" => pick(&["7A", "6A", "5A", "4A", "3A", "2A", "A"]),
        "HI" => pick(&["Open", "Division I", "Division II"]),
        "IA" => pick(&["5A", "4A", "3A", "2A", "1A", "A", "8-player"]),
        "KS" => pick(&["6A", "5A", "4A", "3A", "2A", "1A", "8-player Division I", "8-player Division II", "6-player"]),
        "LA" => format!("{} Division {}", if h.private { "Select" } else { "Non-Select" }, ROMAN[at(4)]),
        "ME" => pick(&["Class A", "Class B", "Class C", "Class D", "8-man Large", "8-man Small"]),
        "MD" => pick(&["4A", "4A/3A", "3A", "2A", "2A/1A", "1A"]),
        "NH" => format!("Division {}", ROMAN[at(4)]),
        "MA" => format!("Division {}", at(8) + 1),
        "RI" => format!("Division {}", at(4) + 1),
        "MI" => pick(&[
            "Division 1",
            "Division 2",
            "Division 3",
            "Division 4",
            "Division 5",
            "Division 6",
            "Division 7",
            "Division 8",
            "8-player Division 1",
            "8-player Division 2",
        ]),
        "MN" => pick(&["6A", "5A", "4A", "3A", "2A", "1A", "9-player"]),
        "MO" => pick(&["Class 6", "Class 5", "Class 4", "Class 3", "Class 2", "Class 1", "8-man"]),
        "MT" => pick(&["Class AA", "Class A", "Class B", "Class C 8-player", "Class C 6-player"]),
        "NE" => pick(&["Class A", "Class B", "Class C-1", "Class C-2", "Class D-1", "Class D-2", "Class D-6"]),
        "NV" => pick(&["Open", "5A", "4A", "3A", "2A", "1A"]),
        "NJ" if h.private => pick(&["Non-Public A", "Non-Public B"]),
        "NJ" => format!("Group {}", 5 - at(5)),
        "NM" => pick(&["6A", "5A", "4A", "3A", "2A", "8-man", "6-man"]),
        "NY" => pick(&["Class AA", "Class A", "Class B", "Class C", "Class D"]),
        "ND" => pick(&["Class AAA", "Class AA", "Class A", "9-man"]),
        "OH" => format!("Division {}", ROMAN[at(7)]),
        "OK" => pick(&["6A-I", "6A-II", "5A", "4A", "3A", "2A-I", "2A-II", "A-I", "A-II", "B-I", "B-II", "C"]),
        "OR" => pick(&["6A", "5A", "4A", "3A", "2A", "1A 8-player", "1A 6-player"]),
        "SC" => pick(&["4A", "3A", "2A", "1A Division I", "1A Division II"]),
        "SD" => pick(&["11AAA", "11AA", "11A", "11B", "9AA", "9A", "9B"]),
        "TN" if h.private => pick(&["Division II-AAA", "Division II-AA", "Division II-A"]),
        "TN" => a(6),
        "TX" if h.private => format!("TAPPS Division {}", ROMAN[at(4)]),
        "TX" => pick(&[
            "6A Division I",
            "6A Division II",
            "5A Division I",
            "5A Division II",
            "4A Division I",
            "4A Division II",
            "3A Division I",
            "3A Division II",
            "2A Division I",
            "2A Division II",
            "1A Division I",
            "1A Division II",
        ]),
        "UT" => pick(&["6A", "5A", "4A", "3A", "2A", "1A", "8-player"]),
        "VA" => format!("Class {}", 6 - at(6)),
        "WA" => pick(&["4A", "3A", "2A", "1A", "2B", "1B"]),
        "WV" => pick(&["Class AAAA", "Class AAA", "Class AA", "Class A"]),
        "WI" => pick(&[
            "Division 1",
            "Division 2",
            "Division 3",
            "Division 4",
            "Division 5",
            "Division 6",
            "Division 7",
            "8-player",
        ]),
        "WY" => pick(&["4A", "3A", "2A", "1A 9-man", "1A 6-man"]),
        _ => a(n),
    }
}

/// The NFL division a club plays in.
pub(crate) fn nfl_division(w: &World, t: usize) -> Option<&'static str> {
    const NAMES: [&str; 8] =
        ["AFC East", "AFC North", "AFC South", "AFC West", "NFC East", "NFC North", "NFC South", "NFC West"];
    let (cf, dv) = w.nfl_alignment()?;
    let d = if *dv.get(t)? >= 4 { dv[t] } else { cf.get(t)? * 4 + dv[t] };
    NAMES.get(d).copied()
}

/// Where a team plays, in a line: "Big 12 · FBS", "NFC North", "Texas 5A".
pub(crate) fn team_line(w: &World, t: TeamRef) -> String {
    match t {
        TeamRef::College(i) => {
            format!("{} · {}", w.conference_name(&w.programs[i].conference), w.programs[i].division.name())
        }
        TeamRef::Nfl(i) => nfl_division(w, i).unwrap_or("NFL").to_string(),
        TeamRef::HighSchool(i) => {
            let st = w.high_schools[i].state;
            format!("{} {}", state_name(&w.states[st].code), hs_class(w, i))
        }
        TeamRef::Other(i) => other_line(w, i),
    }
}

/// A club in another league in a line: "CFL · West Division".
pub(crate) fn other_line(w: &World, fr: usize) -> String {
    use afm_engine::world::pro::other as o;
    let k = o::league_of(fr);
    match o::def(fr, w.year) {
        Some(d) => format!("{} · {}", o::league_short(k), o::division_name(k, w.year, d.div))
            .trim_end_matches(" · ")
            .to_string(),
        None => o::league_short(k).to_string(),
    }
}

/// A state's name from its postal code.
pub(crate) fn state_name(code: &str) -> &str {
    const S: [(&str, &str); 51] = [
        ("AL", "Alabama"),
        ("AK", "Alaska"),
        ("AZ", "Arizona"),
        ("AR", "Arkansas"),
        ("CA", "California"),
        ("CO", "Colorado"),
        ("CT", "Connecticut"),
        ("DE", "Delaware"),
        ("DC", "District of Columbia"),
        ("FL", "Florida"),
        ("GA", "Georgia"),
        ("HI", "Hawaii"),
        ("ID", "Idaho"),
        ("IL", "Illinois"),
        ("IN", "Indiana"),
        ("IA", "Iowa"),
        ("KS", "Kansas"),
        ("KY", "Kentucky"),
        ("LA", "Louisiana"),
        ("ME", "Maine"),
        ("MD", "Maryland"),
        ("MA", "Massachusetts"),
        ("MI", "Michigan"),
        ("MN", "Minnesota"),
        ("MS", "Mississippi"),
        ("MO", "Missouri"),
        ("MT", "Montana"),
        ("NE", "Nebraska"),
        ("NV", "Nevada"),
        ("NH", "New Hampshire"),
        ("NJ", "New Jersey"),
        ("NM", "New Mexico"),
        ("NY", "New York"),
        ("NC", "North Carolina"),
        ("ND", "North Dakota"),
        ("OH", "Ohio"),
        ("OK", "Oklahoma"),
        ("OR", "Oregon"),
        ("PA", "Pennsylvania"),
        ("RI", "Rhode Island"),
        ("SC", "South Carolina"),
        ("SD", "South Dakota"),
        ("TN", "Tennessee"),
        ("TX", "Texas"),
        ("UT", "Utah"),
        ("VT", "Vermont"),
        ("VA", "Virginia"),
        ("WA", "Washington"),
        ("WV", "West Virginia"),
        ("WI", "Wisconsin"),
        ("WY", "Wyoming"),
    ];
    S.iter().find(|x| x.0 == code).map_or(code, |x| x.1)
}

pub(crate) fn record_text(w: &World, t: TeamRef) -> String {
    season_record(w, t).0
}

pub(crate) fn record_note(w: &World, t: TeamRef) -> String {
    season_record(w, t).1
}

/// Who is on a team's books today: the engine's one roster list
/// (`afm_engine::world::counts::roster`), so the Squad, the team room and
/// every roster count start from the same men.
pub fn roster_people(w: &World, t: TeamRef) -> Vec<usize> {
    afm_engine::world::counts::roster(w, crate::counts::team(t))
}

pub(crate) fn is_mine(w: &World, t: TeamRef) -> bool {
    mine(w) == Some(t)
}

/// The eye of the coach who reads a player on your staff (1-20): his
/// position coach, else the coordinator, else you. Used only to size the
/// range, never shown.
pub(crate) fn eye_for(w: &World, t: TeamRef, pos: Position) -> f64 {
    let g = Group::of(pos);
    let coach = match t {
        TeamRef::College(i) => {
            let p = &w.programs[i];
            p.position_coaches[g as usize].or(if g.offense() { p.oc } else { p.dc }).or(p.head_coach)
        }
        TeamRef::Nfl(i) => {
            let tm = &w.nfl[i];
            if g.offense() { tm.oc } else { tm.dc }.or(tm.head_coach)
        }
        TeamRef::HighSchool(i) => w.high_schools[i].coach,
        TeamRef::Other(i) => w.others.team(i).and_then(|tm| if g.offense() { tm.oc } else { tm.dc }.or(tm.head_coach)),
    };
    coach.and_then(|c| w.coaches.get(c)).map_or(10.0, |c| c.evaluation())
}

pub(crate) fn reader_key(w: &World) -> u64 {
    w.career.as_ref().map_or(0x5EED, |c| c.seed as u64 ^ (c.coach as u64) << 32)
}

/// His class or years, in the words of his level.
pub(crate) fn class_text(w: &World, p: &Person) -> String {
    match p.stage {
        Stage::HighSchool | Stage::PrepSchool => {
            // The grade moves up the day after his state's last day of
            // school (`hs_year::seniors`), not with the football year.
            match afm_engine::world::hs_year::grade(w, p) {
                12 => "Sr".into(),
                11 => "Jr".into(),
                10 => "So".into(),
                _ => "Fr".into(),
            }
        }
        Stage::College | Stage::Declared => {
            // His year in school, one back with a redshirt
            // (`eligibility::class_now`), not the seasons he has used.
            let (y, rs) = afm_engine::world::eligibility::class_now(w, p);
            let c = ["Fr", "So", "Jr", "Sr", "Sr"][y as usize];
            if rs { format!("RS {c}") } else { c.to_string() }
        }
        Stage::Pro => {
            let y = p.pro.as_ref().map_or(0, |c| c.accrued);
            if y == 0 { "Rookie".into() } else { format!("{y} yr{}", if y == 1 { "" } else { "s" }) }
        }
        // A man no club ever had didn't retire: his playing days ended.
        Stage::Done if p.pro.is_none() => "Done playing".into(),
        Stage::Done => "Retired".into(),
        Stage::Away => match p.roads.away.map(|a| a.kind) {
            Some(
                afm_engine::world::eligibility::AwayKind::Military | afm_engine::world::eligibility::AwayKind::Service,
            ) => "Serving".into(),
            _ => "On mission".into(),
        },
        Stage::CflPool => match w.others.pool.get(&p.player.id) {
            Some(x) if !x.global() => format!("Year {}", x.year),
            _ => "Global".into(),
        },
    }
}

/// Whether he has no college eligibility left (`eligibility::out_of_eligibility`):
/// every screen that lists him shows his class in red (Cain 2026-12-12). A
/// senior still in his playoff has this season left until his last game.
pub(crate) fn spent(w: &World, p: &Person) -> bool {
    use afm_engine::world::eligibility as el;
    el::out_of_eligibility(w, p) && el::season_in_play(w, p).is_none()
}

pub(crate) fn level_of(w: &World, p: &Person) -> Level {
    match p.stage {
        Stage::Pro => Level::NFL,
        Stage::Declared | Stage::Done => match p.college {
            Some(c) if p.stage == Stage::Declared => afm_engine::world::division_level(w.programs[c].division),
            _ => p.player.history.last().map_or(Level::HS, |h| h.level),
        },
        _ => p.level(&w.programs),
    }
}

pub(crate) fn hometown(w: &World, p: &Person) -> String {
    // A Canadian in the CFL grew up across the border.
    if let Some(&school) = w.others.nationals.get(&p.player.id) {
        return afm_engine::world::pro::other::national_home(p.player.id, school);
    }
    let s = w.high_schools.get(p.hs);
    match s {
        Some(s) => format!("{}, {}", s.town, w.states.get(s.state).map_or("", |x| x.code.as_str())),
        None => w.states.get(p.home_state).map_or(String::new(), |x| x.code.clone()),
    }
}

/// Where a man who is leaving through the portal stands today: in it once
/// his day has come, else entering after his team's playoff run or on his
/// day (`PortalEntry::open`). Every label that names a man in the portal
/// reads this, so no screen calls him in it before he is.
pub(crate) fn portal_words(e: afm_engine::world::PortalEntry, today: afm_engine::calendar::Date) -> String {
    if e.open(today) {
        "In the portal".into()
    } else if e.on_hold() {
        "Enters the portal after his season".into()
    } else {
        format!("Enters the portal {}", afm_engine::calendar::day_text(e.entered))
    }
}

pub(crate) fn status_text(w: &World, p: &Person) -> String {
    // Your players hurt in practice or on the non-football list.
    let hurt =
        w.training.hurt.iter().find(|h| h.id == p.player.id && h.from <= w.today && h.until > w.today).map(|h| {
            let days = w.today.days_to(h.until);
            let back = if days <= 7 { format!("{days} d") } else { format!("{} wk", (days + 6) / 7) };
            match h.kind {
                Some(k) => format!("Injured ({}), {back}", afm_engine::text::lower(k.name())),
                None => format!("Non-football injury list, {back}"),
            }
        });
    // Another team's player hurt in a game or practice (update 3, A1, F13).
    let hurt = hurt.or_else(|| {
        w.training.other_hurt(p.player.id, w.today).map(|(until, kind)| {
            let days = w.today.days_to(until);
            let back = if days <= 7 { format!("{days} d") } else { format!("{} wk", (days + 6) / 7) };
            match kind {
                Some(k) => format!("Injured ({}), {back}", afm_engine::text::lower(k.name())),
                None => format!("Out, {back}"),
            }
        })
    });
    if let Some(c) = &p.pro {
        use afm_engine::world::pro::Status;
        let s = match c.status {
            Status::Roster => "",
            Status::PracticeSquad => "Practice squad",
            Status::Reserve => "Injured reserve",
            Status::FreeAgent => "Free agent",
            Status::Other(_) => "Other league",
        };
        if c.out_weeks > 0 {
            return format!("Injured, {} wk", c.out_weeks);
        }
        if let Some(h) = hurt {
            return h;
        }
        // Held out by the league, his club or your ruling.
        if let Some(i) = person_index(w, p.player.id)
            && let Some(o) = afm_engine::world::availability::out(w, i)
        {
            return afm_engine::world::folk::offfield::status(w, p.player.id)
                .unwrap_or_else(|| afm_engine::text::upper_first(&o.why));
        }
        return s.to_string();
    }
    if let Some(e) = p.cal.portal {
        return portal_words(e, w.today);
    }
    if let Some(s) = afm_engine::world::folk::offfield::status(w, p.player.id) {
        return s;
    }
    if p.cal.academic_sit {
        return "Academically ineligible".into();
    }
    // Ruled out for grades for his team's next game (minor bug B23); the
    // season's count stays on his School tab.
    if p.stage == Stage::HighSchool
        && p.cal.hs_grade_out > 0
        && let Some(i) = person_index(w, p.player.id)
        && w.hs_grade_out_now(i)
    {
        return "Out for grades".into();
    }
    // A high school transfer's sit, once drawn, is his season's role.
    if p.sit_out > 0.0
        || p.cal.sitting_transfer
        || (p.stage == Stage::HighSchool && p.last_role == Some(afm_engine::player::PlayingTime::Redshirt))
    {
        return "Sitting out (transfer)".into();
    }
    // The game's own answer for the rest (a team rule, a grades rule, a
    // cut, an opt-out, the postseason after a failed fall term).
    if hurt.is_none()
        && let Some(o) = person_index(w, p.player.id).and_then(|i| afm_engine::world::availability::out(w, i))
    {
        return afm_engine::text::upper_first(&o.why);
    }
    hurt.unwrap_or_default()
}

/// The schools that offered a recruit, once each: his early offers first
/// (by day), then the last stage's, best first, then the school he
/// committed or signed with if it isn't among them (its scholarship came
/// with the commitment). A walk-on place is no offer.
pub(crate) fn offers_of(p: &Person) -> Vec<usize> {
    let mut early = p.cal.early_offers.clone();
    early.sort_by_key(|o| o.1);
    let mut v: Vec<usize> = Vec::new();
    let took = p.cal.signed.filter(|s| !s.walk_on).map(|s| s.program).or(p.cal.commit.filter(|c| !c.2).map(|c| c.0));
    for o in early.iter().map(|o| o.0).chain(p.cal.offers.iter().copied()).chain(took) {
        if !v.contains(&o) {
            v.push(o);
        }
    }
    v
}

pub(crate) fn level_words(l: Level) -> &'static str {
    match l {
        Level::HS => "High school",
        Level::FBS => "FBS",
        Level::FCS => "FCS",
        Level::SmallCollege => "Small college",
        Level::NFL => "NFL",
    }
}

pub(crate) fn role_words(r: PlayingTime) -> &'static str {
    match r {
        PlayingTime::Starter => "Starter",
        PlayingTime::Rotation => "Rotation",
        PlayingTime::Backup => "Backup",
        PlayingTime::Redshirt => "Redshirt",
        PlayingTime::PracticeSquad => "Practice squad",
        PlayingTime::Unsigned => "Unsigned",
    }
}

/// A season row's role in words: high school has no redshirt, so a
/// Redshirt there is a transfer's year sat out.
///
/// The `k`th row of his record, read at its own season: where every year
/// counts a redshirt is a backup (`eligibility::label_row_role`).
pub(crate) fn row_role(w: &World, p: &Person, k: usize) -> &'static str {
    let h = &p.player.history[k];
    if h.level == Level::HS && h.playing_time == PlayingTime::Redshirt {
        return "Sat out";
    }
    let season = crate::lane_squadboards::arc::record_season(w, p, k);
    // The row says only "below Division I": his coaches' book has the school.
    let below = p.college_staff.iter().find(|s| s.0 == season).and_then(|s| w.programs.get(s.1)).map(|g| g.division);
    role_words(afm_engine::world::eligibility::label_row_role(p, k, season, below))
}

pub(crate) fn person_index(w: &World, id: u32) -> Option<usize> {
    // People are kept in id order: ids are handed out in turn
    // (`next_person`) and people are only ever appended or retained, so a
    // binary search finds anyone at once (a scan took seconds on a full
    // world's leaderboards).
    w.people.binary_search_by_key(&id, |p| p.player.id).ok()
}

pub(crate) fn ft_in(inches: f64) -> String {
    afm_engine::body::height_text(inches)
}

pub(crate) fn mood_words(p: &Person) -> &'static str {
    match p.mood {
        m if m > 0.5 => "Very happy",
        m if m > 0.15 => "Happy",
        m if m > -0.15 => "Settled",
        m if m > -0.5 => "Unhappy",
        _ => "Very unhappy",
    }
}

pub(crate) fn row(w: &World, k: usize, t: TeamRef, own: bool, reader: u64) -> Value {
    let p = &w.people[k];
    let pos = p.player.position;
    let _ = (t, own, reader);
    let seen = reads::seen(w, k);
    let notes = w.notes_on(p.player.id).len();
    let starter = p.last_role == Some(PlayingTime::Starter);
    json!({
        "id": p.player.id,
        "name": p.name,
        "pos": pos.name(),
        "group": unit(pos),
        "age": p.age_on(w.today),
        "class": class_text(w, p), "spent": crate::views::spent(w, p),
        "ht": ft_in(body_now(&p.player).height),
        "wt": body_now(&p.player).weight.round(),
        "stars": p.stars,
        "home": hometown(w, p),
        "ovr": seen.overall().json(),
        "yours": seen.mine().json(),
        "status": status_text(w, p),
        "mood": mood_words(p),
        "starter": starter,
        "notes": notes,
        "my_stars": w.my_stars(p.player.id),
    })
}

pub(crate) fn unit(pos: Position) -> &'static str {
    if pos.is_specialist() {
        "ST"
    } else if matches!(pos, Position::QB | Position::RB | Position::WR | Position::TE | Position::OT | Position::IOL) {
        "OFF"
    } else {
        "DEF"
    }
}

pub fn status(w: &World) -> Value {
    let next = next_dates(w, 3);
    json!({
        "today": date_text(w.today),
        // The top bar: your local date and section (the six-part day).
        "clock": w.clock_text(),
        "section": w.section(),
        "zone": w.seat_zone().name(),
        "season": w.year,
        "mine": mine(w).map(|t| team_brief(w, t)),
        "you": w.career.as_ref().map(|c| c.you.name.clone()),
        // The career's own save, which Save writes (`career_save.rs`).
        "save_name": w.career.as_ref().map(|c| c.save_name.clone()).filter(|n| !n.is_empty()),
        // Sandbox mode (Settings, a test switch): the frame's badge.
        "sandbox": w.career.as_ref().is_some_and(|c| c.sandbox.on),
        "open_development": w.open_development(),
        // The in-game editor is on (Settings): players' pages carry its tab.
        "editor": w.editor_on(),
        // The truth switch is lifted: screens carry the truth beside every
        // read, and the player page's Truth switch shows it (`truth.rs`).
        "truth_switch": w.truth_on(),
        "seat": crate::lane_frontoffice::setup::seat_json(w),
        "next": next,
        // What needs you (the open-decisions list): the pinned row under
        // Continue, and how many in all.
        "pinned": crate::lane_core::needs::pinned(w),
        "needs": crate::lane_core::needs::count(w),
        // The next thing that is yours, for Next for you's hover (lane T2).
        "for_you": crate::lane_core::for_you::next(w),
        "names": format!("{:?}", w.options.names),
        "unread": crate::lane_core::desk::unread(w),
        // The inbox's quiet count beside the badge (sanity check T6): the
        // badge counts what needs you, this the unread rest.
        "quiet": crate::lane_core::desk::quiet(w),
        // The big moments to show: the stop's own, and one for a new recap
        // of what happened while you were away (sanity check T4).
        "reveals": w.career.as_ref().map_or(0, |c| c.desk.reveals.len() + usize::from(c.desk.fresh_recap().is_some())),
        "my_players": w.career.as_ref().map_or(0, |c| c.desk.listed.len()),
        // The draft live from your chair: the sidebar shows the war room.
        "draft_live": w.scouting.live.is_some(),
        // A CFL draft under way with your club in the room (SK77).
        "cfl_live": w.others.room.is_some() && afm_engine::world::pro::cfl::seat_club(w).is_some(),
        // Your archetype's name, for its line in the sidebar.
        "archetype": w.your_archetype().map(|a| a.kind().name),
        "cfl": afm_engine::world::pro::cfl::seat_club(w).is_some(),
        // Your stories waiting on you (This week's badge).
        "stories_need": crate::lane_storylines::need_count(w),
        // A team in its year before the first game (lane 10, SK68).
        "ground": crate::lane_groundzero::status(w),
        "ground_winter": crate::lane_ground_winter::phase(w),
        "ground_retention": w.ground.staff.courted.iter().any(|offer| offer.state == 0),
        // Ground's two sidebar counts, from the world each day, not from
        // what their screens loaded last: your open leads and your men
        // another school is after (Leads, Your men).
        "ground_leads": crate::lane_leads::open_count(w),
        "ground_courted": crate::lane_groundstaff::courted_count(w),
        "compliance": crate::lane_compliance::waiting_count(w),
        // Your planned cuts, for the mark beside his name in your lists.
        "planned_cuts": crate::lane_planned::cut_marks(w),
        // A coach you sent has texted you: it pops up over any screen.
        "message": crate::lane_frontoffice::errands::first_text(w),
        // The interim coaching your team's last games (the Jan 1 start).
        "interim": interim(w),
    })
}

/// The interim on your sideline while your team still has games this
/// season (the Jan 1 start): who he is, his job on the staff, the next game
/// and what is yours meanwhile.
pub fn interim(w: &World) -> Value {
    let Some(c) = w.seat_interim() else { return Value::Null };
    let coach = &w.coaches[c];
    let role = coach.job.map_or("assistant".to_string(), |j| j.role.name().to_string());
    let next = mine(w).and_then(|t| next_game(w, t));
    json!({
        "id": c,
        "name": coach.name,
        "role": role,
        "next": next,
        "text": format!(
            "{}, the {role}, is the interim head coach for the games left this season. The staff that got the team here prepares them and calls them: their depth chart, their plan, their play calls. The results go on his record, not yours.",
            coach.name
        ),
        "yours": [
            "Your staff: keep, let go, interview, hire",
            "The flight risks and their one-on-ones",
            "Your signees, commits and recruiting board",
            "The portal and NIL offers",
            "From the team's last game: the depth chart, practice and the game plan",
        ],
    })
}

/// Your next game as the bar says it, with its days away: "vs Georgia ·
/// Sugar Bowl (CFP semifinal)", or the playoff round you wait for.
pub(crate) fn next_up(w: &World, t: TeamRef) -> Option<(String, i64, String)> {
    if let Some(g) = next_game(w, t) {
        let name = match t {
            TeamRef::College(_) => g["name"].as_str().map_or_else(String::new, |n| format!(" · {n}")),
            _ => String::new(),
        };
        let text = format!("{} {}{name}", g["at"].as_str().unwrap_or("vs"), g["opp"]["name"].as_str().unwrap_or(""));
        return Some((g["date"].as_str()?.to_string(), g["in"].as_i64()?, text));
    }
    let TeamRef::College(p) = t else { return None };
    let r = w.playoff_road(p)?;
    Some((date_text(r.date), w.today.days_to(r.date) as i64, r.line(w)))
}

/// The playoff round your college team waits for, on any page that shows
/// your games: the round, its day, its place and who comes out of it.
pub(crate) fn road(w: &World, t: TeamRef) -> Option<Value> {
    let TeamRef::College(p) = t else { return None };
    let r = w.playoff_road(p)?;
    Some(json!({
        "name": r.name,
        "seed": r.seed,
        "bye": r.bye,
        "date": date_text(r.date),
        "in": w.today.days_to(r.date),
        "kick": w.clock_of(afm_engine::calendar::Moment::at(r.date, r.kickoff.0, r.kickoff.1)),
        "where": r.ground(),
        "opponent": r.opponent(w),
        "meets": r.meets.iter().map(|&o| team_brief(w, TeamRef::College(o))).collect::<Vec<_>>(),
        "known": r.known.map(date_text),
    }))
}

/// Whether a day ahead is one of your own dates: your team's, or a date
/// your whole level works to (a window, a deadline, the draft). Another
/// school's paperwork and the sport's news happen on a day too, but they
/// ask nothing of you: they stay on the calendar and never count down. A
/// school coming into or leaving your conference is yours.
pub(crate) fn your_date(w: &World, e: &afm_engine::calendar::Event) -> bool {
    use afm_engine::calendar::Kind;
    use afm_engine::world::{big_days, finance::college::MOVE_RULE};
    if e.rule == MOVE_RULE
        && let Some(p) = w.seat.and_then(|s| s.college())
        && !w.programs[p].conference.is_empty()
        && e.text.contains(&*w.programs[p].conference)
    {
        return true;
    }
    let whole_level = e.program.is_none() && e.nfl_team.is_none();
    let news = matches!(e.kind, Kind::News | Kind::Whisper) && !matches!(e.rule, "Your school" | "Your career");
    big_days::yours(w.seat, e) && !(whole_level && news)
}

/// The next dated moments on your calendar (the top bar, and the stop
/// card's next date): your next game or the playoff round you wait for, the
/// big ones that matter to you and the days at your level Continue stops on.
pub(crate) fn next_dates(w: &World, n: usize) -> Vec<Value> {
    let row = |(d, text): (Date, String)| json!({ "date": date_text(d), "in": w.today.days_to(d), "text": text });
    // Out of work, the days that count are your job hunt's; with none of
    // them set, football's big days.
    if w.career.is_some() && w.seat_team().is_none() {
        let hunt = afm_engine::world::front_office::market::hunt_days(w);
        if !hunt.is_empty() {
            return hunt.into_iter().take(n).map(row).collect();
        }
    }
    let mut v: Vec<(Date, String)> = w
        .calendar
        .events
        .range(w.today..)
        .flat_map(|(d, evs)| evs.iter().map(move |e| (d, e)))
        .filter(|(_, e)| e.loud >= Loudness::Big && your_date(w, e))
        .take(n)
        .map(|(d, e)| (*d, e.text.clone()))
        .collect();
    let to = if v.len() >= n { v[v.len() - 1].0 } else { w.today.add(120) };
    for (d, name) in w.your_days(w.today, to) {
        if !v.iter().any(|x| x.0 == d) {
            v.push((d, name));
        }
    }
    v.sort_by_key(|x| x.0);
    let mut v: Vec<Value> = v.into_iter().map(row).collect();
    if let Some((date, days, text)) = mine(w).and_then(|t| next_up(w, t)) {
        let at = v.iter().position(|e| e["in"].as_i64().is_some_and(|d| d > days)).unwrap_or(v.len());
        v.insert(at, json!({ "date": date, "in": days, "text": text }));
    }
    v.truncate(n);
    v
}

/// Where a decision opens (minor bug 69): its desk, on the player it
/// names when there is one.
pub(crate) fn decision_go(e: &afm_engine::calendar::Event) -> Option<(&'static str, Value)> {
    use afm_engine::calendar::Link;
    let who = e.refs.iter().find_map(|r| match r.to {
        Link::Person(id) => Some(id),
        _ => None,
    });
    let t = e.text.as_str();
    let rule: &str = e.rule;
    Some(match rule {
        "Your front office" => {
            if t.contains("offer sheet") || t.contains("tag deadline") || t.contains("Fifth-year option") {
                ("fo_expiring", json!({ "id": who }))
            } else if t.contains(" call about ") {
                ("fo_trades", json!({}))
            } else if t.contains("cutdown") || t.contains("Cutdown") {
                ("fo_moves", json!({}))
            } else if let Some(id) = who {
                ("player", json!({ "id": id }))
            } else if t.contains("trade deadline") {
                ("fo_trades", json!({}))
            } else {
                return None;
            }
        }
        "Your school" => match who {
            Some(id) if t.contains("college") || t.contains("offer") => {
                ("player", json!({ "id": id, "tab": "Recruiting" }))
            }
            _ => ("squads", json!({})),
        },
        "The May review" => ("evaluate", json!({})),
        "Board meeting" => ("evaluate", json!({ "tab": "Meetings" })),
        _ => return None,
    })
}

/// After Continue: the days that ran and why it stopped.
/// A section stop (the six-part day, topic 5): what came since the last
/// stop (your mail, results, news, other teams' moves, deadlines passed),
/// what you're doing now and what's due before the next stop, on your local
/// clock; and the rooms a stop opens (your game, a meeting, the war room).
/// `from` is the moment of the stop before.
/// The ids of the letters on your desk (before a Continue, so its stop
/// card can list the letters it filed).
pub fn desk_ids(w: &World) -> Vec<u64> {
    w.career.as_ref().map_or(Vec::new(), |c| c.desk.mails.iter().map(|m| m.id).collect())
}

pub fn stopped(w: &World, from: afm_engine::calendar::Moment, filed: &[u64]) -> Value {
    use afm_engine::calendar::{Kind, Moment, Zone, zone};
    use afm_engine::world::sections::day_text;
    let seat = w.seat;
    let now = w.now();
    let (nd, nm) = w.next_stop();
    let next = zone::moment(nd, nm);
    let yours = yours_test(w);
    let cares = |e: &afm_engine::calendar::Event| seat.is_none_or(|s| s.cares(e));
    let live = w.live_moment_now();
    let local_now = w.local_now();
    let section = Zone::section_of(local_now.minute);
    let first_stop = live.is_none() && local_now.minute == 5 * 60;
    // A stop's name on your clock: "1 PM", "7:30 PM".
    let name = |m: Moment| zone::clock(w.local(m).minute);
    // A college seat's portal lines (and the signing rankings) have their
    // own messages in the inbox: the card lists the message, not each line.
    let college = matches!(mine(w), Some(TeamRef::College(_)));
    // Since the last stop.
    let picked: Vec<&afm_engine::calendar::Event> = w
        .calendar
        .between(from, now)
        .into_iter()
        .filter(|e| !matches!(e.kind, Kind::Rhythm | Kind::Anniversary) || yours(e))
        .filter(|e| !(college && crate::lane_core::mail::card_covered(e)))
        .filter(|e| {
            yours(e)
                || e.needs_decision
                || (e.loud == Loudness::Huge && (!e.regular || cares(e)))
                || (e.loud >= Loudness::Big && cares(e))
                || (e.loud >= Loudness::Medium
                    && cares(e)
                    && seat.is_none_or(|s| s.level == e.level)
                    && matches!(
                        e.kind,
                        Kind::Transfer | Kind::Signing | Kind::Coaching | Kind::DraftPick | Kind::Deadline
                    ))
        })
        .collect();
    let link = Linker::new(w, picked.iter().flat_map(|e| e.refs.iter()));
    let kind_word = |k: Kind| match k {
        Kind::Game => "Result",
        Kind::Transfer => "Move",
        Kind::Signing => "Signing",
        Kind::DraftPick | Kind::DraftChoice => "Draft",
        Kind::Commitment => "Commit",
        Kind::Offer => "Offer",
        Kind::Deadline => "Deadline",
        Kind::Window => "Window",
        Kind::Poll => "Poll",
        Kind::Award => "Award",
        Kind::Coaching => "Coaching",
        Kind::Practice => "Practice",
        Kind::Slot => "Your day",
        Kind::Weather => "Weather",
        Kind::Whisper => "Rumor",
        Kind::Visit => "Visit",
        Kind::Academic => "School",
        Kind::RuleChange => "Rules",
        Kind::Ceremony => "Ceremony",
        _ => "News",
    };
    let mut rows: Vec<(Moment, Value)> = picked
        .iter()
        .map(|e| {
            let parts = link.parts(w, &e.text, &e.refs, e.program, e.nfl_team);
            let mut v = json!({
                "t": w.clock_of(e.when),
                "k": kind_word(e.kind),
                "x": rich_parts(&parts),
                "mine": yours(e),
                "dl": e.kind == Kind::Deadline,
            });
            if let Some((go, args)) = decision_go(e).filter(|_| e.needs_decision) {
                v["go"] = json!({ "screen": go, "args": args, "label": "Answer" });
            }
            (e.when, v)
        })
        .collect();
    // Your letters.
    if let Some(c) = &w.career {
        let z = w.seat_zone();
        for m in &c.desk.mails {
            let at = z.to_eastern(Moment { date: m.date, minute: m.minute });
            // Shown now, and new at this stop: its stamp came since the
            // last stop, or it was filed at this one.
            if at <= now && (at > from || !filed.contains(&m.id)) {
                rows.push((
                    at,
                    json!({ "t": w.clock_of(at), "k": "Mail", "x": format!("{}: {}", m.from, m.subject), "mine": true, "dl": false,
                        "go": { "mail": m.id.to_string(), "label": "Open" } }),
                ));
            }
        }
    }
    // Answers to your money (NIL) come as a memo from the collective (`mail/nil.rs`):
    // the Mail rows above carry them.
    // Each practice that ended since the last stop: what it gave back.
    for (at, text) in crate::lane_training::days::stop_rows(w, from, now) {
        rows.push((
            at,
            json!({ "t": w.clock_of(at), "k": "Practice", "x": text, "mine": true, "dl": false,
                "go": { "screen": "training", "args": { "tab": "This week" }, "label": "Report" } }),
        ));
    }
    // The morning's news of your ground: who warmed or cooled overnight and
    // whose call you missed, with the map's "Your day" behind it.
    if let Some(text) = first_stop.then(|| crate::lane_groundweek::morning_line(w)).flatten() {
        rows.push((
            now,
            json!({ "t": w.clock_of(now), "k": "Ground", "x": text, "mine": true, "dl": false,
                "go": { "screen": "ground", "args": { "side": "day" }, "label": "See why" } }),
        ));
    }
    rows.sort_by_key(|x| x.0);
    let total = rows.len();
    // Your own and the deadlines first when the list runs long.
    if rows.len() > 12 {
        let keep: Vec<bool> = rows
            .iter()
            .map(|(_, v)| v["mine"].as_bool().unwrap_or(false) || v["dl"].as_bool().unwrap_or(false))
            .collect();
        let mut out = Vec::new();
        let room = 12usize.saturating_sub(keep.iter().filter(|&&k| k).count());
        let mut others = 0;
        for (k, r) in rows.into_iter().enumerate() {
            if keep[k] {
                out.push(r);
            } else if others < room {
                others += 1;
                out.push(r);
            }
        }
        rows = out;
    }
    let items: Vec<Value> = rows.into_iter().map(|x| x.1).collect();
    // Due before the next stop.
    let due: Vec<Value> = w
        .calendar
        .between(now, next)
        .into_iter()
        .filter(|e| e.when.timed())
        .filter(|e| (e.kind == Kind::Deadline && (cares(e) || yours(e))) || (e.needs_decision && yours(e)))
        .take(4)
        .map(|e| {
            let parts = Linker::new(w, e.refs.iter()).parts(w, &e.text, &e.refs, e.program, e.nfl_team);
            json!({ "when": w.clock_of(e.when), "what": rich_parts(&parts), "tag": (e.kind == Kind::Deadline).then_some("Deadline") })
        })
        .collect();
    let upcoming = next_dates(w, 1).into_iter().next();
    // The rooms a stop opens.
    let games = w.seat_games();
    let game = games.iter().rposition(|g| g.whistle.is_some_and(|m| m > from && m <= now)).map(|k| {
        let g = &games[k];
        json!({ "index": k, "text": w.game_line(g) })
    });
    let meeting = w
        .folk
        .scenes
        .iter()
        .filter(|s| !s.done && s.stops && s.kind != afm_engine::world::folk::scene::Kind::Story)
        .filter(|s| {
            // It rang since the last stop: at its hour, or as it was made
            // (a call made on the way stops Continue right then).
            let at = afm_engine::world::folk::scene::rings(w, s);
            (s.date <= w.today && at > from && at <= now) || (s.minute.is_none() && s.date == w.today && first_stop)
        })
        .map(|s| s.id)
        .min();
    // Now: the live moment, a call that rang on the way, or your day's next
    // thing.
    let rang =
        meeting.filter(|_| live.is_none() && !first_stop).and_then(|id| w.folk.scenes.iter().find(|s| s.id == id));
    let now_line = match rang {
        Some(s) => format!("{}: now.", crate::lane_people::plain(&s.title)),
        None => now_line(w, live.as_ref().map(|l| l.what.as_str()), first_stop),
    };
    let studio = if afm_engine::world::pro::cfl::holds(w) {
        Some(json!({ "screen": "cfldraft", "cfltab": "Draft room" }))
    } else if afm_engine::world::scouting::live::holds(w) {
        Some(json!({ "screen": "warroom" }))
    } else {
        // Signing day's first hour opens its board (lane T5 of the seed
        // 402 sanity check). A meeting that rang on the way opens first; the
        // board waits in the film room and the search.
        let signing = live.as_ref().is_some_and(|l| l.what == afm_engine::world::sections::SIGNING_OPENS);
        // A window's first day opens its board at the office hour and again
        // at the evening (sanity check J8).
        let portal = live.as_ref().is_some_and(|l| {
            l.what == afm_engine::world::portal_day::OPENS || l.what == afm_engine::world::portal_day::EVENING
        });
        (signing && meeting.is_none())
            .then(|| json!({ "screen": "signingday" }))
            .or_else(|| (portal && meeting.is_none()).then(|| json!({ "screen": "portalday" })))
    };
    let story = w
        .folk
        .scenes
        .iter()
        .filter(|s| !s.done && s.stops && s.kind == afm_engine::world::folk::scene::Kind::Story)
        .filter(|s| s.date >= from.date && s.date <= w.today)
        .map(|s| s.id)
        .min();
    // The morning's reasons (your game, a meeting, a day you decide things
    // on), at the day's first stop.
    let morning = first_stop.then(|| w.morning_stop(w.today)).flatten();
    let mut why: Vec<Value> = picked
        .iter()
        .filter(|e| e.needs_decision)
        .map(|e| {
            let mut v = json!({ "text": e.text, "loud": e.loud.name(), "decision": true });
            if let Some((go, args)) = decision_go(e) {
                v["go"] = json!(go);
                v["args"] = args;
            }
            v
        })
        .collect();
    if let Some(m) = &morning {
        why.insert(0, json!({ "text": m, "loud": "Big", "decision": false }));
    }
    // The day's six sections, with a live moment marked in its own.
    let mark = live.as_ref().map(|l| {
        let lm = w.local(zone::moment(l.date, l.minute)).minute;
        let sec = Zone::section_of(lm);
        let start = zone::SECTION_HOURS[sec] * 60;
        let end = if sec == 5 { 29 * 60 } else { zone::SECTION_HOURS[sec + 1] * 60 };
        let at = if lm < 5 * 60 { lm + 24 * 60 } else { lm };
        let pct = ((at - start) as f64 / (end - start) as f64 * 100.0).round();
        json!({ "sec": sec, "pct": pct, "label": format!("{} · {}", zone::clock(lm), l.what) })
    });
    let date = if local_now.minute < 5 * 60 { local_now.date.add(-1) } else { local_now.date };
    let card = json!({
        "stop": name(now),
        "next_stop": name(next),
        "since": name(from),
        "date": day_text(date),
        "section": section,
        "live": live.as_ref().map(|l| l.what.clone()),
        "mark": mark,
        "items": items,
        "more": total - items.len(),
        "now": now_line,
        "due": due,
        "due_none": "Nothing due.",
        "next": upcoming.map(|u| json!({ "when": u["date"], "what": u["text"] })),
        // Where you are, who is around and what they notice (mentoring day
        // lane CD1, `folk::building`), drawn on the card with each moment's
        // check-in (lane CD3).
        "here": here_card(w),
        // A coach calling you back who is on the line now (Ground, GR14).
        "caller": crate::lane_groundweek::on_line(w),
        // The stop it is the card of: the date opens it again while the
        // clock stands here (`stop_here`).
        "at": stop_stamp(w),
    });
    json!({
        "from": date_text(from.date),
        "days": from.date.days_to(w.today),
        "stopped_on": date_text(w.today),
        "morning": morning.is_some(),
        "today": date_text(w.today),
        "why": why,
        "game": game,
        "meeting": meeting,
        "story": story,
        "studio": studio,
        "card": card,
        "status": status(w),
    })
}

/// What you're doing now, from your seat's day (topic 5 item 2): the live
/// moment, else the next thing on your day: your game, a meeting, practice.
fn now_line(w: &World, live: Option<&str>, first_stop: bool) -> String {
    use afm_engine::calendar::{Moment, zone};
    if let Some(l) = live {
        return format!("{l}.");
    }
    let now = w.now();
    let z = w.seat_zone();
    let mut items: Vec<(Moment, String)> = Vec::new();
    if let Some(k) = w.seat_kickoff(w.today) {
        items.push((k, format!("kickoff at {}", w.clock_of(k))));
    }
    for s in w.folk.scenes.iter().filter(|s| !s.done && s.date == w.today) {
        if let Some(m) = s.minute {
            items.push((
                z.to_eastern(Moment::at(s.date, m / 60, m % 60)),
                format!("{} at {}", afm_engine::text::lower_first(&s.title), zone::clock(m)),
            ));
        }
    }
    if let Some((level, t)) = w.seat_team()
        && let Some(st) = w.training_team()
        && practice_day(w)
    {
        let start = afm_engine::training::days::practice_start(w, st.tier, t, w.today);
        let at = z.to_eastern(Moment::at(w.today, start / 60, start % 60));
        let _ = level;
        items.push((at, format!("practice at {}", zone::clock(start))));
    }
    items.retain(|x| x.0 > now);
    items.sort_by_key(|x| x.0);
    let lead = if first_stop { w.morning_stop(w.today) } else { None };
    let mut line = match items.as_slice() {
        [] => String::new(),
        [a] => format!("Next: {}.", a.1),
        [a, b, ..] => format!("Next: {}, then {}.", a.1, b.1),
    };
    if let Some(m) = lead {
        line = if line.is_empty() { format!("{m}.") } else { format!("{m}. {line}") };
    }
    if line.is_empty() {
        let quiet = ["The day starts", "Office hours", "The afternoon", "Late afternoon", "The evening", "Late night"];
        line = format!(
            "{}: nothing on your day until the next stop.",
            quiet[afm_engine::calendar::Zone::section_of(w.local_now().minute)]
        );
    }
    upper_first(&line)
}

/// Whether your team practices today (a day of its week with work on the
/// field).
fn practice_day(w: &World) -> bool {
    let Some(st) = w.training_team() else { return false };
    let monday = w.today.add(-(w.today.weekday() as i32));
    let pw = afm_engine::training::seat::planned(w, &st, monday);
    let k = monday.days_to(w.today) as usize;
    pw.week.days.get(k).is_some_and(|d| !d.game && d.periods.iter().any(|p| p.kind.on_field()))
}

/// The stop the clock stands at, as one number (minutes on the Eastern
/// clock): a stop card's own, so the date opens it again only while the
/// clock stands there (mentoring day lane CD3, `stop_here`).
pub(crate) fn stop_stamp(w: &World) -> i64 {
    let now = w.now();
    now.date.0 as i64 * 24 * 60 + now.minute as i64
}

/// Your stop as a building (mentoring day lane CD1): the place, who is
/// around and the moments, each a sign in rich text (`[[p:id|Name]]`) and
/// who noticed it. The cause stays in the engine: you see the sign. The
/// stop card draws it with a check-in on each moment (lane CD3).
pub(crate) fn here_card(w: &World) -> Value {
    let Some(h) = afm_engine::world::folk::building::now(w) else { return Value::Null };
    let moments: Vec<Value> = h
        .moments
        .iter()
        .map(|m| {
            json!({
                "id": m.id,
                "sign": m.sign,
                "eye": m.eye.word(),
                "by": m.by,
                // Who told you, in words (none when you saw it or he came
                // to you himself).
                "from": m.source(),
                "good": m.good,
                "hard": m.hard,
                "trusts_you": m.trusts_you,
                // You stopped for him here (lane CD2, `people_check_in`).
                "checked": m.checked,
                // A lift he skipped with no excuse: yours to take up under
                // your team rules (`people_rule_case`).
                "rules": m.skipped && afm_engine::world::folk::rules::can_take_up(w, m.id).is_ok(),
                // Next for you stops for it (lane CD3): a close man's hard
                // moment you haven't been there for.
                "yours": m.yours,
            })
        })
        .collect();
    json!({ "place": h.words, "around": h.around, "moments": moments })
}

/// The screens' rich text (`[[p:id|Name]]`) from a line's linked parts.
/// A calendar line as rich text (its linked names marked), for lists that
/// are not the stop card (the recap's lines, sanity check T3).
pub(crate) fn rich_line(
    w: &World,
    text: &str,
    refs: &[afm_engine::calendar::Ref],
    program: Option<usize>,
    club: Option<usize>,
) -> String {
    let link = Linker::new(w, refs.iter());
    rich_parts(&link.parts(w, text, refs, program, club))
}

pub(crate) fn rich_parts(parts: &Value) -> String {
    let mut out = String::new();
    for p in parts.as_array().into_iter().flatten() {
        let t = p["t"].as_str().unwrap_or("").replace(['[', ']', '|'], "");
        match p["go"].as_str() {
            Some("player") => out += &format!("[[p:{}|{t}]]", p["id"]),
            Some("coach") => out += &format!("[[c:{}|{t}]]", p["id"]),
            Some("team") => out += &format!("[[t:{}:{}|{t}]]", p["kind"].as_str().unwrap_or(""), p["id"]),
            Some("game") => out += &format!("[[g:{}|{t}]]", p["index"]),
            Some("schedule") => {
                out += &format!("[[s:schedule?kind={}&id={}|{t}]]", p["kind"].as_str().unwrap_or(""), p["id"])
            }
            _ => out += &t,
        }
    }
    out
}

pub fn home(w: &World) -> Value {
    let me = mine(w);
    let team = me.map(|t| {
        let mut v = team_brief(w, t);
        v["record"] = json!(record_text(w, t));
        v["record_note"] = json!(record_note(w, t));
        v["level"] = json!(match t {
            TeamRef::Nfl(_) => "NFL".to_string(),
            TeamRef::College(i) => {
                format!("{} · {}", w.programs[i].division.name(), w.conference_name(&w.programs[i].conference))
            }
            TeamRef::HighSchool(i) => {
                let s = &w.high_schools[i];
                format!("{} high school · {}", w.states[s.state].code, hs_class(w, s.id))
            }
            TeamRef::Other(i) => other_line(w, i),
        });
        v
    });
    let next_game = me.and_then(|t| next_game(w, t));
    json!({
        "status": status(w),
        "team": team,
        "next_game": next_game,
        "inbox": inbox(w, 21)["items"].clone(),
        "news": news(w, &json!({ "limit": 12 }))["items"].clone(),
        "followed": followed(w),
    })
}

pub(crate) fn next_game(w: &World, t: TeamRef) -> Option<Value> {
    match t {
        TeamRef::College(i) => w
            .college_fixtures(Some(i))
            .into_iter()
            .filter(|g| g.score.is_none() && !g.cancelled && g.date >= w.today)
            .min_by_key(|g| g.date)
            .map(|g| {
                let home = g.home == i;
                let opp = if home { g.away } else { g.home };
                json!({
                    "date": date_text(g.date),
                    "in": w.today.days_to(g.date),
                    "opp": team_brief(w, TeamRef::College(opp)),
                    "home": home,
                    "at": g.versus(i),
                    "neutral": g.neutral,
                    "where": g.ground(i),
                    "name": g.name,
                    "why": g.why,
                })
            }),
        TeamRef::Nfl(i) => w.nfl_fixtures(Some(i)).into_iter().find(|g| !g.played).map(|g| {
            let home = g.home == i;
            let opp = if home { g.away } else { g.home };
            json!({
                "date": g.when.map(date_text),
                "in": g.when.map(|d| w.today.days_to(d)),
                "week": g.week,
                "opp": team_brief(w, TeamRef::Nfl(opp)),
                "home": home,
                "at": g.versus(i),
                "neutral": g.neutral,
            })
        }),
        TeamRef::HighSchool(i) => w.hs_fixtures(i).into_iter().find(|g| g.date >= w.today).map(|g| {
            let home = g.home == i;
            let opp = if home { g.away } else { g.home };
            json!({
                "date": date_text(g.date),
                "in": w.today.days_to(g.date),
                "opp": team_brief(w, TeamRef::HighSchool(opp)),
                "home": home,
                "at": if home { "vs" } else { "at" },
            })
        }),
        TeamRef::Other(i) => afm_engine::world::pro::other::season_games(w, i)
            .into_iter()
            .find(|g| g.3.is_none() && g.0 >= w.today)
            .map(|(d, opp, home, _, _)| {
                let neutral = w.neutral_game(afm_engine::calendar::Level::Other, [i, opp], d);
                json!({
                    "date": date_text(d),
                    "in": w.today.days_to(d),
                    "opp": team_brief(w, TeamRef::Other(opp)),
                    "home": home,
                    "at": if home || neutral { "vs" } else { "at" },
                    "neutral": neutral,
                })
            }),
    }
}

/// The players on your "my players" list: everyone you have a note on.
pub(crate) fn followed(w: &World) -> Vec<Value> {
    let Some(c) = &w.career else { return Vec::new() };
    c.notes
        .iter()
        .filter(|(_, l)| !l.is_empty())
        .filter_map(|(id, l)| {
            let k = person_index(w, *id)?;
            let p = &w.people[k];
            Some(json!({ "id": id, "name": p.name, "pos": p.player.position.name(), "where": where_now(w, p), "note": l.last().map(|n| n.text.clone()) }))
        })
        .collect()
}

pub(crate) fn where_now(w: &World, p: &Person) -> String {
    match p.stage {
        Stage::HighSchool | Stage::PrepSchool => w.school_name(p.hs).to_string(),
        Stage::College => match (p.college, p.cut_here()) {
            (Some(c), Some(_)) => format!("Cut by {}, waiting for the transfer window", w.program_name(c)),
            (c, _) => c.map_or("College".into(), |c| w.program_name(c).to_string()),
        },
        Stage::Declared => "Draft pool".into(),
        Stage::Pro => match p.pro.as_ref().map(|c| (c.team, c.status)) {
            Some((Some(t), _)) => w.nfl_team_name(t),
            Some((None, afm_engine::world::pro::Status::Other(k))) => {
                use afm_engine::world::pro::other;
                match person_index(w, p.player.id).and_then(|i| w.others.team_of(i)) {
                    Some(fr) => format!("{} ({})", other::name(fr, w.year), other::league_short(k)),
                    None => format!("Between teams ({})", other::league_short(k)),
                }
            }
            _ => "Free agent".into(),
        },
        Stage::Done => "Out of football".into(),
        Stage::Away => match p.roads.away {
            Some(a) => {
                let held = match (a.program, a.rights) {
                    (Some(c), _) => format!(", {} holds his place", w.program_name(c as usize)),
                    (None, Some(r)) => format!(", the {} hold his rights", w.nfl[r.club as usize].name),
                    _ => String::new(),
                };
                format!("Away on {} until the summer of {}{held}", a.kind.name(), a.until)
            }
            None => "Away from football".into(),
        },
        Stage::CflPool => {
            let at = afm_engine::world::pro::cfl::pool_words(w, p.player.id).unwrap_or_else(|| "U Sports".into());
            match w.others.rights.get(&p.player.id) {
                Some(&(fr, _)) => format!(
                    "{at}, back for his last year; {} hold his rights",
                    afm_engine::world::pro::other::name(fr as usize, w.year)
                ),
                None => at,
            }
        }
    }
}

/// For a high school seat, the names that make a moment yours: your
/// school's and your players' (the calendar files a moment under a college
/// program or an NFL club, never a high school).
pub(crate) fn hs_names(w: &World) -> Vec<String> {
    let Some(t @ TeamRef::HighSchool(h)) = mine(w) else { return Vec::new() };
    let mut v: Vec<String> = roster_people(w, t).iter().map(|&k| w.people[k].name.clone()).collect();
    v.push(w.school_name(h).to_string());
    v
}

/// Whether a line is about a high school seat's own people: one of his
/// players by full name anywhere, or his school in a high school line (a
/// school named Allen is not every college player called Allen, nor Allen
/// East).
pub(crate) fn about_us(names: &[String], e: &afm_engine::calendar::Event) -> bool {
    let Some((school, people)) = names.split_last() else { return false };
    let named = |n: &str, whole: bool| {
        e.text.match_indices(n).any(|(i, _)| {
            let before = e.text[..i].chars().next_back();
            let rest = &e.text[i + n.len()..];
            let longer = whole && rest.strip_prefix(' ').and_then(|r| r.chars().next()).is_some_and(char::is_uppercase);
            !before.is_some_and(char::is_alphanumeric)
                && !rest.chars().next().is_some_and(char::is_alphanumeric)
                && !longer
        })
    };
    people.iter().any(|n| named(n, false)) || (e.level == CalLevel::HighSchool && named(school, true))
}

/// Whether a line may show yet (the six-part day, topic 4: nothing shows
/// before its hour). What is scheduled shows ahead: a date, a window, a
/// deadline, your day's slots and practice.
/// Whether a line filed under date `d` is on screen now: its hour has
/// come, and a line filed under tomorrow's date (after Eastern midnight)
/// only once that hour has come.
pub(crate) fn on_screen(w: &World, d: Date, e: &afm_engine::calendar::Event) -> bool {
    shown(w, e) && (d <= w.today || (e.when.timed() && w.has_come(e.when)))
}

pub(crate) fn shown(w: &World, e: &afm_engine::calendar::Event) -> bool {
    use afm_engine::calendar::Kind;
    w.has_come(e.when)
        || matches!(e.kind, Kind::Date | Kind::Window | Kind::Deadline | Kind::Slot | Kind::Practice | Kind::Rhythm)
}

/// Whether a calendar line is about your own team: your program or club,
/// at any loudness, or a high school seat's school and players by name.
pub(crate) fn yours_test(w: &World) -> impl Fn(&afm_engine::calendar::Event) -> bool + use<> {
    let seat = w.seat;
    let names = hs_names(w);
    move |e| {
        seat.is_some_and(|s| {
            (e.program.is_some() && e.program == s.college()) || (e.nfl_team.is_some() && e.nfl_team == s.nfl_team)
        }) || about_us(&names, e)
            || matches!(e.rule, "Your school" | "Your career")
    }
}

/// Your own day's lines (meetings, talks, your staff's news): `Slot` lines
/// about your team. A high school line carries no team, and the world posts
/// one only for a high school seat, so every one is yours.
pub(crate) fn my_slot_test(w: &World) -> impl Fn(&afm_engine::calendar::Event) -> bool + use<> {
    let yours = yours_test(w);
    move |e| e.kind == afm_engine::calendar::Kind::Slot && (e.level == CalLevel::HighSchool || yours(e))
}

/// The wanted ids that are in a list kept in id order, each found by binary
/// search (Home built two linkers and each walked all 1.17 million people).
/// `w.people` grows in id order and its yearly compaction keeps that order
/// (`folk::person`'s note); an id no longer in it is simply not found, the
/// same as the full walk it replaces.
fn found_by_id<T>(
    list: &[T],
    id_of: impl Fn(&T) -> u32,
    want: &std::collections::HashSet<u32>,
) -> std::collections::HashSet<u32> {
    want.iter().copied().filter(|&id| list.binary_search_by_key(&id, &id_of).is_ok()).collect()
}

/// Turns the linked names of lines into the screens' parts (L2): plain text
/// `{t}`, or a link `{t, go, kind?, id?, index?}` that `app.js` opens. A
/// person is linked while he is in the world; a game opens its game page
/// when you kept it, else the home team's schedule.
struct Linker {
    people: std::collections::HashSet<u32>,
}

impl Linker {
    fn new<'a>(w: &World, refs: impl Iterator<Item = &'a Ref>) -> Linker {
        let want: std::collections::HashSet<u32> = refs
            .filter_map(|r| match r.to {
                Link::Person(id) => Some(id),
                _ => None,
            })
            .collect();
        let people = if want.is_empty() { Default::default() } else { found_by_id(&w.people, |p| p.player.id, &want) };
        Linker { people }
    }

    /// A line's parts. `program` and `club` are what the line is filed
    /// under: their names are linked too when the writer didn't.
    fn parts(&self, w: &World, text: &str, refs: &[Ref], program: Option<usize>, club: Option<usize>) -> Value {
        let mut refs = refs.to_vec();
        if let Some(p) = program.filter(|&p| p < w.programs.len()) {
            for name in [w.program_name(p), w.programs[p].real_name.as_str()] {
                afm_engine::calendar::events::add_ref(&mut refs, text, Link::Program(p as u32), name);
            }
        }
        if let Some(t) = club.filter(|&t| t < w.nfl.len()) {
            afm_engine::calendar::events::add_ref(&mut refs, text, Link::Club(t as u32), w.nfl[t].name);
        }
        refs.sort_by_key(|r| r.at);
        let parts: Vec<Value> = afm_engine::calendar::events::segments(text, &refs)
            .into_iter()
            .map(|(t, to)| match to.and_then(|to| self.target(w, to)) {
                Some(mut v) => {
                    v["t"] = json!(t);
                    v
                }
                None => json!({ "t": t }),
            })
            .collect();
        json!(parts)
    }

    fn target(&self, w: &World, to: Link) -> Option<Value> {
        Some(match to {
            Link::Person(id) => {
                if !self.people.contains(&id) {
                    return None;
                }
                json!({ "go": "player", "id": id })
            }
            Link::Coach(c) if (c as usize) < w.coaches.len() => json!({ "go": "coach", "id": c }),
            Link::Program(p) if (p as usize) < w.programs.len() => json!({ "go": "team", "kind": "college", "id": p }),
            Link::School(h) if (h as usize) < w.high_schools.len() => json!({ "go": "team", "kind": "hs", "id": h }),
            Link::Club(t) if (t as usize) < w.nfl.len() => json!({ "go": "team", "kind": "nfl", "id": t }),
            Link::League(f) if (f as usize) < afm_engine::world::pro::other::FRANCHISES => {
                json!({ "go": "team", "kind": "other", "id": f })
            }
            Link::Game(date, level, home) => {
                let home = home as usize;
                let kept = w.seat_games().iter().position(|g| g.date == date && g.level == level && g.teams[0] == home);
                match (kept, level) {
                    (Some(k), _) => json!({ "go": "game", "index": k }),
                    (None, CalLevel::Nfl) if home < w.nfl.len() => {
                        json!({ "go": "schedule", "kind": "nfl", "id": home })
                    }
                    (None, CalLevel::College) if home < w.programs.len() => {
                        json!({ "go": "schedule", "kind": "college", "id": home })
                    }
                    (None, CalLevel::HighSchool) if home < w.high_schools.len() => {
                        json!({ "go": "schedule", "kind": "hs", "id": home })
                    }
                    (None, CalLevel::Other) if home < afm_engine::world::pro::other::FRANCHISES => {
                        json!({ "go": "team", "kind": "other", "id": home })
                    }
                    _ => return None,
                }
            }
            _ => return None,
        })
    }
}

/// The refs of a seat game's score line: both teams and the score.
fn final_line(g: &afm_engine::world::seat::SeatGame) -> (String, Vec<Ref>) {
    let [h, a] = g.stats.score;
    let text = format!("Final: {} {a}, {} {h}.", g.names[1], g.names[0]);
    let team = |k: usize| match g.level {
        CalLevel::Nfl => Link::Club(g.teams[k] as u32),
        CalLevel::HighSchool => Link::School(g.teams[k] as u32),
        CalLevel::Other => Link::League(g.teams[k] as u32),
        _ => Link::Program(g.teams[k] as u32),
    };
    let mut refs = Vec::new();
    afm_engine::calendar::events::add_ref(&mut refs, &text, Link::Game(g.date, g.level, g.teams[0] as u32), "Final");
    afm_engine::calendar::events::add_ref(&mut refs, &text, team(1), &g.names[1]);
    afm_engine::calendar::events::add_ref(&mut refs, &text, team(0), &g.names[0]);
    (text, refs)
}

pub fn inbox(w: &World, days: i32) -> Value {
    let seat = w.seat;
    // Yours: anything about your team. Around you: your level's big moments
    // and huge ones anywhere (the rest is in the news).
    let yours = yours_test(w);
    let from = w.today.add(-days);
    let picked: Vec<(&Date, &afm_engine::calendar::Event)> = w
        .calendar
        .events
        .range(from..=w.today.add(1))
        .rev()
        .flat_map(|(d, evs)| evs.iter().rev().map(move |e| (d, e)))
        // Nothing shows before its hour (the six-part day); the night's
        // lines after Eastern midnight are filed under tomorrow.
        .filter(|(d, e)| on_screen(w, **d, e))
        .filter(|(_, e)| {
            // Conference moves reach the coaches they matter to (1b): FBS
            // moves every college coach, lower ones only their own level.
            if let Some(reach) = afm_engine::world::finance::college::move_reaches(w, e) {
                return reach || yours(e);
            }
            e.needs_decision
                || yours(e)
                || e.loud == Loudness::Huge
                || (e.loud >= Loudness::Big && seat.is_none_or(|s| s.cares(e)))
        })
        .take(80)
        .collect();
    let staff: Vec<&afm_engine::world::news::NewsItem> = match mine(w) {
        Some(TeamRef::College(p)) => {
            w.news.iter().rev().filter(|n| n.program == Some(p) && n.date.is_none_or(|d| d >= from)).take(20).collect()
        }
        _ => Vec::new(),
    };
    let link =
        Linker::new(w, picked.iter().flat_map(|(_, e)| e.refs.iter()).chain(staff.iter().flat_map(|n| n.refs.iter())));
    let mut items: Vec<(Date, Value)> = picked
        .into_iter()
        .map(|(d, e)| {
            let loud = if yours(e) { e.loud.max(Loudness::Medium) } else { e.loud };
            let parts = link.parts(w, &e.text, &e.refs, e.program, e.nfl_team);
            (*d, json!({ "date": date_text(*d), "loud": loud.name(), "text": e.text, "parts": parts, "rule": e.rule, "decision": e.needs_decision }))
        })
        .collect();
    // Your own games, won or lost.
    for g in w.seat_games().iter().filter(|g| g.date >= from) {
        let (text, refs) = final_line(g);
        let parts = link.parts(w, &text, &refs, None, None);
        items.push((
            g.date,
            json!({ "date": date_text(g.date), "loud": "Big", "text": text, "parts": parts, "rule": "", "decision": false }),
        ));
    }
    // Your staff's own messages to you (the program's inbox channel).
    for n in staff {
        let d = n.date.unwrap_or(w.today);
        let parts = link.parts(w, &n.text, &n.refs, n.program, None);
        items.push((d, json!({ "date": n.date.map(date_text), "loud": "Medium", "text": n.text, "parts": parts, "rule": "", "decision": false })));
    }
    items.sort_by_key(|x| std::cmp::Reverse(x.0));
    json!({ "items": items.into_iter().map(|x| x.1).collect::<Vec<_>>() })
}

pub fn news(w: &World, args: &Value) -> Value {
    let limit = args.get("limit").and_then(Value::as_u64).unwrap_or(120) as usize;
    let mine_only = args.get("mine").and_then(Value::as_bool).unwrap_or(false);
    let my_prog = match mine(w) {
        Some(TeamRef::College(p)) => Some(p),
        _ => None,
    };
    let mut items: Vec<Value> = Vec::new();
    // Yours: your team, and for a high school coach his state's high school
    // lines too ("TX high school poll").
    let yours = yours_test(w);
    let state = match mine(w) {
        Some(TeamRef::HighSchool(h)) => w.high_schools.get(h).map(|s| format!("{} ", w.states[s.state].code)),
        _ => None,
    };
    let ours = |e: &afm_engine::calendar::Event| {
        yours(e) || state.as_ref().is_some_and(|code| e.level == CalLevel::HighSchool && e.text.contains(code.as_str()))
    };
    // The calendar's small lines are the news wire.
    let wire: Vec<(&Date, &afm_engine::calendar::Event)> = w
        .calendar
        .events
        .range(..=w.today.add(1))
        .rev()
        .flat_map(|(d, evs)| evs.iter().rev().map(move |e| (d, e)))
        .filter(|(d, e)| on_screen(w, **d, e))
        .filter(|(_, e)| !mine_only || ours(e))
        .take(limit)
        .collect();
    let desk_room = limit - wire.len();
    let my_club = match mine(w) {
        Some(TeamRef::Nfl(t)) => Some(format!("The {} ", w.nfl[t].name)),
        _ => None,
    };
    // The news desk's stories: a college program's, or the NFL's (a story
    // with no program, except the FBS diversity report).
    let desk: Vec<(&afm_engine::world::news::NewsItem, bool)> = if desk_room == 0 {
        Vec::new()
    } else {
        w.news
            .iter()
            .rev()
            .map(|n| {
                let college =
                    n.program.is_some() || matches!(n.kind, afm_engine::world::news::NewsKind::DiversityReport);
                (n, college)
            })
            .filter(|(n, college)| {
                let yours = match (&my_club, my_prog) {
                    (_, Some(p)) => n.program == Some(p),
                    (Some(club), None) => !college && n.text.starts_with(club.as_str()),
                    _ => false,
                };
                !mine_only || yours
            })
            .take(desk_room)
            .collect()
    };
    let link = Linker::new(
        w,
        wire.iter().flat_map(|(_, e)| e.refs.iter()).chain(desk.iter().flat_map(|(n, _)| n.refs.iter())),
    );
    let me = mine(w);
    for (d, e) in wire {
        let parts = link.parts(w, &e.text, &e.refs, e.program, e.nfl_team);
        // H6: a line about one of your people says why, as your staff sees it.
        let why = me.filter(|_| ours(e)).and_then(|t| {
            // One person's story only: a roundup of five commitments has no single why.
            let mut people = e.refs.iter().filter_map(|r| match r.to {
                afm_engine::calendar::Link::Person(id) => Some(id),
                _ => None,
            });
            match (people.next(), people.next()) {
                (Some(id), None) => crate::lane_help::news_why(w, t, *d, id),
                _ => None,
            }
        });
        items.push(json!({ "date": date_text(*d), "text": e.text, "parts": parts, "level": format!("{:?}", e.level), "loud": e.loud.name(), "why": why }));
    }
    for (n, college) in desk {
        let level = if college { "College" } else { "Nfl" };
        let parts = link.parts(w, &n.text, &n.refs, n.program, None);
        items.push(
            json!({ "date": n.date.map(date_text), "text": n.text, "parts": parts, "level": level, "loud": "Small" }),
        );
    }
    json!({ "items": items })
}

/// Your level's year: every dated moment from today to the end of the
/// football year, yours marked.
/// The football year's fixed dates at your level (and the few everyone
/// watches) for the given seasons: the calendar list and the month grid.
pub(crate) fn fixed_dates(w: &World, years: &[i32]) -> Vec<(Date, String)> {
    use afm_engine::calendar::{Level, YearDates};
    let level = w.seat.map(|s| s.level);
    let mut items: Vec<(Date, String)> = Vec::new();
    for &year in years {
        let y = YearDates::new(year);
        let mut add = |d: Date, text: String, lv: Level| {
            let everyone = matches!(text.as_str(), "Super Bowl" | "NFL draft, round 1" | "National championship game");
            if everyone || level.is_none_or(|l| l == lv) {
                items.push((d, text));
            }
        };
        add(y.super_bowl, "Super Bowl".into(), Level::Nfl);
        add(y.combine_start, "NFL combine".into(), Level::Nfl);
        add(y.league_year.date, "The NFL's new league year: free agency opens".into(), Level::Nfl);
        add(y.draft[0].date, "NFL draft, round 1".into(), Level::Nfl);
        add(y.draft[1].date, "NFL draft, rounds 2 and 3".into(), Level::Nfl);
        add(y.draft[2].date, "NFL draft, rounds 4 to 7".into(), Level::Nfl);
        add(y.otas.0, "Organized team activities start".into(), Level::Nfl);
        add(y.minicamp.0, "Mandatory minicamp".into(), Level::Nfl);
        add(y.rookies_report, "Rookies report to camp".into(), Level::Nfl);
        add(y.veterans_report, "Veterans report to camp".into(), Level::Nfl);
        // The sizes come from the year's rule book, so a roster-size vote
        // moves the line with it (playtest bug 8).
        let rules = w.changes.rules(year);
        add(y.cutdown.date, format!("Cutdown day: {} to {}", rules.nfl_offseason, rules.nfl_roster), Level::Nfl);
        add(y.nfl_kickoff, "NFL kickoff game".into(), Level::Nfl);
        add(y.trade_deadline.date, "NFL trade deadline".into(), Level::Nfl);
        add(y.black_monday, "Black Monday".into(), Level::Nfl);
        add(y.wild_card, "NFL wild card round".into(), Level::Nfl);
        add(y.spring_practice.0, "Spring practice opens".into(), Level::College);
        add(y.spring_game, "Spring game".into(), Level::College);
        add(y.media_days.0, "Conference media days".into(), Level::College);
        add(y.fall_camp, "Fall camp opens".into(), Level::College);
        add(y.portal_open, "Transfer portal opens".into(), Level::College);
        add(y.portal_close, "Transfer portal closes".into(), Level::College);
        add(y.rivalry_week, "Rivalry week".into(), Level::College);
        add(y.conference_championships, "Conference championships".into(), Level::College);
        add(y.selection_day, "Playoff selection day".into(), Level::College);
        add(y.heisman, "Heisman ceremony".into(), Level::College);
        add(y.cfp_first_round.0, "College Football Playoff, first round".into(), Level::College);
        add(y.title_game, "National championship game".into(), Level::College);
        add(y.declare_deadline, "Deadline to declare for the NFL draft".into(), Level::College);
        if let Some(d) = y.early_signing {
            add(d, "Early signing period opens".into(), Level::College);
        }
        add(y.signing_day, "National signing day".into(), Level::College);
        add(y.hs_school_start, "High school year starts".into(), Level::HighSchool);
        add(y.official_visits_from, "Official visits open for juniors".into(), Level::HighSchool);
        add(y.all_american_bowl, "All-American Bowl".into(), Level::HighSchool);
        add(y.signing_day, "National signing day".into(), Level::HighSchool);
    }
    items
}

pub fn calendar(w: &World) -> Value {
    type Line<'a> = (Date, String, &'a str, bool, Vec<Ref>, Option<usize>, Option<usize>);
    let mut items: Vec<Line> = fixed_dates(w, &[w.year, w.year + 1])
        .into_iter()
        .map(|(d, t)| (d, t, "date", false, Vec::new(), None, None))
        .collect();
    // Your games.
    if let Some(t) = mine(w) {
        for g in schedule_rows(w, t) {
            items.push((g.0, g.1, "game", true, g.2, None, None));
        }
    }
    // Moments already set for days ahead, and your own meetings.
    let my_slot = my_slot_test(w);
    for (d, evs) in w.calendar.events.range(w.today..) {
        for e in evs.iter().filter(|e| e.loud >= Loudness::Big || e.loud >= Loudness::Medium && my_slot(e)) {
            items.push((
                *d,
                e.text.to_string(),
                e.loud.name(),
                my_slot(e) || w.seat.is_some() && your_date(w, e),
                e.refs.clone(),
                e.program,
                e.nfl_team,
            ));
        }
    }
    items.retain(|x| x.0 >= w.today);
    // One line a moment: a date two levels share (signing day) shows once,
    // your own game's line first on its day.
    items.sort_by(|a, b| (a.0, !a.3, &a.1).cmp(&(b.0, !b.3, &b.1)));
    let mut seen = std::collections::HashSet::new();
    items.retain(|x| seen.insert((x.0, x.1.clone())));
    items.truncate(160);
    let link = Linker::new(w, items.iter().flat_map(|x| x.4.iter()));
    let items: Vec<Value> = items
        .into_iter()
        .map(|(d, text, loud, mine, refs, prog, club)| {
            let parts = link.parts(w, &text, &refs, prog, club);
            json!({ "date": date_text(d), "in": w.today.days_to(d), "text": text, "parts": parts, "loud": loud, "mine": mine })
        })
        .collect();
    json!({ "items": items })
}

/// Your team's games ahead as (date, text).
pub(crate) fn schedule_rows(w: &World, t: TeamRef) -> Vec<(Date, String, Vec<Ref>)> {
    match t {
        TeamRef::College(p) => w
            .college_fixtures(Some(p))
            .into_iter()
            .filter(|f| f.score.is_none() && !f.cancelled)
            .map(|f| {
                let opp = if f.home == p { f.away } else { f.home };
                let name = team_name(w, TeamRef::College(opp));
                let text = f.line(p, &name);
                let mut refs = Vec::new();
                afm_engine::calendar::events::add_ref(&mut refs, &text, Link::Program(opp as u32), &name);
                (f.date, text, refs)
            })
            .chain(w.playoff_road(p).map(|r| (r.date, r.line(w), Vec::new())))
            .collect(),
        TeamRef::Nfl(c) => w
            .nfl_fixtures(Some(c))
            .into_iter()
            .filter(|f| !f.played)
            .filter_map(|f| {
                let home = f.home == c;
                let opp = if home { f.away } else { f.home };
                let name = w.nfl_team_name(opp);
                let text = format!("{} {name}", f.versus(c));
                let mut refs = Vec::new();
                afm_engine::calendar::events::add_ref(&mut refs, &text, Link::Club(opp as u32), &name);
                Some((f.when?, text, refs))
            })
            .collect(),
        TeamRef::HighSchool(h) => w
            .hs_fixtures(h)
            .into_iter()
            .filter(|f| f.date >= w.today)
            .map(|f| {
                let home = f.home == h;
                let opp = if home { f.away } else { f.home };
                let name = w.school_name(opp);
                let text = format!("{} {name}", if home { "vs" } else { "at" });
                let mut refs = Vec::new();
                afm_engine::calendar::events::add_ref(&mut refs, &text, Link::School(opp as u32), name);
                (f.date, text, refs)
            })
            .collect(),
        // Another league's clubs have no news links of their own: plain words.
        TeamRef::Other(i) => afm_engine::world::pro::other::season_games(w, i)
            .into_iter()
            .filter(|g| g.3.is_none() && g.0 >= w.today)
            .map(|(d, opp, home, _, _)| {
                let name = afm_engine::world::pro::other::name(opp, w.year);
                let vs =
                    if home || w.neutral_game(afm_engine::calendar::Level::Other, [i, opp], d) { "vs" } else { "at" };
                (d, format!("{vs} the {name}"), Vec::new())
            })
            .collect(),
    }
}

/// How far an NFL season went, by `NflTeamSeason::round`.
pub(crate) const NFL_ROUNDS: [&str; 6] = [
    "",
    "Lost in the wild card round",
    "Lost in the divisional round",
    "Lost the conference title game",
    "Lost the Super Bowl",
    "Won the Super Bowl",
];

pub fn team(w: &World, t: TeamRef) -> Value {
    let mut v = team_brief(w, t);
    v["record"] = json!(record_text(w, t));
    v["record_note"] = json!(record_note(w, t));
    v["mine"] = json!(is_mine(w, t));
    v["next_game"] = next_game(w, t).unwrap_or(Value::Null);
    match t {
        TeamRef::College(i) => {
            let p = &w.programs[i];
            v["level"] = json!(format!("{} · {}", p.division.name(), w.conference_name(&p.conference)));
            v["place"] = json!(format!("{}, {}", p.city, w.states[p.state].code));
            v["stadium"] = json!(p.stadium);
            v["titles"] = json!(p.titles);
            v["conference_titles"] = json!(p.conference_titles);
            v["prestige"] = json!(prestige_words(p.prestige_rel));
            v["seasons"] = json!(
                p.seasons
                    .iter()
                    .rev()
                    .take(30)
                    .map(|s| json!({
                        "year": s.year,
                        "record": format!("{}-{}", s.wins, s.losses),
                        "conf": s.conference_title,
                        "nat": s.national_title,
                        // The title's own level: "National", "FCS" (bug 293).
                        "nat_word": s.national_title
                            .then(|| upper_first(college_title(season_division(p, s)).one.trim_end_matches(" title"))),
                        "coach": s.coach.and_then(|c| w.coaches.get(c)).map(|c| c.name.clone()),
                        // The engine's totals, else every game's score
                        // (seasons played on the stand-in keep no totals).
                        "pf": if s.totals.games > 0 { s.totals.points_for as i64 } else { s.points[0] as i64 },
                        "pa": if s.totals.games > 0 { s.totals.points_against as i64 } else { s.points[1] as i64 },
                        "g": if s.totals.games > 0 { s.totals.games } else if s.points != [0, 0] { s.wins + s.losses } else { 0 },
                        "w": s.wins, "l": s.losses,
                    }))
                    .collect::<Vec<_>>()
            );
        }
        TeamRef::Nfl(i) => {
            v["level"] = json!("NFL");
            if i < w.clubs.len() {
                v["roster_count"] = json!(roster_people(w, t).len());
            }
            let titles: Vec<i32> = w.nfl_champions.iter().filter(|(_, t)| *t == i).map(|(y, _)| *y).collect();
            if !titles.is_empty() {
                let years: Vec<String> = titles.iter().map(i32::to_string).collect();
                v["prestige"] = json!(format!(
                    "{} Super Bowl{}: {}",
                    titles.len(),
                    if titles.len() == 1 { "" } else { "s" },
                    years.join(", ")
                ));
            }
            v["titles"] = json!(titles);
            v["seasons"] = json!(
                w.nfl_seasons
                    .iter()
                    .rev()
                    .filter(|s| s.team == i)
                    .take(30)
                    .map(|s| {
                        let record = if s.ties > 0 {
                            format!("{}-{}-{}", s.wins, s.losses, s.ties)
                        } else {
                            format!("{}-{}", s.wins, s.losses)
                        };
                        let note = NFL_ROUNDS[s.round.min(5) as usize];
                        let coach = s.coach.and_then(|c| w.coaches.get(c)).map(|c| c.name.clone());
                        json!({ "year": s.year, "record": record, "coach": coach, "note": note, "nat": s.round == 5, "w": s.wins, "l": s.losses, "round": s.round })
                    })
                    .collect::<Vec<_>>()
            );
        }
        TeamRef::HighSchool(i) => {
            let s = &w.high_schools[i];
            v["level"] = json!(format!("High school · {} {}", w.states[s.state].code, hs_class(w, i)));
            v["place"] = json!(format!("{}, {}", s.town, w.states[s.state].code));
            v["enrollment"] = json!(s.enrollment);
            v["titles"] = json!(s.state_titles);
            v["private"] = json!(s.private);
            v["seasons"] = json!(
                s.seasons
                    .iter()
                    .rev()
                    .take(30)
                    .map(|h| json!({
                        "year": h.year, "record": format!("{}-{}", h.wins, h.losses), "nat": h.state_title,
                        "coach": h.coach.and_then(|c| w.coaches.get(c)).map(|c| c.name.clone()),
                        "pf": h.points[0], "pa": h.points[1], "g": if h.points == [0, 0] { 0 } else { h.wins + h.losses },
                        "w": h.wins, "l": h.losses, "playoff_wins": h.playoff_wins, "semi": h.semifinal,
                    }))
                    .collect::<Vec<_>>()
            );
        }
        TeamRef::Other(i) => {
            use afm_engine::world::pro::other as o;
            let k = o::league_of(i);
            v["level"] = json!(format!("{} · {}", o::league_name(k, w.year), other_line(w, i)));
            v["place"] = json!(o::city(i, w.year));
            v["roster_count"] = json!(roster_people(w, t).len());
            let t = w.others.team(i).cloned().unwrap_or_default();
            v["titles"] = json!(t.titles);
            v["seasons"] = json!(
                o::team_seasons(w, i)
                    .into_iter()
                    .rev()
                    .take(30)
                    .map(|(y, wn, l, note)| json!({ "year": y, "record": format!("{wn}-{l}"), "note": note, "nat": note.starts_with("won") }))
                    .collect::<Vec<_>>()
            );
        }
    }
    v
}

/// What a college title is called: a title keeps the name of the level it
/// was won at, so a program that moved up keeps its FCS titles as FCS
/// titles (James Madison: 2004 and 2016), never national ones (bug 293).
pub(crate) struct TitleWords {
    /// "a" or "an", for "a national title", "an FCS title".
    pub a: &'static str,
    pub one: &'static str,
    pub many: &'static str,
    pub champs: &'static str,
}

pub(crate) fn college_title(d: afm_engine::world::data::Division) -> TitleWords {
    use afm_engine::world::data::Division as D;
    let (a, one, many, champs) = match d {
        D::FBS => ("a", "national title", "national titles", "national champions"),
        D::FCS => ("an", "FCS title", "FCS titles", "FCS champions"),
        D::D2 => ("a", "Division II title", "Division II titles", "Division II champions"),
        D::NAIA => ("an", "NAIA title", "NAIA titles", "NAIA champions"),
        D::D3 => ("a", "Division III title", "Division III titles", "Division III champions"),
        D::JUCO => ("a", "junior college title", "junior college titles", "junior college champions"),
    };
    TitleWords { a, one, many, champs }
}

/// The level a program played a season at: the season's own, or today's
/// for a season from an older file.
pub(crate) fn season_division(
    p: &afm_engine::world::program::Program,
    s: &afm_engine::world::program::ProgramSeason,
) -> afm_engine::world::data::Division {
    s.division.unwrap_or(p.division)
}

pub(crate) fn prestige_words(rel: f64) -> &'static str {
    match rel {
        r if r > 0.85 => "A blue blood",
        r if r > 0.65 => "A national power",
        r if r > 0.45 => "A solid program",
        r if r > 0.25 => "Rebuilding",
        _ => "A tough job",
    }
}

pub fn roster(w: &World, t: TeamRef) -> Value {
    let own = is_mine(w, t);
    let reader = reader_key(w);
    let mut rows: Vec<(usize, Value)> = roster_people(w, t)
        .into_iter()
        .map(|k| {
            let mut v = row(w, k, t, own, reader);
            // Every attribute's read, for the quick filter: what your staff
            // has of another team's players (their bodies wide, their skills
            // only once scouted), as on their pages.
            v["attrs"] = crate::quick_filter::attrs_json(&reads::attributes(w, k));
            (w.people[k].player.position.index(), v)
        })
        .collect();
    rows.sort_by_key(|x| x.0);
    json!({ "team": team_brief(w, t), "mine": own, "rows": rows.into_iter().map(|r| r.1).collect::<Vec<_>>(), "qf": crate::quick_filter::catalog(None) })
}

pub fn schedule(w: &World, t: TeamRef) -> Value {
    let games: Vec<Value> = match t {
        TeamRef::College(i) => {
            let mut g = w.college_fixtures(Some(i));
            g.sort_by_key(|g| g.date);
            g.into_iter()
                .map(|g| {
                    let home = g.home == i;
                    let opp = if home { g.away } else { g.home };
                    let called_off = g.cancelled.then(|| "Called off".to_string());
                    let result = g.score.map(|s| {
                        let (me, them) = if home { (s[0], s[1]) } else { (s[1], s[0]) };
                        format!(
                            "{} {}-{}",
                            if me > them {
                                "W"
                            } else if me < them {
                                "L"
                            } else {
                                "T"
                            },
                            me,
                            them
                        )
                    });
                    json!({
                        "date": date_text(g.date),
                        "kick": w.clock_of(afm_engine::calendar::Moment::at(g.date, g.kickoff.0, g.kickoff.1)),
                        "opp": team_brief(w, TeamRef::College(opp)),
                        "at": if g.neutral { "vs (n)" } else if home { "vs" } else { "at" },
                        "name": g.name,
                        "conf": g.conference,
                        "why": g.why,
                        "result": result.or(called_off),
                        "line": line_json(g.line, home, g.score, g.attendance),
                    })
                })
                .collect()
        }
        TeamRef::Nfl(i) => w
            .nfl_fixtures(Some(i))
            .into_iter()
            .map(|g| {
                let home = g.home == i;
                let opp = if home { g.away } else { g.home };
                // The game's score, or your kept game page's for a game
                // from before scores were kept per game.
                let score = g.score.or_else(|| {
                    let d = g.when?;
                    w.seat_games()
                        .iter()
                        .find(|k| k.level == CalLevel::Nfl && k.date == d && k.teams == [g.home, g.away])
                        .map(|k| k.stats.score.map(|x| x.max(0) as u32))
                });
                let result = match score {
                    Some([a, b]) => {
                        let (me, them) = if home { (a, b) } else { (b, a) };
                        Some(format!(
                            "{} {me}-{them}",
                            if me > them {
                                "W"
                            } else if me < them {
                                "L"
                            } else {
                                "T"
                            }
                        ))
                    }
                    None if g.played => Some("Played".to_string()),
                    None => None,
                };
                json!({
                    "week": g.week,
                    "date": g.when.map(date_text),
                    "kick": g.minute.zip(g.when).map(|(m, d)| w.clock_of(afm_engine::calendar::Moment { date: d, minute: m })),
                    "opp": team_brief(w, TeamRef::Nfl(opp)),
                    "at": g.versus(i),
                    "result": result,
                    "line": line_json(g.line, home, score, g.attendance),
                })
            })
            .collect(),
        TeamRef::HighSchool(i) => {
            // Played games from the kept game pages (your school's are all
            // kept), then the regular season still to come.
            let season_start = w.hs_fixtures(i).first().map(|f| f.date);
            let mut rows: Vec<(Date, Value)> = w
                .seat_games()
                .iter()
                .filter(|k| k.teams.contains(&i) && season_start.is_none_or(|d| k.date >= d.add(-21)))
                .map(|k| {
                    let home = k.teams[0] == i;
                    let opp = if home { k.teams[1] } else { k.teams[0] };
                    let [a, b] = k.stats.score;
                    let (me, them) = if home { (a, b) } else { (b, a) };
                    let res = format!("{} {me}-{them}", if me > them { "W" } else if me < them { "L" } else { "T" });
                    let at = if home || w.game_neutral(k) { "vs" } else { "at" };
                    (k.date, json!({ "date": date_text(k.date), "kick": afm_engine::calendar::clock(19 * 60), "opp": team_brief(w, TeamRef::HighSchool(opp)), "at": at, "result": res }))
                })
                .collect();
            for g in w.hs_fixtures(i).into_iter().filter(|g| g.date >= w.today) {
                if rows.iter().any(|r| r.0 == g.date) {
                    continue;
                }
                let home = g.home == i;
                let opp = if home { g.away } else { g.home };
                rows.push((g.date, json!({ "date": date_text(g.date), "kick": afm_engine::calendar::clock(19 * 60), "opp": team_brief(w, TeamRef::HighSchool(opp)), "at": if home { "vs" } else { "at" }, "result": null })));
            }
            rows.sort_by_key(|r| r.0);
            rows.into_iter().map(|r| r.1).collect()
        }
        TeamRef::Other(i) => {
            let title = afm_engine::world::pro::other::format(afm_engine::world::pro::other::league_of(i), w.year)
                .map_or("title game", |f| f.title);
            afm_engine::world::pro::other::season_games(w, i)
                .into_iter()
                .enumerate()
                .map(|(n, (d, opp, home, score, round))| {
                    let result = score.map(|[me, them]| {
                        format!(
                            "{} {me}-{them}",
                            if me > them {
                                "W"
                            } else if me < them {
                                "L"
                            } else {
                                "T"
                            }
                        )
                    });
                    let neutral = w.neutral_game(afm_engine::calendar::Level::Other, [i, opp], d);
                    json!({
                        "week": if round == 0 { json!(n + 1) } else { Value::Null },
                        "date": date_text(d),
                        "opp": team_brief(w, TeamRef::Other(opp)),
                        "at": if home || neutral { "vs" } else { "at" },
                        "name": (round > 0).then(|| format!("Playoffs, round {round} (the {title} last)")),
                        "result": result,
                    })
                })
                .collect()
        }
    };
    let kept: Vec<Value> = w
        .seat_games()
        .iter()
        .enumerate()
        .rev()
        .map(|(k, g)| json!({ "index": k, "date": date_text(g.date), "home": g.names[0], "away": g.names[1], "score": g.stats.score, "line": w.game_line(g) }))
        .collect();
    json!({ "team": team_brief(w, t), "games": games, "box_scores": if is_mine(w, t) { kept } else { Vec::new() } })
}

/// A game's betting line from one side (C8): the spread as that team
/// sees it ("-3.5" favored, "+3.5" the underdog, "Pick"), the total, how
/// the game went against it, and the crowd once played.
pub(crate) fn line_json(line: Option<[f32; 2]>, home: bool, score: Option<[u32; 2]>, crowd: u32) -> Value {
    let Some([spread, total]) = line else {
        return if crowd > 0 { json!({ "crowd": crowd }) } else { Value::Null };
    };
    let mine = if home { spread } else { -spread };
    let text = if mine == 0.0 { "Pick".to_string() } else { format!("{mine:+.1}") };
    let against = score.map(|[h, a]| {
        let margin = if home { h as f32 - a as f32 } else { a as f32 - h as f32 };
        let cover = margin + mine;
        let ou = (h + a) as f32;
        let side = if ou > total {
            "over"
        } else if ou < total {
            "under"
        } else {
            "push on the total"
        };
        let ats = if cover > 0.0 {
            "Covered"
        } else if cover < 0.0 {
            "Didn't cover"
        } else {
            "Push"
        };
        format!("{ats}, {side}")
    });
    json!({ "spread": text, "total": total, "against": against, "crowd": if crowd > 0 { Some(crowd) } else { None } })
}

pub fn standings(w: &World, args: &Value) -> Value {
    // The page names conferences as this world shows them (fictional in a
    // fictional league); the programs keep the real names.
    let shown = args.get("conference").and_then(Value::as_str);
    let real = shown.and_then(|s| {
        w.programs.iter().map(|p| &p.conference).find(|c| w.conference_name(c) == s || c.as_str() == s).cloned()
    });
    let conf = real.or_else(|| match mine(w) {
        Some(TeamRef::College(p)) => Some(w.programs[p].conference.clone()),
        _ => None,
    });
    if matches!(mine(w), Some(TeamRef::Nfl(_))) || args.get("kind").and_then(Value::as_str) == Some("nfl") {
        let Some((cf, dv)) = w.nfl_alignment() else { return json!({ "groups": [] }) };
        let names =
            ["AFC East", "AFC North", "AFC South", "AFC West", "NFC East", "NFC North", "NFC South", "NFC West"];
        let groups: Vec<Value> = (0..8)
            .map(|d| {
                let mut teams: Vec<(usize, (u32, u32, u32))> =
                    (0..cf.len()).filter(|&t| cf[t] * 4 + dv[t] % 4 == d || dv[t] == d).map(|t| (t, w.nfl_record(t))).collect();
                teams.dedup_by_key(|x| x.0);
                // The NFL's tiebreakers, as the league orders them (B30).
                let order = w.nfl_order(&teams.iter().map(|x| x.0).collect::<Vec<_>>());
                teams.sort_by_key(|x| order.iter().position(|&t| t == x.0));
                json!({ "name": names[d], "teams": teams.iter().map(|(t, r)| json!({ "team": team_brief(w, TeamRef::Nfl(*t)), "w": r.0, "l": r.1, "t": r.2 })).collect::<Vec<_>>() })
            })
            .collect();
        return json!({ "groups": groups });
    }
    if let Some(TeamRef::HighSchool(h)) = mine(w) {
        let Some((name, rows)) = w.hs_standings(h) else { return json!({ "groups": [] }) };
        let teams: Vec<Value> = rows
            .iter()
            .map(|&(s, wn, l)| json!({ "team": team_brief(w, TeamRef::HighSchool(s)), "w": wn, "l": l, "t": 0 }))
            .collect();
        return json!({ "groups": [{ "name": name, "teams": teams }] });
    }
    let Some(conf) = conf else { return json!({ "groups": [] }) };
    let div = match mine(w) {
        Some(TeamRef::College(p)) => Some(w.programs[p].division),
        _ => None,
    };
    let ids: Vec<usize> = w
        .programs
        .iter()
        .filter(|p| p.conference == conf && div.is_none_or(|d| p.division == d))
        .map(|p| p.id)
        .collect();
    let tables = w.college_standings(&ids, false);
    let mut confs: Vec<String> = w
        .programs
        .iter()
        .filter(|p| div.is_none_or(|d| p.division == d))
        .map(|p| w.conference_name(&p.conference))
        .collect();
    confs.sort();
    confs.dedup();
    json!({
        "conferences": confs,
        "conference": w.conference_name(&conf),
        "groups": tables.iter().map(|s| json!({
            "name": s.name,
            "note": title_race(s, tables.len()),
            "teams": s.teams.iter().map(|&p| {
                let r = w.college_record(p);
                json!({
                    "team": team_brief(w, TeamRef::College(p)),
                    "cw": r.conf_wins, "cl": r.conf_losses, "w": r.wins, "l": r.losses, "champ": r.conf_title,
                })
            }).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
    })
}

/// How a college league's standings fill its title race, in a line.
pub(crate) fn title_race(s: &afm_engine::world::league_rules::Standing, tables: usize) -> &'static str {
    match (s.finalists, tables) {
        (0, _) => "no title game, the best record wins it",
        (_, 2..) => "first place plays for the title",
        _ => "the top two play for the title",
    }
}

/// A coach's standing in words as your seat reads him, by his place among
/// the men at his job (words by place, `staff::place`): the trade's field
/// at FBS and the NFL, a lower level's own field below them.
pub(crate) fn coach_standing_words(w: &World, c: usize) -> String {
    afm_engine::world::staff::place::words_for_you(w, c)
}

/// A coach's name (C10): what fans, boosters, recruits and small schools
/// know of him, apart from his standing in the trade.
pub(crate) fn name_words(r: f64) -> &'static str {
    match r {
        x if x >= 16.0 => "A household name",
        x if x >= 12.0 => "Well known",
        x if x >= 8.0 => "Known in football circles",
        x if x >= 4.0 => "Little known outside the game",
        _ => "Unknown to the public",
    }
}

/// What a coach did as a player (C1), in words.
pub(crate) fn played_words(w: &World, c: usize) -> Option<String> {
    w.coaches[c].played.map(|p| format!("Played: {}", p.words(w)))
}

/// What a coach came up as: his first group, or for you, your road in.
pub(crate) fn came_up(w: &World, c: usize) -> String {
    match &w.career {
        Some(k) if k.coach == c && !k.you.road.is_empty() => k.you.road.clone(),
        _ => w.coaches[c].came_up.coach_title().to_string(),
    }
}

/// A coach's record in the job he holds: a head coach's games there (from
/// the first season of kept records), and for an assistant the ones he led
/// for a head coach suspended or gone.
pub(crate) fn job_record(w: &World, c: usize) -> String {
    let Some(j) = w.coaches[c].job else { return "-".into() };
    let (wn, l) = w.stint_record(c);
    if j.role != Role::HeadCoach {
        return acting_record(wn, l);
    }
    let kept_from = w.options.start_year - w.options.history_years as i32;
    if j.first_season() < kept_from { format!("{wn}-{l} (since {kept_from})") } else { format!("{wn}-{l}") }
}

/// An assistant's record: only games he led as acting head coach.
fn acting_record(wins: u32, losses: u32) -> String {
    if wins + losses > 0 { format!("{wins}-{losses} (acting)") } else { "-".into() }
}

/// Which plays a head coach or coordinator calls, in words: "Offense",
/// "Defense", "Both sides", or that the head coach calls a coordinator's.
pub(crate) fn calls_line(w: &World, c: usize) -> Option<&'static str> {
    let role = w.coaches[c].job?.role;
    Some(match afm_engine::world::staff::calls::calling(w, c)? {
        [true, true] => "Both sides",
        [true, false] => "Offense",
        [false, true] => "Defense",
        _ if role == Role::HeadCoach => "Neither",
        _ => "No, the head coach does",
    })
}

pub(crate) fn coach_row(w: &World, places: &mut Places, c: usize, role: &str) -> Value {
    let co = &w.coaches[c];
    json!({
        "id": c,
        "name": co.name,
        "role": role,
        "age": co.age_on(w.today),
        "reputation": places.words(c),
        "renown": name_words(co.name_value()),
        "played": played_words(w, c),
        "came_up": came_up(w, c),
        "calls": calls_line(w, c),
        "record": job_record(w, c),
        "since": co.job.map(|j| j.first_season()),
        "ex_pro": co.ex_pro,
        "you": w.career.as_ref().is_some_and(|k| k.coach == c),
    })
}

pub fn staff(w: &World, t: TeamRef) -> Value {
    let mut rows = Vec::new();
    let places = &mut Places::yours(w);
    match t {
        TeamRef::College(i) => {
            let p = &w.programs[i];
            for (c, role) in
                [(p.head_coach, "Head coach"), (p.oc, "Offensive coordinator"), (p.dc, "Defensive coordinator")]
            {
                if let Some(c) = c {
                    rows.push(coach_row(w, places, c, role));
                }
            }
            for g in Group::ALL {
                if let Some(c) = p.position_coaches[g as usize] {
                    rows.push(coach_row(w, places, c, g.coach_title()));
                }
            }
            juniors(w, places, Employer::College(i), &mut rows);
        }
        TeamRef::Nfl(i) => {
            let tm = &w.nfl[i];
            for (c, role) in
                [(tm.head_coach, "Head coach"), (tm.oc, "Offensive coordinator"), (tm.dc, "Defensive coordinator")]
            {
                if let Some(c) = c {
                    rows.push(coach_row(w, places, c, role));
                }
            }
            juniors(w, places, Employer::Nfl(i), &mut rows);
        }
        TeamRef::HighSchool(i) => {
            use afm_engine::world::infractions::{Party, association};
            let suspended = |w: &World, p: Party, role: String| match association::out_words(w, p) {
                Some(x) => format!("{role} · {x}"),
                None => role,
            };
            let s = &w.high_schools[i];
            // An AI school's coordinators are coaches of the world (C37).
            for (c, role) in [(s.coach, "Head coach"), (s.oc, "Offensive coordinator"), (s.dc, "Defensive coordinator")]
            {
                if let Some(c) = c {
                    rows.push(coach_row(w, places, c, &suspended(w, Party::Coach(c), role.into())));
                }
            }
            // Your own assistants: teachers who coach for a stipend.
            if is_mine(w, t)
                && let Some(k) = w.career.as_ref()
            {
                // Your coordinators are the school's coaches, listed above; a
                // coach you hired into a room has a page of his own too.
                for a in k.hs_staff.iter().filter(|a| a.coach.is_none() || a.coordinator.is_none()) {
                    let g = Group::ALL[a.group as usize];
                    if let Some(c) = a.coach {
                        rows.push(coach_row(w, places, c, &suspended(w, Party::Coach(c), g.coach_title().into())));
                        continue;
                    }
                    let role = match a.coordinator {
                        Some(true) => "Offensive coordinator".to_string(),
                        Some(false) => "Defensive coordinator".to_string(),
                        None => g.coach_title().to_string(),
                    };
                    rows.push(json!({
                        "id": null, "name": a.name, "role": suspended(w, Party::Assistant(a.key()), role), "age": a.age_on(w.today),
                        "reputation": "Local",
                        "came_up": a.subject.as_ref().map_or("Walk-on coach (doesn't teach)".to_string(), |s| format!("Teaches {s}")),
                        "record": if a.led == (0, 0) { String::new() } else { format!("{}-{}", a.led.0, a.led.1) },
                        "since": a.since, "pay": a.stipend, "you": false,
                    }));
                }
            }
        }
        TeamRef::Other(i) => {
            if let Some(tm) = w.others.team(i) {
                for (c, role) in
                    [(tm.head_coach, "Head coach"), (tm.oc, "Offensive coordinator"), (tm.dc, "Defensive coordinator")]
                {
                    if let Some(c) = c {
                        rows.push(coach_row(w, places, c, role));
                    }
                }
            }
        }
    }
    json!({ "team": team_brief(w, t), "rows": rows })
}

/// A team's graduate assistants, analysts and quality-control coaches
/// (lane 18, C36): real coaches you can read and hire.
fn juniors(w: &World, places: &mut Places, e: Employer, rows: &mut Vec<Value>) {
    for c in afm_engine::world::staff::juniors_of(w, e) {
        if let Some(j) = w.coaches[c].junior_now() {
            let post = j.post.name();
            let title = format!("{} ({})", upper_first(post), j.group.name());
            rows.push(coach_row(w, places, c, &title));
        }
    }
}

pub fn coach(w: &World, c: usize) -> Result<Value, String> {
    let co = w.coaches.get(c).ok_or("No such coach.")?;
    let job = co.job.map(|j| {
        let team = employer_brief(w, j.employer);
        let name = employer_name(w, j.employer);
        let record = (j.role == Role::HeadCoach).then(|| job_record(w, c));
        let role = afm_engine::world::front_office::market::title_of(w, c)
            .map_or_else(String::new, |t| afm_engine::text::lower(&t));
        json!({ "team": team["ref"], "name": name, "role": role, "since": j.first_season(), "record": record })
    });
    // A graduate assistant, analyst or quality-control coach (C36).
    let job = job.or_else(|| {
        co.junior_now().map(|j| {
            let team = employer_brief(w, j.employer);
            let role = format!("{} ({})", j.post.name(), j.group.name());
            json!({ "team": team["ref"], "name": employer_name(w, j.employer), "role": role, "since": j.since, "record": null })
        })
    });
    // Records are kept from the first season of recorded history: a job
    // that began before it counts its games from then.
    let kept_from = w.options.start_year - w.options.history_years as i32;
    let history: Vec<Value> = co
        .history
        .iter()
        .rev()
        .map(|s| {
            let name = employer_name(w, s.employer);
            // A head coach's job has a record, its seasons from the first
            // kept one; an assistant's only the games he led as acting head
            // coach.
            let record = if s.role != Role::HeadCoach {
                acting_record(s.wins, s.losses)
            } else if s.to < kept_from {
                "-".to_string()
            } else if s.from < kept_from {
                format!("{}-{} (since {kept_from})", s.wins, s.losses)
            } else {
                format!("{}-{}", s.wins, s.losses)
            };
            let ended = afm_engine::world::pronoun::coach(w, c).say(s.ended);
            json!({ "where": name, "role": s.role.name(), "from": s.from, "to": s.to, "record": record, "ended": ended })
        })
        .collect();
    let mentor = co.mentor.and_then(|m| w.coaches.get(m)).map(|m| json!({ "id": m.id, "name": m.name }));
    // His standing by his place among the men at his job, and whose view.
    let place = afm_engine::world::staff::place::yours(w, c);
    Ok(json!({
        "id": c, "name": co.name, "age": co.age_on(w.today), "reputation": place.words(w),
        "standing_among": place.among(w),
        "renown": name_words(co.name_value()), "played": played_words(w, c),
        "came_up": came_up(w, c), "calls": calls_line(w, c), "ex_pro": co.ex_pro, "job": job, "history": history,
        // What he does without a job ("Retired", "On national television").
        "now": afm_engine::world::staff::roads::words(w, c),
        "mentor": mentor, "titles": co.career_titles,
        "you": w.career.as_ref().is_some_and(|k| k.coach == c),
        "she": afm_engine::world::pronoun::coach(w, c).she,
        "ats": ats_text(w, c),
    }))
}

/// A head coach's record against the spread (C8), from the games the
/// books hung a line on: "34-28-2 against the spread".
pub(crate) fn ats_text(w: &World, c: usize) -> Option<String> {
    let [cov, miss, push] = afm_engine::world::finance::lines::ats(w, c);
    (cov + miss + push > 0).then(|| {
        let pct = 100.0 * cov as f64 / (cov + miss).max(1) as f64;
        format!("{cov}-{miss}-{push} against the spread ({pct:.0}% covers)")
    })
}

/// The board spots a position's first rows name, in order: your order
/// names them and the engine keeps them (`spots::board_jobs`; the line
/// since playtest bug 12).
pub(crate) fn slot_names(pos: Position) -> &'static [&'static str] {
    match pos {
        Position::OT => &["LT", "RT"],
        Position::IOL => &["LG", "C", "RG"],
        Position::LB => &["SAM", "MIKE", "WILL"],
        Position::CB => &["CB", "CB", "NICKEL"],
        Position::S => &["FS", "SS"],
        _ => &[],
    }
}

/// Your depth chart: the order the engine will play, position by position,
/// built the way the engine builds it on game day (a two-way high schooler
/// or a corner at receiver shows at the spot he would play), your own order
/// first where you set one. The rest of the position's players follow.
/// Where the first rows name spots (`slot_names`), they stand in the spots'
/// order with the man the engine plays at each, and say the spot.
pub fn depth(w: &World) -> Value {
    let Some(t) = mine(w) else { return json!({ "positions": [] }) };
    let people = roster_people(w, t);
    let reader = reader_key(w);
    let game = w.seat_game_depth();
    let seating = w.seat_game_team().map(|(team, level)| afm_engine::game::flow::seating(&team, level));
    let by_id = |id: u32| people.iter().copied().find(|&k| w.people[k].player.id == id);
    let positions: Vec<Value> = Position::ALL
        .iter()
        .map(|&pos| {
            let mut own: Vec<usize> = people.iter().copied().filter(|&k| w.people[k].player.position == pos).collect();
            // Without a game team (too few players to dress), the staff's read.
            let read = |k: usize| reads::centre(w, k).unwrap_or(0.0);
            own.sort_by(|&a, &b| read(b).same_cmp(&read(a)));
            let names = slot_names(pos);
            let ids: Vec<u32> = game
                .as_ref()
                .and_then(|g| g.iter().find(|(p, _)| *p == pos))
                .map_or(Vec::new(), |(_, ids)| ids.clone());
            // Your own order is the chart as you set it, a man who is out
            // (hurt, suspended, ineligible) where you put him: the game
            // plays the next man who can go until he's back, so the order
            // the engine dresses leaves him out (Cain, 2026-11-15: a starter
            // out in the spring went to the bottom and could not be moved
            // up). It already stands in the spots' order.
            let mine = w.seat_depth.iter().find(|(p, _)| *p == pos).map(|(_, v)| v.as_slice());
            let yours = mine.is_some();
            let ids = match mine {
                Some(v) => {
                    let mut o: Vec<u32> = Vec::new();
                    for &id in v.iter().filter(|&&id| by_id(id).is_some()) {
                        if !o.contains(&id) {
                            o.push(id);
                        }
                    }
                    for id in ids {
                        if !o.contains(&id) {
                            o.push(id);
                        }
                    }
                    o
                }
                None => crate::lane_training::seated_first(seating.as_ref(), names, ids),
            };
            // The spot each first row plays: the spots your order names, else
            // as far as the engine seats them (of the two outside corners
            // either may line up on the left).
            let slots: Vec<&str> = names
                .iter()
                .enumerate()
                .map_while(|(k, name)| {
                    let n = names.iter().filter(|x| *x == name).count();
                    let here = ids.get(k).copied();
                    let seated =
                        (0..n).any(|j| seating.as_ref().and_then(|s| s.at(name, j)).is_some_and(|id| Some(id) == here));
                    (here.is_some() && (yours || seated)).then_some(*name)
                })
                .collect();
            let mut list: Vec<usize> = ids.iter().filter_map(|&id| by_id(id)).collect();
            let slots = if list.len() == ids.len() { slots } else { Vec::new() };
            // The men in the order who dress today.
            let dressed = game
                .as_ref()
                .and_then(|g| g.iter().find(|(p, _)| *p == pos))
                .map_or(0, |(_, g)| list.iter().filter(|&&k| g.contains(&w.people[k].player.id)).count());
            for k in own {
                if !list.contains(&k) {
                    list.push(k);
                }
            }
            json!({
                "pos": pos.name(),
                "controls": w.controls(pos),
                "starters": afm_engine::world::folk::parts::catalogue::your_places(w, pos).starters,
                "set_by_you": yours,
                "listed": dressed,
                "slots": slots,
                "players": list.iter().map(|&k| {
                    let mut v = row(w, k, t, true, reader);
                    v["here"] = json!(w.people[k].player.position == pos);
                    v
                }).collect::<Vec<_>>(),
            })
        })
        .collect();
    json!({ "team": team_brief(w, t), "positions": positions })
}

pub fn set_depth(w: &mut World, args: &Value) -> Result<Value, String> {
    let pos = args.get("pos").and_then(Value::as_str).ok_or("Missing pos.")?;
    let pos = Position::ALL.into_iter().find(|p| p.name() == pos).ok_or("No such position.")?;
    let ids: Vec<u32> = args
        .get("ids")
        .and_then(Value::as_array)
        .map(|a| a.iter().filter_map(Value::as_u64).map(|v| v as u32).collect())
        .unwrap_or_default();
    // An assistant proposes: the head coach can overrule him.
    let note = w.propose_depth(pos, ids)?;
    let mut v = depth(w);
    v["note"] = json!(note);
    Ok(v)
}

pub fn player(w: &World, id: u32) -> Result<Value, String> {
    let k = person_index(w, id).ok_or("That player is no longer in football.")?;
    let p = &w.people[k];
    let team = team_of(w, p);
    let own = team.is_some_and(|t| is_mine(w, t));
    let reader = reader_key(w);
    let pos = p.player.position;
    // His body now: a boy still growing is smaller than the man he becomes.
    let body = body_now(&p.player);
    let eye = team.filter(|_| own).map_or(10.0, |t| eye_for(w, t, pos));
    let attrs = reads::attributes(w, k);
    let mine_attrs = reads::mine_attributes(w, k);
    // Minor bug 24: an outside high schooler shows his school's listing,
    // and his arms and hands only once your staff has measured him.
    let hs_out = !own && matches!(p.stage, Stage::HighSchool | Stage::PrepSchool);
    let measured = !hs_out || reads::hs_tested(w, id);
    let (lh, lw) =
        if measured { (body.height, body.weight) } else { afm_engine::world::scouting::file::listed(&p.player) };
    let groups: Vec<Value> = [
        (Category::Physical, "Physical"),
        (Category::Passing, "Passing"),
        (Category::Running, "Running"),
        (Category::Receiving, "Receiving"),
        (Category::LinePlay, "Line play"),
        (Category::Defense, "Defense"),
        (Category::KickingAndSnapping, "Kicking and snapping"),
        (Category::Mental, "Mental"),
    ]
    .iter()
    .map(|&(cat, name)| {
        json!({
            "name": name,
            "attrs": attrs.iter().zip(&mine_attrs).filter(|((a, _), _)| a.category() == cat).map(|((a, r), (_, m))| json!({ "key": a.key(), "label": a.label(), "read": r.json(), "yours": m.json() })).collect::<Vec<_>>(),
        })
    })
    .collect();
    let potential = reads::potential_words(w, k);
    // Each season's team: his high school, his college in the order of his
    // college seasons (the coaches' book has one row a season), his NFL club.
    let college = |l: Level| matches!(l, Level::FBS | Level::FCS | Level::SmallCollege);
    let college_rows = p.player.history.iter().filter(|h| college(h.level)).count();
    // The college row's place (not `k`: the reads below need his index).
    let mut row = 0;
    let mut history: Vec<Value> = p
        .player
        .history
        .iter()
        .enumerate()
        .map(|(n, h)| {
            let team = match h.level {
                Level::HS => w.high_schools.get(p.hs).map(|s| w.school_name(s.id).to_string()),
                // A pro season with no club: unsigned all year.
                Level::NFL => Some(h.team.get().map_or("Unsigned".to_string(), |t| w.nfl_team_name(t))),
                _ => {
                    row += 1;
                    (p.college_staff.len() == college_rows)
                        .then(|| p.college_staff.get(row - 1).map(|s| w.program_name(s.1).to_string()))
                        .flatten()
                }
            };
            json!({
                "age": h.age,
                "level": level_words(h.level),
                "pos": h.position.name(),
                "role": row_role(w, p, n),
                "missed": h.games_missed,
                "team": team,
                "events": h.events.iter().map(|e| e.name()).collect::<Vec<_>>(),
            })
        })
        .collect();
    history.reverse();
    let notes: Vec<Value> = w
        .notes_on(id)
        .iter()
        .enumerate()
        .rev()
        .map(|(i, n)| json!({ "k": i, "date": date_text(n.date), "text": n.text }))
        .collect();
    let pro = p.pro.as_ref().map(|c| {
        json!({
            "team": c.team.map(|t| w.nfl_team_name(t)),
            "accrued": c.accrued,
            "draft": c.draft.map(|(y, r, pk, t)| format!("{y} round {r}, pick {pk} by {}", w.nfl_team_name(t))),
            "contract": c.contract.as_ref().map(|k| json!({
                "years": k.real_years(), "total": k.total().round(), "apy": k.apy().round(),
                "guaranteed": k.guaranteed().round(), "through": k.last_year(),
                "cap_hit": k.cap_hit(w.year).round(),
            })),
            "earnings": c.earnings.round(),
        })
    });
    let offers: Vec<Value> = offers_of(p).iter().map(|&o| json!(w.program_name(o))).collect();
    let tendencies: Vec<Value> = if own {
        afm_engine::tendencies::Tend::ALL
            .iter()
            .map(|&t| {
                let v = p.player.tend.get(t);
                let r = reads::range(v * 99.0 / 20.0, 6.0, reader, id, 200 + t.index());
                json!({ "key": t.index(), "label": t.label(), "read": r.json() })
            })
            .collect()
    } else {
        Vec::new()
    };
    let mut v = json!({
        "id": id,
        "name": p.name,
        "pos": pos.name(),
        "positions": p.player.position_history.iter().map(|(a, ps)| json!([a, ps.name()])).collect::<Vec<_>>(),
        "age": p.age_on(w.today),
        "born": born_text(p.born),
        "class": class_text(w, p),
        // A player in another league links to his club there.
        "team": team.map(|t| team_brief(w, t)).or_else(|| {
            matches!(p.pro.as_ref().map(|c| c.status), Some(afm_engine::world::pro::Status::Other(_)))
                .then(|| w.others.team_of(k))
                .flatten()
                .map(|fr| other_brief(w, fr))
        }),
        "where": where_now(w, p),
        "followers": (p.followers > 0).then_some(p.followers),
        "brand": (p.brand >= 1000.0).then_some((p.brand as f64 / 1000.0).round() * 1000.0),
        "hs_nil": hs_nil_json(w, p),
        "on_camera": afm_engine::world::fame::aura_read(p, if own { 13.0 } else { 9.0 }, reader),
        "mine": own,
        "home": hometown(w, p),
        "high_school": w.high_schools.get(p.hs).filter(|_| !w.others.national(p.player.id)).map(|s| w.school_name(s.id).to_string()),
        "high_school_id": w.high_schools.get(p.hs).filter(|_| !w.others.national(p.player.id)).map(|_| p.hs),
        "national": w.others.nationals.get(&p.player.id).map(|&s| afm_engine::world::pro::other::U_SPORTS.get(s as usize).copied().unwrap_or("")),
        "ht": ft_in(lh),
        "wt": lw.round(),
        "arm": measured.then_some(body.arm),
        "hand": measured.then_some(body.hand),
        "stars": p.stars,
        "status": status_text(w, p),
        "mood": mood_words(p),
        "ovr": reads::overall(w, k).json(),
        "yours": reads::mine(w, k).json(),
        "yours_looks": reads::seen(w, k).mine_looks,
        "stake": stake_json(w, k),
        "pitch": pitch_json(w, k),
        "hunt": crate::lane_hunt::player_json(w, k),
        "potential": potential,
        "groups": groups,
        "tendencies": tendencies,
        "links": reads::links(&p.player, own, p.stage == Stage::Pro || p.cal.combine_invite, eye, reader),
        "history": history,
        "pro": pro,
        "offers": offers,
        "notes": notes,
        "stories": story_lines(p, 20),
        "left": left_lines(w, id),
    });
    // His class in red once he has no college eligibility left (`spent`).
    v["spent"] = json!(spent(w, p));
    // Your own star rating of him, in half stars (outside the json! above:
    // it is at the macro's recursion limit).
    v["my_stars"] = json!(w.my_stars(id));
    // How often a passer went down (Gen 2 D07).
    v["taken"] = json!(afm_engine::world::battered::line(w, id));
    Ok(v)
}

/// His story's lines for a screen, newest first. The world's own record
/// can carry his exact rating ("rated 71", and in older worlds "+4.3
/// overall by the spring game"): no screen ever says it.
pub fn story_lines(p: &Person, n: usize) -> Vec<String> {
    p.notes.iter().rev().take(n).map(|s| plain_story(s)).collect()
}

fn plain_story(s: &str) -> String {
    if let Some((head, tail)) = s.split_once(": +")
        && tail.ends_with(" overall by the spring game.")
    {
        return format!("{head}.");
    }
    if s.starts_with("Released by")
        && let Some((head, tail)) = s.split_once(": rated ")
    {
        return format!("{head}{}", tail.trim_start_matches(|c: char| c.is_ascii_digit()));
    }
    s.to_string()
}

/// Each time he left a program of yours by the portal, newest first: the
/// day he decided, the school, and what might have kept him as your staff
/// read it that day (sanity check J2).
fn left_lines(w: &World, id: u32) -> Vec<String> {
    let Some(c) = w.career.as_ref() else { return Vec::new() };
    c.left
        .iter()
        .rev()
        .filter(|l| l.id == id)
        .map(|l| format!("{}, left {}. {}", date_text(l.date), w.program_name(l.program), l.line()))
        .collect()
}

/// A high schooler's NIL line (NIL update N3): what his deals bring a year,
/// who pays, and his school's state rule in a sentence with its note. The
/// money is public, as the associations that collect deal reports publish
/// their counts; under $10,000 it is shown to the $100.
pub(crate) fn hs_nil_json(w: &World, p: &Person) -> Option<Value> {
    use afm_engine::world::data::{HsNilScope, hs_nil_rule};
    use afm_engine::world::fame;
    if !matches!(p.stage, Stage::HighSchool | Stage::PrepSchool) || w.others.national(p.player.id) {
        return None;
    }
    let school = w.high_schools.get(p.hs)?;
    let state = w.states.get(school.state)?;
    let name = state_name(&state.code);
    let rule = hs_nil_rule(&state.code);
    // A state the data bars or limits can open later by a state vote (from
    // 2027, `college_changes`): then its year is the vote's, and its note.
    let voted = w
        .changes
        .applied
        .iter()
        .find(|c| c.change == afm_engine::calendar::Change::HsNil && c.detail == state.code)
        .map(|c| c.season);
    let note = match voted {
        Some(y) if rule.scope != HsNilScope::All => format!("Opened to every high schooler by a state vote in {y}."),
        _ => rule.note.clone(),
    };
    let since = if rule.scope == HsNilScope::All { rule.from } else { voted };
    let text = if state.hs_nil {
        match since {
            _ if rule.min_age > 0 && rule.scope == HsNilScope::All => {
                format!("{name} allows it from age {}", rule.min_age)
            }
            Some(y) if y <= w.year => format!("{name} allows it, since {y}"),
            _ => format!("{name} allows it"),
        }
    } else {
        match (rule.scope, rule.from) {
            (HsNilScope::All, Some(y)) => format!("{name} allows it from the {y} season"),
            (HsNilScope::SignedInState, Some(y)) if y <= w.year => {
                format!("{name} allows it only once he signs with a college in {name}")
            }
            (HsNilScope::CollegeAfterHs, Some(y)) if y <= w.year => {
                format!("{name} lets him sign only with a college, paid once his high school days are over")
            }
            _ => format!("{name} bars high school NIL"),
        }
    };
    let money = p.brand as f64;
    let shown = if money >= 10_000.0 { (money / 1000.0).round() * 1000.0 } else { (money / 100.0).round() * 100.0 };
    Some(json!({
        "state": name,
        "rule": text,
        "note": note,
        "open": fame::hs_nil_open(w, p),
        "money": (shown > 0.0).then_some(shown),
        "kinds": fame::hs_nil_kinds(money),
    }))
}

/// A date of birth as the player page writes it: "14 March 2009".
pub(crate) fn born_text(d: Date) -> Option<String> {
    (d != afm_engine::calendar::born::UNKNOWN).then(|| afm_engine::calendar::date_words_year(d))
}

pub(crate) fn team_of(w: &World, p: &Person) -> Option<TeamRef> {
    match p.stage {
        Stage::HighSchool | Stage::PrepSchool => Some(TeamRef::HighSchool(p.hs)),
        Stage::College => p.college.filter(|_| p.cut_here().is_none()).map(TeamRef::College),
        Stage::Pro => p.pro.as_ref().and_then(|c| c.team).map(TeamRef::Nfl),
        _ => None,
    }
    .filter(|t| match t {
        TeamRef::HighSchool(i) => *i < w.high_schools.len(),
        _ => true,
    })
}

pub fn my_games(w: &World) -> Value {
    let games: Vec<Value> = w
        .seat_games()
        .iter()
        .enumerate()
        .rev()
        .map(|(k, g)| json!({ "index": k, "date": date_text(g.date), "home": g.names[0], "away": g.names[1], "score": g.stats.score, "line": w.game_line(g) }))
        .collect();
    json!({ "games": games })
}

/// A whole game of yours: the box score, each player's line and the
/// play-by-play with the play callers' reasons.
pub fn game(w: &World, k: usize) -> Result<Value, String> {
    let g = w.seat_games().get(k).ok_or("That game is not kept.")?;
    // A player who has left football since is kept with the game.
    let name = |id: u32| -> String {
        person_index(w, id)
            .map(|i| w.people[i].name.clone())
            .or_else(|| afm_engine::world::seat_names::gone(g, id).map(|x| x.name.clone()))
            .unwrap_or_else(|| format!("#{id}"))
    };
    let s = &g.stats;
    let top = possession(s);
    let mut sides = Vec::new();
    for (side, &top) in top.iter().enumerate() {
        let t = &s.team[side];
        let mut passing = Vec::new();
        let mut rushing = Vec::new();
        let mut receiving = Vec::new();
        let mut defense = Vec::new();
        for (&id, l) in &s.players[side] {
            if l.att > 0 {
                passing.push(json!({ "name": name(id), "id": id, "cmp": l.cmp, "att": l.att, "yds": l.pass_yds.round(), "td": l.pass_td, "int": l.int, "sk": l.sacked }));
            }
            if l.rush > 0 {
                rushing.push(json!({ "name": name(id), "id": id, "car": l.rush, "yds": l.rush_yds.round(), "td": l.rush_td, "long": l.rush_long.round() }));
            }
            if l.targets > 0 {
                receiving.push(json!({ "name": name(id), "id": id, "rec": l.rec, "tgt": l.targets, "yds": l.rec_yds.round(), "td": l.rec_td }));
            }
            if l.tackles + l.assists > 0 || l.sacks > 0.0 || l.tfl > 0.0 || l.ints > 0 || l.pbus > 0 {
                defense.push(json!({ "name": name(id), "id": id, "tkl": l.tackles + l.assists, "tfl": l.tfl, "sk": l.sacks, "int": l.ints, "pd": l.pbus + l.ints }));
            }
        }
        fn by(v: &mut [Value], k: &str) {
            v.sort_by(|a, b| b[k].as_f64().unwrap_or(0.0).same_cmp(&a[k].as_f64().unwrap_or(0.0)));
        }
        by(&mut passing, "att");
        by(&mut rushing, "yds");
        by(&mut receiving, "yds");
        by(&mut defense, "tkl");
        sides.push(json!({
            "name": g.names[side],
            "score": s.score[side],
            "totals": {
                "plays": t.plays, "yards": t.yards.round(), "pass": t.pass_yards.round(), "rush": t.rush_yards.round(),
                "first_downs": t.first_downs, "turnovers": t.turnovers, "penalties": t.penalties, "pen_yds": t.penalty_yds.round(),
                "third": format!("{}/{}", t.third_conv, t.third_att), "top": format!("{}:{:02}", (top / 60.0) as u32, (top % 60.0) as u32),
            },
            "passing": passing, "rushing": rushing, "receiving": receiving, "defense": defense,
        }));
    }
    let plays: Vec<Value> = s
        .plays
        .iter()
        .map(|r| {
            // Kicks after a score have no down.
            let downless = afm_engine::game::stats::downless(r);
            json!({
                "q": r.quarter,
                "clock": format!("{}:{:02}", (r.clock / 60.0) as u32, (r.clock % 60.0) as u32),
                "off": g.names[r.offense.min(1)],
                "down": if downless { 0 } else { r.down },
                // Goal to go, inches, or whole yards (never "& 0").
                "togo": if r.togo >= r.yardline_100 - 0.5 {
                    "Goal".to_string()
                } else if r.togo < 0.75 {
                    "inches".to_string()
                } else {
                    format!("{}", r.togo.round().max(1.0))
                },
                "spot": spot_text(r.yardline_100),
                "text": play_text(r, &name),
                "call": r.call,
                "why": r.call_why,
                "score": r.score,
            })
        })
        .collect();
    // The line the books hung on it and the crowd (C8, later extras topic 1).
    let (spread, crowd) = kept_line(w, g);
    let score = [s.score[0].max(0) as u32, s.score[1].max(0) as u32];
    let mut line = line_json(spread, true, Some(score), crowd);
    if let Some(l) = spread {
        line["words"] = json!(afm_engine::world::finance::lines::words(l, &g.names[0], &g.names[1]));
    }
    Ok(json!({
        "date": date_text(g.date), "quarters": s.quarters, "overtime": s.overtime, "sides": sides, "plays": plays,
        "line": line,
    }))
}

/// A kept game's line (home side's spread first) and its crowd.
fn kept_line(w: &World, g: &afm_engine::world::seat::SeatGame) -> (Option<[f32; 2]>, u32) {
    let [h, a] = g.teams;
    match g.level {
        CalLevel::College => w
            .college_fixtures(Some(h))
            .into_iter()
            .find(|f| f.date == g.date && f.home == h && f.away == a)
            .map_or((None, 0), |f| (f.line, f.attendance)),
        CalLevel::Nfl => w
            .nfl_fixtures(Some(h))
            .into_iter()
            .find(|f| f.when == Some(g.date) && f.home == h && f.away == a)
            .map_or((None, 0), |f| (f.line, f.attendance)),
        _ => (None, 0),
    }
}

pub(crate) fn spot_text(to_goal: f64) -> String {
    let y = to_goal.round() as i32;
    if y == 50 {
        "50".into()
    } else if y > 50 {
        format!("OWN {}", 100 - y)
    } else {
        format!("OPP {y}")
    }
}

/// Time of possession from the game clock: each snap's team holds the ball
/// until the next snap (or the end of the quarter), a kickoff's receiving
/// team from the kick. The engine's own total counts only the seconds the
/// ball is live.
pub(crate) fn possession(s: &afm_engine::game::stats::GameStats) -> [f64; 2] {
    use afm_engine::game::stats::PlayType;
    let mut top = [0.0; 2];
    for (i, r) in s.plays.iter().enumerate() {
        // College and high school overtime has no clock to hold the ball on.
        if r.offense > 1 || r.clock >= crate::lane_boards::flow::UNTIMED {
            continue;
        }
        let end = match s.plays.get(i + 1) {
            Some(n) if n.quarter == r.quarter => n.clock,
            _ => 0.0,
        };
        // A kickoff's seconds belong to the team that receives it.
        let side = if matches!(r.kind, PlayType::Kickoff) { 1 - r.offense } else { r.offense };
        top[side] += (r.clock - end).max(0.0);
    }
    top
}

pub(crate) fn play_text(r: &afm_engine::game::stats::PlayRecord, name: &dyn Fn(u32) -> String) -> String {
    use afm_engine::game::stats::PlayType;
    let yds = r.yards.round() as i32;
    let gain = |y: i32| {
        if y == 0 {
            "no gain".to_string()
        } else if y == -1 {
            "a loss of 1".to_string()
        } else if y < 0 {
            format!("a loss of {}", -y)
        } else if y == 1 {
            "1 yard".to_string()
        } else {
            format!("{y} yards")
        }
    };
    let mut t = match r.kind {
        PlayType::Pass => {
            let qb = r.passer.map(name).unwrap_or_default();
            let to = r.target.map(name).unwrap_or_default();
            if r.throw_away && !r.interception {
                format!("{qb} throws it away")
            } else if r.interception {
                let by = r.interceptor.map(|i| format!(" by {}", name(i))).unwrap_or_default();
                format!("{qb} pass intended for {to} is INTERCEPTED{by}")
            } else if r.complete {
                format!("{qb} pass to {to} ({}) for {}", r.route, gain(yds))
            } else {
                format!("{qb} pass incomplete, intended for {to}")
            }
        }
        PlayType::Run => format!("{} runs for {}", r.carrier.map(name).unwrap_or_default(), gain(yds)),
        PlayType::Scramble => {
            format!("{} scrambles for {}", r.carrier.or(r.passer).map(name).unwrap_or_default(), gain(yds))
        }
        PlayType::Sack => {
            let by: Vec<String> =
                if r.sackers.is_empty() { &r.tacklers } else { &r.sackers }.iter().map(|&i| name(i)).collect();
            let by = if by.is_empty() { String::new() } else { format!(" by {}", by.join(" and ")) };
            format!("{} sacked{by} for {}", r.passer.map(name).unwrap_or_default(), gain(yds))
        }
        PlayType::Kickoff | PlayType::Punt => {
            let what = if r.kind == PlayType::Punt { "punts" } else { "kicks off" };
            let k = r.kicker.map(name).unwrap_or_default();
            let dist = r.kick_distance.round() as i32;
            if r.blocked {
                format!("{k} {what}: BLOCKED")
            } else if r.touchback {
                format!("{k} {what} {dist} yards, touchback")
            } else if r.fair_catch {
                format!("{k} {what} {dist} yards, fair catch by {}", r.returner.map(name).unwrap_or_default())
            } else if let Some(ret) = r.returner {
                format!("{k} {what} {dist} yards, {} returns it {}", name(ret), gain(r.return_yards.round() as i32))
            } else {
                format!("{k} {what} {dist} yards")
            }
        }
        PlayType::FieldGoal => {
            let k = r.kicker.map(name).unwrap_or_default();
            let dist = r.kick_distance.round() as i32;
            let res = if r.blocked {
                "BLOCKED"
            } else if r.kick_good {
                "good"
            } else {
                "no good"
            };
            format!("{k} {dist}-yard field goal is {res}")
        }
        PlayType::ExtraPoint => {
            let k = r.kicker.map(name).unwrap_or_default();
            let res = if r.blocked {
                "BLOCKED"
            } else if r.kick_good {
                "good"
            } else {
                "no good"
            };
            format!("{k} extra point is {res}")
        }
        PlayType::NoPlay => {
            let fouls: Vec<String> = r
                .penalties
                .iter()
                .map(|(f, _, id, y, _)| {
                    format!(
                        "{} on {}, {} {}",
                        f.name(),
                        name(*id),
                        y.round(),
                        afm_engine::world::folk::noun(y.round() as i64, "yard")
                    )
                })
                .collect();
            // One a flag wiped out was played; the rest never began.
            let what = match (r.nullified, afm_engine::game::stats::try_no_play(r)) {
                (true, true) => "Flag on the try",
                (true, false) => "Flag on the play",
                (false, true) => "Penalty before the try",
                _ => "Penalty before the snap",
            };
            format!("{what}: {}", fouls.join("; "))
        }
        PlayType::TwoPoint => {
            // The try as the play it was, then whether it counted.
            let mut snap = r.clone();
            snap.kind = if !r.sackers.is_empty() {
                PlayType::Sack
            } else if r.target.is_some() || r.throw_away || r.interception {
                PlayType::Pass
            } else if r.carrier.is_some() && r.carrier == r.passer {
                PlayType::Scramble
            } else {
                PlayType::Run
            };
            snap.touchdown = false;
            snap.first_down = false;
            snap.turnover = false;
            snap.fumbled = None;
            snap.penalties.clear();
            let what = play_text(&snap, name);
            format!("Two-point try: {what}, {}", if r.touchdown { "GOOD" } else { "no good" })
        }
        other => format!("{other:?}: {}", gain(yds)),
    };
    if r.nullified {
        t = format!("No play ({t})");
    }
    if let Some(f) = r.fumbled {
        let forced = r.forced_fumble.map(|by| format!(", forced by {}", name(by))).unwrap_or_default();
        let fell = if r.fumble_lost { "the defense recovers" } else { "his team keeps it" };
        t.push_str(&format!(". {} FUMBLES{forced}, {fell}", name(f)));
    }
    if r.touchdown && r.kind != PlayType::TwoPoint {
        t.push_str(if r.defense_td { ", returned for a TOUCHDOWN" } else { ", TOUCHDOWN" });
    }
    if r.safety {
        t.push_str(", SAFETY");
    }
    if r.kind != PlayType::NoPlay {
        for (f, _, id, y, accepted) in &r.penalties {
            t.push_str(&format!(
                ". Flag: {} on {}, {} {}{}",
                f.name(),
                name(*id),
                y.round(),
                afm_engine::world::folk::noun(y.round() as i64, "yard"),
                if *accepted { "" } else { ", declined" }
            ));
        }
    }
    // Fire on the play (coach fire): the big hit and the sideline, what
    // fire carried, footsteps, who was thrown out.
    t.push_str(&fire_text(r, name));
    // A missed field goal or a punt hands the ball over without being a
    // turnover; a snap that does is one on downs.
    let scrimmage = matches!(r.kind, PlayType::Run | PlayType::Pass | PlayType::Sack | PlayType::Scramble);
    if r.turnover && scrimmage && !r.interception && r.fumbled.is_none() && !r.defense_td {
        t.push_str(if r.down == 4 { ", turnover on downs" } else { ", turnover" });
    }
    if r.first_down && !r.touchdown {
        t.push_str(", first down");
    }
    t
}

/// What fire did on a play, in the play log's words (coach fire, item 8):
/// a big hit and his sideline erupting, a play a man's fire carried ("he
/// came downhill hot"), a receiver who heard footsteps, an ejection.
/// Nothing shows a hidden number.
pub(crate) fn fire_text(r: &afm_engine::game::stats::PlayRecord, name: &dyn Fn(u32) -> String) -> String {
    use afm_engine::tendencies::Tend;
    let f = &r.fire;
    let mut t = String::new();
    if let Some((h, m)) = f.big_hit {
        t.push_str(&format!(". BIG HIT by {} on {}", name(h), name(m)));
    }
    for &(id, habit) in &f.hot {
        let what = match habit {
            Tend::BigHit => "came in hot",
            Tend::Strip => "went for the ball hot",
            Tend::JumpRoutes => "jumped the route hot",
            Tend::Downhill => "came downhill hot",
            Tend::SnapTiming => "jumped the count, too hot",
            _ => "played it hot",
        };
        t.push_str(&format!(". {} {what}", name(id)));
    }
    if let Some(id) = f.footsteps {
        t.push_str(&format!(". {} heard footsteps", name(id)));
    }
    if f.spark.is_some() && !r.nullified {
        t.push_str(". His sideline erupts");
    }
    for &id in &f.ejected {
        t.push_str(&format!(". {} is EJECTED", name(id)));
    }
    t
}

pub fn search(w: &World, q: &str) -> Value {
    let q = q.trim().to_lowercase();
    if q.len() < 2 {
        return json!({ "players": [], "teams": [], "coaches": [] });
    }
    // Your own players first, then players still in football, then the
    // closest names: a surname or a first name that starts with what you
    // typed before one that only contains it.
    let mine = mine(w).map(|t| roster_people(w, t)).unwrap_or_default();
    let close = |name: &str| {
        let n = name.to_lowercase();
        if n == q {
            0
        } else if n.split_whitespace().any(|part| part.starts_with(&q)) || n.starts_with(&q) {
            1
        } else {
            2
        }
    };
    let mut found: Vec<(u8, u8, u8, usize)> = w
        .people
        .iter()
        .enumerate()
        .filter(|(_, p)| p.name.to_lowercase().contains(&q))
        .map(|(k, p)| (!mine.contains(&k) as u8, (p.stage == Stage::Done) as u8, close(&p.name), k))
        .collect();
    found.sort();
    let players: Vec<Value> = found
        .iter()
        .take(60)
        .map(|&(_, _, _, k)| {
            let p = &w.people[k];
            json!({ "id": p.player.id, "name": p.name, "pos": p.player.position.name(), "age": p.age_on(w.today), "where": where_now(w, p), "level": if p.stage == Stage::Done { class_text(w, p) } else { level_words(level_of(w, p)).to_string() } })
        })
        .collect();
    let brief = |t: TeamRef| {
        let mut v = team_brief(w, t);
        v["sub"] = json!(match t {
            TeamRef::Nfl(_) => "NFL".to_string(),
            TeamRef::College(i) => {
                let p = &w.programs[i];
                format!(
                    "{} · {} · {}, {}",
                    p.division.name(),
                    w.conference_name(&p.conference),
                    p.city,
                    w.states[p.state].code
                )
            }
            TeamRef::HighSchool(i) => {
                let s = &w.high_schools[i];
                format!("High school · {}, {}", s.town, w.states[s.state].code)
            }
            TeamRef::Other(i) => format!("{} · {}", other_line(w, i), afm_engine::world::pro::other::city(i, w.year)),
        });
        v
    };
    let mut teams: Vec<Value> = (0..w.nfl.len())
        .filter(|&t| w.nfl_team_name(t).to_lowercase().contains(&q))
        .map(|t| brief(TeamRef::Nfl(t)))
        .collect();
    teams.extend(
        w.programs
            .iter()
            .filter(|p| w.program_name(p.id).to_lowercase().contains(&q))
            .take(20)
            .map(|p| brief(TeamRef::College(p.id))),
    );
    teams.extend(
        w.high_schools
            .iter()
            .filter(|s| w.school_name(s.id).to_lowercase().contains(&q))
            .take(20)
            .map(|s| brief(TeamRef::HighSchool(s.id))),
    );
    let coaches: Vec<Value> = w
        .coaches
        .iter()
        .filter(|c| !c.retired && c.name.to_lowercase().contains(&q))
        .take(20)
        .map(|c| {
            let at = c.job.map(|j| employer_name(w, j.employer));
            json!({ "id": c.id, "name": c.name, "role": c.job.map(|j| j.role.name()), "at": at })
        })
        .collect();
    json!({ "players": players, "teams": teams, "coaches": coaches })
}

/// Your own profile: you see your own ratings (people topic 15).
pub fn you(w: &World) -> Value {
    let Some(c) = &w.career else { return Value::Null };
    let co = &w.coaches[c.coach];
    let Some(ab) = w.your_ability() else { return Value::Null };
    let y = &c.you;
    let style = co.style();
    let (wn, l) = w.career_record(c.coach);
    // A photo is shown only if it is a plain JPEG (a shared save can't
    // carry anything else into the page).
    let mut profile = serde_json::to_value(&y.profile).unwrap_or(Value::Null);
    if !y.profile.photo.as_deref().is_some_and(crate::setup::photo_ok) {
        profile["photo"] = Value::Null;
    }
    let place = afm_engine::world::staff::place::yours(w, c.coach);
    json!({
        "name": y.name, "age": co.age_on(w.today), "reputation": place.words(w), "standing_among": place.among(w),
        "record": format!("{wn}-{l}"), "titles": co.career_titles,
        "started": date_text(c.started), "road": y.road,
        // Your ten attributes, as they stand (`world::ten`).
        "ten": afm_engine::world::ten::Attr::ALL.iter().map(|&a| json!({
            "key": a.key(), "name": a.name(), "builds": a.builds(), "value": (ab.get(a) * 10.0).round() / 10.0,
        })).collect::<Vec<_>>(),
        "archetype": y.path.archetype.map(|a| a.kind().name),
        "calls": w.your_extra().map(|x| calls_text(x.calls_offense, x.calls_defense)),
        "profile": profile,
        "home_state": w.states.get(y.home_state).map(|s| state_name(&s.code)),
        "style": { "risk": style.risk, "freedom": style.freedom, "physical": style.physical, "ball_hunting": style.ball_hunting, "mould": style.mould },
        "history": coach(w, c.coach).map(|v| v["history"].clone()).unwrap_or(Value::Null),
        "title": crate::lane_frontoffice::setup::title_line(w),
        "family": crate::lane_frontoffice::setup::family_json(w),
        "known": crate::lane_frontoffice::setup::known_json(w, 12),
    })
}

/// Who calls your plays, in words.
pub(crate) fn calls_text(offense: bool, defense: bool) -> &'static str {
    match (offense, defense) {
        (true, true) => "Both sides",
        (true, false) => "The offense",
        (false, true) => "The defense",
        (false, false) => "Your coordinators call both sides",
    }
}

#[allow(dead_code)]
fn role_name(r: Role) -> &'static str {
    r.name()
}

/// Training (section 6b topic 5): each of your players and his plan's
/// focus, with every rating his position uses to pick from.
pub fn training(w: &World) -> Value {
    let Some(t) = mine(w) else { return json!({ "rows": [] }) };
    let reader = reader_key(w);
    let mut rows: Vec<(usize, Value)> = roster_people(w, t)
        .into_iter()
        .map(|k| {
            let p = &w.people[k];
            let mut v = row(w, k, t, true, reader);
            let pos = p.player.position;
            let mut opts = crate::lane_training::focus_options(pos, w.open_development());
            opts.retain(|o| o["stuck"] == json!(false));
            v["focus"] = json!(w.focus_of(p.player.id).map(|a| a.key()));
            // An assistant plans only his own job's players (lane 10).
            v["may_plan"] = json!(w.may_plan(p.player.id));
            v["options"] = json!(opts);
            (pos.index(), v)
        })
        .collect();
    rows.sort_by_key(|x| x.0);
    json!({ "team": team_brief(w, t), "rows": rows.into_iter().map(|r| r.1).collect::<Vec<_>>() })
}

pub fn set_focus(w: &mut World, args: &Value) -> Result<Value, String> {
    let id = args.get("id").and_then(Value::as_u64).ok_or("Missing id.")? as u32;
    let focus = match args.get("key").and_then(Value::as_str) {
        Some(k) if !k.is_empty() => {
            Some(afm_engine::attributes::Attr::ALL.into_iter().find(|a| a.key() == k).ok_or("No such skill.")?)
        }
        _ => None,
    };
    let t = mine(w).ok_or("No career.")?;
    if !roster_people(w, t).iter().any(|&k| w.people[k].player.id == id) {
        return Err("He isn't on your team.".into());
    }
    if !w.may_plan(id) {
        return Err(format!("His plan is the head coach's. Your job covers {}.", w.your_controls()));
    }
    if let Some(a) = focus {
        crate::lane_training::craft::drillable(w, a)?;
    }
    w.set_focus(id, focus);
    Ok(json!({ "id": id, "focus": focus.map(|a| a.key()) }))
}

/// Recruiting as it stands (the AI's recruiting staff runs it for now):
/// for a college, every high schooler your program has offered, visited,
/// or who committed or signed with you; for a high school, your players
/// with college interest. Your staff knows only what is public about
/// another team's player: stars, body, where he is from.
pub fn recruiting(w: &World) -> Value {
    let Some(t) = mine(w) else { return json!({ "rows": [] }) };
    let reader = reader_key(w);
    let mut rows: Vec<Value> = Vec::new();
    match t {
        TeamRef::College(prog) => {
            for (k, p) in w.people.iter().enumerate() {
                if !matches!(p.stage, Stage::HighSchool | Stage::PrepSchool) {
                    continue;
                }
                let signed = p.cal.signed.is_some_and(|s| s.program == prog);
                let committed = p.cal.commit.is_some_and(|c| c.0 == prog);
                let offered = p.cal.offers.contains(&prog) || p.cal.early_offers.iter().any(|o| o.0 == prog);
                let official = p.cal.visits.iter().any(|v| v.0 == prog && v.2 == afm_engine::world::Visit::Official);
                let visited = p.cal.visits.iter().any(|v| v.0 == prog);
                if !(signed || committed || offered || visited) || p.player.age > 19 {
                    continue;
                }
                let status = if signed {
                    "Signed with you"
                } else if committed {
                    "Committed to you"
                } else if offered && official {
                    "Offered, official visit"
                } else if offered {
                    "Offered"
                } else {
                    "Visited"
                };
                let elsewhere = p.cal.commit.filter(|c| c.0 != prog).map(|c| w.program_name(c.0).to_string());
                let mut v = row(w, k, t, false, reader);
                v["recruit"] = json!(status);
                v["rank"] = json!(if signed {
                    0
                } else if committed {
                    1
                } else if official {
                    2
                } else if offered {
                    3
                } else {
                    4
                });
                v["elsewhere"] = json!(elsewhere);
                v["offers"] = json!(offers_of(p).len());
                v["school"] = json!(w.school_name(p.hs));
                rows.push(v);
            }
        }
        TeamRef::HighSchool(h) => {
            for k in roster_people(w, t) {
                let p = &w.people[k];
                if p.cal.offers.is_empty()
                    && p.cal.early_offers.is_empty()
                    && p.cal.commit.is_none()
                    && p.cal.signed.is_none()
                {
                    continue;
                }
                let mut v = row(w, k, t, true, reader);
                let walk = |on: bool| if on { " (walk-on)" } else { "" };
                let status = match (p.cal.signed, p.cal.commit) {
                    (Some(s), _) => format!("Signed with {}{}", w.program_name(s.program), walk(s.walk_on)),
                    (_, Some(c)) => format!("Committed to {}{}", w.program_name(c.0), walk(c.2)),
                    _ => "Uncommitted".to_string(),
                };
                let offers = offers_of(p);
                v["recruit"] = json!(status);
                v["rank"] = json!(if p.cal.signed.is_some() {
                    0
                } else if p.cal.commit.is_some() {
                    1
                } else {
                    3
                });
                v["offers"] = json!(offers.len());
                v["offer_list"] = json!(offers.iter().map(|&o| w.program_name(o).to_string()).collect::<Vec<_>>());
                v["school"] = json!(w.school_name(h));
                rows.push(v);
            }
        }
        // A pro club signs players; it doesn't recruit them.
        TeamRef::Nfl(_) | TeamRef::Other(_) => {}
    }
    json!({ "team": team_brief(w, t), "level": t.json()["kind"], "rows": rows })
}

/// Your club's contracts this league year (the cap manager runs them for now).
pub fn contracts(w: &World) -> Value {
    let Some(t @ TeamRef::Nfl(club)) = mine(w) else { return json!({ "rows": [] }) };
    let reader = reader_key(w);
    let mut total = 0.0;
    let rows: Vec<Value> = roster_people(w, t)
        .into_iter()
        .filter_map(|k| {
            let p = &w.people[k];
            let c = p.pro.as_ref()?.contract.as_ref()?;
            if c.team != club {
                return None;
            }
            let hit = c.cap_hit(w.year);
            total += hit;
            let mut v = row(w, k, t, true, reader);
            v["cap_hit"] = json!(hit.round());
            v["apy"] = json!(c.apy().round());
            v["total"] = json!(c.total().round());
            v["guaranteed"] = json!(c.guaranteed().round());
            v["through"] = json!(c.last_year());
            v["kind"] = json!(format!("{:?}", c.kind));
            // A deal that ran out with last season: he is a free agent
            // when the new league year opens, unless he signs again first.
            v["ending"] = json!(c.last_year() < w.year);
            Some(v)
        })
        .collect();
    let dead: f64 = w.clubs.get(club).map_or(0.0, |c| c.dead_in(w.year));
    // The books as the league keeps them: until the first game only the 51
    // biggest cap hits count (the rule of 51), and last year's unused room
    // carries over.
    use afm_engine::world::pro;
    let counted = pro::payroll(w, club, w.year) - dead;
    let top51 = counted + 0.5 < total;
    let carry = w.clubs.get(club).map_or(0.0, |c| c.carryover);
    json!({
        "team": team_brief(w, t), "rows": rows, "year": w.year,
        "cap": pro::money::price_cap(w.year).round(),
        "carryover": carry.round(),
        "committed": counted.round(), "all": total.round(), "dead": dead.round(),
        "room": (pro::money::price_cap(w.year) + carry - counted - dead).round(),
        "top51": top51,
    })
}

/// Your stake on him (SK40): whether you can stake your name on him here,
/// and the call you made if you did.
fn stake_json(w: &World, k: usize) -> Value {
    use afm_engine::calendar::Level as L;
    let p = &w.people[k];
    let can = match w.seat.map(|s| s.level) {
        Some(L::Nfl) => matches!(p.stage, Stage::College | Stage::Declared) && p.pro.is_none(),
        Some(L::College) => matches!(p.stage, Stage::HighSchool | Stage::PrepSchool),
        _ => false,
    };
    let on = afm_engine::world::scouting::stake::on(w, p.player.id).map(|s| {
        json!({ "date": date_text(s.date), "public": s.public, "done": s.done, "hit": s.settled, "turned": s.turned })
    });
    json!({ "can": can, "on": on })
}

/// Your pitch to his family (SK42): whether a high school coach can try to
/// bring him to his school, and where it stands if he did.
fn pitch_json(w: &World, k: usize) -> Value {
    let p = &w.people[k];
    let Some(h) = afm_engine::world::front_office::school::your_school(w) else { return Value::Null };
    let can = p.stage == Stage::HighSchool
        && p.hs != h
        && p.class_of > w.dates.season
        && w.high_schools.get(p.hs).map(|x| x.state) == w.high_schools.get(h).map(|x| x.state);
    let on = w
        .scouting
        .pitches
        .list
        .iter()
        .rev()
        .find(|x| x.id == p.player.id)
        .map(|x| json!({ "date": date_text(x.date), "moved": x.moved, "done": x.done }));
    json!({ "can": can, "on": on })
}

#[cfg(test)]
mod found_tests {
    use super::found_by_id;
    use std::collections::HashSet;

    /// The binary search finds the same ids the old walk over the whole
    /// list did: present ones, and not the gaps, the ends or the missing.
    #[test]
    fn found_by_id_matches_the_full_walk() {
        // Ids in order with gaps, as the list is after a compaction.
        let list: Vec<u32> = (0..2_000u32).filter(|i| i % 7 != 3 && *i != 1_999).collect();
        let want: HashSet<u32> =
            [0, 1, 3, 10, 700, 1_000, 1_996, 1_997, 1_999, 2_000, 5_000, u32::MAX].into_iter().collect();
        let old: HashSet<u32> = list.iter().copied().filter(|id| want.contains(id)).collect();
        assert_eq!(found_by_id(&list, |&x| x, &want), old);
        assert!(!old.contains(&3) && !old.contains(&1_999) && old.contains(&1_997));
        assert!(found_by_id(&list, |&x| x, &HashSet::new()).is_empty());
        assert!(found_by_id::<u32>(&[], |&x| x, &want).is_empty());
    }
}

#[cfg(test)]
mod season_tests {
    use super::{newest_year, open_season_at};

    #[test]
    fn a_page_opens_on_the_season_shown() {
        // The season its level shows, when the page holds it.
        assert_eq!(open_season_at(2026, None, [2024, 2025, 2026]), 2026);
        assert_eq!(open_season_at(2025, None, [2026, 2024, 2025]), 2025);
        // Else its newest before it, else its newest.
        assert_eq!(open_season_at(2026, None, [2023, 2024]), 2024);
        assert_eq!(open_season_at(2022, None, [2023, 2024]), 2024);
        // The one asked for when held, else the default.
        assert_eq!(open_season_at(2026, Some(2024), [2024, 2025]), 2024);
        assert_eq!(open_season_at(2026, Some(2019), [2024, 2025]), 2025);
        // A page that holds none.
        assert_eq!(open_season_at(2026, None, []), 2026);
        assert_eq!(open_season_at(2026, Some(2021), []), 2021);
    }

    #[test]
    fn a_page_of_events_opens_on_its_newest() {
        assert_eq!(newest_year(None, [2024, 2026, 2025], 2000), 2026);
        assert_eq!(newest_year(Some(2024), [2024, 2026], 2000), 2024);
        assert_eq!(newest_year(Some(2019), [2024, 2026], 2000), 2026);
        assert_eq!(newest_year(Some(2023), [], 2000), 2023);
        assert_eq!(newest_year(None, [], 2000), 2000);
    }
}

#[cfg(test)]
mod short_name_tests {
    use super::{rule_short, short_name};
    use afm_engine::world::data::{COLLEGES, Division};

    #[test]
    fn every_screen_shortens_a_team_one_way() {
        // Schools by their own letters: the three OSUs and two MSUs apart.
        for (name, short) in [
            ("Howard", "HOW"),
            ("Louisville", "LOU"),
            ("Alabama", "ALA"),
            ("Iowa", "IOWA"),
            ("UConn", "CONN"),
            ("Ohio State", "OSU"),
            ("Oklahoma State", "OKST"),
            ("Oregon State", "ORST"),
            ("Michigan State", "MSU"),
            ("Mississippi State", "MSST"),
            ("San Diego State", "SDSU"),
            ("South Dakota State", "SDST"),
            ("Texas A&M", "TA&M"),
            ("Miami (FL)", "MIA"),
            ("Miami (OH)", "M-OH"),
            ("Chattanooga", "UTC"),
            ("Grand Valley State", "GVSU"),
        ] {
            assert_eq!(short_name(name, false), short, "{name}");
        }
        // Clubs by their home, New York's and Los Angeles' by their own,
        // the old homes too.
        for (name, short) in [
            ("Dallas Cowboys", "DAL"),
            ("Kansas City Chiefs", "KC"),
            ("Jacksonville Jaguars", "JAX"),
            ("New York Giants", "NYG"),
            ("Los Angeles Rams", "LAR"),
            ("Los Angeles Raiders", "RAI"),
            ("Washington Football Team", "WAS"),
            ("St. Louis Rams", "STL"),
            ("Winnipeg Blue Bombers", "WPG"),
            ("Saskatchewan Roughriders", "SSK"),
            ("Birmingham Stallions", "BHAM"),
        ] {
            assert_eq!(short_name(name, true), short, "{name}");
        }
        // A fictional club takes its real home's letters.
        assert_eq!(short_name("Jacksonville Mariners", true), "JAX");
        // The rule, for a team the data doesn't have.
        for (name, short) in [
            ("Taylor", "TAY"),
            ("Hinds CC", "HCC"),
            ("Ohio State", "OSU"),
            ("Texas A&M", "TAMU"),
            ("Notre Dame", "ND"),
            ("Stephen F. Austin", "SFA"),
        ] {
            assert_eq!(rule_short(name, false), short, "{name}");
        }
        assert_eq!(short_name("New York Sentinels", true), "NYS");
        assert_eq!(short_name("Orlando Apollos", true), "ORL");
    }

    /// Every school of the four NCAA divisions has its own letters, and
    /// no two share them.
    #[test]
    fn every_ncaa_school_has_its_own_letters() {
        let mut seen = std::collections::HashMap::new();
        for c in COLLEGES.iter() {
            if !matches!(c.division, Division::FBS | Division::FCS | Division::D2 | Division::D3) {
                continue;
            }
            let s = super::ABBREVIATIONS
                .college
                .get(c.name.as_str())
                .unwrap_or_else(|| panic!("{} has no letters", c.name));
            if let Some(other) = seen.insert(*s, c.name.as_str()) {
                panic!("{} and {} are both {s}", other, c.name);
            }
        }
    }
}

#[cfg(test)]
mod story_line_tests {
    use super::plain_story;

    /// The world's record can hold an exact rating; a screen never says it.
    #[test]
    fn a_players_story_never_shows_a_rating() {
        assert_eq!(
            plain_story("Senior breakout in spring practice: +4.3 overall by the spring game."),
            "Senior breakout in spring practice."
        );
        let released = plain_story("Released by the Dolphins in 2026: rated 71, 5 years in.");
        assert_eq!(released, "Released by the Dolphins in 2026, 5 years in.");
        for same in ["Drafted by the Giants: round 2, pick 41.", "Went for +12 yards on third down."] {
            assert_eq!(plain_story(same), same);
        }
    }
}
