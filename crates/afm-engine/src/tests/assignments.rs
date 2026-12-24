//! Minor bug 265: the assignments your department screen offers do the
//! work. An NFL scout sent to a region calls on its schools and leaves
//! holes at home; one on cross-checks takes the top of your board; the
//! December fall keeps what your staff filed. A college coach sent to a
//! state, a position group or cross-checks spends his evaluation days
//! there, and a personnel staffer on a state studies its film instead of
//! his share of the board.

use std::collections::HashSet;

use crate::calendar::{Date, Period, Weekday};
use crate::world::data::Division;
use crate::world::pro::scouts::{self, LookKind, Role};
use crate::world::scouting::dept::{self, Assignment, Look, Target};
use crate::world::scouting::readers::{COACH, PERSONNEL};
use crate::world::scouting::{Kind, readers};
use crate::world::seat::{Job, You};
use crate::world::{DraftRead, Stage, World, WorldOptions};

pub(super) fn you() -> You {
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

pub(super) fn empty() -> World {
    World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() })
}

/// A world with no history has no college players: pros are made into
/// seniors at the FBS programs, a few at each, with a December read.
fn seniors(w: &mut World, n: usize) {
    let fbs: Vec<usize> = (0..w.programs.len()).filter(|&c| w.programs[c].division == Division::FBS).collect();
    let class_of = w.year + 1 - 4;
    for (k, p) in w.people.iter_mut().filter(|p| p.stage == Stage::Pro).take(n).enumerate() {
        p.stage = Stage::College;
        p.pro = None;
        p.class_of = class_of;
        p.college = Some(fbs[k % fbs.len()]);
        let o = p.player.overall();
        p.cal.draft_read = Some(DraftRead { grade: o, score: o, round: 3, ..Default::default() });
    }
}

fn wednesdays(w: &World) -> Vec<Date> {
    let start = Date::ymd(w.year, 9, 1);
    (0..89).map(|k| start.add(k)).filter(|d| d.weekday() == Weekday::Wed).collect()
}

#[test]
fn an_nfl_scout_sent_to_a_region_calls_on_its_schools_and_leaves_holes_at_home() {
    let mut w = empty();
    let t = (0..w.clubs.len())
        .filter(|&t| crate::world::franchise::active_in(&w, t, w.year))
        .max_by_key(|&t| w.clubs[t].roster.len())
        .unwrap();
    w.start_career(&you(), Job::Nfl(t), 7);
    // The departments are hired with the first fall's work.
    let draft_year = w.year + 1;
    scouts::staff(&mut w, false, draft_year);
    seniors(&mut w, 600);
    // The fall's list is 5 × the draft's picks at the world's scale: at
    // full scale every one of these seniors is on it.
    w.options.scale = 1.0;
    let areas = w.clubs[t].scouts.iter().filter(|s| s.role == Role::Area).count();
    let (k, home) = w.clubs[t]
        .scouts
        .iter()
        .enumerate()
        .find(|(_, s)| s.role == Role::Area)
        .map(|(k, s)| (k as u8, scouts::covers(s.region, areas)))
        .unwrap();
    // Texas, Louisiana and Arkansas, unless that's his own.
    let r = if home.contains(&5) { 2 } else { 5 };
    let region_of = |w: &World, i: usize| w.people[i].college.map(|c| scouts::region_of(w.programs[c].state));
    w.scouting.dept.assignments.push(Assignment {
        who: k as u32,
        target: Target::Region(r),
        since: Date::ymd(w.year, 9, 1),
        look: Look::Now,
    });
    for d in wednesdays(&w) {
        w.today = d;
        dept::day(&mut w, d);
    }
    let looks = |w: &World, kind: LookKind| -> Vec<(usize, Date)> {
        w.clubs[t]
            .files
            .iter()
            .flat_map(|(&id, v)| v.iter().filter(|l| l.who == k && l.kind == kind).map(move |l| (id, l.date)))
            .filter_map(|(id, d)| crate::world::scouting::place(w, id).map(|i| (i, d)))
            .collect()
    };
    let away = looks(&w, LookKind::School);
    assert!(away.len() >= 20, "a fall in the region files its seniors: {} looks", away.len());
    assert!(away.iter().all(|&(i, _)| region_of(&w, i) == Some(r)), "every call is in the region he was sent to");
    let away_days: HashSet<Date> = away.iter().map(|x| x.1).collect();
    assert!(away_days.len() >= 26, "two to four calls a week, a day each: {} days", away_days.len());
    let schools: HashSet<usize> = away.iter().filter_map(|&(i, _)| w.people[i].college).collect();
    let in_region: HashSet<usize> = w
        .people
        .iter()
        .filter(|p| p.stage == Stage::College)
        .filter_map(|p| p.college)
        .filter(|&c| scouts::region_of(w.programs[c].state) == r)
        .collect();
    let mut by_day: Vec<(Date, usize)> = away
        .iter()
        .filter_map(|&(i, d)| w.people[i].college.map(|c| (d, c)))
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    by_day.sort();
    assert!(
        in_region.len() >= 8 && schools.len() >= 8,
        "on from where he left off, not the same school each week: {} of {} ({by_day:?})",
        schools.len(),
        in_region.len()
    );

    // December: the fall keeps his work and makes his own calls on the
    // days he was home.
    w.today = Date::ymd(w.year, 12, 6);
    scouts::fall(&mut w);
    let after = looks(&w, LookKind::School);
    let kept = after.iter().filter(|&&(i, _)| region_of(&w, i) == Some(r)).count();
    assert!(kept >= away.len(), "the region's looks stay in the file: {kept} of {}", away.len());
    let at_home: Vec<Date> =
        after.iter().filter(|&&(i, _)| region_of(&w, i).is_some_and(|x| home.contains(&x))).map(|x| x.1).collect();
    assert!(!at_home.is_empty(), "he still calls on his own region");
    assert!(at_home.iter().all(|d| !away_days.contains(d)), "no call at home on a day he was away");

    // January: the region's prospects on film, five a week, on from where
    // he left off.
    let jan: Vec<Date> =
        (0..21).map(|k| Date::ymd(w.year + 1, 1, 5).add(k)).filter(|d| d.weekday() == Weekday::Wed).take(2).collect();
    let mut films: Vec<HashSet<usize>> = Vec::new();
    for &d in &jan {
        w.today = d;
        dept::day(&mut w, d);
        let f: HashSet<usize> = looks(&w, LookKind::Film).into_iter().filter(|x| x.1 == d).map(|x| x.0).collect();
        assert_eq!(f.len(), 5, "five tapes a week");
        assert!(f.iter().all(|&i| region_of(&w, i) == Some(r)), "the region's prospects");
        films.push(f);
    }
    assert!(films[0].is_disjoint(&films[1]), "a new five each week");
}

