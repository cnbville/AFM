//! Your staff and the open combine circuit (national recruiting NR11; the
//! circuit itself is `world::combines`): what your college staff makes of a
//! combine the night it posts its results.
//!
//! Where the rule book and the recruiting calendar let a coach in and the
//! city is a drive away (`combines::may_attend`: every staff before August
//! 2006, the ones below the FBS since), the coach who works the area goes.
//! He sees every kid there, reads each by his own eye and by your
//! department's instruction (the best now, or projection), and stops for a
//! few. Otherwise a free staffer reads the posted sheet, every kid on it by
//! his size and drills against his own position (`sheet_order`), pulls the
//! film of the ones it puts first and keeps the few whose film holds up.
//! Either way the finds are leads and come in one letter.
//!
//! Your seat's night; every AI staff in Division I reads the kids at the
//! top of the same sheet when it builds its board (`ground::channels`,
//! NR15). Every size here is the build's pick, proposed, not confirmed.

use super::camp::{self, Flag};
use super::dept::{self, Look};
use super::readers::{self, COACH, PERSONNEL, Staff};
use super::{Kind, reach, signs};
use crate::calendar::Date;
use crate::numbers::num;
use crate::same::Same;
use crate::world::coach::Group;
use crate::world::combines::{self, Mark, Stop};
use crate::world::desk::Head;
use crate::world::folk::tips;
use crate::world::folk::voice::Speaker;
use crate::world::ground::week::road::{self, Window};
use crate::world::ground::{areas, leads, projection, staff};
use crate::world::season::key_uniform;
use crate::world::times::Event;
use crate::world::{World, recruiting};

/// The names off a sheet whose film a staffer pulls that night.
pub const FILM: usize = 30;
/// The most he keeps off one sheet, and the most a man who was there names.
pub const SHEET_FLAGS: usize = 2;
pub const THERE_FLAGS: usize = 5;
/// What a point of growth signs (`signs::projection`, 0 to 6) and a class
/// year still ahead of him are worth on a projection sort, in the sheet's
/// standard deviations.
const SIGNS: f64 = 0.35;
const YOUNGER: f64 = 0.4;
/// Keeps the circuit's draws apart from every other keyed draw.
const SALT: u64 = 0xC0B1_0011;

/// The night of a stop, for your college seat: the kids you already work
/// have the sheet in their files, then your man there or your staffer with
/// the sheet finds the rest, and one letter.
pub(crate) fn day(w: &mut World, stop: &Stop, crowd: &[usize]) {
    let Some(Staff::Program(prog)) = readers::seat_staff(w) else { return };
    if w.career.is_none() || crowd.is_empty() {
        return;
    }
    let d = stop.date;
    let board: std::collections::HashSet<usize> = dept::watch(w, prog).into_iter().collect();
    let (ours, rest): (Vec<usize>, Vec<usize>) = crowd
        .iter()
        .copied()
        .partition(|&i| board.contains(&i) || leads::lead(w, w.people[i].player.id).is_some_and(|l| l.live()));
    let man = goes(w, prog, stop);
    for &i in &ours {
        let id = w.people[i].player.id;
        match man {
            Some(m) => dept::add(w, id, COACH + m, Kind::Showcase, d),
            None => dept::add(w, id, PERSONNEL, Kind::Sheet, d),
        };
    }
    let (who, flags) = match man {
        Some(m) => {
            out(w, prog, m as usize, stop);
            let there: Vec<(usize, u32)> = rest.iter().map(|&i| (i, COACH + m)).collect();
            let flags = camp::watch_groups(w, prog, &there, d, THERE_FLAGS);
            for f in &flags {
                dept::file(w, w.people[f.i].player.id, f.who, Kind::Showcase, d);
            }
            (COACH + m, flags)
        }
        None => match sheet(w, prog, stop, &rest) {
            Some(x) => x,
            None => return,
        },
    };
    letter(w, prog, stop, crowd.len(), ours.len(), who, &flags);
}

/// The coach of yours who goes to a stop: the one who works its area, when
/// the rules let him in, he can drive there and back on a Sunday and the
/// spring's evaluation days aren't used up.
fn goes(w: &World, prog: usize, stop: &Stop) -> Option<u32> {
    let d = stop.date;
    if !combines::may_attend(w, prog, d) || areas::trip(areas::campus(w, prog), stop.place()).flight() {
        return None;
    }
    if road::window(w, prog, d).and_then(|win| road::left(w, prog, win)) == Some(0) {
        return None;
    }
    super::satellite::men_for(w, prog, area(stop), 3)
        .into_iter()
        .find(|&m| road::may_go(w, prog, m as usize, d).is_ok())
}

/// The Ground area a stop is in.
fn area(stop: &Stop) -> u16 {
    areas::area_for(stop.state_index(), "", stop.place())
}

