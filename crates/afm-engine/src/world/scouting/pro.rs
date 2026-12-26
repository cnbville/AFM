//! Pro scouting (topic 13) and rookie minicamp tryouts (topic 12).
//!
//! Your club's pro personnel department: a director of pro personnel and
//! three to six pro scouts (people like the college scouts), who grade
//! every player in the league each spring from coaches' film (each scout
//! his assigned clubs), follow their clubs through the season, grade the
//! coming free agents on their clubs in February and keep the street list
//! on Tuesdays (every free agent without a club, in turn). The department
//! and its film belong to the club: a coach who takes the job walks into
//! its last year of work, and the club's coaches keep their read of the
//! men who played for it (screen gap 10, 2026-12-23). Tuesday tryouts
//! work out street free agents. AI clubs' pro reads stay the built grade
//! (their GM's skill, sharper with seasons of film), which is how their
//! department's head reads the league.
//!
//! After the undrafted rush, the players nobody signed get rookie minicamp
//! tryouts on a trial basis, and a few earn a contract that weekend.

use std::collections::{BTreeMap, HashMap};

use super::readers::{COACH, PERSONNEL, PRO_SCOUT};
use super::{Kind, SeatLook};
use crate::calendar::{Date, Weekday};
use crate::rng::Rng;
use crate::world::folk::Team;
use crate::world::pro::scouts::{Board, Role, Scout};
use crate::world::season::key_uniform;
use crate::world::{Stage, World};

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct ProSide {
    /// Your pro department (the director first).
    #[serde(default)]
    pub scouts: Vec<Scout>,
    /// Each pro scout's clubs (by place in `scouts`).
    #[serde(default)]
    pub clubs: Vec<(u8, Vec<usize>)>,
    /// Players you've worked out (player id, date).
    #[serde(default)]
    pub tryouts: Vec<(u32, Date)>,
    /// Your supplemental draft bids this summer: (player id, round).
    #[serde(default)]
    pub supp_bids: Vec<(u32, u32)>,
    /// Last spring's minicamp tryouts: (player id, clubs, signed with).
    #[serde(default)]
    pub minicamp: Vec<(u32, Vec<usize>, Option<usize>)>,
    /// The club this department belongs to and the day your job there
    /// began (None in a save from before screen gap 10).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub club: Option<(u32, Date)>,
    /// The club's own men, by player id: the last day each was on its
    /// books and who coached him then, kept two years after he left so
    /// its coaches keep their read of him.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub ours: BTreeMap<u32, Ours>,
}

/// One of the club's own men (`ProSide::ours`).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Ours {
    /// His last day on the club's books (today while he is on them).
    pub left: Date,
    /// The reader code of his head coach then (the GM's when the club had
    /// none).
    pub coach: u32,
    /// You were on the staff then.
    pub you: bool,
}

/// Street reports a pro scout writes a Tuesday (proposed, not confirmed:
/// real pro departments keep a ready list of the best street players by
/// position, a few reports a scout a week).
pub const STREET_REPORTS: usize = 8;
/// Days before a man still on the street is graded again (proposed, not
/// confirmed).
pub const STREET_REGRADE: i32 = 56;
/// How long the club keeps a former player's coaches' read and its pro
/// film (two years, as the pro film was kept).
pub const KEPT_DAYS: i32 = 730;

