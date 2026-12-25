//! Your own dates (`docs/design/exploding-offers.md`): you put a day on an
//! offer of yours, on his place or on something you add for it (a bigger NIL
//! number, a promise on his role), and your class holds his place until then.
//!
//! - **What it costs.** A week's notice is how recruiting works. Less than
//!   that and his family and his high school coach take it a little badly.
//!   Pulling the offer before the day breaks your word like any offer you
//!   pull. Moving the day unasked or taking it back makes your next dates
//!   less believed; so does offering him again once it passed.
//! - **He may ask for more time**, once: a letter you answer
//!   (`Deadline::asked`). A week more when he asks costs nothing, and his
//!   family remembers it.
//! - **On the day** he says yes, even past a full class, for you gave your
//!   word, or the offer is gone (or the extra, and your offer stands at what
//!   it was).
//!
//! Every size here is Claude's: proposed, not confirmed.

use super::*;
use crate::positions::{POSITION_COUNT, Position};
use crate::world::data::Division;
use crate::world::folk::claims::Ear;
use crate::world::folk::{case, pledge};
use crate::world::ground::{people as gp, standing};
use crate::world::small_college;

/// The furthest off a day you can name: past it, it isn't a date but a wish.
pub const LONGEST: i32 = 45;
/// The days of notice nobody can blame you for.
pub const FAIR_NOTICE: i32 = 7;
/// What a short date costs with his family, in Ground's standing points
/// (a broken word costs 12); his high school coach takes half.
const SHORT: f32 = -2.0;
/// The same for a day or two.
const AMBUSH: f32 = -4.0;
/// What giving the week they asked for is worth with his family.
const GAVE_TIME: f32 = 1.5;
/// What a date moved unasked or taken back costs your name, as a share of
/// one that slid; and one offered again after it passed.
const MOVED: f32 = 0.25;
const TOOK_BACK: f32 = 0.5;

/// What you put the day on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ask {
    /// His place: the offer is gone after it.
    Place,
    /// Something more, only until the day: new yearly numbers (the
    /// school's, the collective's), a promise on his role, or both.
    More { money: Option<(Option<f64>, Option<f64>)>, promise: Option<pledge::Kind> },
}

/// The next day the class signing next can sign with a school at `to`,
/// today's left out: December's early period, or February's signing day, a
/// small college's first (`small_college`).
pub(crate) fn next_signing(w: &World, to: Division, d: Date) -> Date {
    use crate::calendar::anchors::{early_signing, signing_day};
    let season = rec::next_class(w) - 1;
    let early = early_signing(season).filter(|&e| d < e && !small_college::signs_from_february(to));
    early.unwrap_or_else(|| signing_day(season))
}

/// The last day you can name today: the eve of the next signing day, and no
/// more than six weeks off.
pub fn last_day(w: &World) -> Date {
    let to = fo::program(w).map_or(Division::FBS, |j| w.programs[j].division);
    next_signing(w, to, w.today).add(-1).min(w.today.add(LONGEST))
}

/// Your date running on a recruit.
pub fn open(w: &World, id: u32) -> Option<&Deadline> {
    open_on(w, id, fo::program(w)?)
}

/// Your last date on a recruit, running or over.
pub fn last(w: &World, id: u32) -> Option<&Deadline> {
    last_on(w, id, fo::program(w)?)
}

/// The dates other schools have on a recruit that you have heard of.
pub fn rivals(w: &World, id: u32) -> impl Iterator<Item = &Deadline> {
    let mine = fo::program(w);
    w.deadlines.of(id).iter().filter(move |x| x.known && Some(x.prog) != mine)
}

/// What hangs on a date of yours: "his place", "the bigger number".
pub fn what(ends: &Ends) -> &'static str {
    match ends {
        Ends::Place => "his place",
        Ends::Extra(e) => match (e.back.is_some(), e.promise) {
            (true, true) => "the bigger number and your promise",
            (true, false) => "the bigger number",
            _ => "your promise on his role",
        },
    }
}

/// The verb after [`what`]: "is" for one thing, "are" for two.
pub fn is(ends: &Ends) -> &'static str {
    match ends {
        Ends::Extra(e) if e.back.is_some() && e.promise => "are",
        _ => "is",
    }
}

