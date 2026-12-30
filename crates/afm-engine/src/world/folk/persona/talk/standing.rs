//! Where he stands (Cain 2026-11-16: "is it just me or is the core issue
//! that the player/ai doesn't know what he is? like it doesn't know it's own
//! situation", about a senior with no eligibility left who asked about the
//! transfer window and wanted a role). The facts of a man's own situation
//! that he knows without being told: his class and the seasons he has left,
//! the draft (deciding by its deadline, coming back, his last season, or
//! his college career over), what he hears from the scouts, the portal, his
//! place on the team, an injury, his contract. Every talk reads it: the
//! voice's card says it (`stakes`), his wants follow it (`wanting::raw`: a
//! man whose college career is over wants the draft, not a role), and the
//! written lines keep to it (`voice::Speaker::player`'s `lastyear` tag, the
//! draft question's `choice` fact).
//!
//! Only what he'd know himself, in words: no hidden value, rating or
//! potential leaves the engine. The scouts' word is the round they say, as
//! the draft outlook shows it, and only once December's reads are out.
//!
//! Real standing (talk arguments item 7, lane WA2): a recruit's card says
//! his ranking (his stars, his place in the services' national and
//! position order, or unranked), each offer with its school, its level and
//! what that school has done to land him, and where the coach's school
//! stands against the best of them; a transfer's, the schools after him in
//! the portal; a man near the draft, the public boards beside the scouts.
//! Written to whoever speaks: "your son's offers" on a parent's card,
//! "your client" on an agent's.

use super::super::Them;
use super::super::makeup;
use super::super::wants::Kind;
use crate::calendar::Date;
use crate::same::Same;
use crate::text::upper_first;
use crate::world::eligibility as el;
use crate::world::folk::{self as folk, Team, facts};
use crate::world::scouting::public;
use crate::world::{PlayingTime, Stage, World};

/// Where a player is on his road, from the world's own facts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Road {
    /// In high school or a prep year: college comes next.
    HighSchool,
    /// In college, not eligible for the next draft yet.
    College,
    /// In college and eligible for the next draft, with the choice still
    /// his: declare by the deadline or come back.
    Deciding,
    /// Eligible, but the deadline passed without his name in: he's back
    /// for another season.
    Returning,
    /// His last college season: no college football after it, so no
    /// transfer and no coming back; the draft is next.
    LastSeason,
    /// His college career is over (his last season played, or he
    /// declared): the draft is next.
    DraftBound,
    /// A pro.
    Pro,
    /// Out of football, or between places the world keeps no road for.
    Out,
}

impl Road {
    /// No college football left after this season: a line about the portal,
    /// a redshirt or next season isn't his to say.
    pub fn college_ends(self) -> bool {
        matches!(self, Road::LastSeason | Road::DraftBound)
    }

    /// The draft is a choice he still has to make.
    pub fn has_choice(self) -> bool {
        self == Road::Deciding
    }

    /// The draft is on his mind by where he is: his college career ends
    /// this year, or he could go.
    pub fn draft_near(self) -> bool {
        matches!(self, Road::Deciding | Road::LastSeason | Road::DraftBound)
    }
}

/// Whether his college team's season is over: every game it has on the
/// schedule played, once the bowls are set (or the title game is past).
pub fn season_done(w: &World, i: usize) -> bool {
    let p = &w.people[i];
    if w.today > w.dates.title_game {
        return true;
    }
    let Some(prog) = p.college else { return true };
    if w.college.is_none() {
        return true;
    }
    !w.college_season_open(prog) && w.today >= w.dates.selection_day
}

/// College seasons he has after the one being played (or just played).
/// A season counts against him when it settles on January 2
/// (`college::settle_eligibility`), so until then the one being played is
/// counted here as used.
pub fn seasons_after(w: &World, i: usize) -> u32 {
    let p = &w.people[i];
    let dy = public::draft_year(w);
    let div = el::division_of(p, &w.programs);
    let settled = w.today >= Date::ymd(dy, 1, 2);
    let used = p.college_seasons + u32::from(!settled);
    let clock = (el::clock_last(p) - (dy - 1)).max(0) as u32;
    el::seasons_allowed(dy, div).saturating_sub(used).min(clock)
}

/// A player's road today.
pub fn road(w: &World, i: usize) -> Road {
    let p = &w.people[i];
    match p.stage {
        Stage::HighSchool | Stage::PrepSchool => Road::HighSchool,
        Stage::Declared => Road::DraftBound,
        Stage::College => {
            let dy = public::draft_year(w);
            if seasons_after(w, i) == 0 {
                if season_done(w, i) { Road::DraftBound } else { Road::LastSeason }
            } else if public::old_enough(p, dy) {
                if public::Window::of(w).undecided(w, i) { Road::Deciding } else { Road::Returning }
            } else {
                Road::College
            }
        }
        Stage::Pro => Road::Pro,
        _ => Road::Out,
    }
}

