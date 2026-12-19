//! The first Ground visit in a summer career. The calendar grants access.
//! The acknowledgement only controls whether to play the introduction.
use std::collections::BTreeMap;

use afm_engine::calendar::{Date, iso, short_text};
use afm_engine::world::folk::facts::state_name;
use afm_engine::world::ground::{self, Holder, Who, areas, people};
use afm_engine::world::{World, geo};
use serde_json::{Value, json};

use crate::views::{TeamRef, team_colors};
use crate::{Game, Reply};

pub fn phase(w: &World) -> Option<&'static str> {
    let opens = ground::first_winter(w)?;
    if w.today < opens {
        Some("locked")
    } else if !w.career.as_ref()?.ground_revealed {
        Some("reveal")
    } else {
        None
    }
}

pub fn guard(w: &World, cmd: &str) -> Result<(), String> {
    // Staff retention still needs a decision in December. Ground zero
    // (gz_*), the recruiting board and player visits are separate lanes.
    if cmd.starts_with("ground_")
        && !matches!(
            cmd,
            "ground_winter" | "ground_carousel" | "ground_counter" | "ground_let_go" | "ground_waver_call"
        )
        && ground::staff_only(w, w.today)
    {
        return Err("Your coordinator has the Ground until 16 January.".into());
    }
    Ok(())
}

pub fn call(game: &mut Game, cmd: &str, _: &Value) -> Option<Reply> {
    Some(match cmd {
        "ground_winter" => game.w().and_then(report),
        "ground_revealed" => game.wm().and_then(|w| {
            let opens = ground::first_winter(w).ok_or("No summer opening for this seat.")?;
            if w.today < opens {
                return Err("Ground opens 16 January.".into());
            }
            w.career.as_mut().unwrap().ground_revealed = true;
            Ok(Value::Null)
        }),
        _ => return None,
    })
}