/// The yearly number he falls back to once your date passes; None when no
/// money hangs on it, or you have taken his number to that or under it
/// since.
pub fn falls_to(w: &World, x: &Deadline) -> Option<(Option<f64>, Option<f64>)> {
    let Ends::Extra(Extra { back: Some(back), .. }) = x.ends else { return None };
    let sum = |n: (Option<f64>, Option<f64>)| n.0.unwrap_or(0.0) + n.1.unwrap_or(0.0);
    (sum(fo::college::numbers(w, x.id)) > sum(back)).then_some(back)
}

/// How your date on him ended, for his file; None while it runs.
pub fn ended_words(w: &World, x: &Deadline) -> Option<String> {
    let by = date_words(x.by);
    Some(match x.state {
        State::Open => return None,
        State::Yes(d) => format!("He said yes to your date of {by} on {}.", date_words(d)),
        State::Gone(_) if x.is_extra() => {
            format!("Your date of {by} passed without his word, and {} went with it.", what(&x.ends))
        }
        State::Gone(_) => format!("Your date of {by} passed without his word, and the offer went with it."),
        State::Slid(_) => format!("Your date of {by} passed, and the offer stayed."),
        State::Off(d) => format!("Your date of {by} was off on {}.", date_words(d)),
        State::Elsewhere(d) => match w.person_at(x.id).and_then(|i| w.people[i].cal.commit) {
            Some(c) if Some(c.0) != fo::program(w) => {
                format!("He chose {} on {}, before your date of {by}.", w.program_name(c.0), date_words(d))
            }
            _ => format!("He chose another school on {}, before your date of {by}.", date_words(d)),
        },
    })
}

/// Another school's date on him as his side tells it, running or over.
pub fn rival_words(w: &World, x: &Deadline) -> String {
    let school = w.program_name(x.prog);
    let by = date_words(x.by);
    let extra = x.is_extra();
    match x.state {
        State::Open if extra => format!("{school}'s best number is good until {by}."),
        State::Open if x.more > 0 => format!("{school} gave him more time: his place there is his until {by}."),
        State::Open => format!("{school} holds his place until {by}, and gives it away after."),
        State::Yes(d) => format!("He said yes to {school}'s date of {by} on {}.", date_words(d)),
        State::Gone(_) if extra => format!("{school}'s best number ran out on {by}: he let it go."),
        State::Gone(_) => format!("He let {school}'s date of {by} pass, and his place there is gone."),
        State::Slid(_) => format!("{school}'s date of {by} came and went, and its offer is still out."),
        State::Off(_) => format!("{school}'s date of {by} is off."),
        State::Elsewhere(_) => format!("He chose another school before {school}'s date of {by}."),
    }
}

/// The day his date took the place away, while offering him again would
/// tell people your dates mean little.
pub fn again(w: &World, id: u32) -> Option<Date> {
    let x = last(w, id).filter(|x| x.ends == Ends::Place)?;
    matches!(x.state, State::Gone(d) if d.days_to(w.today) < BACK_OFF).then_some(x.by)
}

/// What people make of your dates by now; None while you have no record
/// worth a word.
pub fn name_words(w: &World) -> Option<&'static str> {
    let (kept, slid) = w.deadlines.name(coach_of(w, fo::program(w)?)?);
    match record_of(kept, slid) {
        r if r < 0.52 => Some("People have seen your dates move, so they weigh less than they did."),
        r if r > 0.75 => Some("Your dates have held, and people on the trail know it."),
        _ => None,
    }
}

/// The places your dates hold: men you gave a day who haven't answered.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Held {
    pub all: usize,
    pub at: [usize; POSITION_COUNT],
}

/// The places held by program `j`'s dates today (yours: no AI staff holds
/// one, its first yes takes the place).
pub fn held(w: &World, j: usize) -> Held {
    let mut h = Held::default();
    if fo::program(w) != Some(j) {
        return h;
    }
    for x in w.deadlines.dates.iter().filter(|x| x.prog == j && x.open()) {
        let Some(i) = w.person_at(x.id) else { continue };
        let p = &w.people[i];
        if p.cal.signed.is_none() && p.cal.commit.is_none_or(|c| c.0 != j) {
            h.all += 1;
            h.at[p.player.position.index()] += 1;
        }
    }
    h
}

