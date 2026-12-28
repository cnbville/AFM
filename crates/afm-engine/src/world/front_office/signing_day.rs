//! What a signing day left behind (the class page), and why each recruit
//! you offered chose another school. Your college seat's desk keeps both:
//! the page used to be read from the day itself, so it was empty the next
//! morning, and a lost recruit's reason was read later from whatever was
//! still on the desk, so a man who couldn't qualify or had no place read as
//! one you were in the race for.
//!
//! - [`chose`] runs the moment a recruit gives his word or his letter to
//!   another school (`recruiting::commit_now`, the signing stage), while his
//!   commitment, your offer and his race still stand as he weighed them.
//! - [`close`] runs once the day's letters are in (`college::after_stage`)
//!   and keeps the day: the letters, your commits who didn't sign and why,
//!   the men told there was no place and the class's rank.
//!
//! Nothing in the world reads any of it. How it works:
//! `docs/reference/how-it-works/recruiting.md`, "Signing day's board".

use crate::calendar::Date;
use crate::calendar::text::date_words;
use crate::same::Same;
use crate::world::deadlines::{self, Ends, State};
use crate::world::{World, class_rank};

use super::college;

/// Lost recruits kept: about two classes' worth of offers (proposed, not
/// confirmed).
const KEEP_LOSSES: usize = 400;

/// Signing days kept: December's and February's of one class.
const KEEP_DAYS: usize = 2;

/// What decided a recruit against you, the first that holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Kind {
    /// The academic line kept him from signing with you, not with them.
    CantSign,
    /// You had no place for him: he was told so, or his yes was waiting.
    NoPlace,
    /// He was committed to you and flipped.
    Flipped,
    /// You had pulled your offer.
    Pulled,
    /// Your offer had ended with the date you put on it (`deadlines`).
    Dated,
    /// You were in his race, and they were ahead.
    #[default]
    Race,
}

/// A recruit you offered, or who was committed to you, choosing another
/// school.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Loss {
    pub id: u32,
    pub date: Date,
    /// The school he chose.
    pub to: usize,
    pub kind: Kind,
    /// Why, in a sentence, as he chose.
    pub why: String,
    /// The first signing day on which his word to `to` no longer stood: he
    /// is open again, so from then on you haven't lost him.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open: Option<Date>,
}

impl Loss {
    /// Whether this choice stood once the letters of day `d` were in.
    pub fn stood(&self, d: Date) -> bool {
        self.date <= d && self.open.is_none_or(|o| o > d)
    }
}

/// A letter of the day.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Kept {
    pub id: u32,
    pub to: usize,
    pub ours: bool,
    /// He signed somewhere other than where he was committed.
    pub flip: bool,
    pub line: String,
}

/// Why a commitment of yours didn't sign on the day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Wait {
    /// Your program changed head coaches this cycle.
    NewCoach,
    /// His grades or his test score are close to the line.
    Grades,
    /// His family saves the choice for a signing-day show.
    Show,
    /// He was always going to decide in February.
    February,
    /// He asked for more time.
    Time,
    /// A small college signs its high schoolers from February on
    /// (`small_college::signs_from_february`).
    Level,
    /// February came and no scholarship place reached him.
    LeftOver,
}

/// A commitment of yours who didn't sign on the day, and why. His name is
/// kept with him: a senior nobody signs leaves the world.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct HeldOff {
    pub id: u32,
    pub name: String,
    pub pos: String,
    pub why: String,
}

/// One signing day of yours, as its letters left it.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Day {
    pub date: Date,
    /// The class that signed (its fall).
    pub class: i32,
    pub letters: Vec<Kept>,
    pub held: Vec<HeldOff>,
    /// Commitments told that morning there was no place for them.
    pub told: Vec<HeldOff>,
    /// Where the class stood once the letters were in: (its place, of how
    /// many) in the division and in the conference.
    pub rank: (Option<u32>, usize),
    pub conf: (Option<u32>, usize),
}

/// What your desk keeps of signing days.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Book {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub days: Vec<Day>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub losses: Vec<Loss>,
    /// Commitments told there was no place for them, whoever told them.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub no_place: Vec<(u32, Date)>,
}

impl Book {
    pub fn is_empty(&self) -> bool {
        *self == Book::default()
    }
}

/// Your program with a desk of its own.
fn seat(w: &World) -> Option<usize> {
    super::program(w).filter(|&j| w.front_office.college.program == Some(j))
}

/// The signing days your desk keeps, the latest first.
pub fn days(w: &World) -> impl Iterator<Item = &Day> {
    seat(w).into_iter().flat_map(|_| w.front_office.college.sign_days.days.iter().rev())
}

/// Every recruit who chose another school over yours, as kept, oldest first.
pub fn losses(w: &World) -> impl Iterator<Item = &Loss> {
    seat(w).into_iter().flat_map(|_| w.front_office.college.sign_days.losses.iter())
}

/// Why a recruit chose the school he is with over yours, None when you
/// weren't after him.
pub fn loss(w: &World, id: u32) -> Option<&Loss> {
    seat(w)?;
    w.front_office.college.sign_days.losses.iter().rev().find(|l| l.id == id)
}

