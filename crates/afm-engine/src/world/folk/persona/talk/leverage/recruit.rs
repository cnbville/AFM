//! Recruits, transfers and their parents (leverage lanes LV3 and LV4,
//! `docs/design/leverage.md`, "Recruits and transfers" and "Parents"):
//! what a recruit or a transfer holds in a talk with a college staff after
//! him, and what his family holds beside him, read from the world.
//!
//! Before this a recruit had one line on his offers against your program
//! (`stakes::leverage`, Cain's fix of 2026-11-22), and his family none: a
//! parent with an unranked son and one offer could talk like a five-star's.
//! Now the read has every part. What rides on it: your offer before you've
//! made one (you decide), where he plays once you have (he and his family
//! decide), his commitment to you until he signs (both). His case: his
//! stars and his place in the services' order (a transfer: his play as the
//! portal's market reads it). His way out: his other offers by level, his
//! official visits, his top schools, a commitment elsewhere. Yours: the
//! others you have offered at his spot in his class and the commits you
//! already have there. What a break costs you: the best name in your
//! class. The clock: signing day, the portal window, a transfer's last
//! season. Others with a say: whoever in his family decides. His needs:
//! the academic line, home.
//!
//! His family's read is their son's seen from the family (his name, never
//! "you"), plus their own: who decides, money at home, how far your school
//! is from them. For a player of yours their son's hand comes from his own
//! read (lane LV2), in their words.
//!
//! Hidden values are gates only: his words carry only what he'd know (his
//! stars, his rank, his offers, his visits, his grades, his miles from
//! home), never a rating or a dollar figure. Every size is Claude's
//! (proposed, not confirmed).

use super::{CASE_BAR, Decides, Factor, Frame, HAND_BAR, Hand, Leverage, Part, push, sum};
use crate::calendar::Date;
use crate::calendar::text::date_words;
use crate::world::background::Decider;
use crate::world::coach::Group as Room;
use crate::world::data::Division;
use crate::world::folk::claims::words::spot;
use crate::world::folk::persona::Them;
use crate::world::folk::persona::makeup::{self, Makeup};
use crate::world::folk::persona::talk::standing;
use crate::world::folk::persona::wants::Kind;
use crate::world::folk::pitch::{self, Reach};
use crate::world::folk::scene::Scene;
use crate::world::front_office::{college, portal};
use crate::world::norms::{self, Pool, Rated};
use crate::world::{Stage, Visit, World};

// ---------------------------------------------------------------------------
// Sizes, all proposed, not confirmed (the spec's "Recruits and transfers"
// and "Parents").

/// His stars: five, four, two, unranked (three counts nothing).
pub const FIVE_BY: f32 = 1.5;
pub const FOUR_BY: f32 = 1.0;
pub const TWO_BY: f32 = -0.5;
pub const UNRANKED_BY: f32 = -1.0;
/// His offers against your program (`pitch::reach`): bigger offers than
/// yours, one at your level, none as good with others, none at all.
pub const BELOW_BY: f32 = 1.0;
pub const LEVEL_BY: f32 = 0.25;
pub const STEP_BY: f32 = -0.5;
pub const NONE_BY: f32 = -1.0;
/// So many offers count a little more.
pub const MANY_OFFERS: usize = 10;
pub const MANY_BY: f32 = 0.25;
/// Official visits he took elsewhere.
pub const VISIT_BY: f32 = 0.25;
/// His top schools named without you.
pub const TOPS_BY: f32 = 0.5;
/// Committed somewhere else.
pub const AWAY_BY: f32 = 0.5;
/// Your way out: others you've offered at his spot in his class, commits
/// you already have there.
pub const OTHERS_MANY: usize = 3;
pub const OTHERS_BY: f32 = 0.5;
pub const OTHERS_FEW_BY: f32 = 0.25;
pub const COMMITS_MANY: usize = 2;
pub const COMMITS_BY: f32 = 0.5;
pub const COMMIT_BY: f32 = 0.25;
/// What a break costs you: the best-rated name in your class so far, or the
/// first big one.
pub const BEST_BY: f32 = 0.5;
pub const FIRST_BY: f32 = 0.25;
/// The clock: signing day this close, in days.
pub const SIGNING_NEAR: i32 = 45;
pub const CLOCK_BY: f32 = 0.25;
/// His needs: short of the academic line; home.
pub const GRADES_BY: f32 = 0.5;
pub const HOME_BY: f32 = 0.25;
/// A home want this heavy (his wants sum to 1 over six) makes distance
/// count: near at or under the first, far at or over the second, in miles.
pub const HOME_WANT: f64 = 0.25;
pub const NEAR: f64 = 250.0;
pub const FAR: f64 = 800.0;
/// A transfer's play as the market reads it: the share of a level's
/// starters it beats to start, or to get a shot (lane LV2's bars).
pub const MARKET_START: f64 = 0.5;
pub const MARKET_SHOT: f64 = 0.2;
pub const PLAY_START_BY: f32 = 1.0;
pub const PLAY_SHOT_BY: f32 = 0.5;
pub const PLAY_DOWN_BY: f32 = 0.25;
pub const PLAY_NONE_BY: f32 = -0.5;
/// A transfer's last season to play.
pub const LAST_BY: f32 = 0.25;
/// His family's money at home (hidden, a gate only): tight under the
/// first, comfortable at or over the second.
pub const TIGHT: f64 = 0.25;
pub const COMFORTABLE: f64 = 0.8;
pub const MONEY_BY: f32 = 0.25;
/// For a player of yours, his family reads his options past this team as
/// real or thin at this sum of his read past his case.
pub const OPTIONS_BAR: f32 = 1.0;

