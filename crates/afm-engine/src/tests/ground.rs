//! Ground lane G1b: standing and one memory (`world/ground/`).

use crate::calendar::Date;
use crate::calendar::date_text;
use crate::same::Same;
use crate::world::World;
use crate::world::ground::standing::{self, Contact, Level};
use crate::world::ground::{Holder, Who, people};

/// The tiny college seat with a school whose head coach is in the world.
fn world() -> (World, usize, usize, usize) {
    let w = super::legacy::seat("college");
    let prog = w.seat.and_then(|s| s.program).unwrap();
    let you = w.career.as_ref().unwrap().coach;
    let h = (0..w.high_schools.len())
        .find(|&h| w.high_schools[h].coach.is_some() && w.high_schools[h].oc.is_some())
        .or_else(|| (0..w.high_schools.len()).find(|&h| w.high_schools[h].coach.is_some()))
        .expect("a school with a head coach");
    (w, prog, you, h)
}

/// No day-one ground anywhere: no pipelines, no footprint, no ties.
fn clean(w: &mut World, prog: usize) {
    let p = &mut w.programs[prog];
    p.hs_pipeline.clear();
    p.area_pipeline.clear();
    p.footprint = [0.0; 51];
    p.pipeline = [0.0; 51];
    for c in &mut w.coaches {
        c.ties.clear();
    }
}

fn hc(w: &World, h: usize) -> Who {
    people::head_coach_of(w, h).unwrap()
}

/// A week on from a day.
fn wk(d: Date, n: i32) -> Date {
    d.add(7 * n)
}

#[test]
fn day_one_reads_the_programs_pipelines_and_its_coaches_ties() {
    let (mut w, prog, _, h) = world();
    let who = hc(&w, h);
    let ph = Holder::Program(prog as u32);
    let st = w.high_schools[h].state;
    w.programs[prog].hs_pipeline.clear();
    w.programs[prog].area_pipeline.clear();
    w.programs[prog].pipeline[st] = 0.0;
    w.programs[prog].footprint[st] = 0.0;
    assert_eq!(standing::derived(&w, who, ph), 0.0, "no ground without history");
    // Footprint and the state's pipeline alone stay under Home.
    w.programs[prog].footprint[st] = 1.0;
    w.programs[prog].pipeline[st] = 1.0;
    let area = w.high_schools[h].area;
    w.programs[prog].area_pipeline.insert(area, (1.0, 2030));
    let v = standing::derived(&w, who, ph);
    assert!(v > 50.0 && v <= 74.0, "a strong state and area without the school: {v}");
    // The school itself as a pipeline can make it Home.
    w.programs[prog].hs_pipeline.insert(h, (1.0, 2030));
    assert!(Level::of(standing::derived(&w, who, ph)) == Level::Home);
    // A coach's tie to the school is a bond with its head coach today.
    let other = (0..w.coaches.len()).find(|&c| people::coach_school(&w, c).is_none()).unwrap();
    w.coaches[other].ties.insert(h, 0.5);
    let tie = standing::derived(&w, who, Holder::Coach(other as u32));
    assert!((tie - 42.5).abs() < 1e-3, "{tie}");
    // Nobody stored anything for that: the AI's ground is read when asked.
    assert!(w.ground.memories.is_empty());
}

