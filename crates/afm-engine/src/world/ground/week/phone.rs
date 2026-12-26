//! The day on Ground (GR12-GR15): who moved overnight on the morning map, the
//! in-flight list of everything you're waiting on, your calls and the
//! coaches calling back at their hour, the night calls from the road, and
//! the calls that stop the day at their minute (live moments).

use super::road::{Visited, names};
use super::{CallBack, Done, DoneKind, Moved, monday_of, seat_program};
use crate::calendar::short_text;
use crate::calendar::{Date, Moment, Weekday};
use crate::world::World;
use crate::world::ground::people::{self, Who};
use crate::world::ground::standing::{self, Contact, Level};
use crate::world::scouting::Kind;

/// A call's time on the ledger (GR50: 10 to 20 minutes).
pub const CALL_HOURS: f32 = 0.25;
/// How long a coach who called back waits on the line for you, minutes:
/// past it he hangs up (proposed, not confirmed).
pub const WAITS: i32 = 60;

/// A local minute's clock ("1:20 PM", `calendar::text`).
pub use crate::calendar::clock;

fn eastern(w: &World, d: Date, minute: u16) -> Moment {
    w.seat_zone().to_eastern(Moment::at(d, minute / 60, minute % 60))
}

/// Your coach index (the head coach at a college seat).
fn you(w: &World) -> Option<usize> {
    w.career.as_ref().map(|c| c.coach)
}

/// A person's area in words ("Carver, Columbus").
pub fn where_words(w: &World, who: Who) -> String {
    match people::school(w, who) {
        Some(h) => {
            let a = w.high_schools.get(h).map(|s| crate::world::ground::areas::area(s.ground_area).name);
            match a {
                Some(a) => format!("{}, {a}", w.school_name(h)),
                None => w.school_name(h).to_string(),
            }
        }
        None => people::role(w, who),
    }
}

// --- The morning map (GR15) ---------------------------------------------------------------

/// Each person's level with your staff, for everyone your seat keeps a
/// memory with.
fn levels(w: &World, prog: usize) -> Vec<(Who, u8)> {
    let mut v: Vec<(Who, u8)> = Vec::new();
    for m in &w.ground.memories {
        if v.last().is_some_and(|x| x.0 == m.who) {
            continue;
        }
        v.push((m.who, standing::level(w, prog, m.who) as u8));
    }
    v
}

/// The 5 AM stop: who reached a level and who slipped from one since
/// yesterday's morning, each with why.
pub(crate) fn morning(w: &mut World, prog: usize, d: Date) {
    if w.ground.week.overnight_day == Some(d) {
        return;
    }
    let first = w.ground.week.overnight_day.is_none();
    let now = levels(w, prog);
    let old = std::mem::take(&mut w.ground.week.levels);
    let mut moved: Vec<Moved> = Vec::new();
    if !first {
        for &(who, to) in &now {
            let from = match old.binary_search_by(|x| x.0.cmp(&who)) {
                Ok(i) => old[i].1,
                // His first memory of your staff: he stood where your
                // program's and your men's own ties had him.
                Err(_) => standing::holders(w, prog)
                    .into_iter()
                    .map(|h| Level::of(standing::base(w, who, h)) as u8)
                    .max()
                    .unwrap_or(0),
            };
            if to != from {
                let why = standing::why(w, prog, who);
                let why = why.split_once(": ").map_or(String::new(), |x| x.1.to_string());
                moved.push(Moved { who, from, to, why });
            }
        }
    }
    let wk = &mut w.ground.week;
    wk.levels = now;
    wk.moved = moved;
    wk.overnight_day = Some(d);
}

/// One man's day on the road, from the log.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RoadDay {
    pub man: u32,
    pub area: u16,
    pub schools: usize,
    pub kids: usize,
}

