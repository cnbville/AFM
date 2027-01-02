//! The first days' talks counted (thread "Spread out the first days' talks"):
//! a college head coach's career started on a Jan 1 world, every scene the
//! game files for you, by the day it is dated for and its kind, as it is
//! filed at the start and as the first days play on (your staff takes what
//! stops Continue, so every scene still lands).
//!
//! `first_days_check <world file | new [scale] [years] [seed]> [days] [team] [calm|full]`
//! (defaults: new 0.03 1 647, 14 days, the third job listed, calm); `summer`
//! in place of `new` builds one that stands three weeks before fall camp
//! 2025. A built world is kept in the temp folder. With `calm` or `full` it also counts,
//! for the calmer first month (`docs/design/calm-month.md`), what stopped
//! the day and why, the men who may leave, the letters in the inbox and
//! the ones behind the staff's daily note, and the trust in you lost
//! between one stop and the next (`AFM_ROWS=0` leaves the scene list out),
//! and whose each meeting, call and ask is by month (it stops you, it waits
//! for you, your staff has it), why recruits' families rang you, and your
//! men who entered the portal (delegation step 3, `docs/design/delegation.md`).
//!
//! `first_days_check drift <world file> [rows.csv]` measures the October
//! warnings (`folk::drift`): a world played on without a career (stand-in
//! games) to the day the rooms report, where every FBS position coach reads
//! his room, then to February: who really entered the portal, and how many
//! of them their coach had named, by how good he is with people.
//! `AFM_DRIFT_WORLD=<file>` keeps the world as it stands on that day, so the
//! next run can start there.

use std::collections::{BTreeMap, BTreeSet};

use afm_engine::same::Same;
use afm_game::Game;
use serde_json::json;

/// What one run showed you: what stopped the day, the letters and the trust.
#[derive(Default)]
struct Seen {
    /// Meetings that stop the day: by kind, and by the day they are for.
    stops: BTreeMap<u32, (String, i32)>,
    letters: BTreeMap<u64, String>,
    /// The inbox as it reads now: letters in the list, and behind notes.
    listed: usize,
    behind: usize,
    players: BTreeMap<u32, f32>,
    people: BTreeMap<u64, f32>,
    /// Trust lost and won between two stops: players, then the others.
    lost: [f64; 2],
    won: [f64; 2],
    /// Of the players' losses, those of men whose meeting or call ended
    /// between the two stops, by its kind.
    after: BTreeMap<String, (usize, f64)>,
    ended: BTreeSet<u32>,
    /// The biggest losses: how much, who, the day.
    worst: Vec<(f32, String, i32)>,
    /// Every meeting, call and ask once, by month and by whose it is: it
    /// stops you, it waits for you, your staff has it.
    whose: BTreeMap<(i32, u8), [usize; 3]>,
    kinds: BTreeMap<String, [usize; 3]>,
    /// Why a recruit's family or a recruit rang you and not his recruiter.
    rang: BTreeMap<String, usize>,
    met: BTreeSet<u32>,
    /// Your men who went into the portal.
    roster: BTreeSet<usize>,
    gone: BTreeSet<u32>,
}

/// Why a recruit's call is yours: what of him the rule reads.
fn why_rang(w: &afm_engine::world::World, s: &afm_engine::world::folk::scene::Scene) -> String {
    let Some(i) = afm_engine::world::folk::person(w, s.a as u32) else { return "nobody".into() };
    let p = &w.people[i];
    let j = s.b as usize;
    let mut v = vec![format!("{:?}", s.kind)];
    if s.f[2] > 0.0
        && let Some(k) = afm_engine::world::folk::claims::Kind::ALL.get(s.f[2] as usize)
    {
        v.push(format!("{k:?}"));
    }
    if s.stops {
        v.push("pressing".into());
    }
    v.push(if p.stars >= 4 { "4-5 stars".into() } else { "up to 3 stars".into() });
    if p.cal.commit.is_some_and(|c| c.0 == j) {
        v.push("your commit".into());
    }
    let group = afm_engine::world::coach::Group::of(p.player.position);
    let mine = w.career.as_ref().map(|c| c.coach);
    match w.programs[j].position_coaches[group as usize] {
        None => v.push("no position coach".into()),
        c if c == mine => v.push("you coach his position".into()),
        _ => {}
    }
    v.join(", ")
}