fn report(w: &World) -> Reply {
    let Some(state) = phase(w) else { return Ok(Value::Null) };
    let prog = ground::campaign::seat(w).ok_or("No college head coach.")?;
    let program = &w.programs[prog];
    let start = w.career.as_ref().unwrap().started;
    let opens = ground::first_winter(w).unwrap();
    // Program memories avoid double-counting the staff member's own
    // copy of a contact. Seeded relationships alone aren't staff work.
    let mut by_area = BTreeMap::<u16, Vec<(Date, usize, Who)>>::new();
    for m in &w.ground.memories {
        if m.holder != Holder::Program(prog as u32) || !matches!(m.who, Who::Coach(_)) {
            continue;
        }
        let Some(&day) = m.recent.iter().rev().find(|&&d| d >= start && d <= w.today && d < opens) else { continue };
        let Some(h) = people::school(w, m.who) else { continue };
        let Some(school) = w.high_schools.get(h) else { continue };
        by_area.entry(school.ground_area).or_default().push((day, h, m.who));
    }
    let people_count: usize = by_area.values().map(Vec::len).sum();
    let mut states = Vec::new();
    for (st, &(code, ..)) in geo::STATE_CENTERS.iter().enumerate() {
        let home = st == program.state;
        let ids = areas::in_state(st);
        if !home && !ids.iter().any(|id| by_area.contains_key(id)) {
            continue;
        }
        let rows: Vec<_> = ids
            .iter()
            .map(|&id| {
                let area = areas::area(id);
                let mut contacts = Vec::new();
                if let Some(list) = by_area.get_mut(&id) {
                    list.sort();
                    for &(day, h, who) in list.iter() {
                        let hs = &w.high_schools[h];
                        let note = w
                            .ground
                            .week
                            .log
                            .iter()
                            .rev()
                            .find(|x| x.date == day && x.who == Some(who) && x.school == Some(h as u32))
                            .map(|x| x.text.as_str());
                        contacts.push(json!({
                            "day":day.0, "date":short_text(day), "name":people::name(w, who),
                            "school": w.school_name(h), "town": hs.town, "note":note,
                            "place":areas::school_place(w, h)
                        }));
                    }
                }
                json!({"code":areas::code(id), "name":area.name, "nickname":area.nickname,
                    "schools":area.schools, "label":area.label, "contacts":contacts})
            })
            .collect();
        states.push(json!({"code":code,"name":state_name(code),"home":home,"areas":rows}));
    }
    Ok(json!({
        "phase":state, "opens":iso(opens), "since":short_text(start),
        "team":w.program_name(prog), "color":team_colors(w, TeamRef::College(prog))[0],
        "city":program.city, "campus":geo::campus(program.state, &program.city),
        "people":people_count, "worked":by_area.len(), "states":states
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use afm_engine::world::WorldOptions;
    use afm_engine::world::coach::Role;
    use afm_engine::world::data::Division;
    use afm_engine::world::ground::standing::{Contact, contact};
    use afm_engine::world::seat::{Job, Start, You};

    fn you() -> You {
        let teaching = vec![12.0; afm_engine::world::coach::GROUP_COUNT];
        serde_json::from_value(json!({
            "name": "Test Coach", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 60.0,
            "teaching": teaching, "scheme": 12.0, "game_management": 12.0,
            "motivation": 12.0, "discipline": 12.0, "recruiting": 12.0, "network": 12.0, "relationships": 12.0,
            "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 },
            "yours": { "play_calling": 12.0, "adaptation": 12.0, "evaluation": 12.0, "negotiating": 12.0 }
        }))
        .unwrap()
    }

    fn career(day: Date, assistant: bool) -> (Game, usize) {
        let home = std::env::temp_dir().join(format!("afm-winter-{}-{}-{assistant}", std::process::id(), day.0));
        let mut game = Game::new(home);
        let mut w =
            World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: day.year(), ..Default::default() });
        let p = w.programs.iter().position(|p| p.division == Division::FBS).unwrap();
        w.today = day;
        let job = Job::College(p);
        let start = if assistant { Start::Assistant(job, Role::OffensiveCoordinator) } else { Start::Head(job) };
        w.start_career_as(&you(), start, 7);
        game.world = Some(w);
        (game, p)
    }

    #[test]
    fn first_winter_uses_the_career_clock_and_survives_reload() {
        let (mut game, p) = career(Date::ymd(2037, 7, 15), false);
        let empty = json!({});
        let report = game.call("ground_winter", &empty).unwrap();
        assert_eq!(report["phase"], "locked");
        assert_eq!(report["opens"], "2038-01-16");
        assert_eq!(report["people"], 0);
        assert_eq!(report["states"][0]["home"], true);
        assert!(game.call("ground_map", &empty).is_err());
        let w = game.wm().unwrap();
        use ground::week::{SlotKind, plan};
        plan::ensure_now(w, p);
        assert!(w.ground.week.slots.iter().any(|s| s.kind == SlotKind::Meeting && !s.yours));
        assert!(
            w.ground.week.slots.iter().all(|s| !s.yours || matches!(s.kind, SlotKind::Donor | SlotKind::DonorRoom))
        );
        let who = (0..w.high_schools.len()).find_map(|h| people::head_coach_of(w, h)).unwrap();
        let day = Date::ymd(2037, 10, 8);
        contact(w, p, None, who, Contact::Visit, 1., day);
        contact(w, p, None, who, Contact::Call, 1., day.add(8));
        w.today = Date::ymd(2038, 1, 15);
        assert!(guard(w, "ground_week").is_err());
        assert!(guard(w, "ground_counter").is_ok());
        assert!(guard(w, "gz_status").is_ok());
        let report = game.call("ground_winter", &empty).unwrap();
        assert_eq!(report["people"], 1);
        assert_eq!(report["worked"], 1);
        assert!(game.call("ground_revealed", &empty).is_err());
        let w = game.wm().unwrap();
        w.today = w.today.add(1);
        assert_eq!(phase(w), Some("reveal"));
        assert!(guard(w, "ground_map").is_ok());
        assert!(game.call("ground_map", &empty).is_ok());
        let w = game.wm().unwrap();
        // A later first visit still gets the opening.
        w.today = w.today.add(3);
        assert_eq!(phase(w), Some("reveal"));
        game.call("ground_revealed", &empty).unwrap();
        let path = std::env::temp_dir().join(format!("afm-winter-{}.afm", std::process::id()));
        crate::files::write_world(game.w().unwrap(), &path).unwrap();
        let mut restored = crate::files::read_world(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        assert_eq!(phase(&restored), None);
        plan::ensure_now(&mut restored, p);
        assert!(restored.ground.week.slots.iter().any(|s| s.kind == SlotKind::Meeting && s.yours));
        restored.today = Date::ymd(2038, 7, 15);
        assert_eq!(phase(&restored), None);
        assert!(!ground::staff_only(&restored, restored.today));
    }

    #[test]
    fn leaves_january_starts_and_assistants_alone() {
        for (day, assistant) in [(Date::ymd(2037, 1, 1), false), (Date::ymd(2037, 7, 15), true)] {
            let (g, _) = career(day, assistant);
            let w = g.w().unwrap();
            assert_eq!(phase(w), None);
            assert!(guard(w, "ground_map").is_ok());
        }
    }
}