// What rides on it, in his words. `is` reads them.
const UNOFFERED: &str = "an offer from his program";
const OFFERED: &str = "where you play college football: his offer is one of yours";
const COMMITTED_HERE: &str = "your commitment to his program, until you sign";
const COMMITTED_AWAY: &str = "whether you look again past your commitment";
const T_UNOFFERED: &str = "an offer from his program out of the portal";
const T_OFFERED: &str = "where you land out of the portal: his offer is one of yours";
const T_COMMITTED: &str = "your word to come to his program out of the portal";
const STAKES: [&str; 7] = [UNOFFERED, OFFERED, COMMITTED_HERE, COMMITTED_AWAY, T_UNOFFERED, T_OFFERED, T_COMMITTED];

/// Whose words a factor is in: the recruit's own ("you hold"), or his
/// family's, who say his first name ("Marcus holds"). Either way "he" is
/// the coach.
#[derive(Clone)]
struct Voice {
    kin: bool,
    name: String,
}

impl Voice {
    fn say(&self, you: impl Into<String>, kin: impl Into<String>) -> String {
        if self.kin { kin.into() } else { you.into() }
    }
}

/// Whether a read is a recruit's or a transfer's (his stance is his own).
pub fn is(l: &Leverage) -> bool {
    matches!(l.him, Them::Player(_)) && STAKES.contains(&l.stake.as_str())
}

/// Whether a read is a family's.
pub fn is_family(l: &Leverage) -> bool {
    matches!(l.him, Them::Kin(..))
}

// ---------------------------------------------------------------------------
// The read.

/// What a recruit or a transfer holds in a talk with your staff. None
/// without a college seat, or once he has signed.
pub(super) fn read(w: &World, id: u32) -> Option<Leverage> {
    let i = crate::world::folk::person(w, id)?;
    let v = Voice { kin: false, name: String::new() };
    let (stake, decides, on_the_line, f) = build(w, i, &v)?;
    let case = Hand::of(sum(&f, Some(Part::Case)), CASE_BAR);
    let hand = Hand::of(sum(&f, None), HAND_BAR);
    // A recruit's stance is his own (`stance`), past the shared frame.
    Some(Leverage {
        him: Them::Player(id),
        stake: stake.into(),
        decides,
        frame: Frame::Job,
        on_the_line,
        case,
        hand,
        factors: f,
    })
}

