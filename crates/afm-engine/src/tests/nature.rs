//! Who he is in two lines (Cain's personality answers 3, 6 and 7, 26
//! December 2026; `scouting::nature`): film shows a man's effort and never
//! his work in the week, two men with one grade read differently once
//! somebody has been around them, the clubs weigh the same reads, and what
//! a big deal would do to a man has one read that nothing shows.

use super::legacy::seat;
use crate::attributes::Attr;
use crate::positions::Position;
use crate::same::Same;
use crate::training::deals;
use crate::world::norms;
use crate::world::pro::scouts;
use crate::world::scouting::file::{self, Evidence, FileRead, Link, Reader, TraitRead, WORK};
use crate::world::scouting::film::{session, words};
use crate::world::scouting::nature::{self, Nature};
use crate::world::scouting::usual::Yard;
use crate::world::scouting::{Kind, dept, readers, usual};
use crate::world::{Stage, World};

/// A club scout who reads a man as the usual one does.
fn scout(key: u64) -> Reader {
    Reader { key, link: Link::Scout(0), job: "Area scout".into(), name: "A scout".into(), ..Reader::event("") }
}

/// An NFL seat with a class of college men, and one of them at a position.
fn class(open: bool, pos: Position) -> (World, usize) {
    let mut w = seat("nfl");
    if open {
        w.start_open_development();
    }
    w.add_class_aged(21);
    let c = w.programs.iter().position(|p| p.division == crate::world::data::Division::FBS).unwrap();
    let year = w.year;
    let i = (0..w.people.len())
        .find(|&i| w.people[i].stage == Stage::HighSchool && w.people[i].player.position == pos)
        .expect("a man there");
    let q = &mut w.people[i];
    q.stage = Stage::College;
    q.college = Some(c);
    q.class_of = year - 4;
    q.college_seasons = 4;
    w.programs[c].roster.push(i);
    (w, i)
}

/// What a file of these looks says, all by one scout a week apart and
/// all written up.
fn filed(w: &World, i: usize, kinds: &[Kind]) -> (Vec<Reader>, Vec<Evidence>, FileRead) {
    let staff = readers::seat_staff(w).unwrap();
    let who = vec![scout(0x51)];
    let looks: Vec<Evidence> = kinds
        .iter()
        .enumerate()
        .map(|(k, &kind)| Evidence { reader: 0, kind, date: w.today.add(-21 - 7 * (kinds.len() - k) as i32) })
        .collect();
    let f = file::read(w, i, &who, &looks, &readers::norms(w, staff, i), 10.0, None);
    (who, looks, f)
}

fn lines(w: &World, i: usize, kinds: &[Kind]) -> Nature {
    let (who, looks, f) = filed(w, i, kinds);
    nature::read(w, &w.people[i], 0x77, &who, &looks, &f)
}

/// Every look that is film, a game or one day on a field.
fn no_week() -> Vec<Kind> {
    use Kind::*;
    vec![
        Film,
        HsFilm,
        CollegeFilm,
        PortalFilm,
        ProFilm,
        SideFilm,
        CrossCheck,
        Director,
        Gm,
        Coach,
        Numbers,
        Game,
        Camp,
        Workout,
        Tryout,
        Combine,
        ProDay,
        Showcase,
    ]
}

#[test]
fn film_never_tells_how_he_works_in_the_week() {
    let (mut w, i) = class(false, Position::WR);
    for kind in Kind::ALL.into_iter().filter(|k| k.tape() && *k != Kind::School) {
        assert!(file::week_sees(kind).is_none(), "{kind:?}");
    }
    // Everything film can be, twenty times over.
    let all: Vec<Kind> = no_week().into_iter().cycle().take(20 * no_week().len()).collect();
    w.people[i].player.personality.work_ethic = 19.0;
    let (who, looks, f) = filed(&w, i, &all);
    assert!(!f.traits[WORK].seen);
    let love = file::TRAIT_NAMES.iter().position(|n| n.eq_ignore_ascii_case("love of the game")).unwrap();
    assert!(!f.traits[love].seen, "nor what he loves");
    let n = nature::read(&w, &w.people[i], 0x77, &who, &looks, &f);
    assert!(n.week.said.is_none(), "{:?}", n.week);
    assert!(n.ball.said.is_some(), "his effort is on it");
    // The other man, who only works when he must: the same file to a word.
    let was = (format!("{f:?}"), file::hints(&w, i, &who, &looks));
    w.people[i].player.personality.work_ethic = 2.0;
    let (_, _, f) = filed(&w, i, &all);
    assert_eq!(was, (format!("{f:?}"), file::hints(&w, i, &who, &looks)));
}

