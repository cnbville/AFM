//! What a talk is worth (delegation step 2, `world/folk/talk_worth.rs`,
//! `docs/reference/how-it-works/people.md`, "What a talk is worth"), on a
//! built world:
//!
//! `talk_check <world file> [program ...]`
//!
//! 1. The staffs: every FBS man's position coach by Relationships, how close
//!    the two are, and what the coach's talk is worth beside yours.
//! 2. The size of an ordinary talk: sit-downs with a head coach of ordinary
//!    Relationships on each named program's roster, the best move his staff
//!    reads each time, no promises. `talk_worth::TALK_TRUST` and
//!    `TALK_MOOD` are this.
//! 3. Who still leaves: every man of theirs who asks to see you before the
//!    portal, the share who would go with no talk, with his coach sent as
//!    the old fixed cost had it and as his talk is worth now, and with your
//!    own talk as an ordinary one and as rare as it is. A man's bar is drawn
//!    evenly under his lean, so the share who still go is his lean after
//!    over his lean before. Then the same hand-off over every FBS man with a
//!    lean.

use afm_engine::debug::{self, StayLean};
use afm_engine::same::Same;
use afm_engine::world::data::Division;
use afm_engine::world::folk::scene::{self, PickKind, Scene};
use afm_engine::world::folk::talk_worth as tw;
use afm_engine::world::folk::talks::{self, Subject};
use afm_engine::world::seat::{Job, You};
use afm_engine::world::ten::archetype;
use afm_engine::world::{Stage, World};
use std::path::Path;

fn you() -> You {
    serde_json::from_value(serde_json::json!({
        "name": "Test Coach", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 9.0,
        "ability": archetype::plain_start(), "contacts": 10.0, "path": {}, "pace": "full",
        "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 },
    }))
    .expect("you")
}

fn mean(v: &[f64]) -> f64 {
    v.iter().sum::<f64>() / v.len().max(1) as f64
}

/// The value a share `q` of the men are under.
fn at(v: &mut [f64], q: f64) -> f64 {
    v.sort_by(|a, b| a.same_cmp(b));
    v.get(((v.len() as f64 - 1.0) * q).max(0.0) as usize).copied().unwrap_or(0.0)
}

fn fbs(w: &World) -> Vec<usize> {
    (0..w.people.len())
        .filter(|&i| {
            let p = &w.people[i];
            p.stage == Stage::College && p.college.is_some_and(|c| w.programs[c].division == Division::FBS)
        })
        .collect()
}

fn staffs(w: &World) {
    let men = fbs(w);
    let rows: Vec<debug::TalkShare> = men.iter().map(|&i| debug::talk_share(w, i)).collect();
    let (mut rel, mut close, mut share) = (Vec::new(), Vec::new(), Vec::new());
    for r in rows.iter().filter(|r| r.coach.is_some()) {
        rel.push(r.relationships);
        close.push(r.close as f64);
        share.push(r.share as f64);
    }
    println!("FBS: {} men, {} with a coach over their room", men.len(), rel.len());
    println!("{:<34} {:>7} {:>7} {:>7} {:>7} {:>7}", "", "10%", "25%", "middle", "75%", "90%");
    for (name, v) in [
        ("his coach's Relationships", &mut rel),
        ("how close they are", &mut close),
        ("his talk beside yours", &mut share),
    ] {
        let q = [0.1, 0.25, 0.5, 0.75, 0.9].map(|q| at(v, q));
        println!("{name:<34} {:>7.2} {:>7.2} {:>7.2} {:>7.2} {:>7.2}", q[0], q[1], q[2], q[3], q[4]);
    }
    println!(
        "looked after: {:.0}% of the men; a talk that hurts: {:.1}%",
        100.0 * rows.iter().filter(|r| r.looked_after).count() as f64 / rows.len().max(1) as f64,
        100.0 * rows.iter().filter(|r| r.share < 0.0).count() as f64 / rows.len().max(1) as f64
    );
}