/// Staffs your pro department when your seat is at an NFL club (sized by
/// era and the owner's budget: three pro scouts in the 1990s, five or six
/// in the 2020s).
fn staff(w: &mut World, t: usize) {
    if !w.scouting.pro.scouts.is_empty() {
        return;
    }
    let year = w.year;
    let owner = w.nfl.get(t).map_or(10.0, |x| x.owner);
    let n = match year {
        ..=1999 => 3,
        2000..=2014 => 4,
        _ => 5,
    } + if owner >= 15.0 { 1 } else { 0 };
    let mut rng = Rng::new(w.options.seed ^ 0x9205 ^ (t as u32) << 8 ^ year as u32);
    let budget = (0.55 + 0.03 * (owner - 10.0)).clamp(0.3, 1.0);
    let mut v = Vec::new();
    for k in 0..=n {
        let mean = if k == 0 { 12.0 } else { 9.5 } + 3.0 * (budget - 0.6);
        fn r(rng: &mut Rng, m: f64) -> u8 {
            crate::rng::clamp(rng.normal(m, 2.6), 1.0, 20.0).round() as u8
        }
        let mut know = [0u8; crate::world::coach::GROUP_COUNT];
        for x in know.iter_mut() {
            *x = r(&mut rng, mean);
        }
        let born = year - rng.int(if k == 0 { 38 } else { 26 }, 58);
        let eth = crate::world::pro::scouts::staff_ethnicity(&mut rng, year);
        let name = crate::world::names::person_name(eth, born, &mut rng);
        v.push(Scout {
            name,
            role: if k == 0 { Role::Director } else { Role::Area },
            region: k as u8,
            home: rng.int(0, 7) as u8,
            judge: r(&mut rng, mean),
            potential: r(&mut rng, mean),
            know,
            athletic: r(&mut rng, mean),
            character: r(&mut rng, mean),
            network: r(&mut rng, mean),
            work: r(&mut rng, mean),
            conviction: r(&mut rng, 10.0),
            bias: crate::world::pro::scouts::Bias::Tape,
            key: ((rng.next_u32() as u64) << 32) | rng.next_u32() as u64,
            since: year,
            born,
            contacts: 0.0,
            clubs: Vec::new(),
            held: 0,
            missed: 0,
            pay: 0,
            ethnicity: Some(eth),
        });
    }
    // Each pro scout covers his share of the league's other clubs.
    let others: Vec<usize> =
        crate::world::franchise::active_teams_in(w, year).into_iter().filter(|&c| c != t).collect();
    let scouts = n.max(1);
    let mut clubs: Vec<(u8, Vec<usize>)> = (1..=scouts).map(|k| (k as u8, Vec::new())).collect();
    for (j, c) in others.into_iter().enumerate() {
        clubs[j % scouts].1.push(c);
    }
    w.scouting.pro.scouts = v;
    w.scouting.pro.clubs = clubs;
}

/// Your seat's NFL club, if it is one.
fn seat_club(w: &World) -> Option<usize> {
    w.seat.filter(|s| s.level == crate::calendar::Level::Nfl).and_then(|s| s.nfl_team).filter(|&t| t < w.clubs.len())
}

/// You take a job at a club (or a save from before loads): the club's pro
/// department is yours, with its last year of work (screen gap 10: it
/// started empty on your first day and never graded the street). A new
/// club's department replaces the old club's, whose pro film stays there;
/// a new job at the same club keeps the department. Once a job.
pub(crate) fn take_over(w: &mut World) {
    let Some(t) = seat_club(w) else { return };
    let since = super::dept::job_start(w).unwrap_or(Date(0));
    let key = (t as u32, since);
    let pro = &mut w.scouting.pro;
    match pro.club {
        Some(k) if k == key => return,
        // A promotion or a new deal at the same club.
        Some((c, _)) if c == t as u32 => {}
        // A save from before: the department it has is this club's.
        None if !pro.scouts.is_empty() => {}
        _ => {
            pro.scouts.clear();
            pro.clubs.clear();
            pro.ours.clear();
            for v in w.scouting.dept.looks.values_mut() {
                v.retain(|l: &SeatLook| !(l.kind == Kind::ProFilm && (PRO_SCOUT..PERSONNEL).contains(&l.who)));
            }
            w.scouting.dept.looks.retain(|_, v| !v.is_empty());
        }
    }
    w.scouting.pro.club = Some(key);
    staff(w, t);
    remember(w, t);
}

