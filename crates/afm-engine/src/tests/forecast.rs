//! The five-season forecast (Cain, 2026-12-13): copies of your men played
//! forward on the yearly growth step. Same answer on the same day, the
//! world untouched (its people, their dice and its day the same as a world
//! that never forecast), and every band in order.

use crate::attributes::Attr;
use crate::positions::Position;
use crate::same::Same;
use crate::world::World;
use crate::world::forecast::{self, Forecast, Input};

fn keys(pos: Position) -> Vec<Attr> {
    let mut k: Vec<(f64, Attr)> = Attr::ALL.iter().map(|&a| (crate::positions::weight(pos, a), a)).collect();
    k.sort_by(|a, b| b.0.same_cmp(&a.0));
    k.into_iter().take(4).map(|x| x.1).collect()
}

fn inputs(w: &World) -> Vec<Input> {
    forecast::inputs(w, &|_| Some((50.0, 62.0)), &keys)
}

/// Each person's ratings, ceilings and the next draws of his own dice.
fn print(w: &World) -> Vec<(u32, Vec<u64>, [u32; 3])> {
    w.people
        .iter()
        .map(|p| {
            let mut r = p.rng.clone();
            let bits = Attr::ALL
                .iter()
                .flat_map(|&a| [p.player.attributes.get(a).same_bits(), p.player.ceilings.get(a).same_bits()])
                .collect();
            (p.player.id, bits, [r.next_u32(), r.next_u32(), r.next_u32()])
        })
        .collect()
}

#[test]
fn the_forecast_is_the_same_each_time_and_leaves_the_world_alone() {
    let mut a = super::legacy::seat("nfl");
    let mut b = super::legacy::seat("nfl");
    let ins = inputs(&a);
    assert!(ins.len() >= 40, "{} of your men forecast", ins.len());
    let t = std::time::Instant::now();
    let one: Vec<Forecast> = ins.iter().map(forecast::run).collect();
    let took = t.elapsed().as_secs_f64();
    eprintln!(
        "forecast: {} men, {} copies, {} seasons in {:.2} s on one core ({:.1} ms a man)",
        ins.len(),
        forecast::COPIES,
        forecast::SEASONS,
        took,
        1000.0 * took / ins.len() as f64
    );
    let two: Vec<Forecast> = inputs(&a).iter().map(forecast::run).collect();
    assert_eq!(one, two, "the same day gives the same forecast");
    for f in &one {
        assert_eq!(f.seasons.len(), forecast::SEASONS);
        for s in &f.seasons {
            assert!(s.overall.low <= s.overall.mid && s.overall.mid <= s.overall.high, "{f:?}");
            assert_eq!(s.keys.len(), f.keys.len());
            let (bk, st) = (s.backup.unwrap(), s.starter.unwrap());
            assert!((0.0..=1.0).contains(&st) && st <= bk, "starter {st} over backup {bk}");
        }
    }
    // A world that forecast every day plays the same days as one that
    // never did.
    for _ in 0..3 {
        let _ = inputs(&a).iter().map(forecast::run).count();
        a.advance_day();
        b.advance_day();
    }
    assert_eq!(a.today, b.today);
    assert!(print(&a) == print(&b), "the forecast moved a person's ratings or dice");
}

#[test]
fn the_kept_context_drops_one_seasons_parts() {
    let mut c =
        crate::development::SeasonContext::new(crate::player::Level::NFL, 14.0, crate::player::PlayingTime::Starter);
    c.snaps = Some(0.8);
    c.payday = true;
    c.adjustment = 0.3;
    c.physical = 0.4;
    let k = forecast::keepable(c);
    assert_eq!((k.snaps, k.payday, k.adjustment), (None, false, 0.0));
    assert_eq!(k.physical, 0.4, "the staff around him stays");
}