/// A day's road so far, man by man: how many schools he made and recruits
/// he saw.
pub fn road_day(w: &World, d: Date) -> Vec<RoadDay> {
    let mut v: Vec<RoadDay> = Vec::new();
    for x in w.ground.week.log.iter().filter(|x| x.date == d && x.kind == DoneKind::Visit && has_come(w, x)) {
        let (Some(man), Some(area)) = (x.man, x.area) else { continue };
        match v.iter_mut().find(|r| r.man == man) {
            Some(r) => {
                r.schools += 1;
                r.kids += x.ids.len();
            }
            None => v.push(RoadDay { man, area, schools: 1, kids: x.ids.len() }),
        }
    }
    v
}

/// Whether a line of the log has happened by now, on your clock: a visit
/// and a coach's hour are written ahead of their time.
pub fn has_come(w: &World, x: &Done) -> bool {
    w.has_come(eastern(w, x.date, x.minute))
}

// --- Your calls (GR53) and calls back (GR12, GR14) ---------------------------------------

/// Whether a person picks up at a local minute: in his hour (a coach's
/// planning period, a counselor's school morning, a trainer's evening) or,
/// for a coach, in the evening after practice.
pub fn picks_up(w: &World, who: Who, minute: u16) -> bool {
    let h = people::makeup(w, who).hour;
    let in_hour = minute >= h && minute < h + 50;
    let evening = matches!(who, Who::Coach(_)) && (19 * 60..21 * 60 + 30).contains(&minute);
    in_hour || evening
}

/// His next hour from a local minute on a day: today if it's still ahead,
/// else the next school day (a summer day too: he keeps his hours).
fn next_hour(w: &World, who: Who, d: Date, minute: u16) -> (Date, u16) {
    let h = people::makeup(w, who).hour;
    let mut day = if minute < h { d } else { d.add(1) };
    while matches!(day.weekday(), Weekday::Sat | Weekday::Sun) {
        day = day.add(1);
    }
    (day, h)
}

/// Whether a call with him matters enough to stop your day: he's Trusted
/// or better with you, or his school has a kid in the next two classes you
/// offered, a three-star or better, or (developer's loop DL7) one your
/// staff reads over your level's starter bar whatever his stars.
fn matters(w: &World, prog: usize, who: Who) -> bool {
    if standing::level(w, prog, who) >= Level::Trusted {
        return true;
    }
    let Some(h) = people::school(w, who) else { return false };
    let season = w.dates.season;
    let bar = crate::world::ground::campaign::goals::starter_bar(w, prog);
    let staff = crate::world::scouting::readers::Staff::Program(prog);
    w.people.iter().any(|q| {
        q.hs == h
            && matches!(q.stage, crate::world::Stage::HighSchool)
            && q.class_of > season
            && q.class_of <= season + 2
            && (q.cal.offers.contains(&prog)
                || q.stars >= 3
                || crate::world::scouting::readers::read(w, staff, q.player.id)
                    .is_some_and(|(_, _, f)| f.ceiling.0 >= bar))
    })
}

/// Where a coach's call back stands on your clock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Line {
    /// His hour hasn't come.
    Ahead,
    /// He's on the line now: you can take it.
    On,
    /// You didn't pick up and he hung up.
    Gone,
}

/// Where a call back stands now: he rings at his hour and waits `WAITS`
/// minutes.
pub fn line(w: &World, c: &CallBack) -> Line {
    let at = eastern(w, c.date, c.minute);
    let now = w.now();
    if now < at.add_minutes(-1) {
        Line::Ahead
    } else if now > at.add_minutes(WAITS) {
        Line::Gone
    } else {
        Line::On
    }
}

/// The calls back you're waiting on, the first to ring first.
pub fn waiting(w: &World) -> Vec<&CallBack> {
    let mut v: Vec<&CallBack> = w.ground.week.phone.iter().filter(|c| c.state == 0).collect();
    v.sort_by_key(|c| (c.date, c.minute, c.id));
    v
}

/// Whether he calls once more if you miss him (GR14): a man who trusts your
/// staff does, once.
pub fn tries_again(w: &World, prog: usize, c: &CallBack) -> bool {
    c.tries == 0 && standing::level(w, prog, c.who) >= Level::Trusted
}

/// The day a call back comes, in words: "today" or "Tue 14 Apr".
pub fn day_words(w: &World, c: &CallBack) -> String {
    if c.date == w.today { "today".to_string() } else { short_text(c.date) }
}