/// Who he is to you, what rides on it and his factors, in `v`'s words.
fn build(w: &World, i: usize, v: &Voice) -> Option<(&'static str, Decides, bool, Vec<Factor>)> {
    let j = w.seat.and_then(|s| s.program)?;
    let p = &w.people[i];
    let id = p.player.id;
    if p.cal.signed.is_some() {
        return None;
    }
    let transfer = p.stage == Stage::College && p.cal.portal.is_some();
    if !transfer && !matches!(p.stage, Stage::HighSchool | Stage::PrepSchool) {
        return None;
    }
    let mut f: Vec<Factor> = Vec::new();
    let (stake, decides, on_the_line) = if transfer {
        if portal::committed_to(w, id) {
            (T_COMMITTED, Decides::Both, false)
        } else if portal::offered_to(w, id) {
            (T_OFFERED, Decides::Him, false)
        } else {
            (T_UNOFFERED, Decides::You, true)
        }
    } else {
        match p.cal.commit.map(|c| c.0) {
            Some(c) if c == j => (COMMITTED_HERE, Decides::Both, false),
            Some(_) => (COMMITTED_AWAY, Decides::Him, false),
            None if college::offered_here(w, id) => (OFFERED, Decides::Him, false),
            None => (UNOFFERED, Decides::You, true),
        }
    };
    if transfer {
        transfer_case(w, i, v, &mut f);
    } else {
        stars(w, i, v, &mut f);
    }
    let reach = offers(w, i, j, transfer, v, &mut f);
    if !transfer {
        visits(w, i, j, v, &mut f);
        tops(w, i, j, v, &mut f);
    }
    your_way_out(w, i, j, transfer, v, &mut f);
    if !transfer {
        cost(w, i, j, v, &mut f);
    }
    clock(w, i, reach, transfer, v, &mut f);
    if !transfer {
        say(w, i, v, &mut f);
        needs(w, i, j, v, &mut f);
    }
    Some((stake, decides, on_the_line, f))
}

/// His stars and his place in the services' national order: what every
/// school sees first.
fn stars(w: &World, i: usize, v: &Voice, f: &mut Vec<Factor>) {
    let p = &w.people[i];
    let at = spot(p.player.position);
    let rank = crate::world::scouting::services::class_ranks(w, p.class_of)
        .and_then(|r| r.ids.iter().position(|&x| x == p.player.id))
        .map(|k| format!(", No. {} in the class nationally", k + 1))
        .unwrap_or_default();
    let n = &v.name;
    let (by, words) = match p.stars {
        0 => (
            UNRANKED_BY,
            v.say(
                format!("the services haven't ranked you: you're an unranked {at}"),
                format!("the services haven't ranked {n}: he's an unranked {at}"),
            ),
        ),
        s => {
            let by = match s {
                5.. => FIVE_BY,
                4 => FOUR_BY,
                3 => 0.0,
                _ => TWO_BY,
            };
            let word = ["", "one", "two", "three", "four", "five"][s.min(5) as usize];
            (by, v.say(format!("you're a {word}-star {at}{rank}"), format!("{n} is a {word}-star {at}{rank}")))
        }
    };
    push(f, Part::Case, by, words);
}

/// A transfer's case: who he is and where from, and his play as the
/// portal's market reads it (`nil_bid::season_read`, as lane LV2 reads a
/// player of yours) against the starters at his level, then the level
/// below.
fn transfer_case(w: &World, i: usize, v: &Voice, f: &mut Vec<Factor>) {
    use crate::world::recruiting::competition_discount as off;
    let p = &w.people[i];
    let at = spot(p.player.position);
    let class = crate::world::folk::facts::class_words(w, i);
    let n = &v.name;
    let from = p.college.map(|c| format!(" out of {}", w.program_name(c))).unwrap_or_default();
    push(f, Part::Case, 0.0, v.say(format!("you're a {class} {at}{from}"), format!("{n} is a {class} {at}{from}")));
    let Some(c) = p.college else { return };
    let div = w.programs[c].division;
    let pos = p.player.position;
    // hidden: the market's read is a gate only, never a number in his words.
    let read = crate::world::nil_bid::season_read(w, p).unwrap_or(p.player.overall()) - off(div);
    let beats = |tier: u8, d: Division| {
        norms::marks(w, Pool::College(tier), pos, Rated::Overall).map(|m| m.below(read + off(d)))
    };
    let own = norms::tier(div);
    let level = match own {
        0 => "FBS schools",
        1 => "FCS schools",
        _ => "schools at his level",
    };
    let (by, you, kin) = match beats(own, div) {
        Some(x) if x >= MARKET_START => (
            PLAY_START_BY,
            format!("on your play, {level} would start you"),
            format!("on his play, {level} would start {n}"),
        ),
        Some(x) if x >= MARKET_SHOT => (
            PLAY_SHOT_BY,
            format!("on your play, {level} would give you a shot to start"),
            format!("on his play, {level} would give {n} a shot to start"),
        ),
        _ => {
            let below = match own {
                0 => Some((Division::FCS, "FCS schools")),
                1 => Some((Division::D2, "smaller schools")),
                _ => None,
            };
            match below.and_then(|(d, name)| beats(own + 1, d).map(|x| (x, name))) {
                Some((x, name)) if x >= MARKET_START => (
                    PLAY_DOWN_BY,
                    format!("on your play, {name} would start you, but few schools at your level would"),
                    format!("on his play, {name} would start {n}, but few schools at his level would"),
                ),
                _ => (
                    PLAY_NONE_BY,
                    "your play so far doesn't have schools lining up to start you".to_string(),
                    format!("{n}'s play so far doesn't have schools lining up to start him"),
                ),
            }
        }
    };
    push(f, Part::Case, by, v.say(you, kin));
}