impl Seen {
    fn look(&mut self, g: &mut Game, begin: afm_engine::calendar::Date) {
        if let Ok(x) = g.call("mail", &json!({})) {
            self.listed = x["total"].as_u64().unwrap_or(0) as usize;
            self.behind = x["tucked"].as_u64().unwrap_or(0) as usize;
        }
        let w = g.world.as_ref().unwrap();
        let day = begin.days_to(w.today);
        for s in w.folk.scenes.iter().filter(|s| s.date >= begin) {
            if !self.met.insert(s.id) {
                continue;
            }
            // Taken the moment it came, or held by your staff.
            let k = if s.with_staff || (s.done && s.handed.is_some() && !s.stops) {
                2
            } else if s.stops {
                0
            } else {
                1
            };
            self.whose.entry((s.date.year(), s.date.month() as u8)).or_default()[k] += 1;
            let asked = afm_engine::world::portal_day::is_asked(s);
            let name = if asked { "Wants to leave".to_string() } else { format!("{:?}", s.kind) };
            self.kinds.entry(name).or_default()[k] += 1;
            if k < 2 && matches!(format!("{:?}", s.kind).as_str(), "FamilyCall" | "RecruitCall") {
                *self.rang.entry(why_rang(w, s)).or_default() += 1;
            }
        }
        for s in w.folk.scenes.iter().filter(|s| s.stops && s.date >= begin) {
            let leaves = afm_engine::world::portal_day::is_asked(s);
            let k = if leaves { "Wants to leave".to_string() } else { format!("{:?}", s.kind) };
            self.stops.insert(s.id, (k, begin.days_to(s.date)));
        }
        if let Some(c) = &w.career {
            for m in &c.desk.mails {
                self.letters.entry(m.id).or_insert_with(|| m.from.clone());
            }
        }
        let Some(afm_engine::world::folk::Team::College(j)) = afm_engine::world::folk::Team::seat(w) else { return };
        for &i in &self.roster {
            if w.people[i].cal.portal.is_some() {
                self.gone.insert(w.people[i].player.id);
            }
        }
        self.roster = w.programs[j].roster.iter().copied().filter(|&i| w.people[i].cal.portal.is_none()).collect();
        let mut met: BTreeMap<u32, String> = BTreeMap::new();
        for s in w.folk.scenes.iter().filter(|s| s.done && s.date >= begin) {
            if self.ended.insert(s.id) {
                for x in &s.who {
                    if let afm_engine::world::folk::scene::Who::Player(id) = x {
                        met.insert(*id, format!("{:?}", s.kind));
                    }
                }
            }
        }
        let mut now: BTreeMap<u32, f32> = BTreeMap::new();
        // Only trust in you: a man still carrying his trust in the coach
        // before you starts fresh the first time he is read.
        let you = w.career.as_ref().map_or(u32::MAX, |c| c.coach as u32);
        for p in w.people.iter().filter(|p| p.college == Some(j) && p.trust_in == you) {
            now.insert(p.player.id, p.trust);
            if let Some(&was) = self.players.get(&p.player.id) {
                let by = p.trust - was;
                if by < -0.0005 {
                    self.lost[0] -= by as f64;
                    let k = met.get(&p.player.id).cloned().unwrap_or_else(|| "no meeting".into());
                    let x = self.after.entry(k).or_default();
                    (x.0, x.1) = (x.0 + 1, x.1 - by as f64);
                    self.worst.push((by, p.name.clone(), day));
                } else if by > 0.0 {
                    self.won[0] += by as f64;
                }
            }
        }
        self.players = now;
        let me = afm_engine::world::folk::Team::College(j);
        let names: BTreeMap<u64, String> = afm_engine::world::folk::takeover::roles_around(me)
            .into_iter()
            .flat_map(|r| afm_engine::world::folk::cast::all(w, me, r))
            .map(|c| (c.key(), format!("{} ({})", c.name, c.title)))
            .collect();
        for &(k, t) in &w.folk.mine.trust {
            if let Some(was) = self.people.insert(k, t) {
                let by = t - was;
                if by < -0.0005 {
                    self.lost[1] -= by as f64;
                    self.worst.push((by, names.get(&k).cloned().unwrap_or_else(|| format!("a coach ({k:x})")), day));
                } else if by > 0.0 {
                    self.won[1] += by as f64;
                }
            }
        }
    }

