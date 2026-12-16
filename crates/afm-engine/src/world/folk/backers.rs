//! Booster promises that can be broken (talk facts lane L8, item 17; the
//! design's section 9, "Boosters"). A promise to a booster (takeover item
//! 14) is held to a real test of what he wanted, and each test is a thing
//! you do or don't do:
//!
//! - Access: his pass is tested the first time he crosses the line in a
//!   season (in the locker room after a loss): pull it and the promise is
//!   broken; keep him and the room sees it.
//! - A say in hires: the coordinators you hire must meet him first (a
//!   pick in the interview); hire one he never met and it breaks that day.
//! - A say on a player: the local kid he named gets a real look (games or
//!   a start) by the promise's day.
//! - His old high school: its best prospect in each class hears from you.
//! - His name on a building: when your boss grants a facility, you back
//!   his name or leave it to the AD.
//! - A clean program: no arrest of your players since you promised.
//! - Beating the rival, winning now and NIL deals keep the tests they had
//!   (`boss::want_met`).
//!
//! Broken, it costs his trust (`talks::settle_word`, as before), and he
//! takes it to your boss and cuts what he gives (`broken`). A big giver's
//! walking away is the collective's yearly read (`boss::booster_push`).
//! Sizes are Claude's (proposed, not confirmed).

use super::cast::{self, Cast, CastRef, Want};
use super::scene::{self, Kind, Scene, Who};
use super::talks::{PromiseKind, PromiseTo};
use super::{Team, player_link};
use crate::calendar::date_text;
use crate::calendar::{Date, Level, Loudness};
use crate::player::PlayingTime;
use crate::world::pronoun::Pro;
use crate::world::{Stage, World};

/// Your boss's trust when a big giver tells him you broke your word to
/// him (a smaller giver: `BOSS_HEARS_SMALL`), times `MEDDLER_HEARS` for a
/// meddler (meddling 14 or more).
pub const BOSS_HEARS: f32 = -0.04;
pub const BOSS_HEARS_SMALL: f32 = -0.02;
pub const MEDDLER_HEARS: f32 = 1.5;
/// The share of his yearly gift a booster you broke your word to stops
/// giving to the collective (the same share an NIL promise added).
pub const GIFT_CUT: f64 = 0.15;
/// A real look for his kid: this many games for you this season, or a
/// start.
pub const KID_GAMES: u32 = 4;
/// The odds a booster with a pass crosses the line after a loss: 0.2 at
/// meddling 10, 0.06 a point more, 0.05 to 0.6; once a season.
pub const CROSS_BASE: f64 = 0.2;
pub const CROSS_PER: f64 = 0.06;
/// The room when you let a booster stay in the locker room (each player's
/// trust), and when you pull his pass or put him in his place.
pub const ROOM_LET_GO: f32 = -0.01;
pub const ROOM_PULLED: f32 = 0.006;
pub const ROOM_TALKED: f32 = 0.003;
/// His trust when you tell him the locker room is off limits.
pub const TALKED_TO: f32 = -0.04;
/// Your boss's trust when you back a booster's name on his building (the
/// naming is his to sell), and when you leave it to him.
pub const NAME_PUSHED: f32 = -0.02;
pub const NAME_LEFT: f32 = 0.01;

/// What your booster promises hang on.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Book {
    /// The local kid a booster wants a real look for: (his key, player id).
    pub kid: Vec<(u64, u32)>,
    /// Coordinator candidates a booster met before you hired them.
    pub met: Vec<usize>,
    /// Seasons a booster's pass was tested: (his key, season).
    pub tested: Vec<(u64, i32)>,
    /// The coach a booster who wants a say in hires has followed for
    /// years and pushes you to interview: (his key, coach index).
    pub coach: Vec<(u64, usize)>,
}

/// `Scene.b` of a booster's pass put to the test (a takeover booster
/// meeting keeps 0).
pub const PASS_TEST: u64 = 7;
/// `Scene.b` of the facility's naming, asked at the boss's meeting.
pub const NAMING: u32 = 150;