#[test]
fn standing_climbs_inside_the_gates() {
    let (mut w, prog, you, h) = world();
    clean(&mut w, prog);
    let who = hc(&w, h);
    let man = w.programs[prog].position_coaches.iter().flatten().copied().find(|&c| c != you);
    let d0 = w.today;
    standing::contact(&mut w, prog, man, who, Contact::Visit, 1.0, d0);
    // One contact is still a Stranger, however warm.
    assert_eq!(standing::level(&w, prog, who), Level::Stranger);
    // Thirty visits in a month: Known, but a year short of Trusted (GR28).
    for k in 1..30 {
        standing::contact(&mut w, prog, man, who, Contact::Visit, 1.0, d0.add(k));
    }
    let (pts, _) = standing::staff(&w, prog, who);
    assert_eq!(Level::of(pts), Level::Known, "{pts}");
    assert!(pts <= 49.9);
    // A year on, with visits kept up, Trusted; never Home before three years.
    for k in 0..60 {
        standing::contact(&mut w, prog, man, who, Contact::Visit, 1.0, wk(d0, 5 + k));
    }
    let (pts, holder) = standing::staff(&w, prog, who);
    assert_eq!(Level::of(pts), Level::Trusted, "{pts}");
    // The man who did the work holds the most; the program a third.
    if let Some(c) = man {
        assert_eq!(holder, Holder::Coach(c as u32));
        let program = standing::points(&w, who, Holder::Program(prog as u32));
        assert!(program < pts && program > 0.0, "program {program} man {pts}");
    }
    let m = w.ground.get(who, holder).unwrap();
    assert!(m.known_since.is_some());
    // He said each new level in his own words, at his hour.
    let mails: Vec<_> =
        w.career.as_ref().unwrap().desk.mails.iter().filter(|m| m.head == crate::world::desk::Head::Email).collect();
    assert!(mails.iter().any(|m| m.body.iter().any(|b| b.contains("give you my list"))), "Known came as a letter");
    assert!(mails.iter().any(|m| m.body.iter().any(|b| b.contains("what I really think of my kids"))), "Trusted too");
    assert!(mails.iter().all(|m| (13 * 60..14 * 60).contains(&m.minute)), "a coach writes after lunch");
    assert!(m.moments.iter().any(|x| x.words.contains("what I really think")));
    w.today = wk(d0, 64);
    let why = standing::why(&w, prog, who);
    assert!(why.starts_with("Trusted: ") && why.contains("this year"), "{why}");
}

#[test]
fn a_second_visit_in_a_week_buys_half_and_the_head_coachs_call_counts_by_his_name() {
    let (mut w, prog, _, h) = world();
    clean(&mut w, prog);
    let who = hc(&w, h);
    let ph = Holder::Program(prog as u32);
    // Personnel staff (nobody's name): the program holds it all.
    let d = Date::ymd(2037, 4, 6); // a Monday
    standing::contact(&mut w, prog, None, who, Contact::Visit, 1.0, d);
    let first = standing::points(&w, who, ph);
    standing::contact(&mut w, prog, None, who, Contact::Visit, 1.0, d.add(2));
    let second = standing::points(&w, who, ph) - first;
    assert!((second - first / 2.0).abs() < 1e-3, "first {first} second {second}");
    // A head coach's call: about 2 visits at a top program, about 1 at a small one.
    let head = w.programs[prog].head_coach.unwrap();
    let skill = people::skill(&w, Holder::Coach(head as u32));
    let mut size = |prestige: f64, man: Option<usize>, kind: Contact| -> f32 {
        w.programs[prog].prestige = prestige;
        w.ground = Default::default();
        standing::contact(&mut w, prog, man, who, kind, 1.0, d);
        standing::points(&w, who, man.map_or(ph, |c| Holder::Coach(c as u32)))
    };
    for (p, want) in [(0.9, 2.0), (0.2, 1.0)] {
        let call = size(p, Some(head), Contact::Call);
        let visit = size(p, None, Contact::Visit);
        let r = call / visit / skill;
        assert!((r - want).abs() < 0.2, "prestige {p}: a head coach's call is {r} visits");
    }
}

/// Several places slipping in one month are one memo, a line a place.
#[test]
fn the_months_warnings_are_one_memo() {
    let (mut w, prog, _, _) = world();
    clean(&mut w, prog);
    let ph = Holder::Program(prog as u32);
    let d0 = Date::ymd(2037, 3, 1);
    standing::day(&mut w, d0);
    let mut whos: Vec<Who> = (0..w.high_schools.len()).filter_map(|h| people::head_coach_of(&w, h)).collect();
    whos.dedup();
    whos.truncate(4);
    assert!(whos.len() > 1, "{}", whos.len());
    for &who in &whos {
        let m = w.ground.entry(who, ph, || crate::world::ground::Memory::new(who, ph, 0.0, d0));
        (m.points, m.contacts, m.known_since, m.last) = (25.5, 3, Some(d0.add(-30)), d0);
        w.ground.set_told(who, Level::Known as u8);
    }
    standing::day(&mut w, Date::ymd(2037, 4, 1));
    let mails = &w.career.as_ref().unwrap().desk.mails;
    let of: Vec<_> = mails.iter().filter(|m| m.subject.ends_with("slipping")).collect();
    assert_eq!(of.len(), 1, "{:?}", of.iter().map(|m| &m.subject).collect::<Vec<_>>());
    println!("{} {:#?}", of[0].subject, of[0].body);
    assert_eq!(of[0].subject, format!("{} places are slipping", whos.len()));
    assert_eq!(of[0].body.iter().filter(|b| b.contains("is slipping: ")).count(), whos.len());
}