/// The kept reason recruit `id` chose program `to`, his last choice or an
/// earlier one.
pub fn loss_to(w: &World, id: u32, to: usize) -> Option<&Loss> {
    losses(w).filter(|l| (l.id, l.to) == (id, to)).last()
}

/// How far ahead `chosen` was of `yours` for him, reason by reason, as his
/// decision weighs them today: home, playing time, the money, development,
/// the name, academics and the facilities (taken out of the name, as the
/// rooms are a reason of their own).
pub fn edges(w: &World, i: usize, chosen: usize, yours: usize) -> [f64; 7] {
    use crate::world::capital::race::rooms_part;
    let (a, b) = (college::reasons(w, i, chosen), college::reasons(w, i, yours));
    let (ra, rb) = (rooms_part(w, i, chosen), rooms_part(w, i, yours));
    let mut e: [f64; 7] = std::array::from_fn(|k| if k < 6 { a[k].0 - b[k].0 } else { 0.0 });
    e[4] -= ra.0 - rb.0;
    e[6] = (ra.0 + ra.1) - (rb.0 + rb.1);
    e
}

/// The reasons of [`edges`], as a coach names them.
pub const REASONS: [&str; 7] =
    ["distance from home", "playing time", "the money", "development", "the name", "academics", "the facilities"];

/// The academic line that stops him at `j`, as a fact: `short_of_line`
/// without the advice behind it.
fn line_fact(w: &World, j: usize, i: usize) -> Option<String> {
    let s = college::short_of_line(w, j, i)?;
    let s = s.strip_prefix("Your staff: ").unwrap_or(&s);
    let end = s.find(" As things stand").unwrap_or(s.len());
    Some(s[..end].trim_end_matches('.').to_string())
}

/// Why he chose `to` over your program `j`, read as he chooses. None when
/// neither your offer nor his commitment ever stood between you.
fn read(w: &World, j: usize, i: usize, to: usize) -> Option<Loss> {
    let p = &w.people[i];
    let id = p.player.id;
    let desk = &w.front_office.college;
    let target = desk.board.iter().find(|t| t.id == id);
    let pulled = target.is_some_and(|t| t.pulled.is_some());
    let mine = p.cal.commit.is_some_and(|c| c.0 == j);
    // An offer made to him since opened the door again.
    let last_offer = target.and_then(|t| t.offered);
    let told = desk.sign_days.no_place.iter().any(|x| x.0 == id && last_offer.is_none_or(|o| o <= x.1));
    let offered = p.cal.offers.contains(&j)
        || p.cal.early_offers.iter().any(|o| o.0 == j)
        || target.is_some_and(|t| t.offered.is_some());
    // Your offer ended with your date, and none has followed it: the day it
    // named, and the evening he let it pass.
    let ran_out =
        deadlines::last_on(w, id, j).filter(|x| x.ends == Ends::Place && !offered).and_then(|x| match x.state {
            State::Gone(d) => Some((x.by, d)),
            _ => None,
        });
    if !(mine || told || offered || ran_out.is_some()) {
        return None;
    }
    let school = w.program_name(to);
    // A date of theirs that made him choose before he was ready.
    let hurried = deadlines::last_on(w, id, to).filter(|x| x.state == State::Yes(w.today) && x.was_pressed());
    let hurry = |s: String| match hurried {
        Some(x) => format!("{s} Its date of {} hurried his choice.", date_words(x.by)),
        None => s,
    };
    let race = || {
        let e = edges(w, i, to, j);
        (0..e.len()).max_by(|&a, &b| e[a].same_cmp(&e[b]).then(b.cmp(&a))).filter(|&k| e[k] > 0.004)
    };
    // A line both schools keep didn't decide between them.
    let line = line_fact(w, j, i).filter(|_| college::short_of_line(w, to, i).is_none());
    let (kind, why) = if let Some(line) = line {
        (Kind::CantSign, format!("He couldn't sign with you: {line}."))
    } else if told {
        (Kind::NoPlace, "He was told your class had no place for him.".to_string())
    } else if mine {
        (
            Kind::Flipped,
            hurry(match race() {
                Some(k) => format!("He was committed to you and flipped to {school}, ahead on {}.", REASONS[k]),
                None => format!("He was committed to you and flipped to {school}."),
            }),
        )
    } else if desk.class_places.waiting.iter().any(|x| x.0 == id) {
        (Kind::NoPlace, "He was ready to say yes to you, and your class had no place for him.".to_string())
    } else if pulled {
        (Kind::Pulled, "You had pulled your offer when he chose.".to_string())
    } else if let Some((by, d)) = ran_out {
        let why = w.deadlines.told(id, d).map_or(String::new(), |s| format!(": {s}"));
        (Kind::Dated, format!("Your offer had run out on {} without his word{why}.", date_words(by)))
    } else {
        (
            Kind::Race,
            hurry(match race() {
                Some(k) => format!("{school} was ahead of you on {}.", REASONS[k]),
                None => format!("No single edge: {school} was the better fit to his family."),
            }),
        )
    };
    Some(Loss { id, date: w.today, to, kind, why, open: None })
}