#[test]
fn nothing_after_the_whistle_gives_his_week_away() {
    let (mut w, i) = class(false, Position::WR);
    let mut says = |work: f64| {
        w.people[i].player.personality.work_ethic = work;
        (0..100).map(|k| words::after(&w.people[i].player, k % 2 == 0, f64::from(k) / 100.0)).collect::<Vec<_>>()
    };
    assert_eq!(says(1.0), says(20.0));
}

#[test]
fn two_men_with_one_grade_part_once_somebody_has_been_around_them() {
    // Ross and Turner: one body, one set of ratings, one record. One works
    // when nobody asks, the other when he must.
    let (mut w, ross) = class(false, Position::WR);
    let film = [Kind::Film, Kind::CrossCheck, Kind::Film];
    w.people[ross].player.personality.work_ethic = 18.0;
    let (_, _, a) = filed(&w, ross, &film);
    let on_film = lines(&w, ross, &film);
    let met = lines(&w, ross, &[Kind::Film, Kind::School, Kind::Interview]);
    w.people[ross].player.personality.work_ethic = 3.0;
    let (_, _, b) = filed(&w, ross, &film);
    assert_eq!(a.now, b.now, "one grade");
    assert_eq!(on_film, lines(&w, ross, &film), "film can't tell them apart");
    let other = lines(&w, ross, &[Kind::Film, Kind::School, Kind::Interview]);
    assert_eq!(met.ball, other.ball);
    assert_eq!((met.week.tone, other.week.tone), (1, -1), "{met:?} {other:?}");
    assert_ne!(met.week.said, other.week.said);
}

#[test]
fn film_shows_effort_where_the_draft_goes_by_the_record_too() {
    let (mut w, i) = class(true, Position::WR);
    let film = [Kind::Film, Kind::Film, Kind::CrossCheck, Kind::Director];
    let mut at = |motor: f64| {
        w.people[i].player.attributes.set(Attr::Motor, motor);
        (filed(&w, i, &film).2.attrs[Attr::Motor.index()], lines(&w, i, &film).ball, filed(&w, i, &[Kind::Combine]).2)
    };
    let ((hard, runs, unseen), (lazy, jogs, same)) = (at(75.0), at(25.0));
    assert!(hard.seen && hard.centre - lazy.centre > 45.0, "{} against {}", hard.centre, lazy.centre);
    assert_eq!((runs.tone, jogs.tone), (1, -1), "{runs:?} {jogs:?}");
    // Nobody watched him: nothing of it in the file, his grade included.
    assert_eq!(format!("{unseen:?}"), format!("{same:?}"));
}

#[test]
fn a_staff_says_how_sure_it_is_and_is_right_about_it() {
    // A man seen by one scout, once and in ten weeks: his own eye stays his
    // own eye, so ten looks aren't ten men's.
    let (mut w, i) = class(false, Position::WR);
    w.people[i].player.personality.work_ethic = 10.0;
    for looks in [1usize, 10] {
        let mut sum = 0.0;
        let n = 400;
        for k in 0..n {
            w.people[i].player.id = 900_000 + k;
            // A kind that runs true, so only the misread is left.
            let (_, _, f) = filed(&w, i, &vec![Kind::School; looks]);
            let t = f.traits[WORK];
            sum += ((t.centre - 10.0) / t.sd).same_powi(2);
        }
        let ratio = (sum / f64::from(n)).sqrt();
        assert!((0.85..1.15).contains(&ratio), "{looks} looks: misses of {ratio:.2} times what it says");
    }
}

#[test]
fn both_lines_wait_for_somebody_to_look() {
    let (w, i) = class(false, Position::QB);
    let n = lines(&w, i, &[Kind::Combine]);
    assert!(n.ball.said.is_none() && n.week.said.is_none());
    // A kicker's film is his kicks.
    let (w, i) = class(false, Position::K);
    assert!(lines(&w, i, &[Kind::Film; 6]).ball.said.is_none());
}