/// The scouts' word on him in rounds, as a player hears it through his
/// school (the draft outlook's own words), once December's reads are out
/// and until the draft. None before, or with no read.
pub fn scouts_word(w: &World, i: usize) -> Option<&'static str> {
    let p = &w.people[i];
    let before_draft = w.today <= w.dates.draft[2].date;
    let reads_out = before_draft || w.today > w.dates.fbs_regular_end;
    if !reads_out {
        return None;
    }
    // hidden: the league's read gives a word for the round, never its
    // grade.
    let r = p.cal.draft_read?;
    Some(match r.round {
        1 => "a first-round pick",
        2..=3 => "a day-two pick, the second or third round",
        4..=7 => "a day-three pick, somewhere in rounds four to seven",
        _ => "likely undrafted: a free agent after the draft",
    })
}

/// Who the words are about: the man himself, a family's son ("your son",
/// "your grandson", "the young man you train", `channels::son_word`), or
/// an agent's client (lane WA2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Voice {
    You,
    Son(&'static str),
    Client,
}

impl Voice {
    fn are(self) -> String {
        match self {
            Voice::You => "You're".into(),
            Voice::Son(x) => format!("{} is", upper_first(x)),
            Voice::Client => "Your client is".into(),
        }
    }
    fn have(self) -> &'static str {
        match self {
            Voice::You => "You have",
            _ => "He has",
        }
    }
    fn your(self) -> &'static str {
        match self {
            Voice::You => "your",
            _ => "his",
        }
    }
    fn subj(self) -> &'static str {
        match self {
            Voice::You => "you",
            _ => "he",
        }
    }
    /// The man as the object: "you", "your son", "your client".
    fn obj(self) -> &'static str {
        match self {
            Voice::You => "you",
            Voice::Son(x) => x,
            Voice::Client => "your client",
        }
    }
    /// Whose offers: "Your", "Your son's", "Your client's" ("His" for the
    /// young man a trainer or a guardian speaks for).
    fn whose(self) -> String {
        match self {
            Voice::You => "Your".into(),
            Voice::Son(x) if x.starts_with("your ") => format!("{}'s", upper_first(x)),
            Voice::Son(_) => "His".into(),
            Voice::Client => "Your client's".into(),
        }
    }
    /// The family's home: his own, or the parent's too.
    fn home(self) -> &'static str {
        match self {
            Voice::Client => "his home",
            _ => "your home",
        }
    }
}

/// His own choice about the draft in words, in an Open development career:
/// where he leans while he can still declare, why he came back or went once
/// he has chosen. None for a man with no choice, or before he has weighed it.
fn draft_lean(w: &World, i: usize, v: Voice, road: Road) -> Option<String> {
    let p = &w.people[i];
    scouts_word(w, i)?;
    if !w.open_development() || seasons_after(w, i) == 0 {
        return None;
    }
    let goes = p.cal.declare_plan?;
    let you = v == Voice::You;
    let why = crate::world::early_entry::reason(w, i, you)?;
    let (is, has) = if you { ("you're", "you") } else { ("he's", "he") };
    Some(match road {
        Road::Deciding => format!(
            "About the draft {is} leaning toward {}, and what weighs most is {why}. It isn't said and done until {has} {} or the day passes: asked about it, that's the reason, in {} own words, never another one",
            if goes { "going" } else { "another year of college" },
            if you { "declare" } else { "declares" },
            v.your()
        ),
        Road::Returning if !goes => format!("What weighed most in coming back instead of declaring: {why}"),
        Road::DraftBound if goes => format!("What weighed most in declaring early: {why}"),
        _ => return None,
    })
}

fn seasons(n: u32) -> String {
    match n {
        1 => "one season".into(),
        n => format!("{n} seasons"),
    }
}