/// Whose place is held at a position (or anywhere in the class) and until
/// when, for the man told to wait: the first one to run out.
pub fn holder(w: &World, j: usize, pos: Option<Position>) -> Option<(String, Date)> {
    w.deadlines
        .dates
        .iter()
        .filter(|x| x.prog == j && x.open())
        .filter_map(|x| Some((x, w.person_at(x.id)?)))
        .filter(|(_, i)| pos.is_none_or(|q| w.people[*i].player.position == q))
        .min_by_key(|(x, _)| (x.by, x.id))
        .map(|(x, i)| (w.people[i].name.clone(), x.by))
}

/// Why you can't put a day on his offer, or his place in the world.
pub fn set_rule(w: &World, id: u32) -> Result<usize, String> {
    let i = new_rule(w, id)?;
    if !fo::college::offered_here(w, id) {
        return Err("He doesn't hold your offer.".into());
    }
    Ok(i)
}

/// The same for an offer you haven't made yet, for one that carries its day
/// from the start (a talk).
pub fn new_rule(w: &World, id: u32) -> Result<usize, String> {
    let j = fo::college::board_mine(w)?;
    let i = w.person_at(id).ok_or("No such player.")?;
    let p = &w.people[i];
    if p.stage != Stage::HighSchool {
        return Err("He gives no word before signing day: only a high school recruit commits by a date.".into());
    }
    if p.cal.signed.is_some() {
        return Err("He has signed.".into());
    }
    let class = rec::next_class(w);
    if p.class_of < class {
        return Err("His class has had its signing day: he answers on one of the late ones this spring.".into());
    }
    if p.class_of > class {
        return Err(format!("He can't commit to a date yet: only the class of {class} can."));
    }
    if p.cal.commit.is_some_and(|c| c.0 == j) {
        return Err("He's committed to you already.".into());
    }
    if let Some(x) = open(w, id) {
        return Err(format!("He has a date from you already: {}.", date_words(x.by)));
    }
    if last_day(w) <= w.today {
        return Err("Signing day is tomorrow: he answers with his letter.".into());
    }
    let left = crate::world::counts::places_left(w, j);
    let holds = held(w, j);
    if left.open == 0 {
        return Err("Your class has no place left to hold for him.".into());
    }
    if left.open <= holds.all {
        return Err("Your dates hold every place your class has left.".into());
    }
    Ok(i)
}

/// Why you can't add something for a day today: his numbers and promises as
/// they stand.
fn more_rule(w: &World, i: usize, j: usize, ask: &Ask) -> Result<(), String> {
    let Ask::More { money, promise } = ask else { return Ok(()) };
    if money.is_none() && promise.is_none() {
        return Err("Say what you add for the day: a bigger number or a promise.".into());
    }
    if let Some(new) = money {
        let id = w.people[i].player.id;
        let sum = |x: (Option<f64>, Option<f64>)| x.0.unwrap_or(0.0) + x.1.unwrap_or(0.0);
        if sum(*new) <= sum(fo::college::numbers(w, id)) {
            return Err("That isn't more than he has from you today.".into());
        }
        fo::college::promise_rule(w, j, id, new.0, new.1)?;
    }
    if promise.is_some() && case::of(&w.people[i], j).is_some_and(|c| c.promise != 0) {
        return Err("He has a promise on his role from you already.".into());
    }
    Ok(())
}

/// The days a date you set today for `by` gives him, or why not.
fn notice(w: &World, by: Date) -> Result<i32, String> {
    let n = w.today.days_to(by);
    if n < 1 {
        return Err("Give him at least a day.".into());
    }
    if by > last_day(w) {
        return Err(format!("The last day you can name today is {}.", date_words(last_day(w))));
    }
    Ok(n)
}

/// Everything a date needs before you can set it: the man, your class, the
/// day and what you add.
pub fn check(w: &World, id: u32, by: Date, ask: &Ask) -> Result<usize, String> {
    let i = set_rule(w, id)?;
    notice(w, by)?;
    more_rule(w, i, fo::program(w).ok_or("You have no college job.")?, ask)?;
    Ok(i)
}