#[test]
fn standing_fades_warns_and_a_pulled_offer_is_held_for_years() {
    let (mut w, prog, _, h) = world();
    clean(&mut w, prog);
    let who = hc(&w, h);
    let ph = Holder::Program(prog as u32);
    let d0 = Date::ymd(2037, 3, 1);
    standing::day(&mut w, d0); // day one
    // Known with the program, last seen in early March.
    {
        let m = w.ground.entry(who, ph, || crate::world::ground::Memory::new(who, ph, 0.0, d0));
        m.points = 25.5;
        m.contacts = 3;
        m.known_since = Some(d0.add(-30));
        m.last = d0;
    }
    w.ground.set_told(who, Level::Known as u8);
    // April 1 (31 days): no fade yet, but the month ahead drops it: a warning.
    let before = w.career.as_ref().unwrap().desk.mails.len();
    standing::day(&mut w, Date::ymd(2037, 4, 1));
    let p1 = standing::points(&w, who, ph);
    assert_eq!(p1, 25.5, "no fade inside 60 days");
    let mails = &w.career.as_ref().unwrap().desk.mails;
    assert!(mails.len() > before, "a warning came");
    let warn = mails.iter().rev().find(|m| m.subject.ends_with("is slipping")).expect("a slipping memo");
    assert!(
        warn.body[0].contains("no visit since March") && warn.body[0].contains("A visit this month holds it"),
        "{:?}",
        warn.body
    );
    // May 1 (61 days): -1.
    standing::day(&mut w, Date::ymd(2037, 5, 1));
    let p2 = standing::points(&w, who, ph);
    assert!(p1 - p2 >= 1.0 - 1e-3, "{p1} -> {p2}");
    // A pulled offer: -20 and a big moment held for years.
    let kid = w.people.iter().position(|q| q.hs == h && q.stage == crate::world::Stage::HighSchool);
    if let Some(i) = kid {
        let id = w.people[i].player.id;
        let d = Date::ymd(2037, 5, 3);
        w.front_office.college.board.push(crate::world::front_office::college::Target {
            id,
            added: d,
            by: crate::world::front_office::college::Source::You,
            offered: Some(d.add(-30)),
            pulled: Some(d),
            priority: false,
            nil: None,
            nil_coll: None,
            years: 0,
            why: None,
            seen: Default::default(),
        });
        let before = standing::points(&w, who, ph);
        standing::day(&mut w, d);
        let after = standing::points(&w, who, ph);
        assert!((before - after - 20.0).abs() < 1e-3 || after == 0.0, "{before} -> {after}");
        let m = w.ground.get(who, ph).unwrap();
        let held = m.holding(d.add(365 * 2)).expect("held two years on");
        assert!(held.words.contains("pulled") && held.words.contains("May"), "{}", held.words);
        assert!(m.holding(d.add(365 * 6)).is_none(), "gone by six years");
        // Paid once.
        standing::day(&mut w, d.add(1));
        assert_eq!(standing::points(&w, who, ph), after);
        // While he holds it, a visit buys a quarter.
        let p = standing::points(&w, who, ph);
        standing::contact(&mut w, prog, None, who, Contact::Visit, 1.0, d.add(10));
        let got = standing::points(&w, who, ph) - p;
        let mk = people::makeup(&w, who);
        let full = standing::VISIT * mk.warmth * (0.9 + 0.2 * w.programs[prog].prestige as f32);
        assert!((got - full * standing::HELD).abs() < 1e-2, "{got} vs {}", full * standing::HELD);
    }
}