/// A player's own situation in words (`Voice::You`), or his parent's view of
/// it (`Voice::Son`).
fn player(w: &World, i: usize, v: Voice) -> Vec<String> {
    let p = &w.people[i];
    let mut out = Vec::new();
    let road = road(w, i);
    let dy = public::draft_year(w);
    let class = facts::class_words(w, i);
    match road {
        Road::HighSchool => {
            let school = w.high_schools.get(p.hs).map(|_| w.school_name(p.hs).to_string()).unwrap_or_default();
            // A high school class said as one, and when he'd get to college:
            // "a junior at Muskego" read as a college junior who faces the
            // coach's depth chart this fall (Cain 2026-12-20).
            out.push(if school.is_empty() {
                format!("{} a high school {class}", v.are())
            } else {
                format!("{} a high school {class} at {school}", v.are())
            });
            out.push(format!(
                "{} first college season would be the {} season, after {} finishes high school",
                upper_first(v.your()),
                p.class_of,
                v.subj()
            ));
            if let Some(s) = &p.cal.signed {
                out.push(format!("{} signed with {}", v.subj_cap(), w.program_name(s.program)));
            } else {
                if let Some((c, _, walk_on)) = p.cal.commit {
                    out.push(format!(
                        "{} committed to {}{}",
                        v.subj_cap(),
                        w.program_name(c),
                        if walk_on { " as a walk-on" } else { "" }
                    ));
                }
                // His real standing (talk arguments item 7): his ranking,
                // each offer by school and level, and the coach's school
                // against the best of them.
                out.extend(recruitment(w, i, v));
            }
        }
        Road::College | Road::Deciding | Road::Returning | Road::LastSeason | Road::DraftBound => {
            let school = p.college.map(|c| w.program_name(c).to_string()).unwrap_or_default();
            if !school.is_empty() {
                out.push(format!("{} a {class} at {school}", v.are()));
            }
            // How he pays for school (Cain 2026-12-19: a senior walk-on
            // offered a scholarship answered "I'm already on scholarship").
            out.extend(aid_words(w, i, v));
            let after = seasons_after(w, i);
            match road {
                Road::DraftBound if p.stage == Stage::Declared => out.push(format!(
                    "{} declared for the {dy} NFL draft: {} college career is over, so there's no transfer and no coming back",
                    v.have(),
                    v.your()
                )),
                Road::DraftBound => out.push(format!(
                    "{} college eligibility is used up and {} played {} last college game: {} college career is over, so there's no transfer and no coming back. The {dy} NFL draft is next",
                    upper_first(v.your()),
                    if v == Voice::You { "you've" } else { "he's" },
                    v.your(),
                    v.your()
                )),
                Road::LastSeason => out.push(format!(
                    "This is {} last college season: {} no eligibility after it, so there's no transfer and no coming back. The {dy} NFL draft comes after it",
                    v.your(),
                    if v == Voice::You { "you have" } else { "he has" }
                )),
                Road::Deciding => {
                    let deadline = public::Window::of(w).decides_by(w, i);
                    out.push(format!(
                        "{} {} of college eligibility left after this one, and {} eligible for the {dy} NFL draft: {} can declare by {} or come back",
                        v.have(),
                        seasons(after),
                        if v == Voice::You { "you're" } else { "he's" },
                        v.subj(),
                        claims_date(deadline)
                    ));
                }
                Road::Returning => out.push(format!(
                    "{} coming back for another college season: the deadline to declare for the draft passed. {} {} left after this one",
                    if v == Voice::You { "You're" } else { "He's" },
                    v.have(),
                    seasons(after)
                )),
                _ => out.push(format!("{} {} of college eligibility left after this one", v.have(), seasons(after))),
            }
            if road.draft_near()
                && let Some(word) = scouts_word(w, i)
            {
                out.push(format!(
                    "What {} {} from the NFL scouts through the school: {word}",
                    v.subj(),
                    if v == Voice::You { "hear" } else { "hears" }
                ));
            }
            // Which way he leans and what weighs most: his own reason, so what
            // he says about the draft is what he will do (2026-12-30).
            if road != Road::College
                && let Some(x) = draft_lean(w, i, v, road)
            {
                out.push(x);
            }
            // The public boards, which anyone can read (item 7).
            if road.draft_near()
                && let Some(x) = boards(w, i, v)
            {
                out.push(x);
            }
            if p.cal.portal.is_some() && !road.college_ends() {
                out.push(format!("{} in the transfer portal", v.are()));
                // Who would take him, and at what level (item 7).
                out.extend(portal_market(w, i, v));
            }
            // The transfer window around it (`year::portal`).
            out.extend(super::year::portal(
                w,
                i,
                if v == Voice::You { super::year::Who::You } else { super::year::Who::Son },
            ));
            out.extend(crate::world::bowl_talk::words(w, p.player.id, &v.are(), v.your()));
            if p.cal.opted_out {
                out.push(format!("{} opted out of the bowl game to get ready for the draft", v.have()));
            }
        }
        Road::Pro => {
            if let Some(c) = &p.pro {
                let club = c.team.map(|t| w.nfl_team_name(t)).unwrap_or_default();
                let yrs = c.seasons.len();
                let when = match yrs {
                    0 => "a rookie".to_string(),
                    n => format!("in {} {} NFL season", v.your(), ordinal(n + 1)),
                };
                match (club.is_empty(), c.status) {
                    (true, _) | (_, crate::world::pro::Status::FreeAgent) => {
                        out.push(format!("{} a free agent, {when}, looking for a club", v.are()))
                    }
                    (false, crate::world::pro::Status::PracticeSquad) => {
                        out.push(format!("{} on {club}'s practice squad, {when}", v.are()))
                    }
                    (false, crate::world::pro::Status::Reserve) => {
                        out.push(format!("{} on {club}'s injured reserve, {when}", v.are()))
                    }
                    (false, _) => out.push(format!("{} with {club}, {when}", v.are())),
                }
                if let Some(k) = &c.contract
                    && let Some(last) = k.years.last().map(|y| y.year)
                {
                    let league_year = w.year;
                    if last <= league_year {
                        out.push(format!(
                            "{} contract ends after this season: free agency is next",
                            upper_first(v.your())
                        ));
                    } else {
                        out.push(format!("{} contract runs through the {last} season", upper_first(v.your())));
                    }
                }
            }
        }
        Road::Out => {}
    }
    // His place on the team as he sees it: this season's practice weeks and
    // games, else what he did last season (the talks audit, 2026-11-16: a
    // DT in the offseason asked where he stood on the depth chart, then "do
    // I have a real role?" right after "you're my first pick at DT").
    // Out of season his place is what he saw last, dated, and when it gets
    // set again (`year::place_off`; Cain 2026-11-18: "he's asking for proof
    // while we're in fucking january").
    let who = if v == Voice::You { super::year::Who::You } else { super::year::Who::Son };
    let off = if matches!(p.stage, Stage::College | Stage::Pro | Stage::HighSchool) && !matches!(road, Road::DraftBound)
    {
        super::year::place_off(w, i, who)
    } else {
        None
    };
    if let Some(words) = off {
        out.extend(words);
    } else if matches!(p.stage, Stage::College | Stage::Pro | Stage::HighSchool) && !matches!(road, Road::DraftBound) {
        match folk::seen::first_now(w, i) {
            Some(true) => out.push(format!("{} with the starters this season", v.are())),
            Some(false) => out.push(format!("{} not a starter right now", v.are())),
            None => out.extend(last_role(w, i, v)),
        }
    }
    out.extend(mate_pay(w, i, v));
    // His record (Cain's Jalen Brooks talk, 2026-12-16): the trouble on his
    // own story, past and present, which he knows and the coach can see. A
    // card without it left the voice to guess, and asked about a season he
    // sat, it guessed a denial.
    if let Some(r) = crate::world::folk::claims::record::words(w, i, v == Voice::You) {
        out.push(format!(
            "{} record: {r}. It's on the record and the coach can see it: asked about it, you never deny it, though you may not want to dwell on it",
            upper_first(v.your())
        ));
    }
    // What your people noticed about him lately, a skipped lift or class
    // (Cain 2026-12-25: a player who missed a lift said he was there).
    out.extend(match v {
        Voice::You => folk::noticed::yours(w, i),
        _ => folk::noticed::on_him(w, i, v.obj()),
    });
    // An injury he knows he has.
    let chart = super::super::office::doctor::chart(w, i);
    if chart.hurt() {
        let weeks = chart.days.div_ceil(7).max(1);
        out.push(format!("{} hurt right now, out about {} week{}", v.are(), weeks, if weeks == 1 { "" } else { "s" }));
    }
    out
}