/// What came of a call you made.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reached {
    /// He picked up.
    Up,
    /// He was calling you back that very minute, and you took it.
    Back,
    /// He's teaching: he calls back.
    Not,
}

/// A call you made: what came of it, in words and as it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Called {
    pub said: String,
    pub reached: Reached,
}

/// Whether you've talked with him on the phone in the week of `w.today`:
/// he picked up, or you took his call back.
pub fn talked(w: &World, who: Who) -> bool {
    let monday = monday_of(w.today);
    w.ground.week.log.iter().any(|x| {
        x.who == Some(who)
            && x.date >= monday
            && (x.kind == DoneKind::Call || x.kind == DoneKind::CallBack && x.matters)
    })
}

/// You call a high school coach (GR53): it counts by your name. In his hour
/// (or in the evening) he picks up; otherwise you leave a message and he
/// calls back at his next hour. 15 minutes on your ledger.
pub fn call(w: &mut World, who: Who) -> Result<Called, String> {
    let prog = seat_program(w).ok_or("Ground's week is for a college seat.")?;
    if super::off_now(w) {
        return Err("You're off this week: your coordinator holds the phones.".into());
    }
    if people::school(w, who).is_none() && !matches!(who, Who::Trainer(_) | Who::SevenOnSeven(_)) {
        return Err("He isn't at a school now.".into());
    }
    let me = you(w).ok_or("Start a career first.")?;
    let d = w.today;
    let minute = w.local_now().minute.max(5 * 60);
    let name = people::name(w, who);
    // You left him a message already: on the line now, this call is his; with
    // his hour still ahead, a second message changes nothing.
    if let Some(c) = waiting(w).into_iter().find(|c| c.who == who).cloned() {
        match line(w, &c) {
            Line::On => return Ok(Called { said: take(w, c.id)?, reached: Reached::Back }),
            Line::Ahead if !picks_up(w, who, minute) => {
                return Err(format!(
                    "You left {name} a message: he calls back {} at {}.",
                    day_words(w, &c),
                    clock(c.minute)
                ));
            }
            // You reach him first, or leave a new message after missing him.
            _ => set_state(w, c.id, 1),
        }
    }
    let at = where_words(w, who);
    w.ground.week.book(d, &format!("Call: {name}"), CALL_HOURS, true);
    if let Some(p) = w.ground.week.calls.iter_mut().find(|p| p.who == who && p.state == 0) {
        p.state = 1;
    }
    if picks_up(w, who, minute) {
        let before = standing::level(w, prog, who);
        if !w.ground.off {
            standing::contact(w, prog, Some(me), who, Contact::Call, 1.0, d);
        }
        let after = standing::level(w, prog, who);
        let text = if after > before {
            format!("You called {name} ({at}): {}.", after.name())
        } else {
            format!("You called {name} ({at}).")
        };
        log(w, d, minute, DoneKind::Call, Some(who), text.clone(), false, if after > before { after as u8 } else { 0 });
        return Ok(Called { said: text, reached: Reached::Up });
    }
    let (day, hour) = next_hour(w, who, d, minute);
    let m = matters(w, prog, who);
    if !m {
        // He calls back between things: you talk at his hour.
        if !w.ground.off {
            standing::contact(w, prog, Some(me), who, Contact::Call, 1.0, d);
        }
        let text = format!("{name} ({at}) called back at {}.", clock(hour));
        log(w, day, hour, DoneKind::CallBack, Some(who), text, false, 0);
        let said = format!("{name} is teaching: he'll call back at his {} planning period.", clock(hour));
        return Ok(Called { said, reached: Reached::Not });
    }
    let id = w.ground.week.next();
    w.ground.week.phone.push(CallBack { id, who, date: day, minute: hour, matters: true, state: 0, tries: 0 });
    let said = format!(
        "{name} is teaching. You left a message: he calls back {} at {}.",
        if day == d { "today".to_string() } else { short_text(day) },
        clock(hour)
    );
    Ok(Called { said, reached: Reached::Not })
}