/// His other offers (the portal's for a transfer) against your program:
/// bigger than yours, about yours, none as good, none at all. Returns
/// where you stand against them.
fn offers(w: &World, i: usize, j: usize, transfer: bool, v: &Voice, f: &mut Vec<Factor>) -> Reach {
    let race = if transfer { portal::race(w, i) } else { college::race_at(w, i) };
    let others: Vec<usize> = race.iter().map(|r| r.0).filter(|&k| k != j && k < w.programs.len()).collect();
    let fbs = others.iter().filter(|&&k| w.programs[k].division == Division::FBS).count();
    let reach = pitch::reach(w, i, j, transfer);
    let n = &v.name;
    let held = match (others.len(), fbs) {
        (0, _) => None,
        (1, 1) => Some("one other offer, from an FBS school".to_string()),
        (1, _) => Some("one other offer".to_string()),
        (k, 0) => Some(format!("{k} other offers, none from an FBS school")),
        (k, b) if b == k => Some(format!("{k} other offers, all from FBS schools")),
        (k, b) => Some(format!("{k} other offers, {b} from FBS schools")),
    };
    let best = others.iter().copied().max_by(|&a, &b| w.programs[a].prestige.total_cmp(&w.programs[b].prestige));
    let (mut by, words) = match (held, reach) {
        (None, _) => (NONE_BY, v.say("no other school has offered you", format!("no other school has offered {n}"))),
        (Some(h), Reach::Below) => {
            let top = best.map(|b| format!(" ({} among them)", w.program_name(b))).unwrap_or_default();
            (
                BELOW_BY,
                v.say(
                    format!("you hold {h}, and the best of them{top} is a step above his program"),
                    format!("{n} holds {h}, and the best of them{top} is a step above his program"),
                ),
            )
        }
        (Some(h), Reach::Level) => (
            LEVEL_BY,
            v.say(
                format!("you hold {h}, the best of them about his program's level"),
                format!("{n} holds {h}, the best of them about his program's level"),
            ),
        ),
        (Some(h), Reach::Step) => (
            STEP_BY,
            v.say(
                format!("you hold {h}, but his program is a clear step above all of them"),
                format!("{n} holds {h}, but his program is a clear step above all of them"),
            ),
        ),
    };
    if others.len() >= MANY_OFFERS {
        by += MANY_BY;
    }
    push(f, Part::WayOut, by, words);
    if !transfer && let Some(c) = w.people[i].cal.commit.map(|c| c.0).filter(|&c| c != j && c < w.programs.len()) {
        let s = w.program_name(c);
        push(f, Part::WayOut, AWAY_BY, v.say(format!("you're committed to {s}"), format!("{n} is committed to {s}")));
    }
    reach
}

/// The official visits he has taken to other schools.
fn visits(w: &World, i: usize, j: usize, v: &Voice, f: &mut Vec<Factor>) {
    let mut took: Vec<usize> = w.people[i]
        .cal
        .visits
        .iter()
        .filter(|x| matches!(x.2, Visit::Official) && x.0 != j && x.0 < w.programs.len() && x.1 <= w.today)
        .map(|x| x.0)
        .collect();
    took.sort_unstable();
    took.dedup();
    if took.is_empty() {
        return;
    }
    let names: Vec<String> = took.iter().take(2).map(|&k| w.program_name(k).to_string()).collect();
    let more = if took.len() > 2 { format!(" and {} more", took.len() - 2) } else { String::new() };
    let list = format!("{}{more}", names.join(" and "));
    let n = &v.name;
    push(
        f,
        Part::WayOut,
        VISIT_BY,
        v.say(format!("you've taken official visits to {list}"), format!("{n} has taken official visits to {list}")),
    );
}