/// What he has heard a teammate on your team makes, when it bothers him
/// (`folk::mate_pay`): the man, who he is on the team and the number as it
/// reached him, never the books.
fn mate_pay(w: &World, i: usize, v: Voice) -> Option<String> {
    let team = folk::Team::seat(w).filter(|&t| folk::claims::team_of(w, i) == Some(t))?;
    let h = *folk::mate_pay::room(w, team).get(&i)?;
    let q = &w.people[h.mate];
    let makes = crate::world::folk::persona::terms::money_words(h.makes);
    let you = v == Voice::You;
    let heard = if q.stage == Stage::Pro {
        format!("{} makes about {makes} a year on the same team, and everyone can look it up", q.name)
    } else {
        format!(
            "{} heard that {}, {} {}, {}, makes about {makes} a year here: word in the locker room, not a number {} seen",
            v.subj_cap(),
            q.name,
            folk::a_an(&folk::facts::class_words(w, h.mate)),
            folk::facts::class_words(w, h.mate),
            folk::facts::role_words(q.last_role),
            if you { "you've" } else { "he's" },
        )
    };
    Some(if you {
        format!("{heard}. It bothers you: next to him you think you've earned more than you're paid")
    } else {
        format!("{heard}. It bothers him: next to that man he thinks he's earned more than he's paid")
    })
}