#[test]
fn an_nfl_scout_on_cross_checks_takes_the_top_of_your_board() {
    let mut w = empty();
    let t = (0..w.clubs.len())
        .filter(|&t| crate::world::franchise::active_in(&w, t, w.year))
        .max_by_key(|&t| w.clubs[t].roster.len())
        .unwrap();
    w.start_career(&you(), Job::Nfl(t), 7);
    // The departments are hired with the first fall's work.
    let draft_year = w.year + 1;
    scouts::staff(&mut w, false, draft_year);
    seniors(&mut w, 300);
    let k = w.clubs[t].scouts.iter().position(|s| s.role == Role::National).unwrap() as u8;
    w.scouting.dept.assignments.push(Assignment {
        who: k as u32,
        target: Target::CrossCheck,
        since: Date::ymd(w.year, 9, 1),
        look: Look::Now,
    });
    let days: Vec<Date> = wednesdays(&w).into_iter().take(2).collect();
    let mut seen: Vec<u32> = Vec::new();
    for d in days {
        w.today = d;
        let top: Vec<u32> = {
            let g = crate::world::scouting::board::seat_grades(&w);
            let mine: HashSet<u32> =
                w.clubs[t].files.iter().filter(|(_, v)| v.iter().any(|l| l.who == k)).map(|(&id, _)| id).collect();
            let mut v: Vec<(f64, u32)> =
                g.into_iter().filter(|(id, _)| !mine.contains(id)).map(|(id, g)| (g, id)).collect();
            v.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
            v.into_iter().take(3).map(|x| x.1).collect()
        };
        dept::day(&mut w, d);
        let today: Vec<u32> = w.clubs[t]
            .files
            .iter()
            .filter(|(_, v)| {
                v.iter().any(|l| l.who == k && l.kind == LookKind::CrossCheck && l.date >= d && l.date < d.add(3))
            })
            .map(|(&id, _)| id)
            .collect();
        assert_eq!(today.len(), 3, "three cross-checks a week");
        assert!(today.iter().all(|id| top.contains(id)), "the top of your board he hasn't seen");
        assert!(today.iter().all(|id| !seen.contains(id)), "not the same men twice");
        seen.extend(today);
    }
}

