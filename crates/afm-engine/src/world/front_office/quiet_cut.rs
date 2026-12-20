//! The quiet NIL cut (summer start, section 9; Cain "yes to all",
//! 2026-12-19): one of your players' deal for next July cut today, the
//! money free for recruits and transfers at once, and the man told when
//! his season is over, before the winter portal window.
//!
//! Before this, a cut on the desk was heard the moment you set it
//! (`college::set_deal` fires his answer, and the stay read reads the
//! desk's number for next July, `college::next_year_pay`), so the push
//! toward the portal landed in October with the season still to play.
//! The root of it: the desk held one number, read alike by your staff and
//! by him. A quiet plan keeps the number he knows (`Quiet::was`) beside
//! the desk's (`Quiet::to`) until he is told, and every read of his own
//! goes through `heard` (his stay read, his talking points).
//!
//! The ten items:
//! 1. His deal for next July, a number per pot, $0 by default (`plan`).
//! 2. The budget reads the new number from the day you file (`plan` sets
//!    the desk's deal through `college::put_deal`).
//! 3. He is told the day after his team's last game, never later than a
//!    week before the winter window (26 December); a team still playing
//!    then tells him on that day (`tell_due`, `last_day`).
//! 4. Until then his own reads keep his old deal (`heard`); your staff
//!    and the desk see the new one.
//! 5. His position coach tells him, with a line to you; `myself` makes it
//!    a meeting of yours (`tell`).
//! 6. His answer (`college::deal_reaction`) fires when he is told. Every
//!    promise he holds is named when you file (the game's question) and
//!    the morning before he is told (`day`).
//! 7. You can never spend money that isn't on the books: taking the plan
//!    off needs the room back, as a raise does, and a guaranteed deal
//!    can't be planned down (`take_off`, `plan`).
//! 8. Teammates hear only through him, one hop, after he knows
//!    (`stores::pass_on`).
//! 9. His family and agent hear the day he does (`stores::pass_on`).
//! 10. Your staff who know (his position coach, the NIL desk, the
//!     personnel director) keep it by their loyalty and trust in you; each
//!     Monday it can get out (`leaks`). Then he and his family hear early,
//!     his answer fires and he trusts you a little less.

use super::college as fc;
use super::{dollars, key, note};
use crate::calendar::{Date, Weekday, date_text};
use crate::world::folk::persona::wants::Kind as WantKind;
use crate::world::folk::persona::{Them, stores};
use crate::world::folk::scene::{self, Kind as Meet, Scene};
use crate::world::folk::talk_points::Topic;
use crate::world::folk::talks::Subject;
use crate::world::{World, ncaa};

/// A week's odds that one man who knows lets it slip, per point of his
/// odds of not keeping a secret (`stores::keep_odds`, 1 minus it): a man
/// with even odds leaks about once in a year of weeks, so a plan filed in
/// August and kept to December gets out about one time in five with three
/// men who know (proposed, not confirmed).
pub const LEAK_WEEK: f64 = 0.015;

/// The trust he loses in you when he hears it from someone else first
/// (proposed, not confirmed): about a broken small word.
pub const LEAK_TRUST: f32 = 0.04;

/// Days before the winter window's first day that the last telling day
/// falls: a week (26 December when the window opens on 2 January).
pub const BEFORE_WINDOW: i32 = 7;

/// One planned cut.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Quiet {
    pub id: u32,
    /// The day you filed it.
    pub filed: Date,
    /// His deal as he knows it: (revenue share, collective deal as
    /// written); the whole deal in the first before two pots.
    pub was: (f64, f64),
    /// The deal the desk holds for next July.
    pub to: (f64, f64),
    /// You tell him yourself, in a meeting of yours; else his position
    /// coach does.
    pub myself: bool,
    /// The day he heard, told or leaked; None while it is kept from him.
    pub heard: Option<Date>,
    /// He heard it from someone else first.
    #[serde(default)]
    pub leaked: bool,
    /// The morning-before line went out.
    #[serde(default)]
    pub warned: bool,
}

/// His untold plan, if he has one.
pub fn of(w: &World, id: u32) -> Option<&Quiet> {
    w.front_office.college.quiet.iter().find(|q| q.id == id && q.heard.is_none())
}

/// His plan, told or not (the desk's row shows when he was told).
pub fn any_of(w: &World, id: u32) -> Option<&Quiet> {
    w.front_office.college.quiet.iter().rev().find(|q| q.id == id)
}