/// The same for the place in an offer you make in the same breath.
pub fn check_new(w: &World, id: u32, by: Date) -> Result<usize, String> {
    let i = new_rule(w, id)?;
    notice(w, by)?;
    Ok(i)
}

/// A date of yours as it starts today.
fn starts(w: &World, i: usize, j: usize, by: Date, ends: Ends) -> Result<Deadline, String> {
    let (id, pos) = (w.people[i].player.id, w.people[i].player.position);
    let left = crate::world::counts::places_left(w, j).at[pos.index()].saturating_sub(held(w, j).at[pos.index()]);
    let today = w.today;
    let seed = w.options.seed as u64 ^ (j as u64) << 40 ^ (today.0 as u64) << 16;
    Ok(Deadline {
        id,
        prog: j,
        coach: coach_of(w, j).ok_or("You have no college job.")?,
        set: today,
        by,
        ends,
        state: State::Open,
        answers: answer_day(seed, id, today, by),
        more: 0,
        asked: None,
        stands: false,
        left: left.min(9) as u8,
        soft: 0.0,
        known: false,
        next: None,
    })
}

/// Puts a day on an offer of yours (`Ask`). A man who takes the bigger
/// number at once needs no date: he commits.
pub fn set(w: &mut World, id: u32, by: Date, ask: Ask) -> Result<String, String> {
    let i = check(w, id, by, &ask)?;
    let n = w.today.days_to(by);
    let j = fo::program(w).ok_or("You have no college job.")?;
    let mine = |w: &World| w.people[i].cal.commit.is_some_and(|c| c.0 == j);
    let ends = match ask {
        Ask::Place => Ends::Place,
        Ask::More { money, promise } => {
            let mut e = Extra::default();
            if let Some((nil, coll)) = money {
                e.back = Some(fo::college::numbers(w, id));
                let said = fo::college::set_promise(w, id, nil, coll)?;
                if mine(w) {
                    return Ok(said);
                }
            }
            if let Some(k) = promise {
                e.promise = pledge::make(w, i, j, k, Ear::Decider).is_some();
                if let Some(yes) = fo::college::yes_now(w, j, id) {
                    return Ok(yes);
                }
            }
            Ends::Extra(e)
        }
    };
    let x = starts(w, i, j, by, ends)?;
    w.deadlines.put(x);
    count(w, j, Counted::Set);
    let name = w.people[i].name.clone();
    if n < FAIR_NOTICE {
        let by_points = if n <= 2 { AMBUSH } else { SHORT };
        let words = if n == 1 {
            format!("You gave {name} one day to decide the next four years.")
        } else {
            format!("You gave {name} {n} days to decide.")
        };
        heard_at_home(w, i, j, by_points, words);
    }
    let day = date_words(by);
    let text = match ends {
        Ends::Place => format!(
            "{name} has until {day} to take his place. Your class holds it for him until then, and the offer is gone after it."
        ),
        Ends::Extra(_) => {
            format!("{name} has until {day} for {}. After it your offer stands at what it was.", what(&ends))
        }
    };
    fo::note(w, text.clone(), Some(id));
    Ok(text)
}

/// A moment his family keeps, and his high school coach at half.
fn heard_at_home(w: &mut World, i: usize, j: usize, by: f32, words: String) {
    if standing::seat_program(w) != Some(j) {
        return;
    }
    let d = w.today;
    let (fam, hs) = (gp::family_of(w, i), w.people[i].hs);
    standing::grant(w, j, fam, by, Some(words.clone()), d);
    if let Some(c) = gp::head_coach_of(w, hs) {
        standing::grant(w, j, c, by / 2.0, Some(words), d);
    }
}

/// Why you can't move his day today.
pub fn extend_rule(w: &World, id: u32) -> Result<Deadline, String> {
    fo::college::board_mine(w)?;
    let x = *open(w, id).ok_or("He has no date from you.")?;
    if last_day(w) <= x.by {
        return Err("There is no later day to give him: signing day is next.".into());
    }
    Ok(x)
}

/// Whether he asked for more time and you haven't answered.
pub fn waits(w: &World, x: &Deadline) -> bool {
    x.open() && x.asked.is_some() && !x.stands && x.more == 0 && w.today <= x.by
}