/// An open promise to a booster of yours for a want.
fn open_promise(w: &World, want: Want) -> Option<(usize, CastRef, u16)> {
    w.folk.promises.iter().enumerate().find_map(|(k, p)| match (p.to, p.kind) {
        (PromiseTo::Cast(r, term), PromiseKind::Booster(x)) if x == want && p.kept.is_none() => Some((k, r, term)),
        _ => None,
    })
}

/// The booster himself, if he still holds the job he held then.
fn backer(w: &World, r: CastRef, term: u16) -> Option<Cast> {
    let c = cast::get(w, r);
    (c.term == term).then_some(c)
}

/// Settles an open booster promise now, kept or broken, as the promise's
/// day would (`talks::check_promises`).
fn settle(w: &mut World, k: usize, kept: bool, why: &str) {
    let p = w.folk.promises[k].clone();
    w.folk.promises[k].kept = Some(kept);
    super::talks::settle_word(
        w,
        p.to,
        kept,
        if p.public { 2.0 } else { 1.0 },
        if kept { super::talks::Reason::PromiseKept } else { super::talks::Reason::PromiseBroken },
    );
    if !kept && let PromiseTo::Cast(r, term) = p.to {
        broken(w, r, term);
    }
    let text = format!(
        "{} the promise of {} you made to {} on {}: {why}",
        if kept { "You kept" } else { "You broke" },
        p.kind.words(),
        p.who,
        date_text(p.made)
    );
    super::note(w, "talk", "Your promises".into(), text.clone(), None);
    super::post_mine(w, w.today, Loudness::Small, false, "people: promise", &text);
}

/// What a broken promise costs beyond his trust: he takes it to your boss,
/// and gives less (`talks::check_promises` and `settle` call it).
pub(crate) fn broken(w: &mut World, r: CastRef, term: u16) {
    let Some(c) = backer(w, r, term) else { return };
    let Some(b) = c.booster.as_ref() else { return };
    let Some(team) = Team::seat(w) else { return };
    let size = if b.big { BOSS_HEARS } else { BOSS_HEARS_SMALL } * if c.meddling >= 14.0 { MEDDLER_HEARS } else { 1.0 };
    let boss = super::boss::boss(w, team);
    w.folk.mine.nudge(boss.key(), size);
    if let Team::College(p) = team
        && b.yearly > 0.0
    {
        let col = &mut w.programs[p].collective;
        col.budget = (col.budget - b.yearly * GIFT_CUT).max(0.0);
    }
}

/// Whether a booster's want is met on his promise's day (`talks::kept`).
/// The tests settled on the spot (his pass, a hire, the naming) leave
/// nothing to break by then.
pub(crate) fn kept(w: &World, to: PromiseTo, made: Date, want: Want) -> bool {
    let Some(team) = Team::seat(w) else { return true };
    match want {
        Want::Clean => clean_since(w, team, made),
        Want::SayOnPlayer => match to {
            PromiseTo::Cast(r, term) => kid_kept(w, team, r.key(term)),
            _ => true,
        },
        Want::OldSchool => match to {
            PromiseTo::Cast(r, term) => backer(w, r, term)
                .and_then(|c| c.booster.and_then(|b| b.old_school))
                .is_none_or(|h| old_school_kept(w, team, h, made)),
            _ => true,
        },
        Want::Access | Want::SayInHires | Want::Building => true,
        _ => super::boss::want_met(w, want),
    }
}

/// No case opened against your players since a day (an arrest you ruled on
/// counts even after he left).
fn clean_since(w: &World, team: Team, since: Date) -> bool {
    first_case(w, team, since).is_none()
}

/// The first case that breaks a clean program since a day: one opened
/// against a player on your roster, or an arrest you ruled on (which
/// counts even after he left). His player id, the day it opened and what
/// it is. Your ledger shows it where the promise stands (sanity check J5).
pub(crate) fn first_case(w: &World, team: Team, since: Date) -> Option<(u32, Date, String)> {
    let ids: Vec<u32> = team.roster(w).iter().map(|&i| w.people[i].player.id).collect();
    let c = &w.folk.courts;
    let cases = c
        .open
        .iter()
        .chain(c.closed.iter())
        .filter(|c| c.opened >= since && ids.contains(&c.id))
        .map(|c| (c.id, c.opened, c.what.clone()));
    let ruled = w.folk.rules.arrests.iter().filter(|r| r.case >= since).map(|r| (r.id, r.case, r.charge.clone()));
    cases.chain(ruled).min_by_key(|x| x.1)
}

