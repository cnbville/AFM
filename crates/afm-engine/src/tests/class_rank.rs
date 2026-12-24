//! One class rank everywhere (final college pass, piece 9): your class read
//! 96th in the country and first in the SEC on the same day. The score paid
//! 70 points for every body, and each page had a copy of its own that
//! counted its own men: the board lost the ones on campus in January, the
//! boss's goal kept them.

use crate::world::class_rank::{self, score};
use crate::world::data::Division;
use crate::world::folk::boss;
use crate::world::scouting::services::star_rating;
use crate::world::{Stage, World, recruiting};

fn stars(n: usize, s: u8) -> Vec<f64> {
    vec![star_rating(s); n]
}

#[test]
fn good_recruits_beat_many() {
    let four = score(stars(10, 4));
    assert!(four > 2.0 * score(stars(20, 2)), "ten four-stars over twenty two-stars");
    assert!(four > score(stars(25, 3)), "and over twenty-five three-stars");
    // An unrated man adds nothing a page shows, and a worse one never
    // takes from the class.
    let five = [stars(3, 5), stars(12, 3)].concat();
    let more = [five.clone(), stars(20, 0)].concat();
    assert!((score(more.clone()) - score(five.clone())).abs() < 0.01 && score(more) > score(five));
    // Classes of unrated men stand by size.
    assert!(score(stars(30, 0)) > score(stars(12, 0)));
    // A top class on the services' own points: Texas's 25 men of 2025 (five
    // five-stars, thirteen four-stars, seven three-stars), about 330.
    let top = score([stars(5, 5), stars(13, 4), stars(7, 3)].concat());
    assert!((290.0..350.0).contains(&top), "{top}");
}

/// A world with one class to sign and three FBS schools of one conference.
fn world() -> (World, i32, [usize; 3], Vec<usize>) {
    let mut w = crate::tests::legacy::seat("scholarship");
    let class = recruiting::next_class(&w);
    // The tiny world has no boys of its own.
    w.add_class_aged(17);
    for p in w.people.iter_mut().filter(|p| p.stage == Stage::HighSchool) {
        p.class_of = class;
    }
    let me = crate::world::front_office::program(&w).expect("a college seat");
    let conf = w.programs[me].conference.clone();
    let mut near = (0..w.programs.len()).filter(|&j| {
        j != me
            && w.programs[j].conference == conf
            && w.programs[j].division == Division::FBS
            && w.programs[j].plays(w.year)
    });
    let at = [me, near.next().unwrap(), near.next().unwrap()];
    // Nobody of the class is anyone's yet.
    for p in w.people.iter_mut().filter(|p| p.class_of == class) {
        p.cal.signed = None;
        p.cal.commit = None;
        p.stars = 0;
    }
    let kids: Vec<usize> = (0..w.people.len())
        .filter(|&i| {
            let p = &w.people[i];
            p.class_of == class && p.stage == Stage::HighSchool && !p.player.position.is_specialist()
        })
        .collect();
    assert!(kids.len() >= 40, "{} boys in the class", kids.len());
    (w, class, at, kids)
}

#[test]
fn every_page_reads_the_same_rank_after_the_january_men_enroll() {
    let (mut w, class, [me, big, small], kids) = world();
    let day = w.today;
    // Yours: three five-stars and three four-stars. The big class: twenty
    // two-stars. The small one: two four-stars, and walk-ons who count for
    // nothing.
    let mut give = |k: std::ops::Range<usize>, j: usize, s: u8, walk_on: bool| {
        for &i in &kids[k] {
            w.people[i].stars = s;
            w.people[i].cal.commit = Some((j, day, walk_on));
        }
    };
    give(0..3, me, 5, false);
    give(3..6, me, 4, false);
    give(6..26, big, 2, false);
    give(26..28, small, 4, false);
    give(28..36, small, 3, true);
    let read = |w: &World| {
        let s = class_rank::scores(w, class);
        [me, big, small].map(|j| class_rank::place(w, &s, j).conf_rank)
    };
    assert_eq!(read(&w), [Some(1), Some(2), Some(3)]);
    let mine = |w: &World| class_rank::place(w, &class_rank::scores(w, class), me);
    let before = mine(&w);
    assert_eq!(before.rank, Some(1), "the best class in the country too");
    // The five-stars sign and enroll in January.
    for &i in &kids[0..3] {
        let p = &mut w.people[i];
        p.cal.commit = None;
        p.stage = Stage::College;
        p.college = Some(me);
        p.path = vec![me];
    }
    assert_eq!(mine(&w), before, "on campus is still in the class");
    // Signing day keeps the same order, and the boss reads it.
    recruiting::class_rankings_news(&mut w, class, "National signing day");
    assert_eq!(boss::class_rank(&w, me, class), before.conf_rank);
    let kept = class_rank::kept(&w, class);
    assert_eq!(class_rank::place(&w, &kept, me), before);
    assert_eq!(kept, class_rank::scores(&w, class));
}

#[test]
fn an_old_file_works_its_classes_out_again() {
    let (mut w, class, [me, big, _], kids) = world();
    let day = w.today;
    for (k, &i) in kids[..14].iter().enumerate() {
        let (j, s) = if k < 4 { (me, 4) } else { (big, 2) };
        w.people[i].stars = s;
        w.people[i].cal.commit = Some((j, day, false));
    }
    // The old scale had the bodies ahead; an old class of a small college
    // whose men are gone has nothing to be read from.
    w.programs[me].class_scores = vec![(class, 360.0)];
    w.programs[big].class_scores = vec![(class - 9, 700.0), (class, 740.0)];
    w.class_rank_rev = 0;
    class_rank::after_load(&mut w);
    assert_eq!(w.programs[big].class_scores.len(), 1);
    assert_eq!(boss::class_rank(&w, me, class), Some(1));
    // Once only.
    let read = w.programs[me].class_scores.clone();
    w.people[kids[0]].stars = 5;
    class_rank::after_load(&mut w);
    assert_eq!(w.programs[me].class_scores, read);
}

#[test]
fn his_classes_are_read_against_the_ones_before_him() {
    let (mut w, _, [me, ..], _) = world();
    let p = &mut w.programs[me];
    p.class_scores = vec![(2030, 200.0), (2031, 200.0), (2032, 200.0), (2033, 225.0)];
    assert_eq!(class_rank::swing(p, 2032, 2033), Some(0.5), "an eighth better is half a swing");
    p.class_scores.push((2034, 400.0));
    assert_eq!(class_rank::swing(p, 2032, 2034), Some(1.0));
    assert_eq!(class_rank::swing(p, 2034, 2034), None, "no class of his own yet");
    // One rated signee at a small college is not a full swing.
    p.class_scores = vec![(2032, 0.002), (2033, 4.0)];
    assert!(class_rank::swing(p, 2032, 2033).unwrap() < 1.0);
}