/// Moves his day back. When he asked for it, it costs nothing and his family
/// remembers it; unasked, people learn your days can move.
pub fn extend(w: &mut World, id: u32, to: Date) -> Result<String, String> {
    let x = extend_rule(w, id)?;
    if to <= x.by {
        return Err(format!("He has until {} already.", date_words(x.by)));
    }
    if to > last_day(w) {
        return Err(format!("The last day you can name today is {}.", date_words(last_day(w))));
    }
    let i = w.person_at(id).ok_or("No such player.")?;
    let asked = waits(w, &x);
    let k = w.deadlines.at(id, x.prog, Deadline::open).ok_or("He has no date from you.")?;
    more_time(w, k, to);
    let name = w.people[i].name.clone();
    if asked {
        heard_at_home(w, i, x.prog, GAVE_TIME, format!("You gave {name} the time we asked for."));
    } else {
        w.deadlines.book(x.coach, 0.0, MOVED);
    }
    let text = format!(
        "{name} has until {} now{}.",
        date_words(to),
        if asked { ", as he asked" } else { ". Nobody asked you to move it, and people notice" }
    );
    fo::note(w, text.clone(), Some(id));
    Ok(text)
}

/// The day you gave him stands, whatever he asked.
pub fn stand(w: &mut World, id: u32) -> Result<String, String> {
    let x = *open(w, id).ok_or("He has no date from you.")?;
    let i = w.person_at(id).ok_or("No such player.")?;
    let k = w.deadlines.at(id, x.prog, Deadline::open).ok_or("He has no date from you.")?;
    w.deadlines.dates[k].stands = true;
    let text = format!("You told {} the date stands: {}.", w.people[i].name, date_words(x.by));
    fo::note(w, text.clone(), Some(id));
    Ok(text)
}

/// Takes the day off his offer: it stands as it is, whatever came with the
/// date included, and your next dates are worth a little less.
pub fn take_off(w: &mut World, id: u32) -> Result<String, String> {
    fo::college::board_mine(w)?;
    let x = *open(w, id).ok_or("He has no date from you.")?;
    let i = w.person_at(id).ok_or("No such player.")?;
    let d = w.today;
    let k = w.deadlines.at(id, x.prog, Deadline::open).ok_or("He has no date from you.")?;
    w.deadlines.dates[k].state = State::Off(d);
    w.deadlines.book(x.coach, 0.0, TOOK_BACK);
    let text = format!(
        "The date on {}'s offer is off: he can take his time, and {}. The next one you set will be believed a little less.",
        w.people[i].name,
        if x.is_extra() { "what you added stays with it" } else { "your place for him is no longer held" }
    );
    fo::note(w, text.clone(), Some(id));
    Ok(text)
}

/// You pulled his offer with a day running: the date goes with it, and it
/// was worth nothing.
pub(crate) fn pulled(w: &mut World, id: u32, j: usize) {
    let d = w.today;
    if let Some(k) = w.deadlines.at(id, j, Deadline::open) {
        let coach = w.deadlines.dates[k].coach;
        w.deadlines.dates[k].state = State::Off(d);
        w.deadlines.book(coach, 0.0, 1.0);
    }
}

/// You offer him again after his date took the place away: the day meant
/// less than you said.
pub(crate) fn came_back(w: &mut World, id: u32, j: usize) {
    let Some(x) = last_on(w, id, j).copied() else { return };
    if x.ends == Ends::Place && matches!(x.state, State::Gone(d) if d.days_to(w.today) < BACK_OFF) {
        w.deadlines.book(x.coach, 0.0, TOOK_BACK);
    }
}

/// What your extra is worth to him, in appeal points: the money against
/// what he had before the date, and the promise's pull.
fn worth(w: &World, i: usize, j: usize, e: &Extra) -> f64 {
    let money = e.back.map_or(0.0, |back| {
        let before = fo::college::money_at(w, i, back);
        rec::appeal(w, i, j, None) - rec::appeal(w, i, j, Some(before))
    });
    let promise = if e.promise { case::of(&w.people[i], j).map_or(0.0, |c| c.pledge as f64) } else { 0.0 };
    money + promise
}