/// His deal as he knows it: the old one while a quiet plan is kept from
/// him, else the desk's (`college::deal_of`).
pub fn heard(w: &World, id: u32) -> Option<(f64, f64)> {
    match of(w, id) {
        Some(q) => Some(q.was),
        None => fc::deal_of(w, id),
    }
}

/// The last day he can be told: a week before the winter window's first
/// day for the season in play.
pub fn last_day(w: &World) -> Date {
    crate::calendar::anchors::january_window(w.dates.season).0.add(-BEFORE_WINDOW)
}

/// Whether program `j`'s season is over as of the morning of `d`: no game
/// on or after it, the schedule this season's, and no postseason place
/// still to come (the bowls and playoffs are set on selection day; a team
/// under six wins can't be picked; proposed, not confirmed).
fn season_over(w: &World, j: usize, d: Date) -> bool {
    if w.college_year() != Some(w.dates.season) {
        return false;
    }
    let games = w.college_fixtures(Some(j));
    if games.is_empty() || games.iter().any(|f| !f.cancelled && f.date >= d) {
        return false;
    }
    if d > w.dates.title_game || d > w.dates.selection_day {
        return true;
    }
    let wins = games
        .iter()
        .filter_map(|f| f.score.map(|s| if f.home == j { s[0] > s[1] } else { s[1] > s[0] }))
        .filter(|&won| won)
        .count();
    wins < 6
}

/// Whether he is told on day `d` (item 3).
fn tell_due(w: &World, j: usize, d: Date) -> bool {
    d >= last_day(w) || season_over(w, j, d)
}

/// The day he will be told, as far as the schedule says today: the day
/// after the last game on it, never past `last_day`. A team that may
/// still get a postseason game shows the last day it could be told.
pub fn tell_on(w: &World, j: usize) -> Date {
    let last = last_day(w);
    if w.college_year() != Some(w.dates.season) {
        return last;
    }
    let after = w.college_fixtures(Some(j)).iter().filter(|f| !f.cancelled).map(|f| f.date).max().map(|d| d.add(1));
    match after {
        Some(d) if d <= last && season_over(w, j, d.max(w.today)) => d.max(w.today),
        _ => last,
    }
}

/// Whether a quiet plan can be filed today: a season ahead to keep it
/// through, and next July's payday after the day he is told.
fn can_plan(w: &World, j: usize) -> Result<(), String> {
    if !ncaa::two_pots(w.today) && !ncaa::nil_era(w.today.year()) {
        return Err("NIL deals are allowed from 1 July 2021.".into());
    }
    if tell_due(w, j, w.today) {
        return Err(
            "His season is over: there's nothing to wait for. Set his deal on the desk and he hears it today.".into()
        );
    }
    if fc::payday(w).date <= last_day(w) {
        return Err("This deal is paid on 1 July, before his season ends: a quiet plan waits for next July's deal, so file it once this payday has passed.".into());
    }
    Ok(())
}

/// What a quiet cut filed today would do, or why it can't be filed: the
/// game's question reads it before `plan` does anything.
pub struct Preview {
    /// His deal as he knows it, and the deal for next July.
    pub was: (f64, f64),
    pub to: (f64, f64),
    /// The day he is told, as the schedule stands.
    pub on: Date,
    /// He has a plan already: only its numbers change.
    pub again: bool,
}