#[test]
fn your_roots_are_ground_on_day_one_and_your_own_ties_go_with_you() {
    let (mut w, prog, you, h) = world();
    let town = w.high_schools[h].town.clone();
    let state = w.high_schools[h].state;
    let neighbor = (0..w.high_schools.len()).find(|&x| {
        x != h
            && w.high_schools[x].state == state
            && w.high_schools[x].town == town
            && w.high_schools[x].coach.is_some()
    });
    w.career.as_mut().unwrap().past = Some(crate::world::front_office::market::Placement {
        college: None,
        played: false,
        high_school: Some((h, 2000, 2003)),
        stops: Vec::new(),
    });
    let today = w.today;
    standing::day(&mut w, today);
    let who = hc(&w, h);
    let yh = Holder::Coach(you as u32);
    assert_eq!(Level::of(standing::points(&w, who, yh)), Level::Trusted, "your own high school's coach");
    assert!(w.ground.get(who, yh).unwrap().moments.iter().any(|m| m.words == "You're one of ours."));
    if let Some(n) = neighbor {
        assert_eq!(Level::of(standing::points(&w, hc(&w, n), yh)), Level::Known, "a hometown coach");
    }
    let kid = w.people.iter().position(|q| q.hs == h).unwrap();
    assert!(standing::knows_your_name(&w, kid));
    // The staff's level is the best of the program and its men (GR29).
    assert!(standing::level(&w, prog, who) >= Level::Trusted);
    assert!(standing::why(&w, prog, who).contains("you played for his school"));
    // A new job: the old program's memories stay behind, yours come along.
    let ph = Holder::Program(prog as u32);
    let today = w.today;
    standing::contact(&mut w, prog, None, who, Contact::Visit, 1.0, today);
    assert!(w.ground.get(who, ph).is_some());
    // The job change's hook lets the old program's go (sanity check Y1).
    let other = (0..w.programs.len()).find(|&p| p != prog).unwrap();
    w.seat.as_mut().unwrap().program = Some(other);
    crate::world::seat::job_changed(&mut w);
    let today = w.today;
    standing::day(&mut w, today);
    assert!(w.ground.get(who, ph).is_none(), "the program's ties stay with it");
    assert!(w.ground.get(who, yh).is_some(), "your own ties go with you");
}

/// A promise judged reaches the kid's high school coach from the program
/// it was made at: one made here pays your program and you; one made at
/// another program you coached pays only your own word, which goes with
/// you; one made at a pro job is no word to him.
#[test]
fn a_promise_reaches_his_coach_from_the_program_it_was_made_at() {
    use crate::world::folk::Team;
    use crate::world::folk::talks::{Promise, PromiseKind, PromiseTo};
    let (mut w, prog, you, h) = world();
    let d = if w.today.parts().2 == 1 { w.today.add(1) } else { w.today };
    standing::day(&mut w, d);
    let kids: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].hs == h).take(3).collect();
    assert_eq!(kids.len(), 3, "three kids from his school");
    let who = hc(&w, h);
    let (ph, yh) = (Holder::Program(prog as u32), Holder::Coach(you as u32));
    let other = (0..w.programs.len()).find(|&p| p != prog).unwrap();
    // Both start well above the floor, so each loss shows.
    for holder in [ph, yh] {
        let m = w.ground.entry(who, holder, || crate::world::ground::Memory::new(who, holder, 0.0, d));
        m.points = 60.0;
    }
    let broken = |w: &mut World, n: usize, team: Team| {
        let mut p = Promise::blank(PromiseTo::Player(w.people[kids[n]].player.id), PromiseKind::Snaps);
        p.made = d.add(-100 - n as i32);
        p.due = d.add(-1);
        p.kept = Some(false);
        p.team = Some(team);
        w.folk.promises.push(p);
        standing::day(w, d);
        (standing::points(w, who, ph), standing::points(w, who, yh))
    };
    let (p0, y0) = (standing::points(&w, who, ph), standing::points(&w, who, yh));
    let (p1, y1) = broken(&mut w, 0, Team::College(other));
    assert_eq!(p1, p0, "this program never gave it");
    assert!(y1 < y0, "your own word goes with you: {y0} to {y1}");
    // His family still remembers a pro job's promise, on your own word.
    let fam = people::family_of(&w, kids[1]);
    for holder in [ph, yh] {
        let m = w.ground.entry(fam, holder, || crate::world::ground::Memory::new(fam, holder, 0.0, d));
        m.points = 60.0;
    }
    let (fp, fy) = (standing::points(&w, fam, ph), standing::points(&w, fam, yh));
    let (p2, y2) = broken(&mut w, 1, Team::Nfl(0));
    assert_eq!((p2, y2), (p1, y1), "a pro job's promise is no word to him");
    assert!(standing::points(&w, fam, yh) < fy, "his family remembers");
    assert_eq!(standing::points(&w, fam, ph), fp, "not the program's");
    // Dated the day it was judged, not the day the word reached Ground.
    let lie = w.ground.get(fam, yh).and_then(|m| m.moments.iter().find(|x| x.words == "You lied to us.")).cloned();
    assert_eq!(lie.map(|m| m.date), Some(d.add(-1)), "the day it was judged");
    // The family holds it against you though the program's memory is the
    // better one: your own word is your staff's.
    assert!(standing::points(&w, fam, ph) > standing::points(&w, fam, yh));
    assert_eq!(crate::world::ground::stores::family_name(&w, kids[1]), Some(-1.0), "held against you");
    // A cousin's good word doesn't lift a family you lied to.
    let cousin = (0..w.people.len()).map(|j| people::family_of(&w, j)).find(|&f| f != fam).unwrap();
    let m = w.ground.entry(cousin, yh, || crate::world::ground::Memory::new(cousin, yh, 0.0, d));
    m.points = 90.0;
    let before = standing::points(&w, fam, yh);
    standing::from_cousin(&mut w, prog, fam, cousin, d);
    assert_eq!(standing::points(&w, fam, yh), before, "it knows you for itself");
    // An assistant's own word: a promise made here reaches you as well as
    // the program and your head coach.
    let boss = (0..w.coaches.len()).find(|&c| c != you).unwrap();
    w.programs[prog].head_coach = Some(boss);
    let (p3, y3) = broken(&mut w, 2, Team::College(prog));
    assert!(p3 < p2 && y3 < y2, "made here: your program and you");
}