/// What your date weighs with him today.
pub(crate) fn weigh(w: &World, i: usize, x: &Deadline) -> Option<Weighed> {
    let _paid = rec::PaidScope::open(w);
    let r = fo::offer_read::plain(w, i, x.prog, None, 0.0)?;
    let extra = match &x.ends {
        Ends::Extra(e) => Some(worth(w, i, x.prog, e)),
        Ends::Place => None,
    };
    Some(weighed(w, i, x, r.lead, r.next, r.bar, extra))
}

/// The lead he needs from you today (`front_office::offer_read`): on the day
/// he answers your date and from then on what waiting would cost him counts;
/// before it, only his own bar.
pub(crate) fn bar_today(w: &World, i: usize, j: usize, bar: f64, next: Option<usize>) -> f64 {
    let Some(x) = open_on(w, w.people[i].player.id, j).filter(|x| w.today >= x.answers) else { return bar };
    let extra = match &x.ends {
        Ends::Extra(e) => Some(worth(w, i, j, e)),
        Ends::Place => None,
    };
    weighed(w, i, x, 0.0, next, bar, extra).need
}

/// He says yes to your date, in the evening of his day.
pub(super) fn says_yes(w: &mut World, x: &Deadline, _d: Date) {
    fo::college::date_yes(w, x.prog, x.id);
}

/// His yes to your date in your recruiting coordinator's words, for the
/// board's line: how near the end it came, and whether he was there on his
/// own.
pub(crate) fn yes_words(w: &World, i: usize, x: &Deadline) -> String {
    let p = &w.people[i];
    // `commit_now` has read how pressed it was.
    let x = last_on(w, x.id, x.prog).unwrap_or(x);
    format!("{} ({}) commits to you. {}", p.name, p.player.position, yes_line(w, x))
}

/// How his yes to your date came, a sentence or two for the memo and the
/// board's line.
pub fn yes_line(w: &World, x: &Deadline) -> String {
    let day = date_words(x.by);
    let what = if x.is_extra() { "what you put on the table" } else { "his place" };
    match (x.was_pressed(), pick(seed_of(w, x) ^ 0x55, x.id, 2)) {
        (false, 0) => format!("It came inside your date of {day}, and he was nearly there without it."),
        (false, _) => format!("He took {what} before {day}, and he sounded sure."),
        (true, 0) => format!(
            "He didn't want to lose {what} after {day}. He was pushed into it, so stay close to him, for others will call."
        ),
        (true, _) => format!(
            "It came against your date of {day}. He would have liked more time, and his word is softer for it over the next weeks."
        ),
    }
}

/// Who calls about your date for his side: "He", "His mother", "His
/// parents".
pub fn caller(w: &World, i: usize) -> &'static str {
    match w.people[i].family.decider {
        Decider::Himself => "He",
        _ => crate::world::folk::dialogue::decider_words(w, i),
    }
}

/// Your day passed without his word: his place goes back to your class, or
/// the extra goes and your offer stands at what it was.
pub(super) fn passed(w: &mut World, i: usize, x: &Deadline, d: Date, why: &str) {
    let name = w.people[i].name.clone();
    let day = date_words(x.by);
    match x.ends {
        Ends::Place => fo::college::date_passed(w, x.id, None),
        Ends::Extra(e) => {
            let back = falls_to(w, x);
            fo::college::date_passed(w, x.id, Some(back));
            if e.promise {
                let j = x.prog;
                if let Some(c) = w.people[i].cal.cases.iter_mut().find(|c| c.prog as usize == j) {
                    c.promise = 0;
                    c.pledge = 0.0;
                }
                w.folk.usage_pledges.retain(|u| !(u.0 == x.id && u.1 == j));
            }
        }
    }
    gone(w, i, x, d, Some(why));
    let text = match x.ends {
        Ends::Place => {
            format!("{name} let your date of {day} pass: {why}. The offer is gone, and his place is open again.")
        }
        Ends::Extra(_) => {
            format!(
                "{name} let your date of {day} pass: {why}. What you added for it is gone; your offer stands at what it was."
            )
        }
    };
    fo::note(w, text, Some(x.id));
}