/// The checks `plan` makes, in its words, with nothing changed.
pub fn preview(w: &World, id: u32, school: Option<f64>, coll: Option<f64>) -> Result<Preview, String> {
    let j = super::program(w).ok_or("You have no college job.")?;
    let i = super::index_of(w, id).ok_or("No such player.")?;
    let p = &w.people[i];
    if p.college != Some(j) || p.stage != crate::world::Stage::College {
        return Err("He isn't on your roster.".into());
    }
    if !fc::on_payroll(w, p, j) {
        return Err("He has no eligibility left: no NIL payday comes for him.".into());
    }
    if ncaa::service_academy(&w.programs[j]) {
        return Err("Your players are service members: federal ethics rules bar them from NIL money.".into());
    }
    if p.cal.portal.is_some() {
        return Err("He's in the portal: his NIL has ended.".into());
    }
    can_plan(w, j)?;
    if fc::contract_of(w, id).is_some() {
        return Err("His deal is guaranteed: a multi-year deal can be raised, never planned down.".into());
    }
    let two = ncaa::two_pots(w.today);
    if school.is_some_and(|x| x < 0.0) || coll.is_some_and(|x| x < 0.0) {
        return Err("A deal can't be below nothing.".into());
    }
    let had = of(w, id);
    // What he knows: his deal before the plan, or the plan's own.
    let was = had.map_or_else(|| fc::deal_now(w, id).unwrap_or((0.0, 0.0)), |q| q.was);
    let to = (school.unwrap_or(0.0), if two { coll.unwrap_or(0.0) } else { 0.0 });
    if to.0 + to.1 >= was.0 + was.1 - 0.5 {
        return Err(format!(
            "That isn't a cut: he makes {} now. Set a raise on the desk, and he hears it today.",
            dollars(was.0 + was.1)
        ));
    }
    // A plan's numbers raised back up need the room, as a raise does.
    let (now_s, now_c) = fc::deal_now(w, id).unwrap_or((0.0, 0.0));
    let b = fc::budget(w, j);
    if to.0 > now_s + 0.5 && !b.fits(to.0 - now_s) {
        return Err(format!("That's more than the {} left in your revenue share.", dollars(b.left.max(0.0))));
    }
    if two && to.1 > now_c + 0.5 && !b.fits_coll(to.1 - now_c) {
        return Err(format!("That's more than the {} left in the collective.", dollars(b.coll_left.max(0.0))));
    }
    Ok(Preview { was, to, on: tell_on(w, j), again: had.is_some() })
}

/// Files a quiet cut, or changes the numbers or who tells him on one you
/// filed. `school` and `coll` are the deal for next July (None: $0, item
/// 1); in one pot `coll` is refused. The money is free today (item 2).
pub fn plan(
    w: &mut World,
    id: u32,
    school: Option<f64>,
    coll: Option<f64>,
    myself: Option<bool>,
) -> Result<String, String> {
    let j = super::program(w).ok_or("You have no college job.")?;
    let i = super::index_of(w, id).ok_or("No such player.")?;
    let two = ncaa::two_pots(w.today);
    if coll.is_some_and(|c| c > 0.5) && !two {
        return Err("Before 1 July 2025 the collective's money is one pot: plan one number.".into());
    }
    let had = of(w, id).cloned();
    // Only who tells him changes.
    if had.is_some() && school.is_none() && coll.is_none() {
        let Some(m) = myself else { return Err("Missing amount.".into()) };
        if let Some(x) = w.front_office.college.quiet.iter_mut().find(|x| x.id == id && x.heard.is_none()) {
            x.myself = m;
        }
        let who = teller_words(w, i, m);
        return Ok(format!("{who} {} on {}.", w.people[i].name, date_text(tell_on(w, j))));
    }
    let Preview { was, to, .. } = preview(w, id, school, coll)?;
    // The desk's number moves today, through the desk's own tests.
    fc::put_deal(w, id, Some(to.0), two.then_some(to.1))?;
    let today = w.today;
    let myself = myself.or(had.as_ref().map(|q| q.myself)).unwrap_or(false);
    let desk = &mut w.front_office.college;
    desk.quiet.retain(|q| q.id != id);
    desk.quiet.push(Quiet { id, filed: today, was, to, myself, heard: None, leaked: false, warned: false });
    let name = w.people[i].name.clone();
    let on = date_text(tell_on(w, j));
    let who = teller_words(w, i, myself);
    note(
        w,
        format!("Planned a quiet NIL cut for {name}: {} from 1 July, told on {on}.", deal_words(two, to)),
        Some(id),
    );
    Ok(format!(
        "{name}'s deal for next July is {} on your books today, and the money is yours to spend. He still thinks he makes {}. {who} him on {on}.",
        deal_words(two, to),
        dollars(was.0 + was.1)
    ))
}

