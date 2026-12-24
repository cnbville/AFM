//! The paid lines read once while the world stands still (speed lane SP5,
//! `recruiting::PaidScope`): over a played winter, spring and summer every
//! kept read of a school's July paid line, every kept bid and every kept
//! room at a recruit's spot (`spot_room::men_in`), equals the
//! same read worked out fresh, bit for bit. Builds a small world, so the
//! quick check skips it (full tests run it).

use crate::calendar::{Date, date_text};
use crate::world::data::Division;
use crate::world::seat::{Job, Start, You};
use crate::world::{World, WorldOptions};
use std::sync::atomic::Ordering;

fn you() -> You {
    let teaching = vec![12.0; crate::world::coach::GROUP_COUNT];
    serde_json::from_value(serde_json::json!({
        "name": "Test Coach", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 60.0,
        "teaching": teaching, "scheme": 12.0, "game_management": 12.0,
        "motivation": 12.0, "discipline": 12.0, "recruiting": 12.0, "network": 12.0, "relationships": 12.0,
        "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 },
        "yours": { "play_calling": 12.0, "adaptation": 12.0, "evaluation": 12.0, "negotiating": 12.0 }
    }))
    .unwrap()
}

#[test]
fn kept_paid_lines_equal_fresh_reads_over_a_played_spring_and_summer() {
    let mut w = World::new(WorldOptions {
        seed: 78,
        scale: 0.004,
        history_years: 1,
        engine_from: Some(2100),
        stop_jan1: true,
        ..Default::default()
    });
    let p = w.programs.iter().position(|p| p.division == Division::FBS).unwrap();
    w.start_career_as(&you(), Start::Head(Job::College(p)), 5);
    w.paid_memo.check = true;

    // A scope joins the one open and the last to close drops the reads.
    {
        let a = crate::world::recruiting::PaidScope::open(&w);
        let b = crate::world::recruiting::PaidScope::open(&w);
        assert!(a.same(&b));
    }
    assert!(!w.paid_memo.is_open());

    let until = Date::ymd(w.today.year(), 7, 20);
    for _ in 0..400 {
        if w.today >= until {
            break;
        }
        let before = w.now();
        w.holiday_to(until);
        if w.now() == before {
            w.advance_day();
        }
        assert!(!w.paid_memo.is_open(), "a read left open on {}", date_text(w.today));
    }
    assert!(w.today >= until, "the clock never reached {}", date_text(until));
    let lines = w.paid_memo.checked[0].load(Ordering::Relaxed);
    let bids = w.paid_memo.checked[1].load(Ordering::Relaxed);
    let rooms = w.paid_memo.checked[2].load(Ordering::Relaxed);
    // The paid lines, the bids and the rooms were kept and checked many
    // times.
    assert!(lines > 1000 && bids > 1000 && rooms > 1000, "lines {lines}, bids {bids}, rooms {rooms}");
}