#[allow(clippy::too_many_arguments)]
fn log(w: &mut World, d: Date, minute: u16, kind: DoneKind, who: Option<Who>, text: String, matters: bool, level: u8) {
    let id = w.ground.week.next();
    let area = who.and_then(|x| people::school(w, x)).and_then(|h| w.high_schools.get(h)).map(|s| s.ground_area);
    let school = who.and_then(|x| people::school(w, x)).map(|h| h as u32);
    w.ground.week.log.push(Done {
        id,
        date: d,
        minute,
        kind,
        man: None,
        area,
        school,
        who,
        ids: Vec::new(),
        text,
        matters,
        heard: false,
        level,
    });
}

/// You take a coach's call back (GR14): now, while he's on the line.
pub fn take(w: &mut World, id: u32) -> Result<String, String> {
    let prog = seat_program(w).ok_or("Ground's week is for a college seat.")?;
    let me = you(w).ok_or("Start a career first.")?;
    let k = w.ground.week.phone.iter().position(|c| c.id == id && c.state == 0).ok_or("No such call waiting.")?;
    let c = w.ground.week.phone[k].clone();
    match line(w, &c) {
        Line::Ahead => return Err(format!("He calls at {}.", clock(c.minute))),
        Line::Gone => return Err("He's off the line: the moment passed.".into()),
        Line::On => {}
    }
    let name = people::name(w, c.who);
    let place = where_words(w, c.who);
    let before = standing::level(w, prog, c.who);
    if !w.ground.off {
        standing::contact(w, prog, Some(me), c.who, Contact::Call, 1.0, w.today);
    }
    let after = standing::level(w, prog, c.who);
    w.ground.week.phone[k].state = 1;
    let d = w.today;
    w.ground.week.book(d, &format!("Call back: {name}"), CALL_HOURS, true);
    let text = if after > before {
        format!("{name} ({place}) called back and you took it: {}.", after.name())
    } else {
        format!("{name} ({place}) called back and you took it.")
    };
    log(
        w,
        d,
        c.minute,
        DoneKind::CallBack,
        Some(c.who),
        text.clone(),
        true,
        if after > before { after as u8 } else { 0 },
    );
    Ok(text)
}

/// The day's calls back that went by: your coordinator takes them on your
/// week off (his call, GR58); otherwise a coach who barely knows you
/// doesn't call again (GR14), and a Trusted one tries once more.
pub(crate) fn lapse(w: &mut World, prog: usize, d: Date) {
    let off = super::off_now(w) || super::super::staff_only(w, d);
    let list: Vec<CallBack> = w.ground.week.phone.iter().filter(|c| c.state == 0).cloned().collect();
    for c in list {
        let gone = c.date < d || line(w, &c) == Line::Gone;
        let due = c.date <= d;
        let name = people::name(w, c.who);
        let place = where_words(w, c.who);
        if off && due {
            if let Some(coord) = super::coordinator(w, prog)
                && !w.ground.off
            {
                standing::contact(w, prog, Some(coord), c.who, Contact::Call, 1.0, d);
            }
            set_state(w, c.id, 2);
            let who = super::coordinator(w, prog)
                .map_or_else(|| "Your coordinator".into(), |x| super::last_name(w, x as u32));
            log(
                w,
                d,
                c.minute,
                DoneKind::CallBack,
                Some(c.who),
                format!("{who} took {name}'s call ({place})."),
                false,
                0,
            );
            continue;
        }
        if !gone {
            continue;
        }
        if tries_again(w, prog, &c) {
            let (day, hour) = next_hour(w, c.who, d.add(-1).max(c.date), c.minute.saturating_add(1));
            if let Some(x) = w.ground.week.phone.iter_mut().find(|x| x.id == c.id) {
                x.date = day.max(d);
                x.minute = hour;
                x.tries = 1;
            }
            continue;
        }
        set_state(w, c.id, 3);
        log(
            w,
            c.date,
            c.minute,
            DoneKind::Missed,
            Some(c.who),
            format!("{name} ({place}) called back and you missed him; he didn't call again."),
            false,
            0,
        );
    }
}