/// The top schools he named, and whether yours is one of them.
fn tops(w: &World, i: usize, j: usize, v: &Voice, f: &mut Vec<Factor>) {
    let id = w.people[i].player.id;
    let Some(t) = w.scouting.rankings.tops.iter().rev().find(|t| t.id == id) else { return };
    let k = t.schools.len();
    let n = &v.name;
    if t.schools.contains(&(j as u16)) {
        push(
            f,
            Part::WayOut,
            0.0,
            v.say(
                format!("his program is on the top {k} you named"),
                format!("his program is on the top {k} {n} named"),
            ),
        );
    } else {
        push(
            f,
            Part::WayOut,
            TOPS_BY,
            v.say(
                format!("you named your top {k}, and his program isn't on it"),
                format!("{n} named his top {k}, and his program isn't on it"),
            ),
        );
    }
}

/// Your way out as he can see it (offers and commitments are public): the
/// others your staff has offered at his spot in his class, and the commits
/// you already have there. A transfer: the others you've offered in the
/// portal at his spot.
fn your_way_out(w: &World, i: usize, j: usize, transfer: bool, v: &Voice, f: &mut Vec<Factor>) {
    let p = &w.people[i];
    let (id, room, class) = (p.player.id, Room::of(p.player.position), p.class_of);
    let at = spot(p.player.position);
    let n = &v.name;
    let same = |x: u32| {
        crate::world::folk::person(w, x).filter(|&k| {
            let q = &w.people[k];
            Room::of(q.player.position) == room && (transfer || q.class_of == class)
        })
    };
    let your_spot = v.say(format!("your spot ({at})"), format!("{n}'s spot ({at})"));
    if transfer {
        let others = w
            .front_office
            .college
            .portal
            .iter()
            .filter(|t| t.id != id && t.offered.is_some() && !t.settled && same(t.id).is_some())
            .count();
        if others > 0 {
            let by = if others >= OTHERS_MANY - 1 { -OTHERS_BY } else { -OTHERS_FEW_BY };
            push(f, Part::YourWayOut, by, format!("his staff has offered {others} other transfers at {your_spot}"));
        }
        return;
    }
    let commits: Vec<usize> =
        joined(w, j, class).into_iter().filter(|&k| k != i && Room::of(w.people[k].player.position) == room).collect();
    let others = w
        .front_office
        .college
        .board
        .iter()
        .filter(|t| t.id != id && t.offered.is_some() && t.pulled.is_none())
        .filter_map(|t| same(t.id))
        .filter(|&k| {
            let q = &w.people[k];
            q.cal.signed.is_none() && q.cal.commit.is_none()
        })
        .count();
    match commits.len() {
        0 => {}
        c if c >= COMMITS_MANY => push(
            f,
            Part::YourWayOut,
            -COMMITS_BY,
            format!("{c} players at {your_spot} in the class are already committed to him"),
        ),
        _ => push(
            f,
            Part::YourWayOut,
            -COMMIT_BY,
            format!("{} is already committed to him at {your_spot}", w.people[commits[0]].name),
        ),
    }
    if others > 0 {
        let by = if others >= OTHERS_MANY { -OTHERS_BY } else { -OTHERS_FEW_BY };
        push(f, Part::YourWayOut, by, format!("his staff has offered {others} others at {your_spot} in the class"));
    }
}

/// The high schoolers of a class committed or signed to program `j`
/// (public, as the services list them).
fn joined(w: &World, j: usize, class: i32) -> Vec<usize> {
    (0..w.people.len())
        .filter(|&k| {
            let q = &w.people[k];
            q.class_of == class
                && matches!(q.stage, Stage::HighSchool | Stage::PrepSchool)
                && q.cal.signed.as_ref().map(|s| s.program).or(q.cal.commit.map(|c| c.0)) == Some(j)
        })
        .collect()
}

/// What a break costs you: he'd be the best-rated name in your class so
/// far, or the first big one in it.
fn cost(w: &World, i: usize, j: usize, v: &Voice, f: &mut Vec<Factor>) {
    let p = &w.people[i];
    if p.stars < 3 {
        return;
    }
    let best = joined(w, j, p.class_of).into_iter().filter(|&k| k != i).map(|k| w.people[k].stars).max();
    let n = &v.name;
    match best {
        Some(b) if p.stars > b => push(
            f,
            Part::Cost,
            BEST_BY,
            v.say(
                "you'd be the highest-rated player in his class so far",
                format!("{n} would be the highest-rated player in his class so far"),
            ),
        ),
        None if p.stars >= 4 => push(
            f,
            Part::Cost,
            FIRST_BY,
            v.say("you'd be the first big name in his class", format!("{n} would be the first big name in his class")),
        ),
        _ => {}
    }
}