/// His day out counts as any other on the road (one evaluation day in the
/// spring's window).
fn out(w: &mut World, prog: usize, man: usize, stop: &Stop) {
    let spring = road::window(w, prog, stop.date) == Some(Window::Spring);
    if spring && road::pool(w, prog, Window::Spring).is_some() {
        let season = w.dates.season;
        if w.scouting.dept.eval_days.0 != season {
            w.scouting.dept.eval_days = (season, 0, 0);
        }
        w.scouting.dept.eval_days.2 += 1;
    }
    staff::note_worked(w, area(stop), stop.date);
    staff::beats::count_day(w, man, spring);
}

/// A free staffer reads the posted sheet: the order it puts the kids in,
/// the film of the first `FILM`, and the ones whose film clears your
/// level's floor. None when you have no personnel staff.
fn sheet(w: &mut World, prog: usize, stop: &Stop, rest: &[usize]) -> Option<(u32, Vec<Flag>)> {
    let d = stop.date;
    let staff = readers::personnel(w, prog);
    let n = staff.len();
    if n == 0 {
        return None;
    }
    let busy: Vec<u32> = w.scouting.dept.assignments.iter().map(|a| a.who).collect();
    let mut free: Vec<usize> = (0..n).filter(|&k| !busy.contains(&(PERSONNEL + k as u32))).collect();
    if free.is_empty() {
        // Everyone's on the road: the sheet waits for whoever's in first.
        free = (0..n).collect();
    }
    let u = key_uniform(readers::staff_key(Staff::Program(prog)) ^ SALT, d.0 as u64);
    let k = free[((u * free.len() as f64) as usize).min(free.len() - 1)];
    let who = PERSONNEL + k as u32;
    leads::classes(w);
    let look = w.scouting.dept.reach_look;
    let level = tips::rank(w.programs[prog].division);
    let played = recruiting::hs_played(w);
    let film: Vec<usize> = sheet_order(w, rest, d, look)
        .into_iter()
        .filter(|&i| !reach::filmed(w, w.people[i].player.id) && leads::end_of(w, prog, &w.people[i], d).is_none())
        .take(FILM)
        .collect();
    let mut flags: Vec<Flag> = film
        .into_iter()
        .filter_map(|i| reach::sort_one(w, &staff[k], i, look, level, &played).map(|read| Flag { i, who, read }))
        .collect();
    flags.sort_by(|a, b| camp::order(look, a, b));
    flags.truncate(SHEET_FLAGS);
    for f in &flags {
        let id = w.people[f.i].player.id;
        dept::file(w, id, who, Kind::Sheet, d);
        dept::file(w, id, who, Kind::HsFilm, d);
    }
    Some((who, flags))
}

/// The kids on a posted sheet, best first by what it shows: each one's
/// size and drills against the others in his position group that day. On a
/// projection sort a younger kid and one with the signs of growth
/// (`signs::projection`) move up.
pub fn sheet_order(w: &World, kids: &[usize], d: Date, look: Look) -> Vec<usize> {
    let mut out: Vec<(f64, usize)> = Vec::with_capacity(kids.len());
    for g in Group::ALL {
        let rows: Vec<(usize, [f64; 7])> = kids
            .iter()
            .copied()
            .filter(|&i| Group::of(w.people[i].player.position) as usize == g as usize)
            .filter_map(|i| {
                let id = w.people[i].player.id;
                let m = w.times.mark_on(id, d)?;
                let forty = w.times.laser_on(id, Event::Forty, d)?;
                // Faster is better: the timed drills count down.
                Some((i, [-forty, m.vertical(), m.broad(), -m.shuttle(), -m.cone(), m.height(), m.weight()]))
            })
            .collect();
        let n = rows.len() as f64;
        let mut z = vec![0.0; rows.len()];
        for c in 0..7 {
            let mean = rows.iter().map(|r| r.1[c]).sum::<f64>() / n;
            let sd = (rows.iter().map(|r| (r.1[c] - mean).same_powi(2)).sum::<f64>() / n).sqrt();
            if sd > 0.0 {
                for (k, r) in rows.iter().enumerate() {
                    z[k] += (r.1[c] - mean) / sd / 7.0;
                }
            }
        }
        for (k, &(i, _)) in rows.iter().enumerate() {
            let grows = match look {
                Look::Now => 0.0,
                Look::Projection => {
                    let years = f64::from((w.people[i].class_of - d.year() - 1).max(0));
                    SIGNS * signs::projection(w, i).unwrap_or(0.0) + YOUNGER * years
                }
            };
            out.push((z[k] + grows, i));
        }
    }
    out.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
    out.into_iter().map(|x| x.1).collect()
}

/// "6'4, 196 lb, a 4.61 forty, a 38-inch vertical, a 10'2 broad jump, a
/// 4.30 shuttle": a posted sheet's line.
pub fn numbers(m: &Mark, forty: Option<f64>) -> String {
    let mut v = vec![crate::body::height_text(m.height()), format!("{} lb", m.weight())];
    if let Some(f) = forty {
        v.push(format!("a {f:.2} forty"));
    }
    v.push(format!("a {}-inch vertical", m.vertical()));
    let b = m.broad() as u32;
    let (ft, a) = (b / 12, if matches!(b / 12, 8 | 11) { "an" } else { "a" });
    v.push(format!("{a} {ft}'{} broad jump", b % 12));
    v.push(format!("a {:.2} shuttle", m.shuttle()));
    v.join(", ")
}

