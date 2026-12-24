//! What a staff goes by when it changes the lineup during a game
//! (`game::pull`), and what a benching leaves behind (`folk::pulled`).

use crate::game::pull::{Look, Note, Span, Today, Why, foul, fumble, need, qb_need, qb_score, score};
use crate::player::Level;
use crate::positions::Position;
use crate::world::folk::pulled::sting;

fn look() -> Look {
    Look {
        level: Level::NFL,
        halftime: false,
        quarter: 3,
        margin: -7,
        hot_seat: false,
        gm: 10.0,
        strict: 10.0,
        seed: 7,
        changes: 0,
    }
}

#[test]
fn a_quarterback_goes_by_his_day_the_score_and_the_man_behind_him() {
    let bad = Today { dropbacks: 19, epa: -12.0, ..Today::default() };
    let l = look();
    let lean = |t: &Today, gap: f64, l: &Look| qb_score(t, gap, l);
    assert!(lean(&bad, 3.0, &l) > lean(&Today { epa: 0.0, ..bad }, 3.0, &l));
    assert!(lean(&bad, 3.0, &l) > lean(&bad, 9.0, &l), "a worse backup keeps him in");
    assert!(lean(&bad, 3.0, &l) > lean(&bad, 3.0, &Look { margin: 7, ..l }), "a lead keeps him in");
    assert!(lean(&bad, 3.0, &Look { halftime: true, ..l }) > lean(&bad, 3.0, &l));
    assert!(lean(&bad, 3.0, &l) > lean(&bad, 3.0, &Look { quarter: 1, ..l }));
    assert!(qb_need(&l, 0) > qb_need(&Look { level: Level::FBS, ..l }, 0));
    assert!(qb_need(&Look { changes: 1, ..l }, 0) > qb_need(&l, 0));
}

#[test]
fn a_lost_ball_sits_a_back_at_the_real_rate() {
    let n = 40_000;
    let count = |pos, strict: f64| {
        let (mut game, mut series) = (0, 0);
        for id in 0..n {
            match fumble(pos, 4.0, 1, &Look { strict, ..look() }, id) {
                Some(Span::Game) => game += 1,
                Some(Span::Series) => series += 1,
                None => {}
            }
        }
        (game as f64 / n as f64, series as f64 / n as f64)
    };
    let (game, series) = count(Position::RB, 10.0);
    assert!((game - 0.06).abs() < 0.006 && (series - 0.15).abs() < 0.01, "{game} {series}");
    assert!(count(Position::RB, 18.0).0 > game);
    assert!(count(Position::WR, 10.0).0 < game);
    let sat = |strict| (0..n).filter(|&id| foul(1, &Look { strict, ..look() }, id)).count();
    assert!(sat(18.0) > sat(10.0));
}

#[test]
fn anyone_else_sits_when_he_costs_enough() {
    let l = look();
    let burned = Today { targets: 6, burned: 14.0, busts: 2, ..Today::default() };
    let harm = burned.harm(Position::CB);
    let sits = |harm: f64, gap: f64| (0..1000).filter(|&i| score(harm, gap, &l, i) > need(Position::CB, &l, i)).count();
    assert!(sits(harm, 4.0) > 900);
    assert_eq!(sits(2.0, 4.0), 0);
    assert!(sits(12.0, 2.0) > sits(12.0, 12.0));
}

#[test]
fn a_benching_he_did_not_earn_stings_more() {
    let n = Note {
        team: 0,
        out: 1,
        inn: Some(2),
        why: Why::Struggling,
        span: Span::Game,
        play: 60,
        quarter: 3,
        yours: false,
        earned: 1.0,
        back: None,
    };
    let (mood, trust) = sting(&n, 10.0);
    assert!(mood < 0.0 && trust == 0.0);
    let (worse, lost) = sting(&Note { earned: 0.0, ..n }, 10.0);
    assert!(worse < mood && lost < 0.0);
    assert!(sting(&n, 18.0).0 < mood, "a big ego takes it harder");
    assert!(sting(&Note { back: Some(90), ..n }, 10.0).0 > mood);
    assert_eq!(sting(&Note { why: Why::Rest, ..n }, 18.0), (0.0, 0.0));
}