/// A college seat with recruits from one state: pros made into high
/// school juniors and seniors at home in `st`, at its schools (Ground's
/// road goes to schools, so a kid's school is in his home state).
pub(super) fn college_world() -> (World, usize, u8) {
    let mut w = empty();
    let prog = w.programs.iter().position(|p| p.division == Division::FBS).unwrap();
    w.start_career(&you(), Job::College(prog), 7);
    let st = w.programs[prog].state as u8;
    let season = w.dates.season;
    let schools_in = |w: &World, s: usize| -> Vec<usize> {
        (0..w.high_schools.len())
            .filter(|&h| w.high_schools[h].state == s && w.high_schools[h].coach.is_some())
            .collect()
    };
    let by_state: Vec<Vec<usize>> = (0..51).map(|s| schools_in(&w, s)).collect();
    let others: Vec<usize> = (0..51).filter(|&s| s != st as usize && !by_state[s].is_empty()).collect();
    for (k, p) in w.people.iter_mut().filter(|p| p.stage == Stage::Pro).take(240).enumerate() {
        p.stage = Stage::HighSchool;
        p.pro = None;
        p.class_of = season + 1 + (k % 2) as i32;
        p.player.age = 17;
        p.home_state = if k % 3 == 0 || others.is_empty() { st as usize } else { others[k % others.len()] };
        let list = &by_state[p.home_state];
        if !list.is_empty() {
            p.hs = list[k % list.len()];
        }
        p.stars = 3;
    }
    (w, prog, st)
}

/// The fall's first two weeks of evaluation days, every day of them (the
/// week is planned Monday, the road runs Thursday and Friday).
fn fall_weeks(w: &World) -> Vec<Date> {
    let s = w.dates.season;
    let first = (0..91)
        .map(|k| Date::ymd(s, 9, 1).add(k))
        .find(|&d| crate::calendar::recruiting_period(&w.dates, d) == Period::Evaluation && d.weekday() == Weekday::Mon)
        .unwrap();
    (0..14).map(|k| first.add(k)).collect()
}

fn play(w: &mut World, days: &[Date]) {
    for &d in days {
        w.today = d;
        crate::world::ground::week::day(w, d);
        dept::day(w, d);
    }
}

#[test]
fn a_college_coach_sent_to_a_state_or_a_group_spends_his_days_there() {
    // Ground lane G3: an assignment is the man's row in the week's plan.
    let (mut w, prog, st) = college_world();
    let days = fall_weeks(&w);
    let coaches: Vec<usize> = w.programs[prog].position_coaches.iter().flatten().copied().collect();
    let (a, b) = (coaches[0], coaches[1]);
    let g = 3u8;
    w.scouting.dept.assignments.push(Assignment {
        who: COACH + a as u32,
        target: Target::Region(st),
        since: days[0],
        look: Look::Now,
    });
    w.scouting.dept.assignments.push(Assignment {
        who: COACH + b as u32,
        target: Target::Group(g),
        since: days[0],
        look: Look::Now,
    });
    play(&mut w, &days);
    let in_person = |w: &World, who: u32| -> Vec<usize> {
        w.scouting
            .dept
            .looks
            .iter()
            .filter(|(_, v)| v.iter().any(|l| l.who == who && matches!(l.kind, Kind::Practice | Kind::Game)))
            .filter_map(|(&id, _)| crate::world::scouting::place(w, id))
            .collect()
    };
    let by_a = in_person(&w, COACH + a as u32);
    assert!(!by_a.is_empty(), "he spent days on the road");
    assert!(
        by_a.iter().all(|&i| w.high_schools[w.people[i].hs].state == st as usize),
        "all in the state he was sent to"
    );
    let by_b = in_person(&w, COACH + b as u32);
    assert!(
        by_b.iter().any(|&i| crate::world::coach::Group::of(w.people[i].player.position) as u8 == g),
        "the schools of his group's kids first"
    );
    let why = |w: &World, c: usize| w.ground.week.roads.iter().find(|r| r.man == c as u32).map(|r| r.why.clone());
    // The second week's plan still puts them first.
    assert!(why(&w, a).is_some_and(|x| x.starts_with("Your assignment")), "{:?}", why(&w, a));
    // A third coach on cross-checks: a recruit another coach saw.
    w.scouting.dept.assignments.clear();
    let c = coaches[2];
    let more: Vec<Date> = (14..21).map(|k| days[0].add(k)).collect();
    w.scouting.dept.assignments.push(Assignment {
        who: COACH + c as u32,
        target: Target::CrossCheck,
        since: more[0],
        look: Look::Now,
    });
    play(&mut w, &more);
    let by_c: Vec<usize> = w
        .scouting
        .dept
        .looks
        .iter()
        .filter(|(_, v)| {
            v.iter().any(|l| {
                l.who == COACH + c as u32 && matches!(l.kind, Kind::Practice | Kind::Game) && l.date >= more[0]
            })
        })
        .filter_map(|(&id, _)| crate::world::scouting::place(&w, id))
        .collect();
    assert!(!by_c.is_empty(), "his cross-checks");
    assert!(
        by_c.iter().any(|&i| {
            let id = w.people[i].player.id;
            w.scouting.dept.looks[&id]
                .iter()
                .any(|l| l.who != COACH + c as u32 && matches!(l.kind, Kind::Practice | Kind::Game))
        }),
        "a second look at a recruit another coach saw"
    );
}

