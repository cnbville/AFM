//! Screen gap 10 (2026-12-23): in the NFL every free agent read "Not
//! seen" for good. Your club's pro department now walks in with its last
//! year of film, grades the street on Tuesdays and the coming free agents
//! in February, and its coaches keep their read of the men who left.

use crate::calendar::Weekday;
use crate::world::coach::{Employer, Role};
use crate::world::pro;
use crate::world::scouting::readers::{self, PERSONNEL, PRO_SCOUT, Staff};
use crate::world::scouting::{Kind, pro as pro_side};
use crate::world::seat::{Job, You};
use crate::world::{World, WorldOptions};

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

fn nfl_world() -> (World, usize) {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let mut teams: Vec<usize> =
        (0..w.clubs.len()).filter(|&t| crate::world::franchise::active_in(&w, t, w.year)).collect();
    teams.sort_by_key(|&t| std::cmp::Reverse(w.clubs[t].roster.len()));
    let t = teams[0];
    w.start_career(&you(), Job::Nfl(t), 7);
    (w, t)
}

fn pro_looks(w: &World, id: u32) -> usize {
    w.scouting
        .dept
        .looks
        .get(&id)
        .map_or(0, |v| v.iter().filter(|l| l.kind == Kind::ProFilm && (PRO_SCOUT..PERSONNEL).contains(&l.who)).count())
}

/// A man on another club, by place in the people list.
fn other_man(w: &World, t: usize) -> usize {
    let c = (0..w.clubs.len()).find(|&c| c != t && !w.clubs[c].roster.is_empty()).unwrap();
    w.clubs[c].roster[0]
}

#[test]
fn the_department_walks_in_with_a_year_of_film() {
    let (w, t) = nfl_world();
    assert_eq!(w.scouting.pro.club.map(|k| k.0), Some(t as u32));
    assert!(!w.scouting.pro.scouts.is_empty());
    // Every man on the other clubs has pro film from before your first
    // day, and a staff read on the first morning.
    let mut seen = 0;
    let mut men = 0;
    for c in (0..w.clubs.len()).filter(|&c| c != t) {
        for &i in &w.clubs[c].roster {
            men += 1;
            let id = w.people[i].player.id;
            if pro_looks(&w, id) > 0 && readers::read(&w, Staff::Club(t), id).is_some() {
                seen += 1;
            }
        }
    }
    assert!(men > 0);
    assert!(seen as f64 >= 0.95 * men as f64, "{seen} of {men} other clubs' men read on day one");
    // A read, never the truth: a range around a centre.
    let i = other_man(&w, t);
    let (_, _, f) = readers::read(&w, Staff::Club(t), w.people[i].player.id).unwrap();
    assert!(f.now.1 > 0.5, "a pro scout's read has a spread ({})", f.now.1);
}

#[test]
fn the_street_is_graded_on_tuesdays() {
    let (mut w, t) = nfl_world();
    let i = other_man(&w, t);
    let id = w.people[i].player.id;
    let d = w.today;
    pro::release_with(&mut w, i, d, "a test", false, false, pro::DeadWhy::Released);
    assert!(pro_side::on_street(&w.people[i]));
    // Forget what the department had on him: the street list finds him.
    w.scouting.dept.looks.remove(&id);
    let tue = w.today.add(1).on_or_after(Weekday::Tue);
    while w.today < tue {
        let day = w.today.add(1);
        w.today = day;
        pro_side::day(&mut w, day);
    }
    assert_eq!(w.today.weekday(), Weekday::Tue);
    assert!(pro_looks(&w, id) > 0, "a street free agent gets a pro scout's look on the Tuesday");
    // Graded again only after STREET_REGRADE days.
    let before = pro_looks(&w, id);
    let next = w.today.add(7);
    w.today = next;
    pro_side::day(&mut w, next);
    assert_eq!(pro_looks(&w, id), before);
    // The report is written within the read's lag.
    w.today = w.today.add(21);
    assert!(readers::read(&w, Staff::Club(t), id).is_some());
}

#[test]
fn your_coaches_keep_their_read_of_the_men_who_left() {
    let (mut w, t) = nfl_world();
    let i = w.clubs[t].roster[0];
    let id = w.people[i].player.id;
    let d = w.today;
    pro_side::day(&mut w, d);
    assert_eq!(w.scouting.pro.ours.get(&id).map(|o| o.left), Some(d));
    let d1 = d.add(1);
    w.today = d1;
    pro::release(&mut w, i, d1, "a test");
    w.scouting.dept.looks.remove(&id);
    let (_, looks, _) = readers::evidence(&w, Staff::Club(t), id);
    assert!(looks.iter().any(|l| l.kind == Kind::Practice), "the coaches' practice looks stay with him");
    assert!(readers::read(&w, Staff::Club(t), id).is_some(), "a former player is never Not seen");
    // Two years on, the club has let it go.
    let later = d1.add(pro_side::KEPT_DAYS + 7);
    w.today = later;
    pro_side::day(&mut w, later);
    assert!(!w.scouting.pro.ours.contains_key(&id));
}

#[test]
fn a_new_club_brings_its_own_department() {
    let (mut w, t) = nfl_world();
    let old: Vec<String> = w.scouting.pro.scouts.iter().map(|s| s.name.clone()).collect();
    let t2 = (0..w.clubs.len())
        .find(|&c| c != t && crate::world::franchise::active_in(&w, c, w.year) && !w.clubs[c].roster.is_empty())
        .unwrap();
    crate::world::front_office::market::hired(&mut w, Employer::Nfl(t2), Role::HeadCoach);
    assert_eq!(w.scouting.pro.club.map(|k| k.0), Some(t2 as u32));
    let new: Vec<String> = w.scouting.pro.scouts.iter().map(|s| s.name.clone()).collect();
    assert_ne!(old, new, "the old club's pro scouts stay there");
    assert!(w.scouting.pro.clubs.iter().all(|(_, v)| !v.contains(&t2)), "a pro scout covers the other clubs");
    // The old club's men are now another club's: graded from the new
    // department's film.
    let i = w.clubs[t].roster[0];
    assert!(pro_looks(&w, w.people[i].player.id) > 0);
}