#[test]
fn what_a_big_deal_would_do_has_one_read_and_nothing_shows_it() {
    let (w, i) = class(false, Position::WR);
    let mut p = w.people[i].player.personality;
    let mut say = |greed: u8, work: f64, pro: u8| {
        p.traits.greed = greed;
        p.traits.professionalism = pro;
        p.work_ethic = work;
        deals::would_do(&p)
    };
    let (worker, middling, money) = (say(4, 18.0, 17), say(12, 10.0, 10), say(19, 4.0, 5));
    assert!(worker != middling && middling != money && worker != money, "{worker} {middling} {money}");
    // Only Judging Character may tell it, and it isn't built.
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut open = vec![crates.to_path_buf()];
    let mut readers = Vec::new();
    while let Some(d) = open.pop() {
        for e in std::fs::read_dir(d).unwrap().flatten() {
            let path = e.path();
            if path.is_dir() {
                if e.file_name() != "target" {
                    open.push(path);
                }
            } else if path.extension().is_some_and(|x| x == "rs")
                && std::fs::read_to_string(&path).is_ok_and(|s| s.contains("would_do("))
            {
                readers.push(e.file_name().into_string().unwrap());
            }
        }
    }
    readers.sort();
    assert_eq!(readers, ["deals.rs", "nature.rs"], "the read itself and this test");
}

#[test]
fn clubs_weigh_his_week_once_told_and_bad_teams_need_it_most() {
    let read = |centre: f64, sd: f64, seen: bool| TraitRead { centre, sd, seen, main: 0 };
    assert_eq!(scouts::week_board(read(18.0, 9.0, false), 1.0), 0.0, "nobody knows");
    let (sure, unsure) =
        (scouts::week_board(read(17.0, 1.5, true), 1.0), scouts::week_board(read(17.0, 5.0, true), 1.0));
    assert!(sure > unsure && unsure > 0.0);
    assert!(scouts::week_board(read(4.0, 1.5, true), 1.0) < 0.0);
    let mut w = seat("nfl");
    let clubs = crate::world::franchise::active_teams_in(&w, w.year);
    let mut by: Vec<(f64, f64)> = clubs.iter().map(|&t| (w.nfl[t].strength(), scouts::needs_workers(&w, t))).collect();
    by.sort_by(|a, b| a.0.same_cmp(&b.0));
    assert!(by.windows(2).all(|p| p[0].1 >= p[1].1), "the better the team, the less it needs them");
    assert!(by.iter().all(|x| (0.3..1.7).contains(&x.1)));
    w.today = w.today.add(1);
}

#[test]
fn a_call_to_the_coaches_he_had_tells_his_week_at_a_club() {
    let mut w = seat("nfl");
    w.today = crate::calendar::Date::ymd(w.year, 6, 9);
    let mine = w.seat.unwrap().nfl_team;
    let i = (0..w.people.len())
        .find(|&i| {
            let p = &w.people[i];
            p.stage == Stage::Pro && p.pro.as_ref().is_some_and(|c| c.team.is_some() && c.team != mine)
        })
        .expect("another club's man");
    let id = w.people[i].player.id;
    w.scouting.dept.asks.push((id, Kind::OldStaff, w.today));
    let staff = readers::seat_staff(&w).unwrap();
    // The call within the week, and up to three more for the report.
    for _ in 0..30 {
        w.today = w.today.add(1);
        let d = w.today;
        dept::day(&mut w, d);
    }
    assert!(w.scouting.dept.asks.is_empty(), "the call was made");
    let (rds, looks, f) = readers::read(&w, staff, id).expect("a file");
    let n = nature::read(&w, &w.people[i], 0x77, &rds, &looks, &f);
    assert!(n.week.said.is_some(), "{n:?}");
    assert_eq!(n.week.source, "From the staff he left");
    // A look whose report isn't written yet says nothing, and never moves
    // what the file says it heard from whom.
    let mut late = looks.clone();
    late.insert(0, file::Evidence { date: w.today.add(40), ..looks[f.traits[file::WORK].main] });
    let g = file::read(&w, i, &rds, &late, &readers::norms(&w, staff, i), 10.0, Some(w.today));
    assert_eq!(late[g.traits[file::WORK].main].kind, Kind::OldStaff);
    assert_eq!(nature::read(&w, &w.people[i], 0x77, &rds, &late, &g), n);
}