/// Takes a quiet plan off: his old deal back on the desk, if the money is
/// still there (item 7). Refused, with where the money went, if not.
pub fn take_off(w: &mut World, id: u32) -> Result<String, String> {
    let j = super::program(w).ok_or("You have no college job.")?;
    let q = of(w, id).cloned().ok_or("He has no quiet plan to take off.")?;
    let two = ncaa::two_pots(w.today);
    let b = fc::budget(w, j);
    let (now_s, now_c) = fc::deal_of(w, id).unwrap_or((0.0, 0.0));
    let short_s = (q.was.0 - now_s) - b.left.max(0.0);
    let short_c = if two { (q.was.1 - now_c) - b.coll_left.max(0.0) } else { 0.0 };
    if !b.fits(q.was.0 - now_s) || two && !b.fits_coll(q.was.1 - now_c) {
        let short = short_s.max(0.0) + short_c.max(0.0);
        return Err(format!(
            "The money is spent: you're {} short of his old deal. {}",
            dollars(short),
            where_it_went(w)
        ));
    }
    fc::put_deal(w, id, Some(q.was.0), two.then_some(q.was.1))?;
    w.front_office.college.quiet.retain(|x| !(x.id == id && x.heard.is_none()));
    let name = super::index_of(w, id).map_or_else(|| "He".to_string(), |i| w.people[i].name.clone());
    note(w, format!("Took the quiet NIL cut for {name} off."), Some(id));
    Ok(format!("{name}'s deal is back at {}. He never knew.", deal_words(two, q.was)))
}

/// Where the money went, in words: your biggest promises and portal offers.
fn where_it_went(w: &World) -> String {
    let desk = &w.front_office.college;
    let mut v: Vec<(f64, u32, &str)> = desk
        .board
        .iter()
        .filter(|t| t.offered.is_some() && t.pulled.is_none())
        .map(|t| (t.nil.unwrap_or(0.0) + t.nil_coll.unwrap_or(0.0), t.id, "promised to"))
        .chain(
            desk.portal
                .iter()
                .filter(|t| t.offered.is_some() && !t.settled)
                .map(|t| (t.nil.unwrap_or(0.0) + t.nil_coll.unwrap_or(0.0), t.id, "offered to")),
        )
        .chain(desk.signed.iter().map(|x| (x.1 + x.2, x.0, "signed with")))
        .filter(|x| x.0 >= 1.0)
        .collect();
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    let named: Vec<String> = v
        .iter()
        .take(3)
        .filter_map(|&(x, id, how)| {
            super::index_of(w, id).map(|i| format!("{} {how} {}", dollars(x), w.people[i].name))
        })
        .collect();
    if named.is_empty() {
        "It went to other players' deals on the desk.".into()
    } else {
        format!("It went to: {}.", named.join("; "))
    }
}

/// Who tells him, with the verb: "You tell" or "His position coach, Joe
/// Smith, tells".
fn teller_words(w: &World, i: usize, myself: bool) -> String {
    if myself { "You tell".into() } else { format!("{} tells", coach_words(w, i)) }
}

/// "His position coach, Joe Smith," or "Your staff".
fn coach_words(w: &World, i: usize) -> String {
    match crate::world::folk::talks::position_coach_now(w, i) {
        Some(c) => format!("His position coach, {},", w.coaches[c].name),
        None => "Your staff".into(),
    }
}

/// A deal in words, both pots apart.
fn deal_words(two: bool, (s, c): (f64, f64)) -> String {
    if two && c > 0.5 {
        format!("{} revenue share and a {} collective deal", dollars(s), dollars(c))
    } else {
        dollars(s + c)
    }
}

/// The men on your staff who know (item 10): his position coach, the NIL
/// desk and the personnel director. Only the first is a stored coach; the
/// other two are drawn as your staff (`Them::Drawn`), keyed to the program.
fn knowers(w: &World, i: usize, j: usize) -> Vec<Them> {
    let mut v = Vec::new();
    if let Some(c) = crate::world::folk::talks::position_coach_now(w, i) {
        v.push(Them::Coach(c));
    }
    v.push(Them::Drawn(WantKind::Staff, 0x4E1D_0000 ^ j as u64));
    v.push(Them::Drawn(WantKind::Staff, 0xD1EC_0000 ^ j as u64));
    v
}

/// Every line about a plan is news, never a decision that stops Continue
/// (planned moves, question 11); your meeting is on the calendar.
/// The day's work on the quiet plans: drop the men who left, warn the
/// morning before, tell the ones due, and on Mondays test the secret.
pub(crate) fn day(w: &mut World, j: usize, d: Date) {
    if w.front_office.college.quiet.is_empty() {
        return;
    }
    // A man who left (cut, the portal, out of eligibility) has no plan.
    let on: Vec<u32> = w.programs[j]
        .roster
        .iter()
        .map(|&i| &w.people[i])
        .filter(|p| fc::on_payroll(w, p, j) && p.cal.portal.is_none())
        .map(|p| p.player.id)
        .collect();
    // Told plans are kept for the desk's row until about next July's
    // payday (200 days from 26 December is mid-July).
    w.front_office.college.quiet.retain(|q| on.contains(&q.id) && q.heard.is_none_or(|h| h.add(200) > d));
    let ids: Vec<u32> = w.front_office.college.quiet.iter().filter(|q| q.heard.is_none()).map(|q| q.id).collect();
    for id in ids {
        let Some(i) = super::index_of(w, id) else { continue };
        if tell_due(w, j, d) {
            tell_him(w, j, i, d, false);
            continue;
        }
        if d.weekday() == Weekday::Mon && leaks(w, i, j, d) {
            tell_him(w, j, i, d, true);
            continue;
        }
        // The morning before (item 6, and planned moves' 7-day line).
        if !of(w, id).is_some_and(|q| q.warned) && tell_due(w, j, d.add(1)) {
            warn(w, i, d);
        }
    }
}