/// Plays a talk to its end on the move his staff reads best each time, with
/// no promise; what it moved his trust and mood.
fn play(w: &mut World, sid: u32) -> [f32; 2] {
    let _ = scene::open(w, sid);
    for _ in 0..12 {
        let Some(s) = w.folk.scenes.iter().find(|s| s.id == sid).cloned() else { break };
        if s.done {
            return [s.f[0], s.f[1]];
        }
        let code = best(w, &s).unwrap_or(900);
        if scene::answer(w, sid, code).is_err() {
            let _ = scene::answer(w, sid, 900);
        }
    }
    w.folk.scenes.iter().find(|s| s.id == sid).map_or([0.0; 2], |s| [s.f[0], s.f[1]])
}

fn best(w: &World, s: &Scene) -> Option<u32> {
    let mut v: Vec<(f32, u32)> = s
        .picks
        .iter()
        .filter(|p| p.code != 900 && p.kind == PickKind::Plain && !p.mv.to_lowercase().contains("promise"))
        .filter_map(|p| Some((debug::talk_move(w, s, p.code)?, p.code)))
        .collect();
    v.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
    v.first().filter(|x| x.0 > 0.0).map(|x| x.1)
}

/// What the fixed hand-off did before step 2: 0.004 of mood a point of
/// Relationships over 9 and half of it of trust, then the coach's ask: the
/// lean by 2% a point over 8 (0.85 to 1.05) and 0.01 of trust, 0.002 a point.
fn old_hand(rel: f64) -> (f32, f32, f64) {
    let d = 0.004 * (rel - 9.0);
    ((d * 0.5 + 0.01 + 0.002 * (rel - 9.0)) as f32, d as f32, (1.0 - 0.02 * (rel - 8.0)).clamp(0.85, 1.05))
}

/// The sizes of `LEAN_ASK` tried beside the built one.
const ASKS: [f64; 6] = [tw::LEAN_ASK, 0.12, 0.18, 0.24, 0.30, 0.36];

fn new_hand(share: f32, ask: f64) -> (f32, f32, f64) {
    ((share * tw::TALK_TRUST).min(0.0), share * tw::TALK_MOOD, 1.0 - ask * share as f64)
}

#[derive(Default)]
struct Leavers {
    start: Vec<f64>,
    old: Vec<f64>,
    new: [Vec<f64>; 6],
    plain: Vec<f64>,
    rare: Vec<f64>,
}