/// What a man is like is read beside the men as good as he is: better players
/// play harder, calmer and cleaner, and a tackle's nerve isn't a
/// quarterback's. At every level the seven ratings' lines spread over all
/// five, and stars and reserves read alike. One mark a level told eight in
/// ten or more they were the worst there is.
#[test]
fn what_he_is_like_reads_beside_men_as_good_as_he_is() {
    let mut w = seat("nfl");
    // High school classes and FBS men beside its pros.
    let fbs = w.programs.iter().position(|p| p.division == crate::world::data::Division::FBS).unwrap();
    let from = w.people.len();
    (0..8).for_each(|_| w.add_class_aged(21));
    for p in &mut w.people[from..] {
        p.stage = Stage::College;
        p.college = Some(fbs);
    }
    (0..8).for_each(|_| w.add_class_aged(17));
    let like = [
        Attr::Motor,
        Attr::Discipline,
        Attr::Toughness,
        Attr::Composure,
        Attr::Concentration,
        Attr::Competitiveness,
        Attr::Physicality,
    ];
    let at = |stage: Stage| {
        w.people.iter().filter(move |p| match stage {
            Stage::Pro => p.stage == Stage::Pro && p.pro.as_ref().is_some_and(|c| c.team.is_some()),
            _ => p.stage == stage && (stage != Stage::College || p.college.is_some()),
        })
    };
    let mean = |v: &[(f64, f64)]| v.iter().map(|x| x.1).sum::<f64>() / v.len() as f64;
    for stage in [Stage::HighSchool, Stage::College, Stage::Pro] {
        for a in like {
            let mut men: Vec<(f64, f64)> =
                at(stage).map(|p| (p.player.overall(), usual::stands(&w, p, a, p.player.attributes.get(a)))).collect();
            assert!(men.len() > 300, "{stage:?} {}", men.len());
            let mut bands = [0usize; 5];
            men.iter().for_each(|x| bands[words::band_at(x.1)] += 1);
            let share = bands.map(|n| n as f64 / men.len() as f64);
            println!("{stage:?} {a:?} {share:.2?}");
            assert!(share.iter().all(|s| (0.04..0.5).contains(s)), "{stage:?} {a:?} {share:?}");
            men.sort_by(|a, b| b.0.same_cmp(&a.0));
            let third = men.len() / 3;
            let (best, rest) = (mean(&men[..third]), mean(&men[2 * third..]));
            assert!(mean(&men).abs() < 0.1 && (best - rest).abs() < 0.3, "{stage:?} {a:?} {best:.2} {rest:.2}");
        }
    }
    // One grade, two men: the one with more of it reads higher, in the file
    // and on the tape.
    let p = w.people.iter().find(|p| p.stage == Stage::Pro && p.player.position == Position::WR).unwrap();
    for a in like {
        let has = p.player.attributes.get(a);
        let up = |by: f64| usual::stands(&w, p, a, has + by);
        assert!(up(-15.0) < up(0.0) - 0.8 && up(0.0) < up(15.0) - 0.8, "{a:?}");
        // His own rating is less of a surprise in a better man.
        assert!(usual::beside(&w, p, 80.0, a, has) < usual::beside(&w, p, 50.0, a, has), "{a:?}");
    }
}