#[test]
fn an_areas_level_weights_its_people_by_the_talent_they_control() {
    let (mut w, prog, _, h) = world();
    clean(&mut w, prog);
    let other = (0..w.high_schools.len()).find(|&x| x != h && w.high_schools[x].coach.is_some()).unwrap();
    let ph = Holder::Program(prog as u32);
    for (x, p) in [(h, 80.0), (other, 0.0)] {
        let who = hc(&w, x);
        let d = w.today;
        let m = w.ground.entry(who, ph, || crate::world::ground::Memory::new(who, ph, 0.0, d));
        m.points = p;
    }
    w.ground.seeded = Some((w.career.as_ref().unwrap().coach as u32, prog as u32));
    let mut t = vec![1.0f32; w.high_schools.len()];
    t[h] = 9.0;
    let a = standing::area_points(&w, prog, &[h, other], &t);
    assert!((a - 72.0).abs() < 1.0, "the school with the talent decides: {a}");
    t[h] = 1.0;
    t[other] = 9.0;
    let b = standing::area_points(&w, prog, &[h, other], &t);
    assert!(b < 12.0, "{b}");
    assert_eq!(standing::talents(&w).len(), w.high_schools.len());
}

#[test]
fn the_ground_store_saves_and_an_old_file_loads_empty() {
    let (mut w, prog, _, h) = world();
    let today = w.today;
    standing::day(&mut w, today);
    let who = hc(&w, h);
    standing::contact(&mut w, prog, None, who, Contact::Visit, 1.0, today);
    let bytes = rmp_serde::to_vec_named(&w.ground).unwrap();
    let back: crate::world::ground::Ground = crate::save::from_bytes(&bytes).unwrap();
    assert_eq!(back.memories.len(), w.ground.memories.len());
    let old: crate::world::ground::Ground = serde_json::from_str("{}").unwrap();
    assert!(old.memories.is_empty());
    println!("ground store: {} memories, {} bytes", w.ground.memories.len(), bytes.len());
}

/// The first place two values differ, and both sides there.
fn differ(a: &serde_json::Value, b: &serde_json::Value, at: String) -> Option<String> {
    use serde_json::Value as V;
    match (a, b) {
        (V::Object(x), V::Object(y)) if x.len() == y.len() && x.keys().eq(y.keys()) => {
            x.iter().find_map(|(k, v)| differ(v, &y[k], format!("{at}/{k}")))
        }
        (V::Array(x), V::Array(y)) if x.len() == y.len() => {
            x.iter().zip(y).enumerate().find_map(|(k, (v, u))| differ(v, u, format!("{at}/{k}")))
        }
        _ if a == b => None,
        _ => {
            let cut = |v: &V| v.to_string().chars().take(400).collect::<String>();
            Some(format!("{at}: {} against {}", cut(a), cut(b)))
        }
    }
}