/// The night's letter: how many were tested, how the finds were made, then
/// each one with his numbers from the day, a lead.
fn letter(w: &mut World, prog: usize, stop: &Stop, tested: usize, ours: usize, who: u32, flags: &[Flag]) {
    let kids = if tested == 1 { "1 kid".to_string() } else { format!("{} kids", num(tested as i64)) };
    let d = stop.date;
    let there = who >= COACH;
    if flags.is_empty() && ours == 0 && !there {
        return;
    }
    let (name, job, key) = if there {
        let c = (who - COACH) as usize;
        (w.coaches[c].name.clone(), readers::college_job(w, prog, c), readers::staff_key(Staff::Program(prog)) ^ SALT)
    } else {
        let staff = readers::personnel(w, prog);
        let Some(s) = staff.get((who - PERSONNEL) as usize) else { return };
        (s.name.clone(), crate::text::upper_first(s.job).to_string(), s.key ^ SALT)
    };
    let sorted = match w.scouting.dept.reach_look {
        Look::Now => "by who can play now",
        Look::Projection => "by what they'll become",
    };
    let mut open = if there {
        format!("I worked {} today: {} tested, and I watched them {sorted}.", stop.name(), kids)
    } else {
        format!(
            "The results from {} are posted: {} tested. I read the whole sheet {sorted} and pulled the film on the ones it put first.",
            stop.name(),
            kids
        )
    };
    if !there && !combines::rule(w.programs[prog].division, d) {
        open.push_str(" The rules keep our coaches out of the building, so this is off the sheet.");
    }
    if ours > 0 {
        open.push_str(&format!(
            " {} {} on our board or our leads; {} in {}.",
            num(ours as i64),
            if ours == 1 { "was" } else { "were" },
            if ours == 1 { "his numbers are" } else { "their numbers are" },
            if ours == 1 { "his file" } else { "their files" }
        ));
    }
    let mut body = vec![open];
    let on_leads = leads::seat(w) == Some(prog);
    let voice = Speaker { key: key ^ who as u64, tags: vec![if there { "coach" } else { "personnel" }, "college"] };
    let mut found: Vec<u32> = Vec::new();
    for (k, f) in flags.iter().enumerate() {
        let i = f.i;
        let note = f.read.projected.then(|| {
            projection::words(w, i, &f.read.why, f.read.raw, &voice, false, key ^ ((d.0 as u64) << 20) ^ k as u64)
        });
        let p = &w.people[i];
        let id = p.player.id;
        let Some(m) = w.times.mark_on(id, d).copied() else { continue };
        let forty = w.times.laser_on(id, Event::Forty, d);
        let stars = match p.stars {
            0 => "No stars.".to_string(),
            1 => "One star.".to_string(),
            n => format!("{n} stars."),
        };
        let mut said = format!("{}. {stars} {}", numbers(&m, forty), camp::offers_words(p));
        if let Some(t) = note {
            said.push(' ');
            said.push_str(&t);
        }
        said.push_str(&format!(" {}.", tips::CLAIMS[f.read.claim.min(2) as usize]));
        body.push(format!(
            "{link} ({pos}, {school}, {state}, {class}): {said}",
            link = crate::world::folk::player_link(w, i),
            pos = p.player.position,
            school = w.school_name(p.hs),
            state = w.states[camp::state_of(w, p)].code,
            class = leads::class_name(w, p.class_of),
        ));
        found.push(id);
        if on_leads {
            let lead = leads::Lead {
                kid: id,
                since: d,
                how: leads::How::Combine,
                from: None,
                tipper: Some(name.clone()),
                man: leads::man_for(w, prog, i),
                level: 0,
                said,
                height: Some(m.height() as f32),
                forty: forty.map(|t| t as f32),
                clock: Some(leads::Clock::Laser),
                claim: Some(f.read.claim),
                projected: f.read.projected,
                news: Vec::new(),
                word: None,
                dropped: false,
                closed: None,
                again: None,
            };
            leads::add(w, lead);
        }
    }
    let n = num(tested as i64);
    let subject = match found.len() {
        0 => {
            let none = if there { "Nobody I didn't know" } else { "Nobody new" };
            body.push(format!("{none} stood out at our level."));
            format!("{} open combine: {n} tested", stop.city)
        }
        k => {
            if on_leads {
                body.push(if k == 1 { "He's on your leads." } else { "They're on your leads." }.into());
            }
            format!("{} open combine: {n} tested, and {} to look at", stop.city, crate::world::folk::count_words(k))
        }
    };
    let tag = format!("nr11combine{}", d.0);
    let mut m = crate::world::storylines::credit::mail(w, &tag, Head::Email, name.clone(), job, subject);
    m.body = body;
    m.sign = name;
    m.keys = 1 << 2;
    m.about = found.first().map(|&id| (0, id));
    m.count = tested as u32;
    m.ids = found;
    m.minute = 20 * 60;
    crate::world::storylines::credit::send(w, m);
}