/// Each position has its own yardstick: the starters at every position spread
/// over the tape's five lines in every rating that matters there, a tackle's
/// feet beside tackles' and a receiver's beside receivers'. One mark a level
/// told every tackle his feet were the worst there are. What a report calls a
/// man's best and worst says something about him, not where he lines up.
#[test]
fn a_skill_reads_beside_the_starters_at_his_position() {
    let w = seat("college");
    for (name, pool) in [("NFL", norms::Pool::Nfl), ("FBS", norms::Pool::College(0))] {
        for pos in Position::ALL.into_iter().filter(|p| !p.is_specialist()) {
            let men = norms::starters_in(&w, pool, pos);
            assert!(men.len() >= 12, "{name} {pos} {}", men.len());
            let n = men.len() as f64;
            let matter: Vec<Attr> = Attr::ALL.into_iter().filter(|&a| file::matters_here(pos, a)).collect();
            for &a in &matter {
                let mut share = [0.0; 5];
                for &i in &men {
                    let p = &w.people[i];
                    share[words::band_at(usual::stands(&w, p, a, p.player.attributes.get(a)))] += 1.0 / n;
                }
                let (low, high) = (share[0] + share[1], share[3] + share[4]);
                assert!(
                    share[0] < 0.4 && share[4] < 0.4 && low < 0.75 && high < 0.75,
                    "{name} {pos} {a:?} {share:.2?}"
                );
            }
            // The worst of him, as a report picks it.
            let mut worst = [0usize; crate::attributes::ATTRIBUTE_COUNT];
            for &i in &men {
                let p = &w.people[i];
                let over = |a: Attr| {
                    let r = p.player.attributes.get(a);
                    crate::positions::weight(pos, a) * usual::beside(&w, p, p.player.overall(), a, r)
                };
                let low = matter.iter().copied().min_by(|&a, &b| over(a).same_cmp(&over(b))).unwrap();
                worst[low.index()] += 1;
            }
            let most = *worst.iter().max().unwrap() as f64 / n;
            assert!(most < 0.7, "{name} {pos} {most:.2}");
        }
    }
}

/// A staff reads a boy it could sign beside the class its level signs, not
/// beside the usual boy who plays: the best of a class spread over the
/// tape's lines at a college, and at a high school they are standouts.
#[test]
fn a_recruit_reads_beside_the_class_a_level_signs() {
    let mut w = seat("college");
    // Six FBS schools sign a handful at each spot out of a class.
    let year = w.year;
    let own = w.seat.unwrap().program;
    let fbs = (0..w.programs.len()).filter(|&k| w.programs[k].division == crate::world::data::Division::FBS);
    let stay: Vec<usize> = fbs.filter(|&k| Some(k) != own).take(5).chain(own).collect();
    for (k, p) in w.programs.iter_mut().enumerate() {
        if !stay.contains(&k) {
            p.dark.push((year, year));
        }
    }
    let from = w.people.len();
    (0..80).for_each(|_| w.add_class_aged(17));
    for i in from..w.people.len() {
        let h = w.people[i].hs;
        w.high_schools[h].roster.push(i);
    }
    // The yardsticks are read each week.
    w.today = w.today.add(7);
    let pos = Position::WR;
    let mut men: Vec<usize> = (from..w.people.len()).filter(|&i| w.people[i].player.position == pos).collect();
    men.sort_by(|&a, &b| w.people[b].player.overall().same_cmp(&w.people[a].player.overall()));
    let mean = |w: &World| {
        let z = |&i: &usize| {
            let p = &w.people[i];
            usual::stands(w, p, Attr::RouteRunning, p.player.attributes.get(Attr::RouteRunning))
        };
        men[..12].iter().map(z).sum::<f64>() / 12.0
    };
    let college = mean(&w);
    w.seat = seat("hs").seat;
    let school = mean(&w);
    println!("{} WR: {college:.2} from a college, {school:.2} from a high school", men.len());
    assert!(college.abs() < 0.7 && school > college + 0.5);
}

/// A film question reads his skills over the usual starter at his position at
/// our level and what he is like over the usual man as good as he is, the
/// same on every road to an answer.
#[test]
fn a_question_asks_his_nerve_beside_men_as_good_as_he_is() {
    let w = seat("nfl");
    let i = (0..w.people.len())
        .find(|&i| w.people[i].stage == Stage::Pro && w.people[i].player.position == Position::QB)
        .unwrap();
    let p = &w.people[i];
    let qs = session::questions(&w, p.player.id);
    let pocket = qs.iter().find(|q| q.key == "qb_pocket").expect("the pocket question");
    assert_eq!(pocket.yard(), Yard::Nfl);
    let nerve = -usual::beside(&w, p, p.player.overall(), Attr::Composure, 0.0);
    // The usual NFL starting quarterback's feel for the pocket.
    let men = norms::starters_in(&w, norms::Pool::Nfl, Position::QB);
    let feels = men.iter().map(|&k| w.people[k].player.attributes.get(Attr::PocketPresence));
    let bar = feels.sum::<f64>() / men.len() as f64;
    // The usual nerve and a starter's feel for the pocket: right on the bar.
    let of =
        |feel: f64, calm: f64| session::over_bar(&w, i, pocket, |a| if a == Attr::Composure { calm } else { feel });
    assert!(of(bar, nerve).abs() < 1e-9);
    assert!((of(bar, nerve + 10.0) - 5.0).abs() < 1e-9 && (of(bar - 10.0, nerve) + 5.0).abs() < 1e-9);
}