/// The local kid a booster means: the best man on your roster from your
/// state who doesn't start (what anyone saw of him, `takeover::standing`).
pub fn kid(w: &World, team: Team) -> Option<usize> {
    let st = team.state(w)?;
    team.roster(w)
        .into_iter()
        .filter(|&i| w.people[i].home_state == st && !super::talks::is_starter(w, i))
        .max_by(|&a, &b| super::takeover::standing(w, a).total_cmp(&super::takeover::standing(w, b)))
}

/// Remembers the kid you promised a booster a look for.
pub(crate) fn promised_kid(w: &mut World, key: u64, id: u32) {
    w.folk.backers.kid.retain(|x| x.0 != key);
    w.folk.backers.kid.push((key, id));
}

/// The kid got his look: games or a start for you this season; gone on his
/// own (graduated, drafted, out of football) it holds; transferred or
/// dismissed, the booster blames you.
fn kid_kept(w: &World, team: Team, key: u64) -> bool {
    let Some(&(_, id)) = w.folk.backers.kid.iter().find(|x| x.0 == key) else { return true };
    let Some(i) = super::person(w, id) else { return true };
    if !team.roster(w).contains(&i) {
        let p = &w.people[i];
        return match team {
            Team::College(c) => {
                p.college.is_none_or(|x| x == c) && matches!(p.stage, Stage::Pro | Stage::Declared | Stage::Done)
            }
            _ => true,
        };
    }
    real_look(w, team, i)
}

/// A real look: `KID_GAMES` games or a start this season, or a starter's
/// or rotation role.
fn real_look(w: &World, team: Team, i: usize) -> bool {
    use crate::world::tally::Level as T;
    let id = w.people[i].player.id;
    let level = match team.level() {
        Level::Nfl => T::Nfl,
        Level::HighSchool => T::Hs,
        _ => T::College,
    };
    let line = w.tallies.players.get(level, id).filter(|_| w.tallies.season == w.dates.season);
    line.is_some_and(|s| s.games as u32 >= KID_GAMES || s.starts > 0)
        || matches!(w.people[i].last_role, Some(PlayingTime::Starter | PlayingTime::Rotation))
}

/// His old school's best prospect in each class since the promise heard
/// from you: a contact, an offer, or he signed with you. A school with no
/// prospect of three stars or more asks nothing.
fn old_school_kept(w: &World, team: Team, h: usize, made: Date) -> bool {
    let Team::College(p) = team else { return true };
    let mut best: Vec<(i32, usize)> = Vec::new();
    for (i, q) in w.people.iter().enumerate() {
        if q.hs != h || q.stars < 3 || q.class_of <= made.year() || q.class_of > w.year + 1 {
            continue;
        }
        match best.iter_mut().find(|x| x.0 == q.class_of) {
            Some(x) if w.people[x.1].stars < q.stars => x.1 = i,
            Some(_) => {}
            None => best.push((q.class_of, i)),
        }
    }
    best.iter().all(|&(_, i)| {
        let c = &w.people[i].cal;
        c.offers.contains(&p)
            || c.early_offers.iter().any(|o| o.0 == p)
            || c.visits.iter().any(|v| v.0 == p && v.1 >= made)
            || c.signed.is_some_and(|s| s.program == p)
    })
}

// ---------------------------------------------------------------------------
// A say in hires: the coach he has followed for years.

/// Why a booster has followed a coach for years: the man coached at his
/// program, played there, or coaches in his state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tie {
    /// He coached here: the stint's first and last season.
    Coached(i32, i32),
    /// He played here.
    Played,
    /// He coaches in the booster's state.
    State,
}

/// How much a tie to the program weighs against a coach's name (renown
/// read 0-1) when a booster's man is picked: a man who coached or played
/// here first, then one in the state. Proposed, not confirmed.
pub const TIE_HERE: f64 = 1.0;
pub const TIE_STATE: f64 = 0.3;
/// The most a booster's own taste moves the pick (keyed per booster and
/// coach). Proposed, not confirmed.
pub const TASTE: f64 = 0.5;