fn program(w: &mut World, j: usize, size: &mut [Vec<f64>; 2], out: &mut Leavers) {
    w.start_career(&you(), Job::College(j), 7);
    println!("{}:", w.program_name(j));
    // An ordinary sit-down, on every fourth man.
    let men: Vec<usize> = w.programs[j].roster.iter().copied().step_by(4).collect();
    let keep = w.folk.clone();
    for &i in &men {
        let him = w.people[i].clone();
        debug::talk_ordinary(w, i);
        let subject = if him.mood < -0.1 { Subject::Life } else { Subject::Role };
        if let Ok(sid) = talks::start_talk(w, him.player.id, subject) {
            let f = play(w, sid);
            size[0].push(f[0] as f64);
            size[1].push(f[1] as f64);
        }
        w.people[i] = him;
        w.folk = keep.clone();
    }
    // The portal's asks, as its window opens.
    for _ in 0..4 {
        let next = w.today.add(1);
        w.jump_to(next);
        if !debug::portal_asks(w).is_empty() {
            break;
        }
    }
    let stay = StayLean::new(w);
    let asks = debug::portal_asks(w);
    println!("  {} men ask to see you before the portal", asks.len());
    let keep = w.folk.clone();
    for (i, _, sid) in asks {
        let before = stay.lean(w, i, 0.0, 0.0);
        if before <= 0.0 {
            continue;
        }
        let gone = |l: f64| (l / before).min(1.0);
        let r = debug::talk_share(w, i);
        let (t, m, k) = old_hand(r.relationships);
        out.start.push(1.0);
        out.old.push(gone(stay.lean(w, i, t, m) * k));
        for (v, ask) in out.new.iter_mut().zip(ASKS) {
            let (t, m, k) = new_hand(r.share, ask);
            v.push(gone(stay.lean(w, i, t, m) * k));
        }
        let Some(sid) = sid else { continue };
        for rare in [false, true] {
            let him = w.people[i].clone();
            if !rare {
                debug::talk_ordinary(w, i);
            }
            play(w, sid);
            let l = gone(stay.lean(w, i, 0.0, 0.0));
            if rare {
                out.rare.push(l)
            } else {
                out.plain.push(l)
            }
            w.people[i] = him;
            w.folk = keep.clone();
        }
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let t0 = std::time::Instant::now();
    let mut w = afm_engine::save::open_world(Path::new(&a[1])).expect("a world file");
    w.options.engine_from = Some(2100);
    debug::hs_stand_in(&mut w);
    println!("{} ({:.0} s to open)", afm_engine::calendar::date_text(w.today), t0.elapsed().as_secs_f64());
    staffs(&w);
    // Every FBS man with a lean, sent his position coach.
    let stay = StayLean::new(&w);
    let (mut base, mut old, mut new) = (0.0, 0.0, [0.0; 6]);
    for i in fbs(&w) {
        let before = stay.lean(&w, i, 0.0, 0.0);
        let r = debug::talk_share(&w, i);
        if before <= 0.0 || r.coach.is_none() {
            continue;
        }
        let (t, m, k) = old_hand(r.relationships);
        base += before;
        old += before.min(stay.lean(&w, i, t, m) * k);
        for (v, ask) in new.iter_mut().zip(ASKS) {
            let (t, m, k) = new_hand(r.share, ask);
            *v += before.min(stay.lean(&w, i, t, m) * k);
        }
    }
    for (words, t) in [("an ordinary talk's trust", tw::TALK_TRUST), ("a rare one's", tw::RARE * tw::TALK_TRUST)] {
        let left: f64 = fbs(&w).iter().map(|&i| stay.lean(&w, i, t, 0.0).min(stay.lean(&w, i, 0.0, 0.0))).sum();
        let all: f64 = fbs(&w).iter().map(|&i| stay.lean(&w, i, 0.0, 0.0)).sum();
        println!("every FBS man with {words} won in the fall: {:.1} of 100 who would go", 100.0 * left / all);
    }
    println!(
        "every FBS man with a lean, his coach sent: of 100 who would go, {:.1} did with the fixed hand-off",
        100.0 * old / base
    );
    for (v, ask) in new.iter().zip(ASKS) {
        println!("  {:.1} by what his talk is worth, an ask of {ask}", 100.0 * v / base);
    }
    let mut size = [Vec::new(), Vec::new()];
    let mut out = Leavers::default();
    for name in &a[2..] {
        match (0..w.programs.len()).find(|&j| w.program_name(j) == *name || w.programs[j].real_name == *name) {
            Some(j) => program(&mut w, j, &mut size, &mut out),
            None => println!("no program {name}"),
        }
    }
    let n = size[0].len();
    println!(
        "an ordinary talk ({n}): trust {:+.3}, mood {:+.3}; the middle one {:+.3} and {:+.3}",
        mean(&size[0]),
        mean(&size[1]),
        at(&mut size[0].clone(), 0.5),
        at(&mut size[1].clone(), 0.5)
    );
    println!("of 100 men who ask to see you ({}):", out.start.len());
    for (name, v) in [
        ("his coach sent, the fixed hand-off", &out.old),
        ("your own talk, as it weighed before", &out.plain),
        ("your own talk, by how rare it is", &out.rare),
    ] {
        println!("  {name:<38} {:>5.1} still go", 100.0 * mean(v));
    }
    for (v, ask) in out.new.iter().zip(ASKS) {
        println!("  his coach sent, what his talk is worth, an ask of {ask}: {:.1} still go", 100.0 * mean(v));
    }
    println!("{:.0} s", t0.elapsed().as_secs_f64());
}