/// The world plays the same with the ground on: it only writes its own
/// store, your inbox, (lane G4) your seat's own file, (lane G7) your
/// own network's ground people, (lane G5) your seat's scenes and (lane
/// G6) your AD's goals and talks.
#[test]
fn the_world_plays_the_same_with_the_ground() {
    // Values, so the maps compare by key whatever their order in memory.
    let fp = |w: &World| -> Vec<serde_json::Value> {
        vec![
            serde_json::to_value(&w.people).unwrap(),
            serde_json::to_value(&w.programs).unwrap(),
            serde_json::to_value(&w.coaches).unwrap(),
            serde_json::to_value(&w.folk).unwrap(),
        ]
    };
    let mut on = super::legacy::seat("college");
    let mut off = super::legacy::seat("college");
    off.ground.off = true;
    assert!(fp(&on) == fp(&off), "two seats from one seed start the same");
    // Through the spring evaluation's first Thursdays.
    let start = on.today;
    let end = if start < Date::ymd(start.parts().0, 5, 20) { Date::ymd(start.parts().0, 5, 20) } else { start.add(90) };
    println!("from {} to {}", date_text(start), date_text(end));
    // The tiny world's board is empty, so both worlds get the same history
    // and the same looks by hand: a pipeline school, and a coach at a kid's
    // practice every Thursday through the real hook.
    let prog = on.seat.and_then(|s| s.program).unwrap();
    // The seat world has no high schoolers: six college players go back to
    // high school in both worlds alike.
    let year = on.today.parts().0;
    let picks: Vec<usize> = (0..on.people.len()).filter(|&i| on.people[i].college != Some(prog)).take(6).collect();
    let kids: Vec<u32> = picks.iter().map(|&i| on.people[i].player.id).collect();
    for w in [&mut on, &mut off] {
        for (k, &i) in picks.iter().enumerate() {
            let q = &mut w.people[i];
            q.stage = crate::world::Stage::HighSchool;
            q.college = None;
            q.class_of = year + 1;
            q.hs = k % 3;
        }
    }
    assert!(!kids.is_empty());
    let coach = on.programs[prog].position_coaches.iter().flatten().copied().next().unwrap_or(0);
    for w in [&mut on, &mut off] {
        let h = w.people[crate::world::scouting::place(w, kids[0]).unwrap()].hs;
        w.programs[prog].hs_pipeline.insert(h, (0.9, 2024));
    }
    while on.today < end {
        if on.today.weekday() == crate::calendar::Weekday::Thu {
            for w in [&mut on, &mut off] {
                let d = w.today;
                for &id in &kids {
                    crate::world::scouting::dept::add(
                        w,
                        id,
                        crate::world::scouting::readers::COACH + coach as u32,
                        crate::world::scouting::Kind::Practice,
                        d,
                    );
                }
            }
        }
        on.advance_day();
        off.advance_day();
    }
    // Everything but your own network plays the same; in your network only
    // the people on your ground differ, since their ties read your
    // standing with them (lane G7, `ground::stores`). Your AD's goals and
    // your meetings are your seat's own: the campaign sets his goals in
    // his talk (lane G6).
    let strip = |mut v: Vec<serde_json::Value>| {
        let f = v[3].as_object_mut().unwrap();
        f.remove("network");
        f.remove("goals");
        // Your seat's own scenes (lane G5): Ground's are yours alone, so
        // their ids, the scenes, the meeting log and which of a line's
        // versions you have heard are compared below without them.
        for k in ["scenes", "next_scene", "log", "heard", "shown", "said_on"] {
            f.remove(k);
        }
        // A ruling that waits names its scene, whose number moves with
        // Ground's own scenes.
        for c in f["cases"].as_array_mut().unwrap() {
            c.as_object_mut().unwrap().remove("scene");
        }
        v
    };
    assert!(off.folk.scenes.iter().all(|s| s.kind != crate::world::folk::scene::Kind::Ground));
    let moved = differ(&strip(fp(&on)).into(), &strip(fp(&off)).into(), String::new());
    assert!(moved.is_none(), "the world moved with the ground: {}", moved.unwrap());
    let (a, b) = (&on.folk.network.contacts, &off.folk.network.contacts);
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(b) {
        assert_eq!((x.coach, x.other, &x.how), (y.coach, y.other, &y.how));
        if crate::world::ground::stores::ground_who(&on, x).is_none() {
            assert_eq!(serde_json::to_value(x).unwrap(), serde_json::to_value(y).unwrap(), "{}", x.how);
        }
    }
    // Your seat's own file is its own (lane G4): its board reads your
    // ground, a Trusted coach's word on a kid is a look and his tape comes
    // before you ask, so who was seen when can differ; the world can't.
    let count = |w: &World| w.scouting.dept.looks.values().map(Vec::len).sum::<usize>();
    println!("your file: {} looks with the ground, {} without", count(&on), count(&off));
    let kinds: Vec<String> = on.scouting.dept.looks.values().flatten().map(|l| format!("{:?}", l.kind)).collect();
    println!("looks: {} {:?}", kinds.len(), kinds.iter().take(20).collect::<Vec<_>>());
    assert!(off.ground.memories.is_empty());
    assert!(!on.ground.memories.is_empty(), "the seat's ground was read");
    println!(
        "ground after {}: {} memories, {} bytes",
        date_text(on.today),
        on.ground.memories.len(),
        rmp_serde::to_vec_named(&on.ground).unwrap().len()
    );
}