/// A recruit gives his word or his letter to program `to`: your desk keeps
/// why it wasn't you, read before his record changes.
pub(crate) fn chose(w: &mut World, i: usize, to: usize) {
    let Some(j) = seat(w).filter(|&j| j != to) else { return };
    // A signature where he had already given his word is the same choice.
    if w.people[i].cal.commit.is_some_and(|c| c.0 == to) && loss(w, w.people[i].player.id).is_some_and(|l| l.to == to) {
        return;
    }
    let Some(l) = read(w, j, i, to) else { return };
    let book = &mut w.front_office.college.sign_days;
    // A choice he later changes stays: the day it stood reads it still.
    book.losses.retain(|x| (x.id, x.to) != (l.id, l.to));
    book.losses.push(l);
    if book.losses.len() > KEEP_LOSSES {
        book.losses.remove(0);
    }
}

/// A commitment of yours was told there is no place for him.
pub(crate) fn told(w: &mut World, id: u32, d: Date) {
    if seat(w).is_none() {
        return;
    }
    let book = &mut w.front_office.college.sign_days;
    book.no_place.retain(|x| x.0 != id && x.1.days_to(d) < 400);
    book.no_place.push((id, d));
}

/// Why commitment `i` of your program `j` didn't sign today, in a sentence,
/// with the school still after him if one is.
fn wait_words(w: &World, j: usize, i: usize, wait: Wait, rival: Option<usize>) -> String {
    let mut s = match (line_fact(w, j, i), wait) {
        (Some(line), _) => format!("He can't sign yet: {line}."),
        (_, Wait::NewCoach) => {
            "You have a new head coach this cycle, and he wants to know the staff before he signs.".to_string()
        }
        (_, Wait::Grades) => "His grades sit close to the line: he waits for this term's marks.".to_string(),
        (_, Wait::Show) => "His family is saving the signature for a show in February.".to_string(),
        (_, Wait::February) => "He always meant to sign in February.".to_string(),
        (_, Wait::Time) => "He and his family asked for more time.".to_string(),
        (_, Wait::Level) => "Your level signs its high school class from February on.".to_string(),
        (_, Wait::LeftOver) => "No scholarship place was left for him when the letters landed.".to_string(),
    };
    if let Some(r) = rival {
        s.push_str(&format!(" {} is still after him.", w.program_name(r)));
    }
    s
}

/// The day's letters are in: your desk keeps the day. `held` is each of
/// your commitments who didn't sign (his place in `people`, why, and the
/// other school that would take him today).
pub(crate) fn close(w: &mut World, class: i32, held: &[(usize, Wait, Option<usize>)], told: &[u32]) {
    let Some(j) = seat(w) else { return };
    let letters = crate::world::scouting::film::there::letters(w)
        .into_iter()
        .map(|l| Kept { id: w.people[l.i].player.id, to: l.program, ours: l.ours, flip: l.flip, line: l.line })
        .collect();
    let man = |i: usize, why: String| {
        let p = &w.people[i].player;
        HeldOff { id: p.id, name: w.people[i].name.clone(), pos: p.position.name().to_string(), why }
    };
    let held = held.iter().map(|&(i, wait, rival)| man(i, wait_words(w, j, i, wait, rival))).collect();
    let told = told
        .iter()
        .filter_map(|&id| w.person_at(id))
        .map(|i| man(i, "Your class had no place for him, and he was told so.".to_string()))
        .collect();
    let at = class_rank::place(w, &class_rank::scores(w, class), j);
    let day =
        Day { date: w.today, class, letters, held, told, rank: (at.rank, at.of), conf: (at.conf_rank, at.conf_of) };
    // The choices whose man is with that school no longer.
    let again: Vec<(u32, usize)> = losses(w)
        .filter(|l| l.open.is_none())
        .filter(|l| {
            w.person_at(l.id).is_some_and(|i| {
                let cal = &w.people[i].cal;
                let with = cal.signed.as_ref().map(|s| s.program).or(cal.commit.map(|c| c.0));
                with != Some(l.to)
            })
        })
        .map(|l| (l.id, l.to))
        .collect();
    let today = w.today;
    let book = &mut w.front_office.college.sign_days;
    for l in book.losses.iter_mut().filter(|l| l.open.is_none() && again.contains(&(l.id, l.to))) {
        l.open = Some(today);
    }
    book.days.retain(|d| d.class == class && d.date != day.date);
    book.days.push(day);
    let over = book.days.len().saturating_sub(KEEP_DAYS);
    book.days.drain(..over);
}

/// The true reason of a choice [`chose`] just kept, where the caller knows
/// it better than his race does.
pub(crate) fn because(w: &mut World, id: u32, why: String) {
    if let Some(l) = w.front_office.college.sign_days.losses.iter_mut().rev().find(|l| l.id == id) {
        l.why = why;
    }
}