/// The department's year before your first day, filed as written work
/// (not lived again as contacts): its spring grade, its season of
/// follows, its February free agent grades and its Tuesday street lists,
/// on the league as it stands today; and the men who played for the club
/// in the last two seasons, with the head coach they played for.
fn remember(w: &mut World, t: usize) {
    let today = w.today;
    let mut d = today.add(-365);
    while d < today {
        work(w, d, false);
        d = d.add(1);
    }
    let season = |d: Date| if d.month() >= 3 { d.year() } else { d.year() - 1 };
    let now = season(today);
    let mut adds: Vec<(u32, Ours)> = Vec::new();
    for p in w.people.iter() {
        let Some(c) = p.pro.as_ref() else { continue };
        if p.stage != Stage::Pro || c.team == Some(t) || w.scouting.pro.ours.contains_key(&p.player.id) {
            continue;
        }
        let Some(s) = c.seasons.iter().rev().find(|s| s.team == Some(t) && s.year >= now - 1) else { continue };
        // His last day with the club, from his weeks there that season: a
        // man with none was cut in camp.
        let weeks = (s.games + s.ps_weeks + s.ir_weeks) as i32;
        let left = if weeks == 0 {
            Date::ymd(s.year, 8, 25)
        } else {
            Date::ymd(s.year, 9, 5).add(7 * weeks).min(Date::ymd(s.year + 1, 1, 10))
        }
        .min(today.add(-1));
        if left.days_to(today) > KEPT_DAYS {
            continue;
        }
        adds.push((p.player.id, Ours { left, coach: head_in(w, t, s.year), you: false }));
    }
    for (id, o) in adds {
        w.scouting.pro.ours.insert(id, o);
    }
}

/// The reader code of the club's head coach in a season, other than you:
/// the sitting one from his first season, or one whose stint covered it;
/// the GM's when none did.
fn head_in(w: &World, t: usize, season: i32) -> u32 {
    use crate::world::coach::{Employer, Role};
    let you = super::readers::you(w);
    let e = Employer::Nfl(t);
    w.coaches
        .iter()
        .enumerate()
        .find(|(c, k)| {
            Some(*c) != you
                && (k
                    .job
                    .as_ref()
                    .is_some_and(|j| j.employer == e && j.role == Role::HeadCoach && j.first_season() <= season)
                    || k.history
                        .iter()
                        .any(|s| s.employer == e && s.role == Role::HeadCoach && s.from <= season && season <= s.to))
        })
        .map_or(crate::world::pro::scouts::GM as u32, |(c, _)| COACH + c as u32)
}

/// The pro department's day at your club: the men on its books today, then
/// its work, then the store kept small.
pub(crate) fn day(w: &mut World, d: Date) {
    let Some(t) = seat_club(w) else { return };
    take_over(w);
    let coach = w.nfl[t].head_coach.map_or(crate::world::pro::scouts::GM as u32, |c| COACH + c as u32);
    let you = super::readers::you(w).is_some();
    let ids: Vec<u32> = w.clubs[t].roster.iter().map(|&i| w.people[i].player.id).collect();
    for id in ids {
        w.scouting.pro.ours.insert(id, Ours { left: d, coach, you });
    }
    work(w, d, true);
    // Keep the store small: a pro's looks older than two years go, and so
    // do the men two years gone.
    let cut = d.add(-KEPT_DAYS);
    for v in w.scouting.dept.looks.values_mut() {
        v.retain(|l: &SeatLook| l.kind != Kind::ProFilm || l.date >= cut);
    }
    w.scouting.pro.ours.retain(|_, o| o.left >= cut);
}

/// The department's work on a day: the league grade in the spring (each
/// scout his clubs' players, from film, over March's Mondays), a look at
/// one of his clubs a week on Mondays in season, his clubs' coming free
/// agents on February's Mondays, and the street list on Tuesdays. `live`
/// files a look as today's work (with its contacts and leads); the
/// remembered year files it only.
fn work(w: &mut World, d: Date, live: bool) {
    let (_, m, day) = d.parts();
    let monday = d.weekday() == Weekday::Mon;
    let spring_grade = monday && m == 3 && (1..=28).contains(&day);
    let in_season = monday && matches!(m, 9..=12 | 1);
    let free_agents = monday && m == 2;
    let mut adds: Vec<(u32, u32)> = Vec::new();
    if spring_grade || in_season || free_agents {
        let week = (d.0 / 7) as usize;
        for (k, clubs) in &w.scouting.pro.clubs {
            let who = PRO_SCOUT + *k as u32;
            let mine: Vec<usize> = clubs.iter().copied().filter(|&c| c < w.clubs.len()).collect();
            // The spring grade covers all of his clubs over four Mondays;
            // in season one club a week; in February every coming free
            // agent on his clubs not graded in the last four weeks.
            let take: Vec<usize> = if spring_grade {
                let q = (mine.len() as f64 / 4.0).ceil() as usize;
                mine.iter().copied().skip((week % 4) * q).take(q).collect()
            } else if in_season {
                mine.get(week % mine.len().max(1)).copied().into_iter().collect()
            } else {
                mine.clone()
            };
            for c in take {
                for &i in &w.clubs[c].roster {
                    let p = &w.people[i];
                    let id = p.player.id;
                    if free_agents {
                        let ending =
                            p.pro.as_ref().and_then(|x| x.contract.as_ref()).is_some_and(|x| x.last_year() < d.year());
                        if !ending || last_pro_look(w, id).is_some_and(|l| l.days_to(d) < 28) {
                            continue;
                        }
                    }
                    adds.push((id, who));
                }
            }
        }
    }
    if d.weekday() == Weekday::Tue {
        adds.extend(street_list(w, d));
    }
    for (id, who) in adds {
        if live {
            super::dept::add(w, id, who, Kind::ProFilm, d);
        } else {
            super::dept::file(w, id, who, Kind::ProFilm, d);
        }
    }
}