/// How a college player pays for school, as he knows it: on an athletic
/// scholarship, a walk-on paying his own way (a designated one of the
/// House settlement outside the roster limit while he does), a service
/// academy's cadet, or at a school that gives no athletic aid. None away
/// from a college roster.
fn aid_words(w: &World, i: usize, v: Voice) -> Option<String> {
    let p = &w.people[i];
    let prog = w.programs.get(p.college?)?;
    if p.stage != Stage::College {
        return None;
    }
    // A service academy pays every cadet's way, football or not, for his
    // years of service after: nobody there is on a scholarship or a walk-on.
    if crate::world::ncaa::aid(prog, w.dates.season) == crate::world::ncaa::Aid::Academy {
        let who = if prog.real_name == "Navy" { "midshipman" } else { "cadet" };
        return Some(format!(
            "{} a {who}: the academy pays {} way, as it pays every {who}'s, for {} years of service after, so nobody on the team is on an athletic scholarship",
            v.are(),
            v.your(),
            v.your()
        ));
    }
    let athletic = prog.division != crate::world::data::Division::D3
        && crate::world::ncaa::aid(prog, w.dates.season) == crate::world::ncaa::Aid::Athletic;
    if !athletic {
        return Some(format!(
            "{} school gives no athletic scholarships, so nobody on the team is on one",
            upper_first(v.your())
        ));
    }
    if !p.walk_on {
        return Some(format!("{} on an athletic scholarship", v.are()));
    }
    debug_assert!(pays_own_way(w, i));
    let mut x = format!(
        "{} a walk-on: no athletic scholarship, {} own way through school. A head coach can put a walk-on on scholarship any day",
        v.are(),
        if v == Voice::You { "you pay your" } else { "he pays his" }
    );
    if p.designated {
        x.push_str(&format!(
            ". {} one of the school's designated players under the House settlement: {} no place under the roster limit, on scholarship or not",
            v.are(),
            if v == Voice::You { "you take" } else { "he takes" }
        ));
    }
    // What a scholarship means to him and whether he'd say so (walk-on gap
    // W3): his own feeling, never told to his family's or agent's card.
    let promised = super::super::wanting::met(
        w,
        super::super::Them::Player(p.player.id),
        super::super::wants::WantKind::Scholarship,
    );
    if v == Voice::You && !promised {
        x.push_str(". ");
        x.push_str(if super::super::wanting::raises_scholarship(w, i, false) {
            "A scholarship is on your mind, and today you've got the nerve to bring it up"
        } else {
            "You'd love to be put on one, but you keep that to yourself: a walk-on earns it and waits to be told"
        });
    }
    Some(x)
}

/// A college walk-on paying his own way at a school that gives athletic
/// scholarships, so one is his to earn (walk-on gap W3). Not a service
/// academy's cadet, nor anyone at a school with no athletic aid.
pub fn pays_own_way(w: &World, i: usize) -> bool {
    let p = &w.people[i];
    let Some(prog) = p.college.and_then(|j| w.programs.get(j)) else { return false };
    p.stage == Stage::College
        && p.walk_on
        && !crate::world::program::SERVICE_ACADEMIES.contains(&prog.real_name.as_str())
        && prog.division != crate::world::data::Division::D3
        && crate::world::ncaa::aid(prog, w.dates.season) == crate::world::ncaa::Aid::Athletic
}

// ---------------------------------------------------------------------------
// Real standing (talk arguments item 7, lane WA2). Sizes proposed, not
// confirmed.

/// The most offers named one by one; the rest are counted.
pub const OFFERS_NAMED: usize = 5;

/// The coach's own school when he coaches college (head coach or
/// assistant): the school whose offer the card weighs against the rest.
fn college_seat(w: &World) -> Option<usize> {
    w.seat_college().filter(|&j| j < w.programs.len())
}

/// A school's level as a recruit's family says it: Power 4 and its
/// conference, Group of 5 and its conference, FCS, Division II, the NAIA,
/// Division III or junior college.
pub fn level_words(w: &World, k: usize) -> String {
    use crate::world::data::Division;
    let pr = &w.programs[k];
    let conf = w.conference_name(&pr.conference);
    match pr.division {
        Division::FBS if pr.power_conference(w.year) && pr.conference == "Independent" => "Power 4, independent".into(),
        Division::FBS if pr.power_conference(w.year) => format!("Power 4, {conf}"),
        Division::FBS if pr.conference == "Independent" => "FBS, independent".into(),
        Division::FBS => format!("Group of 5, {conf}"),
        Division::FCS => format!("FCS, {conf}"),
        Division::D2 => "Division II".into(),
        Division::NAIA => "NAIA".into(),
        Division::D3 => "Division III".into(),
        Division::JUCO => "junior college".into(),
    }
}

/// What a school has done to land him, as he sees it: the most a school
/// does first (an official visit, its head coach in his home, an
/// unofficial visit, its staff at his school). None when the offer is all.
fn push_words(w: &World, i: usize, k: usize, v: Voice) -> Option<String> {
    use crate::world::Visit;
    let visits = &w.people[i].cal.visits;
    let had = |kind: Visit, past: bool| visits.iter().any(|x| x.0 == k && x.2 == kind && (x.1 <= w.today) == past);
    Some(if had(Visit::Official, true) {
        "an official visit taken".into()
    } else if had(Visit::Official, false) {
        "an official visit set".into()
    } else if had(Visit::Home, true) {
        format!("its head coach came to {}", v.home())
    } else if had(Visit::Unofficial, true) {
        "an unofficial visit".into()
    } else if had(Visit::DropIn, true) {
        format!("its staff came to watch {} at school", if v == Voice::You { "you" } else { "him" })
    } else {
        return None;
    })
}