/// The next signing day for his class, if it's his class's to sign.
fn signing(w: &World, i: usize) -> Option<Date> {
    if w.people[i].class_of != college::next_class(w) {
        return None;
    }
    [w.dates.early_signing, Some(w.dates.signing_day)].into_iter().flatten().filter(|&d| d >= w.today).min()
}

/// The clock: signing day near for a recruit still open, the portal window
/// and a last season for a transfer. Near the end, holding nothing as good
/// as your offer hurts him, and holding better helps.
fn clock(w: &World, i: usize, reach: Reach, transfer: bool, v: &Voice, f: &mut Vec<Factor>) {
    let n = &v.name;
    if transfer {
        if standing::seasons_after(w, i) <= 1 {
            push(
                f,
                Part::Clock,
                -LAST_BY,
                v.say("you have one season left to play", format!("{n} has one season left to play")),
            );
        }
        if let Some((open, close)) = crate::world::folk::roster_call::next_window(w)
            && open <= w.today
        {
            push(f, Part::Clock, 0.0, format!("the portal window closes {}", date_words(close)));
        }
        return;
    }
    let p = &w.people[i];
    if p.cal.commit.is_some() {
        return;
    }
    let Some(d) = signing(w, i).filter(|d| w.today.days_to(*d) <= SIGNING_NEAR) else { return };
    let day = date_words(d);
    let (by, words) = match reach {
        Reach::Step => (
            -CLOCK_BY,
            v.say(
                format!("signing day is {day}, and you don't hold an offer like his"),
                format!("signing day is {day}, and {n} doesn't hold an offer like his"),
            ),
        ),
        Reach::Below => (
            CLOCK_BY,
            v.say(
                format!("signing day is {day}, and bigger programs than his are waiting on you"),
                format!("signing day is {day}, and bigger programs than his are waiting on {n}"),
            ),
        ),
        Reach::Level => (0.0, format!("signing day is {day}")),
    };
    push(f, Part::Clock, by, words);
}

/// Others with a say: whoever in his family decides with him.
fn say(w: &World, i: usize, v: &Voice, f: &mut Vec<Factor>) {
    if v.kin {
        return;
    }
    let words = match w.people[i].family().decider {
        Decider::Himself => return,
        Decider::Parent => "your parents have the last word on where you go",
        Decider::Grandparent => "your grandparents have the last word on where you go",
        Decider::Handler => "a trainer close to your family has a big say in where you go",
    };
    push(f, Part::Say, 0.0, words);
}

/// The home want that counts: his family's when it decides for him.
fn home_want(w: &World, i: usize, kin: bool) -> f64 {
    let fam = w.people[i].family();
    if kin || fam.decider != Decider::Himself { fam.decider_wants.close_to_home } else { fam.own_wants.close_to_home }
}

/// His needs: the academic line (he knows his own grades), and home when
/// it weighs on him.
fn needs(w: &World, i: usize, j: usize, v: &Voice, f: &mut Vec<Factor>) {
    let n = &v.name;
    if college::short_of_line(w, j, i).is_some() {
        push(
            f,
            Part::Needs,
            -GRADES_BY,
            v.say(
                "your grades are short of the NCAA's line right now, and not every school will wait on that",
                format!("{n}'s grades are short of the NCAA's line right now, and not every school will wait on that"),
            ),
        );
    }
    if home_want(w, i, v.kin) < HOME_WANT {
        return;
    }
    let miles = crate::world::recruiting::home_miles(&w.high_schools, &w.people[i], &w.programs[j]);
    let m = (miles / 10.0).round() as i64 * 10;
    if miles <= NEAR {
        push(
            f,
            Part::Needs,
            -HOME_BY,
            v.say(
                format!("you want to stay close to home, and his school is about {m} miles away"),
                format!("you want {n} close to home, and his school is about {m} miles away"),
            ),
        );
    } else if miles >= FAR {
        push(
            f,
            Part::Needs,
            HOME_BY,
            v.say(
                format!("his school is about {m} miles from home, and you'd rather stay close"),
                format!("his school is about {m} miles from home, and you'd rather have {n} close"),
            ),
        );
    }
}

// ---------------------------------------------------------------------------
// His family (lane LV4).