/// The last day your pro department filed film on a man.
fn last_pro_look(w: &World, id: u32) -> Option<Date> {
    w.scouting
        .dept
        .looks
        .get(&id)?
        .iter()
        .filter(|l| l.kind == Kind::ProFilm && (PRO_SCOUT..PERSONNEL).contains(&l.who))
        .map(|l| l.date)
        .max()
}

/// A street free agent: an NFL man no club holds, not on waivers.
pub fn on_street(p: &crate::world::Person) -> bool {
    p.stage == Stage::Pro
        && p.pro
            .as_ref()
            .is_some_and(|c| c.team.is_none() && c.status == crate::world::pro::Status::FreeAgent && !c.on_waivers)
}

/// The Tuesday street list: the free agents no club holds, the ones never
/// graded or graded longest ago first and, among them, the men with the
/// most NFL snaps in the last two seasons (what the league sees of them),
/// up to `STREET_REPORTS` a scout. Each goes to the scout who follows his
/// last club, the director for the club's own former men. Returns (player
/// id, reader code).
fn street_list(w: &World, d: Date) -> Vec<(u32, u32)> {
    let pro = &w.scouting.pro;
    if pro.scouts.is_empty() {
        return Vec::new();
    }
    let year = d.year();
    let mut list: Vec<(Option<Date>, u32, u32, u32)> = Vec::new();
    for p in w.people.iter() {
        if !on_street(p) {
            continue;
        }
        let id = p.player.id;
        let last = last_pro_look(w, id);
        if last.is_some_and(|l| l.days_to(d) < STREET_REGRADE) {
            continue;
        }
        let c = p.pro.as_ref().unwrap();
        let snaps: u32 = c.seasons.iter().filter(|s| s.year >= year - 2).map(|s| s.snaps.iter().sum::<u32>()).sum();
        let who =
            c.former.and_then(|f| pro.clubs.iter().find(|(_, v)| v.contains(&f)).map(|x| x.0 as u32)).unwrap_or(0);
        list.push((last, snaps, id, PRO_SCOUT + who));
    }
    // Never graded first (None sorts first), then the oldest look; then
    // the most snaps; then id.
    list.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)).then(a.2.cmp(&b.2)));
    list.truncate(STREET_REPORTS * pro.scouts.len());
    list.into_iter().map(|x| (x.2, x.3)).collect()
}

/// A Tuesday tryout: your head coach and a position coach work out a street
/// free agent (a day of a coach's time).
pub fn tryout(w: &mut World, id: u32) -> Result<(), String> {
    let t = w.seat.and_then(|s| s.nfl_team).ok_or("Only an NFL club holds tryouts.")?;
    Team::to_run(w, "Who comes in for a tryout")?;
    let i = super::place(w, id).ok_or("No such player.")?;
    let p = &w.people[i];
    if p.stage != crate::world::Stage::Pro {
        return Err("He isn't eligible for an NFL tryout.".into());
    }
    // A free agent no club holds: not another league's man, not on waivers.
    if !p
        .pro
        .as_ref()
        .is_some_and(|c| c.team.is_none() && c.status == crate::world::pro::Status::FreeAgent && !c.on_waivers)
    {
        return Err("He's under contract with a club.".into());
    }
    let d = w.today;
    let coach = w.nfl[t].head_coach.map_or(crate::world::pro::scouts::HC as u32, |c| super::readers::COACH + c as u32);
    super::dept::add(w, id, coach, Kind::Tryout, d);
    w.scouting.pro.tryouts.push((id, d));
    Ok(())
}