/// Whether you hear of another school's date on a recruit: from him or his
/// people when you're one of his top three, else now and then, more when he
/// holds your offer.
pub(super) fn hears(w: &World, i: usize, x: &Deadline) -> bool {
    let Some(j) = fo::program(w).filter(|&j| j != x.prog) else { return false };
    let Some(t) = w.front_office.college.board.iter().find(|t| t.id == x.id) else { return false };
    let offered = t.offered.is_some() && t.pulled.is_none();
    if !offered && !t.priority {
        return false;
    }
    if offered && fo::college::race_at(w, i).iter().take(3).any(|r| r.0 == j) {
        return true;
    }
    key_uniform(seed_of(w, x) ^ 0x4EA2, x.id as u64) < if offered { 0.5 } else { 0.25 }
}

/// Your staff's guess at what he does with a date.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Guess {
    LetsItGo,
    Leans,
    CoinFlip,
    Takes,
}

/// Your staff's guess from the lead it sees, the lead he needs on the day
/// and the lead he'd need with no day on it.
fn guess_of(lead: f64, need: f64, bar: f64) -> Guess {
    match lead - need {
        _ if lead >= bar => Guess::Takes,
        m if m >= 0.015 => Guess::Takes,
        m if m >= -0.01 => Guess::CoinFlip,
        m if m >= -0.035 => Guess::Leans,
        _ => Guess::LetsItGo,
    }
}

/// How your running date looks today, as your staff reads him.
pub fn now(w: &World, id: u32) -> Option<Guess> {
    let x = *open(w, id)?;
    let i = w.person_at(id)?;
    let _paid = rec::PaidScope::open(w);
    let r = fo::offer_read::plain(w, i, x.prog, None, 0.0)?;
    let need = weigh(w, i, &x)?.need;
    Some(guess_of(fo::offer_read::staff_lead(w, i, &r), need, r.bar))
}

/// A date before you set it, as your recruiting coordinator reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct Preview {
    pub guess: Guess,
    pub words: String,
    /// What speaks for it and against it, loudest first.
    pub good: Vec<String>,
    pub bad: Vec<String>,
    /// What the notice itself costs you at home, if anything.
    pub cost: Option<String>,
}

/// A date you haven't set yet, as he would weigh it today.
pub(super) struct Before {
    pub x: Deadline,
    /// Where the offer stands with what you'd add counted.
    pub r: fo::offer_read::OfferRead,
    /// What the day weighs with him.
    pub wg: Weighed,
}

/// The read of a date before it is set: his race with what you'd add
/// counted, or, for an offer you make in the same breath, as it would stand
/// (`fresh`).
pub(super) fn before(
    w: &World,
    i: usize,
    j: usize,
    by: Date,
    ask: Ask,
    fresh: Option<fo::offer_read::OfferRead>,
) -> Result<Before, String> {
    let _paid = rec::PaidScope::open(w);
    let (money, lift, ends) = match ask {
        Ask::Place => (None, 0.0, Ends::Place),
        Ask::More { money, promise } => (
            money.map(|m| fo::college::money_at(w, i, m)),
            promise.map_or(0.0, |k| pledge::worth(w, i, j, k, Ear::Decider)),
            Ends::Extra(Extra { back: money, promise: promise.is_some() }),
        ),
    };
    let r = match fresh {
        Some(r) => r,
        None => fo::offer_read::plain(w, i, j, money, lift).ok_or("He isn't in a race of yours.")?,
    };
    let extra = matches!(ask, Ask::More { .. })
        .then(|| lift + money.map_or(0.0, |m| rec::appeal(w, i, j, Some(m)) - rec::appeal(w, i, j, None)));
    let x = starts(w, i, j, by, ends)?;
    let wg = weighed(w, i, &x, r.lead, r.next, r.bar, extra);
    Ok(Before { x, r, wg })
}

/// The lead he'd want on his own day (`college::hs_bar`) from which your
/// staff says he takes his time: a recruit who means to choose in December
/// or February, not in the summer.
const SLOW_BAR: f64 = 0.1;