/// A list of schools with their levels and what each has done, the best
/// name first, the rest counted.
fn schools_list(w: &World, i: usize, mut schools: Vec<usize>, v: Voice) -> String {
    schools.sort_by(|&a, &b| w.programs[b].prestige.same_cmp(&w.programs[a].prestige).then(a.cmp(&b)));
    let named: Vec<String> = schools
        .iter()
        .take(OFFERS_NAMED)
        .map(|&k| {
            let push = push_words(w, i, k, v).map(|x| format!("; {x}")).unwrap_or_default();
            format!("{} ({}{push})", w.program_name(k), level_words(w, k))
        })
        .collect();
    let rest = schools.len().saturating_sub(OFFERS_NAMED);
    let list = match named.len() {
        0 => String::new(),
        1 => named[0].clone(),
        n => format!("{} and {}", named[..n - 1].join(", "), named[n - 1]),
    };
    if rest > 0 { format!("{list}, and {rest} more") } else { list }
}

/// His ranking as the services publish it: his stars, his place in the
/// class nationally and at his spot, or unranked.
fn ranking(w: &World, i: usize, v: Voice) -> String {
    use crate::world::folk::claims::words::spot;
    let p = &w.people[i];
    let at = spot(p.player.position);
    if p.stars == 0 {
        return format!(
            "The recruiting services haven't ranked {}: {} unranked",
            v.obj(),
            match v {
                Voice::You => "you're",
                _ => "he's",
            }
        );
    }
    let word = ["", "one", "two", "three", "four", "five"][p.stars.min(5) as usize];
    let mut out = format!("{} a {word}-star {at}", v.are());
    if let Some(r) = crate::world::scouting::services::class_ranks(w, p.class_of) {
        let (mut nat, mut pos) = (0usize, 0usize);
        // Counted as the claim check counts (`claims::check::recruit`,
        // `ranking`): a kid who has left the world holds no place.
        for &x in &r.ids {
            let Some(k) = folk::person(w, x) else { continue };
            nat += 1;
            if w.people[k].player.position == p.player.position {
                pos += 1;
            }
            if x == p.player.id {
                out.push_str(&format!(": No. {nat} in the class nationally and No. {pos} at {at}"));
                break;
            }
        }
    }
    out
}

/// His recruitment as he knows it (item 7): his ranking, his offers by
/// school and level, and where the coach's school stands against the best
/// of them, by `pitch::reach`. Before this the card said "3 college
/// offers", and a parent with an unranked son and one offer could talk
/// like a five-star's.
fn recruitment(w: &World, i: usize, v: Voice) -> Vec<String> {
    use crate::world::folk::pitch::{Reach, reach};
    let p = &w.people[i];
    let mut out = vec![ranking(w, i, v)];
    // Where he and his family put different schools first (`family_say`).
    if let Some(s) = crate::world::family_say::split(w, i) {
        let n = p.name.split_whitespace().next().unwrap_or("your son");
        match v {
            Voice::You => out.push(s.his_words(w, i)),
            Voice::Son(_) => out.push(s.their_words(w, i, n)),
            Voice::Client => {}
        }
    }
    let j = college_seat(w);
    let mut offers: Vec<usize> = p
        .cal
        .offers
        .iter()
        .copied()
        .chain(p.cal.early_offers.iter().map(|o| o.0))
        .filter(|&k| k < w.programs.len())
        .collect();
    offers.sort_unstable();
    offers.dedup();
    let yours =
        j.is_some_and(|j| offers.contains(&j) || crate::world::front_office::college::offered_here(w, p.player.id));
    let others: Vec<usize> = offers.into_iter().filter(|&k| Some(k) != j).collect();
    let committed = p.cal.commit.is_some();
    if others.is_empty() && !yours {
        // No offers is a fact of his recruitment too: without it the voice
        // played a quarterback nobody had offered as one with his pick of
        // schools (Cain 2026-11-22).
        out.push(format!("{} no college offers yet", v.have()));
    } else if !others.is_empty() {
        let n = others.len();
        let other = if yours { " other" } else { "" };
        let open = if committed {
            String::new()
        } else {
            format!(", and {} committed anywhere yet", if v == Voice::You { "you haven't" } else { "he hasn't" })
        };
        let count = if n == 1 { "one".to_string() } else { n.to_string() };
        out.push(format!(
            "{} {count}{other} college offer{} {}{open}",
            v.whose(),
            if n == 1 { " is from" } else { "s are from" },
            schools_list(w, i, others.clone(), v)
        ));
    }
    out.extend(days(w, i, v));
    let Some(j) = j else { return out };
    let school = w.program_name(j);
    let best = others.iter().copied().max_by(|&a, &b| w.programs[a].prestige.same_cmp(&w.programs[b].prestige));
    let your = v.your();
    out.push(match (yours, reach(w, i, j, false), best) {
        (true, _, None) => {
            format!("{school}'s offer is the only one {} {}", v.subj(), if v == Voice::You { "have" } else { "has" })
        }
        (true, Reach::Step, _) => format!("{school}'s offer is {your} best, a clear step above the rest"),
        (true, Reach::Level, _) => format!("{school}'s offer stands with {your} best ones"),
        (true, Reach::Below, Some(b)) => {
            format!("{school}'s offer isn't {your} best: {} is a clear step above it", w.program_name(b))
        }
        (false, _, None) => format!("{school} hasn't offered {}: its offer would be {your} first", v.obj()),
        (false, Reach::Step, _) => format!(
            "{school} hasn't offered {}: its offer would be a clear step above every one {} {}",
            v.obj(),
            v.subj(),
            if v == Voice::You { "hold" } else { "holds" }
        ),
        (false, Reach::Level, _) => {
            format!("{school} hasn't offered {}: it stands about level with {your} best offers", v.obj())
        }
        (false, Reach::Below, Some(b)) => format!(
            "{school} hasn't offered {}, and {your} best offers are a clear step above it ({} among them)",
            v.obj(),
            w.program_name(b)
        ),
    });
    out
}