/// What his family holds: their son's read in their words, plus their
/// own (who decides, money at home). A recruit's or a transfer's family,
/// or a player of yours's. None for anyone else's.
pub(super) fn family(w: &World, s: Option<&Scene>, id: u32, slot: u8) -> Option<Leverage> {
    let i = crate::world::folk::person(w, id)?;
    let p = &w.people[i];
    let first = p.name.split_whitespace().next().unwrap_or("your son").to_string();
    let v = Voice { kin: true, name: first.clone() };
    let (stake, decides, on_the_line, mut f, recruit) = match makeup::kind(w, Them::Player(id)) {
        Kind::Recruit | Kind::Transfer => {
            let (st, d, on, f) = build(w, i, &v)?;
            (son_stake(st, &first), d, on, f, true)
        }
        Kind::Player => {
            let son = super::player::read(w, s, id)?;
            let f = from_son(&son, &first);
            (format!("{first}'s place and his future on his team"), son.decides, son.on_the_line, f, false)
        }
        _ => return None,
    };
    let fam = p.family();
    let decider = slot == 0 && fam.decider != Decider::Himself;
    let who = if decider {
        "; you have the last word".to_string()
    } else if fam.decider == Decider::Himself {
        format!("; {first} decides for himself, and you have a say")
    } else {
        "; you have a say, though someone else in the family has the last word".to_string()
    };
    if recruit {
        let money = p.bg.money;
        if money < TIGHT {
            push(
                &mut f,
                Part::Needs,
                -MONEY_BY,
                format!("money is tight at home: a full scholarship for {first} would mean a great deal"),
            );
        } else if money >= COMFORTABLE {
            push(
                &mut f,
                Part::Needs,
                MONEY_BY,
                format!("your family is comfortable: you can choose on what's best for {first}, not on the money"),
            );
        }
    }
    let case = Hand::of(sum(&f, Some(Part::Case)), CASE_BAR);
    let hand = Hand::of(sum(&f, None), HAND_BAR);
    Some(Leverage {
        him: Them::Kin(id, slot),
        stake: format!("{stake}{who}"),
        decides,
        frame: Frame::Job,
        on_the_line,
        case,
        hand,
        factors: f,
    })
}

/// What rides on it, as his family says it.
fn son_stake(st: &str, n: &str) -> String {
    match st {
        UNOFFERED => format!("an offer for {n} from his program"),
        OFFERED => format!("where {n} plays college football: his offer is one of {n}'s"),
        COMMITTED_HERE => format!("{n}'s commitment to his program, until he signs"),
        COMMITTED_AWAY => format!("whether {n} looks again past his commitment"),
        T_UNOFFERED => format!("an offer for {n} from his program out of the portal"),
        T_OFFERED => format!("where {n} lands out of the portal: his offer is one of {n}'s"),
        _ => format!("{n}'s word to come to his program out of the portal"),
    }
}

/// A player of yours's read, as his family knows it: his case and the
/// rest summed, in their words (the details are his: his film, his place).
fn from_son(son: &Leverage, n: &str) -> Vec<Factor> {
    let mut f = Vec::new();
    let case = sum(&son.factors, Some(Part::Case));
    let words = match son.case {
        Hand::Strong => format!("{n} is playing well, and his film and his place on the team back him"),
        Hand::Even => format!("{n}'s season has been mixed: some of it backs him, some doesn't"),
        Hand::Weak => format!("{n}'s film and his place on the team don't back him right now"),
    };
    push(&mut f, Part::Case, case, words);
    let rest = sum(&son.factors, None) - case;
    if rest >= OPTIONS_BAR {
        push(&mut f, Part::WayOut, rest, format!("{n} would have real options beyond this team"));
    } else if rest <= -OPTIONS_BAR {
        push(&mut f, Part::WayOut, rest, format!("{n}'s options beyond this team are thin"));
    } else if rest != 0.0 {
        push(&mut f, Part::WayOut, rest, format!("{n}'s options beyond this team are about what you'd expect"));
    }
    f
}

// ---------------------------------------------------------------------------
// How they carry themselves.

/// The heading over his case on the card.
pub fn heading(l: &Leverage) -> Option<&'static str> {
    if is_family(l) {
        Some("Where your son stands, as the family knows it")
    } else if is(l) && l.stake.contains("portal") {
        Some("Where you stand in the portal")
    } else if is(l) {
        Some("Where you stand as a recruit")
    } else {
        None
    }
}