/// The observed draft's rookie minicamps (Codex's `minicamp`, setting
/// d74): each club with room invites up to 12 men left on its board at 46
/// or better, only where its camp wants a rookie (`Jobs::wants_rookie`),
/// best first by its board. Camps fall on one of two weekends after the
/// draft, and a man takes the first invite he gets on his weekend: the
/// clubs' top invites first. A club that lost an invite looks once more at a
/// man within 2 points of its cutoff whom nobody has asked and who has a
/// strong earlier season on his record, then fills by its board. A club
/// with one rookie and two or three quarterbacks may ask one more passer.
/// Each invite becomes a contract at 13% to 18% by his place on the list
/// (15.5% for the extra passer), the ordinary ones first and only while the
/// camp has room. Returns the clubs that tried each man and who signed him.
#[allow(clippy::type_complexity)]
fn observed_camps(
    w: &World,
    unsigned: &[usize],
    boards: &[Board],
    teams: &[usize],
) -> (HashMap<usize, Vec<usize>>, HashMap<usize, usize>) {
    use crate::positions::Position;
    use crate::world::pro::camp_jobs::{CampPlan, Jobs};
    use std::collections::HashSet;
    let year = w.year;
    let cap = w.rules.nfl_offseason as usize;
    let seed = w.options.seed as u64;
    let n = w.nfl.len();
    // Which of the two weekends after the draft each club holds its camp.
    let weekend =
        |t: usize| 1 + u8::from(key_uniform(seed ^ 0x51DE_CA77 ^ (year as u64) << 8, w.nfl[t].id as u64) < 0.5);
    let mut after: Vec<CampPlan> = (0..n).map(|t| CampPlan::new(w, t)).collect();
    let strong = crate::world::observed::strong_seasons(w, year, unsigned);
    let grade = |t: usize, i: usize| boards[t].grade.get(&i).copied().unwrap_or(0.0);
    let pos = |i: usize| w.people[i].player.position;
    let id = |i: usize| w.people[i].player.id;
    let mut list = vec![Vec::<usize>::new(); n];
    let mut spare = Vec::new();
    for &t in teams {
        if t >= boards.len() || t >= after.len() {
            continue;
        }
        let a = &after[t];
        if a.total >= cap && !crate::world::front_office::roster_lifted(w, t) {
            continue;
        }
        for &i in unsigned {
            if boards[t].dnd.contains(&i) || grade(t, i) < 46.0 || !boards[t].grade.contains_key(&i) {
                continue;
            }
            let j = a.jobs[pos(i).index()];
            if j.wants_rookie(pos(i)) {
                list[t].push(i);
            } else if pos(i) == Position::QB && (2..=3).contains(&j.players) && j.rookies == 1 {
                spare.push((t, i));
            }
        }
        list[t].sort_by(|&i, &j| grade(t, j).total_cmp(&grade(t, i)).then(i.cmp(&j)));
    }
    let mut invites = vec![Vec::new(); n];
    let mut booked = HashSet::new();
    let mut reached = HashSet::new();
    let mut order = Vec::new();
    for (t, q) in list.iter().enumerate() {
        for (rank, &i) in q.iter().take(12).enumerate() {
            order.push((rank, t, i));
        }
    }
    order.sort_by(|&(r, t, i), &(s, u, j)| r.cmp(&s).then(grade(u, j).total_cmp(&grade(t, i))).then(t.cmp(&u)));
    for (_, t, i) in order {
        if booked.insert((weekend(t), i)) {
            invites[t].push(i);
            reached.insert(i);
        }
    }
    // One close look again for a club that lost an invite.
    let mut refill = Vec::new();
    for (t, q) in list.iter().enumerate() {
        if q.is_empty() || invites[t].len() == q.len().min(12) {
            continue;
        }
        let cutoff = grade(t, q[q.len().min(12) - 1]);
        for &i in q.iter().skip(12) {
            let gap = cutoff - grade(t, i);
            if gap > 2.0 {
                break;
            }
            let years = strong.get(&i).copied().unwrap_or(0);
            if years > 0 && !reached.contains(&i) {
                refill.push((years, gap, t, i));
            }
        }
    }
    refill.sort_by(|&(a, g, t, i), &(b, h, u, j)| b.cmp(&a).then(g.total_cmp(&h)).then(t.cmp(&u)).then(i.cmp(&j)));
    let mut used = HashSet::new();
    for (_, _, t, i) in refill {
        if used.contains(&t) || reached.contains(&i) {
            continue;
        }
        used.insert(t);
        invites[t].push(i);
        booked.insert((weekend(t), i));
        reached.insert(i);
    }
    let mut next = Vec::new();
    for (t, q) in list.iter().enumerate() {
        if invites[t].len() < 12 {
            for (r, &i) in q.iter().enumerate().skip(12) {
                next.push((r, t, i));
            }
        }
    }
    next.sort_by(|&(r, t, i), &(s, u, j)| r.cmp(&s).then(grade(u, j).total_cmp(&grade(t, i))).then(t.cmp(&u)));
    for (_, t, i) in next {
        if invites[t].len() < 12 && booked.insert((weekend(t), i)) {
            invites[t].push(i);
        }
    }
    // Each invite's chance of a contract, ordinary tryouts settled before
    // any extra passer.
    let mut offers = Vec::new();
    let draw = |t: usize, i: usize| key_uniform(0x3C17 ^ (t as u64) << 24 ^ year as u64, id(i) as u64);
    for (t, q) in invites.iter_mut().enumerate() {
        q.sort_by(|&i, &j| grade(t, j).total_cmp(&grade(t, i)).then(i.cmp(&j)));
        let m = q.len();
        for (k, &i) in q.iter().enumerate() {
            let chance = 0.13 + 0.05 * if m > 1 { (m - 1 - k) as f64 / (m - 1) as f64 } else { 0.5 };
            let d = draw(t, i);
            if chance > d {
                offers.push((0usize, chance - d, t, i));
            }
        }
    }
    let count = |a: &[CampPlan], t: usize| a[t].jobs[Position::QB.index()].players;
    spare.sort_by(|&(t, i), &(u, j)| {
        count(&after, t)
            .cmp(&count(&after, u))
            .then(grade(u, j).total_cmp(&grade(t, i)))
            .then(i.cmp(&j))
            .then(t.cmp(&u))
    });
    let mut opened = HashSet::new();
    for (t, i) in spare {
        if invites[t].len() >= 12 || opened.contains(&t) || !booked.insert((weekend(t), i)) {
            continue;
        }
        opened.insert(t);
        invites[t].push(i);
        let d = draw(t, i);
        if 0.155 > d {
            offers.push((count(&after, t) + 1, 0.155 - d, t, i));
        }
    }
    offers.sort_by(|&(a, g, t, i), &(b, h, u, j)| {
        a.cmp(&b).then(h.total_cmp(&g)).then(t.cmp(&u)).then(id(i).cmp(&id(j)))
    });
    let mut won: HashMap<usize, usize> = HashMap::new();
    for (extra, _, t, i) in offers {
        let p = pos(i);
        let a = &mut after[t];
        let j = a.jobs[p.index()];
        if (a.total >= cap && !crate::world::front_office::roster_lifted(w, t)) || won.contains_key(&i) {
            continue;
        }
        if extra == 0 {
            if !j.wants_rookie(p) {
                continue;
            }
        } else if p != Position::QB || j.players + 1 != extra || j.rookies != 1 || j.players >= Jobs::camp_limit(p) {
            continue;
        }
        won.insert(i, t);
        a.add_rookie(p);
    }
    let mut tried: HashMap<usize, Vec<usize>> = HashMap::new();
    for (t, q) in invites.iter().enumerate() {
        for &i in q {
            tried.entry(i).or_default().push(t);
        }
    }
    for v in tried.values_mut() {
        v.sort_unstable();
    }
    (tried, won)
}