/// Days a place or a number that went with its day stays on his mind, and a
/// yes given on one.
const DAY_FRESH: i32 = 45;

/// The days schools put on him (exploding offers, `world::deadlines`): the
/// ones running, the coach's own first, with what ends on them and which way
/// he leans as it stands; then what a day just past left him with. Before
/// this a recruit with four days left at another school talked as if he had
/// all year.
fn days(w: &World, i: usize, v: Voice) -> Vec<String> {
    use crate::world::deadlines::{self, Deadline, State};
    let id = w.people[i].player.id;
    let mine = college_seat(w);
    let (you, your, obj) = (v == Voice::You, v.your(), v.obj());
    let mut of: Vec<&Deadline> = w.deadlines.of(id).iter().collect();
    of.sort_by_key(|x| (!x.open(), Some(x.prog) != mine, x.by, x.prog));
    let mut out = Vec::new();
    for x in of {
        let school = w.program_name(x.prog);
        let own = mine == Some(x.prog);
        let by = claims_date(x.by);
        if let Some(d) = x.ended() {
            if d.days_to(w.today) > DAY_FRESH {
                continue;
            }
            let on = claims_date(d);
            let let_pass = if you { "you let" } else { "he let" };
            out.push(match x.state {
                State::Gone(_) if x.is_extra() => {
                    format!("{school}'s better offer went back on {on}, when {let_pass} its day pass")
                }
                State::Gone(_) if own && crate::world::front_office::college::offered_here(w, id) => {
                    format!("{school} gave {your} place away on {on}, when {let_pass} its day pass, and has offered {obj} again since")
                }
                State::Gone(_) => format!("{school} gave {your} place away on {on}, when {let_pass} its day pass"),
                State::Slid(_) if !own => format!("{school}'s day passed on {on}, and its offer is still there"),
                State::Yes(_) if x.soft >= 0.3 && w.people[i].cal.commit.is_some_and(|c| c.0 == x.prog) => format!(
                    "{} {your} word to {school} with its day running out, sooner than {} would have chosen",
                    if you { "You gave" } else { "He gave" },
                    v.subj()
                ),
                _ => continue,
            });
            continue;
        }
        let mut words = match (x.is_extra(), own) {
            (false, _) => format!(
                "{school} gave {obj} until {by} to commit: after that day {your} place there goes to another recruit"
            ),
            (true, true) => {
                format!("{school}'s better offer to {obj} is good until {by}: after that it goes back to what it was")
            }
            (true, false) => format!("{school}'s best number for {obj} is good until {by}: after that it goes down"),
        };
        if own && deadlines::yours::waits(w, x) {
            words.push_str(if you {
                ". You asked for more time and have no answer yet"
            } else {
                ". You asked for more time for him and have no answer yet"
            });
        } else if own && x.stands {
            words.push_str(". You asked for more time, and the coach told you the day stands");
        } else if x.more > 0 {
            words.push_str(if x.more == 1 { ". It was moved back once" } else { ". It was moved back more than once" });
        }
        let read = if own { deadlines::yours::weigh(w, i, x) } else { deadlines::weigh(w, i, x) };
        if let Some(r) = read {
            let would = if you { "you'd" } else { "he'd" };
            words.push_str(&if !r.yes() {
                format!(". As it stands {would} let that day pass")
            } else if own {
                format!(
                    ". As it stands {would} say yes by then, but {} it before the day",
                    if you { "you don't promise" } else { "he doesn't promise" }
                )
            } else {
                format!(". As it stands {would} say yes to {school} by then")
            });
        }
        out.push(words);
    }
    out
}

/// A transfer's market as he can see it (item 7): the schools after him
/// in the portal, by school and level, or none yet.
fn portal_market(w: &World, i: usize, v: Voice) -> Vec<String> {
    let j = college_seat(w);
    let after: Vec<usize> = crate::world::front_office::portal::race(w, i)
        .into_iter()
        .map(|r| r.0)
        .filter(|&k| k < w.programs.len() && Some(k) != j)
        .collect();
    if after.is_empty() {
        return vec![format!("No other school has come after {} in the portal yet", v.obj())];
    }
    let n = after.len();
    vec![format!(
        "{} after {} in the portal: {}",
        if n == 1 { "One school is".to_string() } else { format!("{n} schools are") },
        v.obj(),
        schools_list(w, i, after, v)
    )]
}

