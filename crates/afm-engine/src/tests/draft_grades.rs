//! Lane DL10: the desks grade every club's draft class the day after the
//! draft, grade it again three years on by what the men became, and the
//! services re-rank a recruiting class four years on.

use crate::world::data::Division;
use crate::world::scouting::{grades, public};
use crate::world::{DraftRead, World, WorldOptions};

fn world() -> World {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    public::staff_desks(&mut w);
    w
}

/// Every news line posted on a day.
fn news(w: &World, d: crate::calendar::Date) -> Vec<String> {
    w.calendar.on(d).iter().map(|e| e.text.clone()).collect()
}

/// 32 pros from four clubs' rosters drafted this year, picks dealt round
/// the four clubs in turn; the desks' read falls with the pick except the
/// man at pick 29, the best on every board.
fn draft(w: &mut World) -> Vec<(usize, u16, u16)> {
    let year = w.year;
    let clubs: Vec<usize> = (0..w.clubs.len()).filter(|&t| w.clubs[t].roster.len() >= 8).take(4).collect();
    assert_eq!(clubs.len(), 4);
    let mut men = Vec::new();
    for k in 0..32usize {
        let t = clubs[k % 4];
        let i = w.clubs[t].roster[k / 4];
        let pick = k as u32 + 1;
        let p = &mut w.people[i];
        p.pro.as_mut().unwrap().draft = Some((year, 1 + k as u32 / 8, pick, t));
        let score = if pick == 29 { 99.0 } else { 90.0 - k as f64 };
        p.cal.draft_read = Some(DraftRead { grade: score, score, round: 1, ..Default::default() });
        men.push((i, pick as u16, t as u16));
    }
    men
}

#[test]
fn the_desks_grade_every_class_and_look_again_three_years_on() {
    let mut w = world();
    let year = w.year;
    let men = draft(&mut w);
    grades::after_draft(&mut w);
    let g = w.scouting.grades.drafts.iter().find(|d| d.year == year).expect("graded").clone();
    assert_eq!(g.men.len(), 32);
    assert_eq!(g.clubs.len(), 4);
    // Every working analyst desk graded every class.
    let desks = w.scouting.desks.iter().filter(|d| d.kind == public::DeskKind::Analyst && d.active(year)).count();
    assert!(desks >= 2);
    for c in &g.clubs {
        assert_eq!(c.desks.len(), desks);
        assert!(c.weekend.is_some() && c.weekend_rank.is_some());
        assert!(c.desks.iter().all(|&(_, l)| l <= 10), "a weekend grade is no lower than a D");
    }
    // The club that took the board's best man at pick 29 grades best.
    let late = men.iter().find(|m| m.1 == 29).unwrap().2;
    let best = g.clubs.iter().find(|c| c.weekend_rank == Some(1)).unwrap();
    assert_eq!(best.club, late);
    let d = w.dates.draft[2].date.add(1).max(w.today);
    assert!(news(&w, d).iter().any(|t| t.contains("draft grades")));

    // Three years on: the man taken 30th started every game, made the Pro
    // Bowl and was a first-team All-Pro; nobody else played.
    let star = men.iter().find(|m| m.1 == 30).unwrap();
    for y in year..year + 3 {
        let c = w.people[star.0].pro.as_mut().unwrap();
        let s = c.season_mut(y);
        s.team = Some(star.2 as usize);
        s.games = 17;
        s.starts = 17;
        s.pro_bowl = true;
        s.all_pro = 1;
    }
    w.year = year + 3;
    grades::after_draft(&mut w);
    let g = w.scouting.grades.drafts.iter().find(|d| d.year == year).unwrap();
    assert!(g.regraded);
    let m = g.men.iter().find(|m| m.pick == 30).unwrap();
    assert_eq!(m.redraft, Some(1));
    assert!(m.worth > 100.0);
    let c = g.clubs.iter().find(|c| c.club == star.2).unwrap();
    assert_eq!(c.later_rank, Some(1));
    assert!(c.later.unwrap() <= 2, "the league's best class grades an A");
    // Every desk's weekend letters are checked against the verdict.
    let checked: u16 = w.scouting.desks.iter().map(|d| d.grade_record.0).sum();
    assert_eq!(checked as usize, 4 * desks);
    let lines = news(&w, d);
    assert!(lines.iter().any(|t| t.contains("Three years on") && t.contains("pick 30")), "{lines:?}");
    // Graded once.
    grades::after_draft(&mut w);
    let again: u16 = w.scouting.desks.iter().map(|d| d.grade_record.0).sum();
    assert_eq!(again, checked);
}

#[test]
fn the_services_rerank_a_class_four_years_on() {
    let mut w = world();
    let year = w.year;
    // Four programs' classes of three, ranked on signing day in order; the
    // fourth class's two-star becomes a two-time All-American.
    // Twelve men with nothing on their record yet: no college snaps, no
    // draft, no honors.
    let ids: Vec<u32> = w.people.iter().take(12).map(|p| p.player.id).collect();
    assert_eq!(ids.len(), 12);
    for p in w.people.iter_mut().take(12) {
        p.college_snaps = 0;
        if let Some(c) = p.pro.as_mut() {
            c.draft = None;
        }
    }
    for id in &ids {
        w.stats.honors.remove(id);
    }
    let classes: Vec<(usize, Vec<(u32, u8)>)> = (0..4)
        .map(|j| (j, ids[j * 3..j * 3 + 3].iter().map(|&id| (id, if j == 0 { 5 } else { 2 })).collect()))
        .collect();
    grades::signing(&mut w, year, &classes);
    let find = ids[10];
    let h = w.stats.honors.entry(find).or_default();
    h.all_america = vec![(year + 2, Division::FBS), (year + 3, Division::FBS)];
    h.all_conference = 3;
    w.year = year + 4;
    grades::after_draft(&mut w);
    let c = w.scouting.grades.classes.iter().find(|c| c.year == year).unwrap();
    assert!(c.reranked);
    let fourth = c.programs.iter().find(|p| p.program == 3).unwrap();
    assert_eq!(fourth.rank, 4);
    assert_eq!(fourth.later, Some(1));
    let d = w.dates.draft[2].date.add(1).max(w.today);
    let lines = news(&w, d);
    assert!(lines.iter().any(|t| t.contains("Four years on") && t.contains("find of the class")), "{lines:?}");
}