/// A recruit's or a transfer's stance, by what rides on it and his hand,
/// coloured by his makeup (never what his hand is). The respect a recruit
/// has for a college head coach is the card's own line (`respect_words`).
pub(super) fn stance(l: &Leverage, m: &Makeup) -> String {
    if is_family(l) {
        return family_stance(l, m);
    }
    let portal = l.stake.contains("portal");
    let base = match (l.stake.as_str(), l.hand) {
        (UNOFFERED | T_UNOFFERED, Hand::Weak) => {
            "You don't hold the cards here: you want his offer. You're eager and respectful with him, you hear his read on your game out even where you see it differently, and you show him what you'd bring and that you'll do the work. You make no demands and don't play schools off each other"
        }
        (UNOFFERED | T_UNOFFERED, Hand::Even) => {
            "You're interested, and you want to see if he's serious: you're polite, you ask what he sees in you and where you'd fit, and you don't oversell yourself"
        }
        (UNOFFERED | T_UNOFFERED, Hand::Strong) => {
            "You hold better options than he has given you so far: he has to give you a reason to look his way. You're polite and you listen, but you aren't chasing him"
        }
        (OFFERED | T_OFFERED, Hand::Weak) => {
            "His offer is one of the best things that has happened in your recruitment, and you know it: you take it seriously and you're grateful, you ask real questions, and you don't push him for promises"
        }
        (OFFERED | T_OFFERED, Hand::Even) => {
            "You're weighing his offer against others like it: you ask hard questions about playing time, development and fit, and you expect real answers"
        }
        (OFFERED | T_OFFERED, Hand::Strong) => {
            "Schools are lining up for you, and you know it: you're respectful but in no hurry, you ask what makes his program different, and you can say you have other options without playing games with him"
        }
        (COMMITTED_HERE | T_COMMITTED, Hand::Strong) => {
            "You're committed to him, and other schools still call: you know what you're worth, and you expect him to keep his word as you keep yours"
        }
        (COMMITTED_HERE | T_COMMITTED, _) => {
            "You're committed to him and settled about it: you talk like one of his, about getting ready to come in"
        }
        (_, Hand::Weak) => {
            "You're committed somewhere else, though his interest means something to you: you're polite and you listen"
        }
        (_, _) => {
            "You're committed somewhere else: he has to give you a real reason to look again. You're polite, you listen, and you don't string him along"
        }
    };
    let then = if m.ego >= 14.0 && l.hand == Hand::Strong {
        "You can be a little guarded: you've heard plenty of pitches"
    } else if m.ego >= 14.0 && l.hand == Hand::Weak {
        "It costs your pride to hear where you really stand, but you take it: you'd rather know"
    } else if m.loyalty >= 14.0 && matches!(l.stake.as_str(), COMMITTED_HERE | COMMITTED_AWAY | T_COMMITTED) {
        "Your word matters to you: you don't take a commitment lightly"
    } else if portal {
        "You know the portal moves fast: you want straight answers, not a long courtship"
    } else {
        ""
    };
    if then.is_empty() { base.to_string() } else { format!("{base}. {then}") }
}

/// A family's stance, by their son's hand and whether they decide.
fn family_stance(l: &Leverage, m: &Makeup) -> String {
    let yours = l.stake.contains("place and his future");
    let base = match (yours, l.hand) {
        (true, Hand::Weak) => {
            "You're calling as a parent: you want what's best for him, but his play doesn't give you much to stand on. You ask where he stands, what he needs to do and how the staff will help him, without demanding snaps or blaming his coaches"
        }
        (true, Hand::Even) => {
            "You ask honestly where he stands and what he needs to do: you speak up for him without making demands"
        }
        (true, Hand::Strong) => {
            "Your son has earned more, and you can say so plainly, on what he's done, without threatening to take him elsewhere"
        }
        (false, Hand::Weak) => {
            "You know what this interest could mean for your son: you're warm and grateful, you ask sensible questions about the coach's plans for him and who'll look after him, and you don't make demands"
        }
        (false, Hand::Even) => {
            "You're interested but careful: you ask about playing time, school and who'll look after your son, and you expect straight answers"
        }
        (false, Hand::Strong) => {
            "Schools are lining up for your son, and you know it: you're gracious but in no hurry, you ask hard questions and expect straight answers, and you can say he has other options without playing games"
        }
    };
    let then = if l.stake.contains("you have a say") || l.stake.contains("someone else in the family") {
        "It's not your call alone in the end: you speak for what you want for him, not for the decision"
    } else if m.ego >= 14.0 && l.hand == Hand::Strong {
        "You can be pointed about what your son is worth"
    } else {
        ""
    };
    if then.is_empty() { base.to_string() } else { format!("{base}. {then}") }
}