fn set_state(w: &mut World, id: u32, s: u8) {
    if let Some(x) = w.ground.week.phone.iter_mut().find(|x| x.id == id) {
        x.state = s;
    }
}

// --- The night calls (GR13) ---------------------------------------------------------------

const OPENERS: [&str; 6] = [
    "Long day in {area}.",
    "{area} today.",
    "Just got back to the hotel.",
    "Checking in from {area}.",
    "Good day on the road.",
    "Quick one from {area}.",
];

/// Your staff's read of where a kid could get to tonight (developer's loop
/// DL7): its file with your man's look of today in it, the way he tells it
/// on the phone before his report is written. None without a look.
fn tonight_ceiling(w: &World, prog: usize, man: usize, i: usize, d: Date) -> Option<f64> {
    use crate::world::scouting::{file, readers};
    let staff = readers::Staff::Program(prog);
    let id = w.people[i].player.id;
    let (rds, looks, codes) = readers::evidence(w, staff, id);
    let his = readers::COACH + man as u32;
    let kept: Vec<file::Evidence> = looks
        .into_iter()
        .filter(|l| {
            l.date.add(rds[l.reader].lag(l.kind, id, l.date)) <= d || (codes.get(l.reader) == Some(&his) && l.date == d)
        })
        .collect();
    if kept.is_empty() {
        return None;
    }
    let f = file::read(w, i, &rds, &kept, &readers::norms(w, staff, i), readers::medical_rating(w, staff), None);
    Some(f.ceiling.0)
}

/// Whether your man's first look at a kid tonight is one to stop your
/// evening for (DL7): a four-star or better, as before, or a kid under the
/// stars you usually sign whom your staff now reads over your level's
/// starter bar (`goals::starter_bar`, `star_line`), whatever his stars.
/// Returns the call's line for the second.
fn special(w: &World, prog: usize, man: usize, i: usize, d: Date) -> (bool, Option<String>) {
    use crate::world::ground::campaign::goals;
    let q = &w.people[i];
    if q.stars >= goals::star_line(w, prog) {
        return (q.stars >= 4, None);
    }
    let bar = goals::starter_bar(w, prog);
    match tonight_ceiling(w, prog, man, i, d) {
        Some(c) if c >= bar => {
            let stars = match q.stars {
                0 => "nobody's ranked him".to_string(),
                1 => "he's a one-star".to_string(),
                n => format!("he's a {}-star", ["", "one", "two", "three", "four"][n.min(4) as usize]),
            };
            (true, Some(format!("I know {stars}, but {} can start for us.", crate::world::names::surname_of(&q.name))))
        }
        _ => (q.stars >= 4, None),
    }
}

/// A man's night call from the road, 7 to 10 PM, in his own voice: his
/// schools, who he saw, where he stands with the coaches. It stops your
/// evening (GR14) when a coach moved up a level with him, or he saw for
/// the first time a 4-star or better, or a kid your staff now reads over
/// your bar whatever his stars (`special`).
pub(crate) fn night_call(w: &mut World, prog: usize, man: usize, area: u16, lines: &[Visited], k: u16, d: Date) {
    // Your own day on the road: you were there, and you don't call yourself.
    if crate::world::stories::seat_coach(w) == Some(man) {
        return;
    }
    let a = crate::world::ground::areas::area(area);
    let open = OPENERS[(crate::world::ground::key(&[0x41A7, man as u64]) % OPENERS.len() as u64) as usize]
        .replace("{area}", a.name);
    let mut parts: Vec<String> = vec![open];
    let mut matters = false;
    let mut all: Vec<u32> = Vec::new();
    let mut level = 0u8;
    let mut found: Vec<String> = Vec::new();
    let since = super::road::recruiting_year(d);
    for v in lines {
        let school = w.school_name(v.school).to_string();
        if v.seen.is_empty() {
            parts.push(format!("Sat with the coach at {school}."));
        } else {
            parts.push(format!("Saw {} at {school}.", told(w, &v.seen)));
        }
        if let Some(c) = v.coach
            && v.after > v.before
        {
            parts.push(format!("{} {}.", people::name(w, c), up_words(v.after)));
            if v.after >= Level::Known {
                matters = true;
                level = level.max(v.after as u8);
            }
        }
        for &id in &v.seen {
            let Some(i) = crate::world::scouting::place(w, id) else { continue };
            let first = !w.scouting.dept.looks.get(&id).is_some_and(|l| {
                l.iter().any(|l| {
                    matches!(l.kind, Kind::Practice | Kind::Game | Kind::Camp) && l.date >= since && l.date < d
                })
            });
            if first {
                let (stop, line) = special(w, prog, man, i, d);
                matters |= stop;
                found.extend(line);
            }
        }
        all.extend(v.seen.iter().copied());
    }
    parts.extend(found);
    let minute = (19 * 60 + 25 * k).min(21 * 60 + 50);
    let text = format!("{}: \"{}\"", super::man_words(w, man as u32), parts.join(" "));
    let id = w.ground.week.next();
    w.ground.week.log.push(Done {
        id,
        date: d,
        minute,
        kind: DoneKind::NightCall,
        man: Some(man as u32),
        area: Some(area),
        school: None,
        who: None,
        ids: all,
        text,
        matters,
        heard: false,
        level,
    });
}