/// Speed lane SP4b: the talent each school controls, read from the kept
/// rows, is bit for bit what a walk of every person gives, every day of a
/// year that moves high schoolers between schools, rates classes, signs
/// them, reclassifies some and cleans up the list.
#[test]
fn the_kept_talent_rows_match_a_walk_of_everyone() {
    const STAR: [f32; 6] = [0.2, 0.3, 1.0, 3.0, 8.0, 20.0];
    fn walk(w: &World) -> Vec<u32> {
        let mut t = vec![1.0f32; w.high_schools.len()];
        let first = w.year - 3;
        for q in &w.people {
            if q.class_of >= first && q.class_of <= w.year && q.hs < t.len() {
                t[q.hs] += STAR[(q.stars as usize).min(5)];
            }
        }
        for a in w.alumni.iter().rev().take_while(|a| a.class_of >= first - 4) {
            if a.class_of >= first && a.class_of <= w.year && a.high_school < t.len() {
                t[a.high_school] += STAR[(a.stars as usize).min(5)];
            }
        }
        t.iter().map(|x| x.same_bits()).collect()
    }
    let bits = |w: &World| standing::talents(w).iter().map(|x| x.same_bits()).collect::<Vec<u32>>();
    let (mut w, _, _, _) = world();
    // The year's games on the stand-in: no game writes a school or a star.
    w.options.engine_from = Some(2100);
    let end = w.today.add(380);
    let mut days = 0;
    while w.today < end {
        assert_eq!(bits(&w), walk(&w), "{}", date_text(w.today));
        assert!(talent_rows_hold(&w), "a kept talent row is stale on {}", date_text(w.today));
        w.advance_day();
        days += 1;
    }
    assert!(days > 360);
}

/// Every kept talent row is the man's own, in the people list's order.
fn talent_rows_hold(w: &World) -> bool {
    w.kept_talents(|rows| {
        rows.len() == w.people.len()
            && rows.iter().zip(&w.people).all(|(r, p)| *r == crate::world::kept::TalentRow::of(p))
    })
}

/// Speed lane SP4b: the writers of a high schooler's school or stars keep
/// his talent row with him. The tiny world's year above moves nobody
/// already on the list, so each writer is called here on its own.
#[test]
fn every_writer_of_a_school_or_stars_keeps_the_talent_rows() {
    let (mut w, _, _, _) = world();
    for age in [14, 15, 16, 17] {
        w.add_class_aged(age);
    }
    assert!(talent_rows_hold(&w), "the rows read everyone once");
    let stars = |w: &World| w.people.iter().map(|p| p.stars).collect::<Vec<u8>>();
    let hs = |w: &World| w.people.iter().map(|p| p.hs).collect::<Vec<usize>>();
    // An underclass rated (the services' stars and the kicking camps).
    let class =
        w.people.iter().filter(|p| p.stage == crate::world::Stage::HighSchool).map(|p| p.class_of).max().unwrap();
    let (before, d) = (stars(&w), w.today);
    crate::world::recruiting::rate_underclass(&mut w, class, d, [1.0; 4]);
    assert_ne!(stars(&w), before, "the class was rated");
    assert!(talent_rows_hold(&w), "rated");
    // The boarding academies take their freshmen.
    let before = hs(&w);
    crate::world::recruiting::boarding_freshmen(&mut w);
    println!("boarders: {}", hs(&w).iter().zip(&before).filter(|(a, b)| a != b).count());
    assert!(talent_rows_hold(&w), "boarded");
    // The summer's transfers and reclassifying.
    crate::world::recruiting::high_school_transfers(&mut w);
    assert!(talent_rows_hold(&w), "transferred");
}