/// The man a booster who wants a say in hires pushes you to interview
/// (Cain 2026-12-16: the booster's "coach I've followed for years" had no
/// name behind him, so asked "What's his name" the voice had none to give):
/// a real coach from the world with a tie to his program, the one he named
/// before while that man is still out there to hire, or else the best fit
/// today. None when no coach fits.
pub fn his_coach(w: &World, c: &Cast) -> Option<(usize, Tie)> {
    let team = c.r.team;
    let named = w.folk.backers.coach.iter().find(|x| x.0 == c.key()).map(|x| x.1);
    if let Some(k) = named.filter(|&k| hireable(w, team, k))
        && let Some(t) = tie(w, team, k)
    {
        return Some((k, t));
    }
    let key = c.key();
    w.coaches
        .iter()
        .enumerate()
        .filter(|&(k, _)| hireable(w, team, k))
        .filter_map(|(k, co)| {
            let t = tie(w, team, k)?;
            let here = if matches!(t, Tie::State) { TIE_STATE } else { TIE_HERE };
            Some((k, t, here + co.renown / 20.0 + TASTE * taste(key, k)))
        })
        .max_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(k, t, _)| (k, t))
}

/// Keeps the man a booster named, so he pushes the same man next time.
pub(crate) fn named_coach(w: &mut World, key: u64, k: usize) {
    w.folk.backers.coach.retain(|x| x.0 != key);
    w.folk.backers.coach.push((key, k));
}

/// A coach you could bring onto the staff: active, not yours already and
/// not a head coach above high school (a booster pushes an assistant or a
/// high school head coach, never another program's head man), and for an
/// NFL club never a high school coach.
fn hireable(w: &World, team: Team, k: usize) -> bool {
    use crate::world::coach::{Employer, Role};
    let Some(co) = w.coaches.get(k) else { return false };
    if co.retired || co.work.is_none() || crate::world::front_office::market::is_you(w, k) {
        return false;
    }
    match co.job {
        Some(j) if j.employer == team.employer() => false,
        Some(j) if j.role == Role::HeadCoach => {
            matches!(j.employer, Employer::HighSchool(_)) && !matches!(team, Team::Nfl(_))
        }
        Some(j) if matches!(j.employer, Employer::HighSchool(_)) => matches!(team, Team::High(_)),
        _ => true,
    }
}

/// Why a booster would have followed him for years, if he would.
fn tie(w: &World, team: Team, k: usize) -> Option<Tie> {
    let co = &w.coaches[k];
    let here = team.employer();
    if let Some(s) = co.history.iter().rev().find(|s| s.employer == here) {
        return Some(Tie::Coached(s.from, s.to));
    }
    if let Team::College(p) = team
        && co.played.as_ref().is_some_and(|x| x.college == Some(p))
    {
        return Some(Tie::Played);
    }
    let state = team.state(w)?;
    let theirs = co.job.and_then(|j| crate::world::front_office::market::state_of(w, j.employer));
    (theirs == Some(state)).then_some(Tie::State)
}

/// A booster's own taste in coaches, 0-1, keyed on him and the man.
fn taste(key: u64, k: usize) -> f64 {
    let mut z = key ^ (k as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 11) as f64 / (1u64 << 53) as f64
}

/// His man in words, for the booster's own card and the scene: "Dan
/// Hayes, the defensive line coach at Troy" and why he knows him.
pub fn coach_words(w: &World, k: usize, t: Tie) -> (String, String) {
    let co = &w.coaches[k];
    let job = match co.job {
        Some(j) => {
            format!("the {} at {}", j.role.name(), crate::world::front_office::market::employer_name(w, j.employer))
        }
        None => "between jobs right now".into(),
    };
    let why = match t {
        Tie::Coached(a, b) if a == b => format!("he coached here in {a}"),
        Tie::Coached(a, b) => format!("he coached here from {a} to {b}"),
        Tie::Played => "he played here".into(),
        Tie::State => "he coaches in this state".into(),
    };
    (format!("{}, {job}", co.name), why)
}