/// How many kids of one school a man names on the phone (proposed, not
/// confirmed); the rest are in his visit notes.
const TOLD: usize = 3;

/// The kids he names from one school, the way a man says it at night: the
/// best known first, then how many more. "Reyes, Banks and Cole, and four
/// more".
pub(crate) fn told(w: &World, ids: &[u32]) -> String {
    if ids.len() <= TOLD + 1 {
        return names(w, ids);
    }
    let mut best: Vec<(u8, usize)> = ids
        .iter()
        .enumerate()
        .map(|(k, &id)| (crate::world::scouting::place(w, id).map_or(0, |i| w.people[i].stars), k))
        .collect();
    best.sort_by_key(|x| (std::cmp::Reverse(x.0), x.1));
    let top: Vec<u32> = best.iter().take(TOLD).map(|x| ids[x.1]).collect();
    format!("{}, and {} more", names(w, &top), crate::world::folk::count_words(ids.len() - TOLD))
}

fn up_words(lv: Level) -> &'static str {
    match lv {
        Level::Stranger => "knows our name now",
        Level::Known => "knows us now: he'll give us his list",
        Level::Trusted => "trusts us now",
        Level::Home => "says we hear about his guys first from now on",
    }
}

/// You hear a night call (or read it after).
pub fn hear(w: &mut World, id: u32) -> Result<String, String> {
    seat_program(w).ok_or("Ground's week is for a college seat.")?;
    let x = w.ground.week.log.iter_mut().find(|x| x.id == id).ok_or("No such call.")?;
    x.heard = true;
    Ok(x.text.clone())
}

/// The live moments Ground puts in your day (GR14): coaches calling back
/// who matter, and night calls that do, at their minute (Eastern).
pub fn moments(w: &World, d: Date) -> Vec<(Moment, String)> {
    if seat_program(w).is_none() || super::super::staff_only(w, d) {
        return Vec::new();
    }
    let mut v = Vec::new();
    let off = super::off_now(w);
    for c in w.ground.week.phone.iter().filter(|c| c.state == 0 && c.matters && c.date == d && !off) {
        v.push((eastern(w, c.date, c.minute), format!("Call: {} is calling back", people::name(w, c.who))));
    }
    for x in w.ground.week.log.iter().filter(|x| x.kind == DoneKind::NightCall && x.date == d && x.matters && !x.heard)
    {
        let man = x.man.map_or_else(|| "Your man".into(), |m| super::last_name(w, m));
        v.push((eastern(w, x.date, x.minute), format!("Night call: {man} from the road")));
    }
    v
}

// --- The in-flight list (GR12) ------------------------------------------------------------

/// Something you're waiting on, with when it lands.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Flight {
    pub what: String,
    pub lands: String,
    pub date: Date,
    /// Local minutes, when it has an hour.
    pub minute: Option<u16>,
}