/// A report saved before each position had its bar kept one number: it still
/// says which level asked, so the look-back three years on settles it on that
/// level's starters.
#[test]
fn an_old_question_keeps_its_level() {
    for (bar, yard) in [
        (70.0, Yard::Nfl),
        (62.0, Yard::Fbs),
        (60.0, Yard::League(crate::world::pro::other::CFL)),
        (57.0, Yard::Fcs),
        (52.0, Yard::Small),
        (46.0, Yard::School),
    ] {
        let old = serde_json::json!({ "key": "k", "text": "t", "why": "w", "attrs": [1], "bar": bar });
        let q: session::Question = serde_json::from_value(old).unwrap();
        assert_eq!(q.yard(), yard);
    }
}

/// A coach who likes him doesn't glow about skipped workouts.
#[test]
fn a_note_leads_with_what_it_goes_on_to_say() {
    use crate::world::scouting::file::Shade;
    use crate::world::scouting::lines::trait_note;
    let good = ["He'll tell", "Glowing", "Sold", "The family says", "Defended", "His mother"];
    for shade in [Shade::Warm, Shade::Defends] {
        for id in 0..60 {
            let says = |k: usize, centre: f64| trait_note(k, centre, shade, Stage::HighSchool, 0x51, id);
            let glows = |n: String| good.iter().any(|g| n.starts_with(g));
            assert!(glows(says(WORK, 17.0)) && !glows(says(WORK, 3.0)));
            // A short fuse (temper) reads bad high.
            assert!(!glows(says(7, 17.0)) && glows(says(7, 3.0)));
        }
    }
}

/// A grown pro's file says nothing that belongs to a boy (bug: a 31-year-old
/// free agent whose mother posts every offer).
#[test]
fn a_pros_file_says_nothing_of_a_boys() {
    use crate::world::background::{Decider, ParentStyle};
    use crate::world::scouting::file::Shade;
    use crate::world::scouting::lines::{family_notes, trait_note};
    let boys =
        ["school", "NIL", "campus", "every offer", "class", "junior", "seniors", "recruit", "at 16", "first year away"];
    let styles = [ParentStyle::CalmPrivate, ParentStyle::LoudAtGames, ParentStyle::SocialMedia, ParentStyle::Absent];
    let deciders = [Decider::Himself, Decider::Parent, Decider::Grandparent, Decider::Handler];
    let mut w = seat("nfl");
    w.add_class_aged(21);
    let i = w.people.len() - 1;
    for shade in [Shade::Warm, Shade::Defends, Shade::Cold, Shade::True] {
        for id in 0..60 {
            for k in 0..13 {
                for centre in [3.0, 17.0] {
                    let n = trait_note(k, centre, shade, Stage::Pro, 0x51, id);
                    assert!(boys.iter().all(|b| !n.contains(b)), "{n}");
                }
            }
        }
    }
    for style in styles {
        for decider in deciders {
            w.people[i].family.parent_style = style;
            w.people[i].family.decider = decider;
            w.people[i].stage = Stage::HighSchool;
            let boy = family_notes(&w, &w.people[i], 0x51);
            w.people[i].stage = Stage::Pro;
            let man = family_notes(&w, &w.people[i], 0x51);
            assert!(man.len() + 2 == boy.len(), "{man:?} {boy:?}");
            w.people[i].stage = Stage::College;
            let college = family_notes(&w, &w.people[i], 0x51);
            assert!(college.iter().all(|n| !n.contains("offer") && !n.contains("recruitment")), "{college:?}");
        }
    }
}