#[test]
fn a_personnel_staffer_on_a_state_studies_its_film_instead_of_his_share() {
    let (mut w, prog, st) = college_world();
    let staff = readers::personnel(&w, prog).len();
    assert!(staff >= 2, "a personnel staff");
    let monday = (0..7).map(|k| Date::ymd(w.dates.season, 9, 7).add(k)).find(|d| d.weekday() == Weekday::Mon).unwrap();
    w.scouting.dept.assignments.push(Assignment {
        who: PERSONNEL,
        target: Target::Region(st),
        since: monday,
        look: Look::Now,
    });
    w.today = monday;
    dept::day(&mut w, monday);
    let film = |w: &World, who: u32| -> Vec<usize> {
        w.scouting
            .dept
            .looks
            .iter()
            .filter(|(_, v)| v.iter().any(|l| l.who == who && l.kind == Kind::HsFilm && l.date == monday))
            .filter_map(|(&id, _)| crate::world::scouting::place(w, id))
            .collect()
    };
    let his = film(&w, PERSONNEL);
    assert!(!his.is_empty(), "he studies the state's film");
    assert!(his.iter().all(|&i| w.people[i].home_state as u8 == st), "only the state's recruits");
    assert!(!film(&w, PERSONNEL + 1).is_empty(), "the rest of the staff keep their share of the board");
}

/// National recruiting NR14: the kids you send to film from Find recruits
/// are your personnel staff's first tapes on Monday, out of their share of
/// the board, so the board gets fewer that week.
#[test]
fn the_film_list_is_studied_first_on_mondays_out_of_the_boards_share() {
    let (mut w, prog, _) = college_world();
    let monday = (0..7).map(|k| Date::ymd(w.dates.season, 9, 7).add(k)).find(|d| d.weekday() == Weekday::Mon).unwrap();
    w.today = monday;
    // Six kids off the board: no stars, no offer, no lead.
    let sent: Vec<u32> = w
        .people
        .iter_mut()
        .filter(|p| p.stage == Stage::HighSchool)
        .take(6)
        .map(|p| {
            p.stars = 0;
            p.player.id
        })
        .collect();
    let board: HashSet<u32> = dept::watch(&w, prog).iter().map(|&i| w.people[i].player.id).collect();
    assert!(sent.iter().all(|id| !board.contains(id)), "off the board");
    let said = dept::send_to_film(&mut w, &sent).unwrap();
    assert!(said.starts_with("6 sent"), "{said}");
    assert!(dept::send_to_film(&mut w, &sent).is_err(), "already on the list");
    assert_eq!(w.scouting.dept.film_list.len(), 6);
    let staff = readers::personnel(&w, prog).len();
    let slice = (board.len() / 4).max(1);
    dept::day(&mut w, monday);
    let with: Vec<u32> = w
        .scouting
        .dept
        .looks
        .iter()
        .filter(|(_, v)| {
            v.iter().any(|l| {
                (PERSONNEL..PERSONNEL + staff as u32).contains(&l.who) && l.kind == Kind::HsFilm && l.date == monday
            })
        })
        .map(|(&id, _)| id)
        .collect();
    assert!(sent.iter().all(|id| with.contains(id)), "every tape sent was studied");
    assert!(w.scouting.dept.film_list.is_empty(), "the list is worked off");
    let board_with = with.iter().filter(|id| !sent.contains(id)).count();
    assert!(board_with + 6 <= slice + staff, "the board's share shrank: {board_with} of a slice of {slice}");
    assert!(board_with + 6 >= slice, "the staff's Monday is the same size: {board_with} + 6 against {slice}");
}