    fn print(&mut self) {
        let mut by_kind: BTreeMap<&str, usize> = BTreeMap::new();
        let mut by_day: BTreeMap<i32, usize> = BTreeMap::new();
        for (k, d) in self.stops.values() {
            *by_kind.entry(k).or_default() += 1;
            *by_day.entry(*d).or_default() += 1;
        }
        println!("\nstopped the day: {} meetings {by_kind:?}", self.stops.len());
        println!("  by day {by_day:?}");
        println!("whose it was: [stops you, waits for you, your staff's]");
        for (m, x) in &self.whose {
            println!("  {}-{:02} {x:?}", m.0, m.1);
        }
        for (k, x) in &self.kinds {
            println!("  {k:<16} {x:?}");
        }
        println!("recruits and families who rang you: {:?}", self.rang);
        println!("your men who went into the portal: {}", self.gone.len());
        println!(
            "letters filed: {}; in the inbox now {}, behind a staff note {}",
            self.letters.len(),
            self.listed,
            self.behind
        );
        println!(
            "trust lost between stops: players {:.2}, everyone else {:.2}; won: {:.2} and {:.2}",
            self.lost[0], self.lost[1], self.won[0], self.won[1]
        );
        for (k, (n, by)) in &self.after {
            println!("  players' losses after {k}: {n}, {by:.2}");
        }
        self.worst.sort_by(|a, b| a.0.same_cmp(&b.0));
        let others = |x: &&(f32, String, i32)| x.1.ends_with(')');
        for (by, who, d) in self.worst.iter().filter(others).take(12) {
            println!("  day {d:>2} {by:+.3} {who}");
        }
        for (by, who, d) in self.worst.iter().filter(|x| !others(x)).take(6) {
            println!("  day {d:>2} {by:+.3} {who}");
        }
    }
}