/// Rookie minicamp tryouts (topic 12): the best players left unsigned get a
/// trial weekend at a club with room, by its board (one to three invites
/// each), and about one in seven earns a contract on the spot (proposed,
/// not confirmed). The rest are done. Returns who was tried (place in the
/// people list to the clubs that tried him).
pub(crate) fn minicamp_tryouts(w: &mut World, unsigned: &[usize], boards: &[Board]) -> HashMap<usize, Vec<usize>> {
    let mut out: HashMap<usize, Vec<usize>> = HashMap::new();
    if w.clubs.is_empty() {
        return out;
    }
    let year = w.year;
    let teams = crate::world::franchise::active_teams_in(w, year);
    let limit = w.rules.nfl_offseason as usize;
    let full =
        |w: &World, t: usize| w.clubs[t].roster.len() >= limit && !crate::world::front_office::roster_lifted(w, t);
    // The observed draft's minicamps (Codex's system): invites by the places
    // in each camp and the weekend it falls on, a contract by the man's
    // place on the club's list, never his rating.
    let observed = crate::world::observed::on(w).then(|| observed_camps(w, unsigned, boards, &teams));
    if let Some((invited, _)) = &observed {
        out = invited.clone();
    }
    for &t in teams.iter().filter(|_| observed.is_none()) {
        if t >= boards.len() || full(w, t) {
            continue;
        }
        let mut list: Vec<(f64, usize)> = unsigned
            .iter()
            .filter(|i| !boards[t].dnd.contains(i))
            .filter_map(|&i| boards[t].grade.get(&i).map(|&g| (g, i)))
            .filter(|x| x.0 >= 46.0)
            .collect();
        list.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
        // About a dozen tryout players a club (real: rookie minicamps carry
        // 10-30 on a trial basis).
        for (_, i) in list.into_iter().take(12) {
            out.entry(i).or_default().push(t);
        }
    }
    let date = w.dates.draft[2].date.add(7);
    let mut rec = Vec::new();
    let mut tried: Vec<(usize, Vec<usize>)> = out.iter().map(|(&i, v)| (i, v.clone())).collect();
    tried.sort_by_key(|x| x.0);
    for (i, clubs) in tried {
        let id = w.people[i].player.id;
        let ov = if observed.is_some() { 0.0 } else { w.people[i].player.overall() };
        let mut signed = None;
        if let Some((_, won)) = &observed {
            signed = won.get(&i).copied();
        }
        for &t in clubs.iter().filter(|_| observed.is_none()) {
            if full(w, t) {
                continue;
            }
            let p = 0.08 + 0.01 * (ov - 50.0).clamp(0.0, 10.0);
            if key_uniform(0x3C17 ^ (t as u64) << 24 ^ year as u64, id as u64) < p {
                signed = Some(t);
                break;
            }
        }
        let names: Vec<&str> = clubs.iter().map(|&t| w.nfl[t].name).collect();
        match signed {
            Some(t) => {
                let team = w.nfl[t].name;
                let p = &mut w.people[i];
                p.stage = Stage::Pro;
                p.note(format!(
                    "Went undrafted, earned a contract with the {team} at their rookie minicamp on a tryout."
                ));
                let terms = crate::world::pro::money::undrafted_offer(year, 0.0, 0.0);
                crate::world::pro::join_undrafted(w, i, t, year, &terms);
                if w.recording {
                    let a = crate::world::Alumnus::from_person(&w.people[i], year, None, false);
                    w.alumni.push(a);
                }
            }
            None => {
                let p = &mut w.people[i];
                p.stage = Stage::Done;
                p.note(format!(
                    "Went undrafted; tried out at rookie minicamp with the {} but wasn't signed, and his football career ended.",
                    names.join(" and the ")
                ));
            }
        }
        rec.push((id, clubs, signed));
    }
    let _ = date;
    w.scouting.pro.minicamp = rec;
    out
}

/// After the draft: your pro department's tryout notes from the minicamps.
pub(crate) fn after_draft(w: &mut World, tried: &HashMap<usize, Vec<usize>>) {
    let _ = tried;
    w.scouting.pro.supp_bids.clear();
}