/// NR14: a projection assignment ranks the kids your staff reads past your
/// level's bar first, then the unread kids by their public signs of
/// growth; stars and footprint never move the order.
#[test]
fn a_projection_list_reads_the_staffs_ceiling_then_the_signs_never_stars() {
    let (mut w, prog, st) = college_world();
    let in_state = |q: &crate::world::Person| q.home_state as u8 == st;
    let unread = |w: &World, i: usize| w.scouting.dept.looks.get(&w.people[i].player.id).is_none_or(|v| v.is_empty());
    let list = dept::recruits_where(&w, prog, Look::Projection, in_state);
    assert!(list.len() >= 10, "the state's recruits");
    // Unread kids run by their signs, most first.
    let signs: Vec<f64> = list
        .iter()
        .filter(|&&i| unread(&w, i))
        .map(|&i| crate::world::scouting::signs::projection(&w, i).unwrap_or(0.0))
        .collect();
    assert!(signs.len() >= 10 && signs.windows(2).all(|x| x[0] >= x[1]), "by the signs: {signs:?}");
    // A kid your staff has read goes ahead of every unread kid if he reads
    // past your bar, else behind them all.
    let k = *list.iter().rev().find(|&&i| unread(&w, i)).unwrap();
    let id = w.people[k].player.id;
    let coach = w.programs[prog].position_coaches.iter().flatten().copied().next().unwrap();
    for n in 0..4 {
        let d = Date::ymd(w.dates.season, 9, 1).add(n * 7);
        dept::add(&mut w, id, COACH + coach as u32, Kind::Practice, d);
    }
    w.today = Date::ymd(w.dates.season, 10, 15);
    let read = readers::read(&w, readers::Staff::Program(prog), id).map(|x| x.2.ceiling.0).unwrap();
    let bar = crate::world::ground::campaign::goals::starter_bar(&w, prog);
    let again = dept::recruits_where(&w, prog, Look::Projection, in_state);
    let at = again.iter().position(|&i| i == k).unwrap();
    let first_unread = again.iter().position(|&i| unread(&w, i)).unwrap();
    let last_unread = again.iter().rposition(|&i| unread(&w, i)).unwrap();
    if read >= bar {
        assert!(at < first_unread, "a read past the bar leads: {read} against {bar}");
    } else {
        assert!(at > last_unread, "a read short of the bar follows the unread: {read} against {bar}");
    }
    // Stars don't move it.
    for (n, p) in w.people.iter_mut().filter(|p| p.stage == Stage::HighSchool).enumerate() {
        p.stars = (n % 6) as u8;
    }
    assert_eq!(dept::recruits_where(&w, prog, Look::Projection, in_state), again, "stars never count");
}

/// NR14: a coach on a state for projection goes to see the kids off the
/// board that his staff's list names, at their schools.
#[test]
fn a_coach_on_a_state_for_projection_sees_kids_off_the_board() {
    let (mut w, prog, st) = college_world();
    for p in w.people.iter_mut().filter(|p| p.stage == Stage::HighSchool && p.home_state as u8 == st) {
        p.stars = 0;
    }
    let days = fall_weeks(&w);
    let a = w.programs[prog].position_coaches.iter().flatten().copied().next().unwrap();
    w.scouting.dept.assignments.push(Assignment {
        who: COACH + a as u32,
        target: Target::Region(st),
        since: days[0],
        look: Look::Projection,
    });
    play(&mut w, &days[..7]);
    let road = w.ground.week.roads.iter().find(|r| r.man == a as u32).cloned();
    let road = road.expect("his week on the road");
    assert!(road.why.ends_with("projection"), "{}", road.why);
    assert!(!road.kids.is_empty(), "the list's kids at his schools");
    let board: HashSet<u32> = dept::watch(&w, prog).iter().map(|&i| w.people[i].player.id).collect();
    let seen: Vec<u32> = w
        .scouting
        .dept
        .looks
        .iter()
        .filter(|(_, v)| v.iter().any(|l| l.who == COACH + a as u32 && matches!(l.kind, Kind::Practice | Kind::Game)))
        .map(|(&id, _)| id)
        .collect();
    assert!(seen.iter().any(|id| !board.contains(id)), "a kid off the board seen in person: {} seen", seen.len());
}