// ---------------------------------------------------------------------------
// What a booster knows of himself (Cain 2026-12-16: asked how much he gave
// this year, a booster said he didn't have the figure in front of him,
// and asked his man's name he had none: his own card held neither).

/// A booster's own facts in the second person, for his card: his money,
/// what he gave and gives, whom he's close to, his old school, and the men
/// his wants name (the coach he pushes for a hire, the kid he wants a
/// look for). Empty for anyone who isn't a booster.
pub fn his_own(w: &World, c: &Cast) -> Vec<String> {
    let Some(b) = c.booster.as_ref() else { return Vec::new() };
    // The cast's words say he or she ("a software company he sold in
    // 2019"); his own card says you.
    let yours = |x: &str| {
        x.split(' ')
            .map(|w| match w {
                "he" | "she" | "him" => "you",
                "his" | "her" => "your",
                w => w,
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    let mut out = Vec::new();
    match (c.r.team, c.r.role) {
        (Team::High(_), cast::Role::ClubPresident) => out.push(format!("you are {}", yours(&b.business))),
        (Team::Nfl(_) | Team::Other(_), _) => out.push(format!("you are the {}", crate::text::lower(&c.title))),
        _ => out.push(format!("you made your money in {}", yours(&b.business))),
    }
    out.push(format!("you gave {}", yours(&b.gift)));
    if b.yearly > 0.0 {
        let v = if b.yearly >= 1e6 {
            format!("${:.1} million", b.yearly / 1e6)
        } else {
            format!("${}k", (b.yearly / 1e3).round())
        };
        out.push(format!(
            "you give the program about {v} a year, this year too: your own giving, which you know and say when asked"
        ));
    }
    out.push(format!("you're close to {}", b.close_to));
    if let Some(h) = b.old_school {
        out.push(format!("you went to {}", w.school_name(h)));
    }
    if b.wants.contains(&Want::SayInHires)
        && let Some((k, t)) = his_coach(w, c)
    {
        let (who, why) = coach_words(w, k, t);
        out.push(format!(
            "the coach you've followed for years and would push for a job on the staff: {who} ({why}); you know him by name and can say why you like him"
        ));
    }
    if b.wants.contains(&Want::SayOnPlayer)
        && let Some(i) = kid_of(w, c)
    {
        let p = &w.people[i];
        out.push(format!(
            "the player you want a real look for: {}, a {} from {}",
            p.name,
            crate::text::lower(p.player.position.name()),
            super::facts::state_name(w.states.get(p.home_state).map_or("", |x| x.code.as_str()))
        ));
    }
    out
}

/// The men a booster's own card lets him name: his coach and his kid.
pub fn his_people(w: &World, c: &Cast) -> (Option<usize>, Option<usize>) {
    let Some(b) = c.booster.as_ref() else { return (None, None) };
    let coach = b.wants.contains(&Want::SayInHires).then(|| his_coach(w, c)).flatten().map(|x| x.0);
    let kid = b.wants.contains(&Want::SayOnPlayer).then(|| kid_of(w, c)).flatten();
    (coach, kid)
}

/// The kid a booster wants a look for: the one you promised him, or the
/// one he'd name today.
fn kid_of(w: &World, c: &Cast) -> Option<usize> {
    let promised = w.folk.backers.kid.iter().find(|x| x.0 == c.key()).and_then(|x| super::person(w, x.1));
    promised.or_else(|| kid(w, c.r.team))
}

// ---------------------------------------------------------------------------
// A say in hires: the candidate meets him first.

/// The pick the interview offers while you owe a booster a say in hires,
/// for a coordinator's job: (code, label).
pub fn meet_pick(w: &World, c: usize, coordinator: bool) -> Option<(u32, String)> {
    if !coordinator || w.folk.backers.met.contains(&c) {
        return None;
    }
    let (_, r, term) = open_promise(w, Want::SayInHires)?;
    let b = backer(w, r, term)?;
    Some((68, format!("Have {} meet him over lunch before you decide", b.name)))
}

/// The candidate meets the booster: logged, so hiring him keeps your word.
/// A proud candidate notices who is vetting him.
pub(crate) fn meet(w: &mut World, s: &mut Scene, c: usize) {
    let Some((_, r, term)) = open_promise(w, Want::SayInHires) else { return };
    let Some(b) = backer(w, r, term) else { return };
    w.folk.backers.met.push(c);
    if w.folk.backers.met.len() > 40 {
        w.folk.backers.met.remove(0);
    }
    let name = w.coaches[c].name.clone();
    let proud = w.coaches[c].personality.ambition >= 14.0;
    if proud {
        w.folk.mine.nudge(super::coach_key(c), -0.02);
    }
    // The booster may be a woman; the candidate is the coach.
    let p = Pro::of_she(b.she);
    s.narrate(format!(
        "{} takes {name} to lunch at {} club. {}",
        b.link(),
        p.his(),
        if proud {
            format!("He goes, and makes it clear he's interviewing for you, not for {}.", p.him())
        } else {
            format!("{} comes back saying the man knows his football.", p.he_cap())
        }
    ));
}

/// You hired a coordinator (`hiring::hire_now`): a booster you promised a
/// say in hires either met him first, or you broke your word today.
pub(crate) fn hired(w: &mut World, c: usize, coordinator: bool) {
    if !coordinator {
        return;
    }
    let Some((k, r, term)) = open_promise(w, Want::SayInHires) else { return };
    let met = w.folk.backers.met.contains(&c);
    let name = w.coaches[c].name.clone();
    let who = backer(w, r, term).map_or_else(|| "the booster".to_string(), |b| b.name);
    if met {
        settle(w, k, true, &format!("{who} met {name} before you hired him."));
    } else {
        settle(w, k, false, &format!("you hired {name} without letting {who} meet him first."));
    }
}

// ---------------------------------------------------------------------------
// Access: his pass put to the test.

/// The Monday after a loss, a booster you promised access may cross the
/// line once a season: in the locker room, at a player's locker. It comes
/// to you that morning.
pub(crate) fn day(w: &mut World, d: Date) {
    if d.weekday() != crate::calendar::Weekday::Mon {
        return;
    }
    let Some(team) = Team::seat(w) else { return };
    let Some((_, r, term)) = open_promise(w, Want::Access) else { return };
    let Some(b) = backer(w, r, term) else { return };
    let season = w.dates.season;
    if w.folk.backers.tested.iter().any(|x| x.0 == b.key() && x.1 == season) {
        return;
    }
    let lost = w.seat_games.last().filter(|g| g.date.days_to(d) <= 3).is_some_and(|g| {
        let (_, me) = team.parts();
        let side = if g.teams[0] == me { 0 } else { 1 };
        g.stats.score[side] < g.stats.score[1 - side]
    });
    if !lost {
        return;
    }
    let p = (CROSS_BASE + CROSS_PER * (b.meddling - 10.0)).clamp(0.05, 0.6);
    if super::roll(w, 0xB005 ^ d.0 as u64, b.key()) >= p {
        return;
    }
    w.folk.backers.tested.push((b.key(), season));
    if w.folk.backers.tested.len() > 40 {
        w.folk.backers.tested.remove(0);
    }
    let mut s = Scene::new(Kind::Booster, d, format!("{} in the locker room", b.name));
    s.a = r.slot as u64;
    s.b = PASS_TEST;
    s.team = Some(team);
    s.place = "Your office".into();
    scene::add(w, s);
}

pub(crate) fn pass_open(w: &mut World, s: &mut Scene, team: Team, b: &Cast) {
    s.who.push(Who::Cast(b.r.token()));
    // Every he, his and him below is the booster's.
    let from = s.lines.len();
    let caps = super::takeover::captains_of(w, team);
    let who = caps.first().map_or_else(|| "One of your captains".into(), |&i| player_link(w, i));
    s.narrate(format!(
        "{who} stops by your office. After the loss {} was in the locker room with his sideline pass, going locker to locker telling players what went wrong. Some of the young ones didn't know who he was.",
        b.link()
    ));
    s.narrate("You promised him that pass. The room is waiting to see what you do about it.");
    s.pick(
        140,
        "Pull his pass. The locker room is for the team",
        "Tell it straight",
        "firm",
        "The room sees where the line is. Your promise to him is broken, and he'll tell your boss.",
    );
    s.pick(
        141,
        format!("Call {}: the sideline stays, the locker room is off limits", b.first()),
        "Tell it straight",
        "calm",
        &format!("You keep your word and draw the line; a proud {} takes it badly.", Pro::of_she(b.she).man()),
    );
    s.pick(
        142,
        "Let it go. He's earned his place around here",
        "Listen",
        "warm",
        "Your word holds. The players saw him in their room, and saw you let it go.",
    );
    s.in_words_of(Pro::of_she(b.she), from);
}

pub(crate) fn pass_answer(w: &mut World, s: &mut Scene, team: Team, b: &Cast, code: u32) {
    let roster = team.roster(w);
    let room = |w: &mut World, by: f32| {
        for &j in &roster {
            w.people[j].trust = (w.people[j].trust + by).clamp(0.0, 1.0);
        }
    };
    let k = open_promise(w, Want::Access).map(|x| x.0);
    match code {
        140 => {
            room(w, ROOM_PULLED);
            if let Some(k) = k {
                settle(
                    w,
                    k,
                    false,
                    &Pro::of_she(b.she).say("you pulled his sideline pass after he went into the locker room."),
                );
            }
            s.outcome.push(format!("You pulled {}'s pass. The room noticed.", b.name));
        }
        141 => {
            room(w, ROOM_TALKED);
            let by = TALKED_TO * if b.ego >= 14.0 { 1.5 } else { 1.0 };
            w.folk.mine.nudge(b.key(), by);
            s.outcome.push(format!("{} keeps the sideline; the locker room is off limits.", b.name));
        }
        _ => {
            room(w, ROOM_LET_GO);
            let his = Pro::of_she(b.she).his();
            s.outcome.push(format!("You let it go. {} keeps {his} pass, and {his} habits.", b.name));
        }
    }
    s.end();
}

// ---------------------------------------------------------------------------
// His name on a building: the naming, when the facility comes.

/// After your boss grants a facility, he asks where you stand on its name
/// while you owe a booster your vote: the picks.
pub(crate) fn naming_picks(w: &World, s: &mut Scene) -> bool {
    let Some((_, r, term)) = open_promise(w, Want::Building) else { return false };
    let Some(b) = backer(w, r, term) else { return false };
    // Your boss asks: a woman reads she and her.
    let p = s.team.map_or(Pro::HE, |t| Pro::of_she(super::boss::boss(w, t).she));
    s.narrate(format!(
        "\"The naming rights go with the gift,\" {} says. \"I hear you've talked to {}. Where are you on it?\"",
        p.he(),
        b.link()
    ));
    s.picks.clear();
    s.pick(
        NAMING,
        format!("Tell {} it should carry {}'s name", p.him(), b.name),
        "Promise",
        "firm",
        &format!("You keep your word to the booster; the naming is your boss's to sell, and {} notes it.", p.he()),
    );
    s.pick(
        NAMING + 1,
        format!("Leave the name to {} and the donors", p.him()),
        "Tell it straight",
        "calm",
        "Your boss likes it. Your promise to the booster is broken.",
    );
    true
}

pub(crate) fn naming_answer(w: &mut World, s: &mut Scene, team: Team, code: u32) {
    let Some((k, r, term)) = open_promise(w, Want::Building) else { return };
    let who = backer(w, r, term).map_or_else(|| "the booster".to_string(), |b| b.name);
    let boss = super::boss::boss(w, team);
    if code == NAMING {
        w.folk.mine.nudge(boss.key(), NAME_PUSHED);
        settle(w, k, true, &format!("you backed {who}'s name on the new building."));
        s.outcome.push(format!("You backed {who}'s name on the building."));
    } else {
        w.folk.mine.nudge(boss.key(), NAME_LEFT);
        settle(w, k, false, &format!("you left the building's name to {} and the donors.", boss.name));
        s.outcome.push("You left the naming to your boss.".into());
    }
}

/// The want a booster's meeting is about, for the takeover's booster scene.
pub fn is_pass_test(s: &Scene) -> bool {
    s.kind == Kind::Booster && s.b == PASS_TEST
}