/// How a date on his offer would go, before you set it: the read of a staff
/// that knows him, never the sums (`offer_read::staff_lead`'s notch off
/// included).
pub fn preview(w: &World, id: u32, by: Date, ask: Ask) -> Result<Preview, String> {
    let i = check(w, id, by, &ask)?;
    let n = w.today.days_to(by);
    let j = fo::program(w).ok_or("You have no college job.")?;
    let _paid = rec::PaidScope::open(w);
    let Before { x, r, wg } = before(w, i, j, by, ask, None)?;
    let (coach, left, extra, push, q) = (x.coach, x.left, wg.extra, wg.push, wg.belief);
    let pos = w.people[i].player.position;
    let lead = fo::offer_read::staff_lead(w, i, &r);
    let guess = guess_of(lead, wg.need, r.bar);
    let p = &w.people[i];
    let next = r.next.map(|k| w.program_name(k).to_string());
    let (mut good, mut bad) = (Vec::new(), Vec::new());
    match (&next, lead) {
        (None, _) => good.push("Nobody else has offered him.".to_string()),
        (Some(k), l) if l < 0.0 => bad.push(format!("{k} is ahead of you with him, and no date changes that.")),
        (Some(k), l) if l >= fo::offer_read::CLEAR => good.push(format!("You're well ahead of {k} with him.")),
        (Some(k), _) => bad.push(format!("It's close between you and {k}.")),
    }
    if q >= 0.55 {
        good.push(match (extra.is_some(), left) {
            (true, _) => "He'd believe it goes after the day.".to_string(),
            (_, 0) => format!("He'd believe it: your class is full at {}, and he'd be one more.", pos.name()),
            (_, 1) => format!("He'd believe it: it's your last place at {}.", pos.name()),
            _ => "He'd believe the place will be gone.".to_string(),
        });
    } else if q < 0.4 {
        bad.push(if record(w, coach) < 0.5 {
            "You've let dates slide before, and people know it.".to_string()
        } else if rec::recruiting_stars(p) as f64 - usual_stars(w, j) > 0.8 {
            "He knows you'd never walk away from a player like him.".to_string()
        } else if left >= 3 {
            format!("He can count: you have {left} places left at {}.", pos.name())
        } else {
            "He doesn't know yet what your word on a day is worth.".to_string()
        });
    }
    if let Some(e) = extra {
        if e >= 0.012 {
            good.push("What you add means something to him.".to_string());
        } else {
            bad.push("What you add barely moves him.".to_string());
        }
    }
    match p.family.decider {
        Decider::Parent => bad.push("His parents have the last word, and they won't be hurried.".to_string()),
        Decider::Grandparent => bad.push("His grandparents have the last word, and they won't be hurried.".to_string()),
        Decider::Handler => bad.push("His trainer has the last word, and will want to shop him around.".to_string()),
        Decider::Himself => good.push("It's his own decision to make.".to_string()),
    }
    if push.pride >= 0.008 {
        bad.push("He's proud, and won't like being told when.".to_string());
    }
    if let Some(k) = next.filter(|_| push.unseen > 0.0) {
        bad.push(format!("He hasn't taken his official visit to {k} yet."));
    }
    if had_official(p, j) {
        good.push("He has had his official visit with you.".to_string());
    } else if push.early >= 2.0 * EARLY_WEEK {
        bad.push("He hasn't had his official visit with you, and it's early for him to choose.".to_string());
    }
    // His own plan stays his; what shows is that he takes his time, and a
    // read that isn't a yes always says why.
    if r.bar >= SLOW_BAR || (bad.is_empty() && !matches!(guess, Guess::Takes)) {
        bad.push("He isn't in a hurry to choose.".to_string());
    }
    let words = match guess {
        Guess::Takes if lead >= r.bar && extra.is_some() => "He'd say yes to this today: you don't need the date.",
        Guess::Takes => "He'd say yes by then.",
        Guess::CoinFlip => "It could go either way.",
        Guess::Leans => "He'd more likely let it pass.",
        Guess::LetsItGo => "He'd let it pass.",
    }
    .to_string();
    let cost = match n {
        1 | 2 => {
            Some("A day or two is an ambush: his family and his high school coach will take it badly.".to_string())
        }
        3..FAIR_NOTICE => {
            Some("Under a week's notice, his family and his high school coach will take it a little badly.".to_string())
        }
        _ => None,
    };
    Ok(Preview { guess, words, good, bad, cost })
}