/// The public boards' read of him for the coming draft (item 7): his place
/// in the consensus top 50 the desks publish, or outside it. None before
/// the boards are out or when he isn't on the public's list.
fn boards(w: &World, i: usize, v: Voice) -> Option<String> {
    let id = w.people[i].player.id;
    let top = public::consensus(w)?;
    let on = public::is_prospect(w, i);
    Some(match top.iter().position(|&x| x == id) {
        Some(k) => format!("The public draft boards have {} No. {} in their consensus top 50", v.obj(), k + 1),
        None if on => format!("The public draft boards don't have {} in their consensus top 50", v.obj()),
        None => return None,
    })
}

/// What he did last season, when nothing this season shows him his place
/// yet: the last thing he saw.
fn last_role(w: &World, i: usize, v: Voice) -> Option<String> {
    let p = &w.people[i];
    let you = v == Voice::You;
    if p.stage == Stage::College && p.college_seasons == 0 {
        return Some(format!(
            "{} played a college snap yet: nobody's place for this season is set until practice starts",
            if you { "You haven't" } else { "He hasn't" }
        ));
    }
    let did = match p.last_role? {
        PlayingTime::Starter => "started",
        PlayingTime::Rotation => "played in the rotation, not as a starter",
        PlayingTime::Backup if you => "were a backup",
        PlayingTime::Backup => "was a backup",
        PlayingTime::Redshirt => "redshirted",
        PlayingTime::PracticeSquad if you => "were on the practice squad",
        PlayingTime::PracticeSquad => "was on the practice squad",
        PlayingTime::Unsigned => return None,
    };
    Some(format!("Last season {} {did}. Nobody's place for this season is set until practice starts", v.subj()))
}

impl Voice {
    fn subj_cap(self) -> &'static str {
        match self {
            Voice::You => "You've",
            _ => "He's",
        }
    }
}

fn ordinal(n: usize) -> String {
    let suf = match (n % 10, n % 100) {
        (1, x) if x != 11 => "st",
        (2, x) if x != 12 => "nd",
        (3, x) if x != 13 => "rd",
        _ => "th",
    };
    format!("{n}{suf}")
}

fn claims_date(d: crate::calendar::Date) -> String {
    folk::claims::words::date_words(d)
}

/// Your boss's own place, in his terms: he runs the program you coach, sets
/// your goals, holds the budget and judges you at the review. How the team
/// has done under you is on the card with your history (`between`).
fn boss(w: &World) -> Vec<String> {
    if Team::seat(w).is_none() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let you = folk::scene::your_name(w);
    out.push(format!(
        "You're {you}'s boss: he coaches for you. You set his goals each season, you hold the budget, and you judge him at the season's review. You never ask him what he's judged on: you're the one who judges him"
    ));
    // The team's record under you is on the card with your history
    // together (`between`).
    out
}

/// Where the man across stands, as whoever speaks for him knows it (talk
/// arguments item 6, lane WA2): his own words when he speaks, his family's
/// ("your son"), his agent's ("your client").
pub fn spoken(w: &World, speaker: Them, him: Them) -> Vec<String> {
    match (speaker, him) {
        (Them::Agent(_), Them::Player(id)) => {
            folk::person(w, id).map(|i| player(w, i, Voice::Client)).unwrap_or_default()
        }
        _ => words(w, speaker),
    }
}

/// What your player does on his own in an open career, and why, as he
/// knows it himself.
fn own_hours(w: &World, i: usize) -> Option<String> {
    use crate::training::{hours::in_words, room};
    let own = crate::training::seat::hours_of(w, i)?;
    let room = room::movers(w).into_iter().find(|m| m.man == i).map_or("", |m| match m.lifts {
        true => ". The others in your room see you there first and stay longer because of it",
        false => ". The others in your room see you start without doing more, and do less themselves",
    });
    Some(format!(
        "On your own, beside what the team has you do, you put in about {} hours a week (film at night, work after practice). Most players at your level do about {}{room}",
        in_words(own.hours()),
        in_words(own.typical)
    ))
}

/// Where the man across stands, in the second person, for the voice's card
/// ("Where you stand"). Empty for a man whose situation the card already
/// carries (a coach of yours makes his case from `stakes::case_facts`).
pub fn words(w: &World, him: Them) -> Vec<String> {
    match him {
        Them::Player(id) => folk::person(w, id)
            .map(|i| {
                let mut out = player(w, i, Voice::You);
                out.extend(own_hours(w, i));
                out
            })
            .unwrap_or_default(),
        Them::Kin(id, k) => folk::person(w, id)
            .map(|i| player(w, i, Voice::Son(super::channels::son_word(w, i, k))))
            .unwrap_or_default(),
        _ if makeup::kind(w, him) == Kind::Boss => boss(w),
        _ => Vec::new(),
    }
}