/// The October warnings on every FBS program of a world without a career,
/// one that stands before its high school season is dealt (a summer world).
fn drift(path: &str, out: Option<&String>) {
    use afm_engine::world::data::Division;
    use afm_engine::world::folk::drift as rooms;
    let mut w = afm_engine::save::open_world(std::path::Path::new(path)).expect("read the world");
    w.options.engine_from = Some(2100);
    let day = w.dates.cfb_weeks[8].add(1);
    // Its own evening already, for a world this wrote (`AFM_DRIFT_WORLD`).
    while w.today < day {
        w.advance_day();
    }
    println!("the rooms are read on the evening of {:?}", w.today);
    let reads = rooms::survey_division(&w, Division::FBS);
    let end = afm_engine::calendar::Date::ymd(day.year() + 1, 2, 5);
    if let Ok(to) = std::env::var("AFM_DRIFT_WORLD") {
        afm_engine::save::write_world(&w, std::path::Path::new(&to), "drift", "drift", None).expect("write the world");
    }
    // By who he is: the people list is packed when the year turns.
    let who: Vec<(u32, usize, usize)> = reads
        .iter()
        .flat_map(|(j, v)| v.iter().map(|r| (r.i, *j)))
        .map(|(i, j)| {
            let p = &w.people[i].player;
            (p.id, j, afm_engine::world::coach::Group::of(p.position) as usize)
        })
        .collect();
    let mut gone: BTreeSet<u32> = BTreeSet::new();
    while w.today < end {
        w.advance_day();
        for p in w.people.iter().filter(|p| p.cal.portal.is_some()) {
            gone.insert(p.player.id);
        }
    }
    let mut csv = String::from("program,coach,relationships,close,group,lean,clarity,seen,gone\n");
    for (r, (id, j, g)) in reads.iter().flat_map(|x| &x.1).zip(&who) {
        csv += &format!(
            "{j},{},{:.1},{:.3},{g},{:.4},{:.3},{:.4},{}\n",
            r.coach,
            r.people,
            r.close,
            r.lean,
            r.clarity,
            r.seen,
            gone.contains(id) as u8
        );
    }
    let n: usize = reads.iter().map(|x| x.1.len()).sum();
    let went = who.iter().filter(|x| gone.contains(&x.0)).count();
    println!("{} programs, {n} men read, {went} entered by {end:?}", reads.len());
    if let Some(p) = out {
        std::fs::write(p, csv).expect("write the rows");
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let first = a.get(1).cloned().expect("a world file or new");
    if first == "drift" {
        return drift(a.get(2).expect("a world file"), a.get(3));
    }
    let dir = std::env::temp_dir().join(format!("afm-first-days-{}", std::process::id()));
    let (world, rest) = if first == "new" {
        let scale: f64 = a.get(2).and_then(|x| x.parse().ok()).unwrap_or(0.03);
        let years: u32 = a.get(3).and_then(|x| x.parse().ok()).unwrap_or(1);
        let seed: u32 = a.get(4).and_then(|x| x.parse().ok()).unwrap_or(647);
        let worlds = std::env::temp_dir().join("afm-first-days-worlds");
        std::fs::create_dir_all(&worlds).expect("worlds folder");
        let name = format!("world-2026-seed{seed}-{years}y-fictional-jan2026.afmworld");
        let path = worlds.join(name);
        if !path.exists() {
            let p = afm_game::jobs::build_world_file_named(&worlds, seed, years, scale, true, true, |n, y| {
                eprintln!("built {n} {y}");
                true
            })
            .expect("build");
            eprintln!("world at {}", p.display());
        }
        (path.to_string_lossy().to_string(), 5)
    } else if first == "summer" {
        // A world that stands three weeks before fall camp 2025, as the
        // summer library worlds are made (`docs/design/summer-start.md`).
        let scale: f64 = a.get(2).and_then(|x| x.parse().ok()).unwrap_or(0.03);
        let years: u32 = a.get(3).and_then(|x| x.parse().ok()).unwrap_or(1);
        let seed: u32 = a.get(4).and_then(|x| x.parse().ok()).unwrap_or(647);
        let worlds = std::env::temp_dir().join("afm-first-days-worlds");
        std::fs::create_dir_all(&worlds).expect("worlds folder");
        let path = worlds.join(format!("world-2025-seed{seed}-{years}y-takeover.afmworld"));
        if !path.exists() {
            let mut w = afm_engine::world::World::new(afm_engine::world::WorldOptions {
                seed,
                history_years: years,
                scale,
                start_year: 2025,
                stop_jan1: true,
                engine_from: Some(2100),
                ..Default::default()
            });
            let day = afm_game::dated::day("takeover", w.today.year()).expect("a takeover day");
            assert!(w.play_on_to(day, |_| true), "played to July");
            afm_game::setup::write(&w, &path).expect("write");
            eprintln!("world at {}", path.display());
        }
        (path.to_string_lossy().to_string(), 5)
    } else {
        (first, 2)
    };
    let days: i32 = a.get(rest).and_then(|x| x.parse().ok()).unwrap_or(14);
    let team = a.get(rest + 1).cloned();
    let pace = a.get(rest + 2).cloned().unwrap_or_else(|| "calm".into());
    let mut g = Game::new(dir);
    g.call("open_world", &json!({ "path": world })).expect("open");
    let jobs = g.call("jobs", &json!({ "level": "college" })).expect("jobs");
    let job = team
        .and_then(|n| jobs["jobs"].as_array().and_then(|v| v.iter().find(|j| j["name"].as_str() == Some(&n)).cloned()))
        .or_else(|| jobs["jobs"].as_array().and_then(|v| v.get(2).cloned()))
        .expect("a job");
    g.call(
        "start_career",
        &json!({ "name": "Count Tester", "age": 44, "background": "college_assistant", "job": job["ref"], "seed": 3, "pace": pace }),
    )
    .expect("start");
    // A build from before the switch has no such command and plays as Full.
    if let Err(e) = g.call("calm", &json!({})) {
        println!("no Calm / Full switch in this build ({e})");
    }
    let begin = g.world.as_ref().unwrap().today;
    println!("college at {}, started {}", job["name"].as_str().unwrap_or(""), begin.0);
    let mut seen: BTreeSet<u32> = BTreeSet::new();
    // (offset of its date, minute, kind, title, filed on day k)
    let mut rows: Vec<(i32, u16, String, String, i32)> = Vec::new();
    let mut seen2 = Seen::default();
    seen2.look(&mut g, begin);
    let mut take = |g: &Game, filed: i32, rows: &mut Vec<(i32, u16, String, String, i32)>| {
        let w = g.world.as_ref().unwrap();
        for s in &w.folk.scenes {
            if s.date >= begin && seen.insert(s.id) {
                rows.push((
                    begin.days_to(s.date),
                    s.minute.unwrap_or(0),
                    format!("{:?}", s.kind),
                    s.title.clone(),
                    filed,
                ));
            }
        }
    };
    take(&g, 0, &mut rows);
    let mut filed = 0;
    for _ in 0..days * 12 {
        let w = g.world.as_ref().unwrap();
        if begin.days_to(w.today) >= days {
            break;
        }
        let before = w.today;
        let _ = g.call("continue", &json!({ "until": "", "staff": true }));
        let w = g.world.as_ref().unwrap();
        if w.today != before {
            filed = begin.days_to(w.today);
        }
        take(&g, filed, &mut rows);
        seen2.look(&mut g, begin);
    }
    rows.sort();
    if std::env::var("AFM_ROWS").as_deref() != Ok("0") {
        for (off, m, k, t, f) in &rows {
            println!("day {off:>2} {:>5} filed d{f:<2} {k:<14} {t}", afm_engine::calendar::clock(*m));
        }
    }
    seen2.print();
    let mut by_day: BTreeMap<i32, usize> = BTreeMap::new();
    let mut by_kind: BTreeMap<String, usize> = BTreeMap::new();
    let mut later: BTreeMap<String, usize> = BTreeMap::new();
    for (off, _, k, _, f) in &rows {
        *by_day.entry(*off).or_default() += 1;
        *by_kind.entry(k.clone()).or_default() += 1;
        if *f > 0 {
            *later.entry(k.clone()).or_default() += 1;
        }
    }
    println!("\nscenes by the day they are dated for: {by_day:?}");
    println!("by kind: {by_kind:?}");
    println!("filed after the start: {later:?}");
    println!("total {}", rows.len());
}