/// Whether one of the men who know lets it slip this week.
fn leaks(w: &World, i: usize, j: usize, d: Date) -> bool {
    let id = w.people[i].player.id;
    knowers(w, i, j).into_iter().enumerate().any(|(k, who)| {
        let slip = (1.0 - stores::keep_odds(w, who, true)) * LEAK_WEEK;
        key(w, 0x9C17_0000 ^ k as u64, (id as u64) << 20 ^ d.0 as u64) < slip
    })
}

/// The morning-before line: who tells him tomorrow, and every promise he
/// holds from you.
fn warn(w: &mut World, i: usize, d: Date) {
    let id = w.people[i].player.id;
    let myself = of(w, id).is_some_and(|q| q.myself);
    if let Some(q) = w.front_office.college.quiet.iter_mut().find(|q| q.id == id && q.heard.is_none()) {
        q.warned = true;
    }
    let who = teller_words(w, i, myself);
    let mut text = format!(
        "{who} {} tomorrow that his NIL deal for next year is cut. Take the plan off on the NIL desk today if you've changed your mind.",
        w.people[i].name
    );
    for line in crate::world::folk::parts::warn::pay_cut(w, id) {
        text.push(' ');
        text.push_str(&line);
    }
    super::tell_about(w, d, text, false, &[i]);
}

/// He hears it: told on his day, or from someone else first (`leaked`).
/// His answer fires now (item 6), his family and agent hear today and his
/// teammates through him (items 8 and 9).
pub(crate) fn tell_him(w: &mut World, j: usize, i: usize, d: Date, leaked: bool) {
    let id = w.people[i].player.id;
    let Some(q) = of(w, id).cloned() else { return };
    if let Some(x) = w.front_office.college.quiet.iter_mut().find(|x| x.id == id && x.heard.is_none()) {
        x.heard = Some(d);
        x.leaked = leaked;
    }
    let two = ncaa::two_pots(w.today);
    let (s, c) = fc::deal_of(w, id).unwrap_or(q.to);
    let r = fc::deal_reaction(w, i, j, s, c);
    let back = fc::remember(w, r);
    let name = w.people[i].name.clone();
    let first = name.split_whitespace().next().unwrap_or(&name).to_string();
    let words = format!("his NIL deal for next year was cut to {}", deal_words(two, (s, c)));
    stores::pass_on(w, Them::Player(id), &words);
    if leaked {
        stores::nudge_trust(w, Them::Player(id), -LEAK_TRUST);
        let text = format!(
            "{name} heard from someone else that {words}, before anyone on your staff told him. He trusts you a little less for it. {back}"
        );
        note(w, format!("{name} heard about his NIL cut before he was told."), Some(id));
        super::tell_about(w, d, text, false, &[i]);
        return;
    }
    if q.myself {
        // Your meeting: his answer is in it, and on the desk by his time.
        let mut s = Scene::new(Meet::OneOnOne, d, format!("Telling {name} about his deal"));
        s.a = id as u64;
        s.b = Topic::Subject(Subject::Money).code();
        s.place = "Your office in the football building".into();
        s.narrate(format!("{first} sits down across from you. He doesn't know yet: {words}. It's yours to tell him."));
        scene::add(w, s);
        note(w, format!("Told {name} about his NIL cut yourself."), Some(id));
        super::tell_about(w, d, format!("You sit down with {name} today to tell him {words}. {back}"), false, &[i]);
        return;
    }
    let who = coach_words(w, i);
    note(w, format!("{name} was told about his NIL cut."), Some(id));
    super::tell_about(w, d, format!("{who} sat down with {name} today and told him {words}. {back}"), false, &[i]);
}