/// Everything you're waiting on, soonest first: your men on the road
/// (their night calls), coaches calling back, your staff's film, your asks
/// for a live look, what you host this week, official visits set, the May
/// list.
pub fn in_flight(w: &World) -> Vec<Flight> {
    let Some(prog) = seat_program(w) else { return Vec::new() };
    let d = w.today;
    let mut v: Vec<Flight> = Vec::new();
    let week = &w.ground.week;
    if let Some(m) = week.monday {
        let k = m.days_to(d);
        if (0..7).contains(&k) {
            // Until he has called in.
            let called = |man: u32| {
                week.log
                    .iter()
                    .any(|x| x.kind == DoneKind::NightCall && x.date == d && x.man == Some(man) && has_come(w, x))
            };
            for r in week.roads.iter().filter(|r| r.days & (1 << k) != 0 && !called(r.man)) {
                v.push(Flight {
                    what: format!(
                        "{} in {}",
                        super::last_name(w, r.man),
                        crate::world::ground::areas::area(r.area).name
                    ),
                    lands: "his night call, 7 to 10 PM".into(),
                    date: d,
                    minute: Some(19 * 60),
                });
            }
        }
    }
    for c in week.phone.iter().filter(|c| c.state == 0) {
        v.push(Flight {
            what: format!("{} ({}) calling back", people::name(w, c.who), where_words(w, c.who)),
            lands: format!(
                "{}by his {} planning period",
                if c.date == d { String::new() } else { format!("{}, ", short_text(c.date)) },
                clock(c.minute)
            ),
            date: c.date,
            minute: Some(c.minute),
        });
    }
    for x in week.log.iter().filter(|x| x.kind == DoneKind::CallBack && !has_come(w, x)) {
        let who = x.who.map_or_else(String::new, |p| people::name(w, p));
        v.push(Flight {
            what: format!("{who} calling back"),
            lands: clock(x.minute),
            date: x.date,
            minute: Some(x.minute),
        });
    }
    for q in w.scouting.film.queue.iter().filter(|q| q.state == crate::world::scouting::film::queue::WAITING) {
        let name = crate::world::scouting::place(w, q.id).map_or_else(String::new, |i| w.people[i].name.clone());
        v.push(Flight {
            what: format!("{name}'s tape from {}", q.from),
            lands: format!("by {}", short_text(q.by)),
            date: q.by,
            minute: None,
        });
    }
    for a in w.scouting.dept.asks.iter().filter(|a| a.1 == Kind::Practice) {
        let Some(i) = crate::world::scouting::place(w, a.0) else { continue };
        let area = w.high_schools.get(w.people[i].hs).map(|s| crate::world::ground::areas::area(s.ground_area).name);
        v.push(Flight {
            what: format!("A live look at {}", w.people[i].name),
            lands: format!("the next road day in {}", area.unwrap_or("his area")),
            date: d,
            minute: None,
        });
    }
    let sun = monday_of(d).add(6);
    let mut hosted: Vec<(Date, usize, &'static str)> = Vec::new();
    for q in
        w.people.iter().filter(|q| matches!(q.stage, crate::world::Stage::HighSchool | crate::world::Stage::PrepSchool))
    {
        for vi in q.cal.visits.iter().filter(|vi| vi.0 == prog && vi.1 > d && vi.1 <= sun) {
            let k = match vi.2 {
                crate::world::Visit::Official => "official visit",
                crate::world::Visit::Home => "home visit",
                _ => "unofficial visit",
            };
            match hosted.iter_mut().find(|h| h.0 == vi.1 && h.2 == k) {
                Some(h) => h.1 += 1,
                None => hosted.push((vi.1, 1, k)),
            }
        }
    }
    for (day, n, k) in hosted {
        v.push(Flight {
            what: format!("{n} {}{} on your campus", k, if n == 1 { "" } else { "s" }),
            lands: short_text(day),
            date: day,
            minute: None,
        });
    }
    let may = super::beat::may_list_day(d.year());
    if may > d && may.days_to(d) > -8 {
        v.push(Flight { what: "The May list".into(), lands: short_text(may), date: may, minute: Some(8 * 60) });
    }
    v.sort_by_key(|f| (f.date, f.minute.unwrap_or(0)));
    v
}
