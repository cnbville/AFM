//! A booster's talk carries his hand (leverage lane LV7,
//! `docs/design/leverage.md`): a sit-down with your program's top booster
//! puts his leverage on the voice's card (what rides on it, his case with
//! you, how he carries himself) beside the college game's respect for you.

use afm_engine::world::folk::Team;
use afm_engine::world::folk::cast::{CastRef, Role};
use afm_engine::world::folk::persona::ear::Turn;
use afm_engine::world::folk::persona::{Them, office};
use serde_json::json;

use super::super::cards;
use super::tests::{game, ok, scene_of};

#[test]
fn a_booster_talks_from_his_hand() {
    let (mut g, _, _) = game("booster-hand", false);
    let him = {
        let w = g.world.as_ref().unwrap();
        office::cast_them(w, CastRef::new(Team::seat(w).unwrap(), Role::Booster, 0))
    };
    let Them::Cast(r, _) = him else { panic!("your top booster") };
    let id = ok(&mut g, "people_sitdown", json!({ "cast": r.token() }))["id"].as_u64().unwrap() as u32;
    let s = scene_of(&g, id);
    let w = g.world.as_ref().unwrap();
    let room = office::room(w, &s).unwrap();
    let parts = office::parts();
    let line = "Thanks for coming by. What's on your mind?";
    let (_, keys) = cards::ear(w, &s, &room, &parts, line);
    let vc = cards::voice(w, &s, &room, &parts, &Turn::default(), line, &keys);
    let hand = vc.leverage.join(" | ");
    assert!(hand.contains("What rides on this for you: your money"), "{hand}");
    assert!(hand.contains("Your case with him, as it stands: you gave "), "{hand}");
    assert!(hand.contains("never how to coach"), "{hand}");
    let text = vc.text();
    assert!(text.contains("Your leverage (true"), "{text}");
    assert!(
        text.contains("Respect: You respect him and his job the way people in the college game respect a head coach"),
        "{text}"
    );
}

/// A booster knows his own giving and the men his wants name (Cain
/// 2026-12-16: asked "What's his name" about "a coach I've followed for
/// years", the booster had none; asked what he gave this year, he "didn't
/// have the exact figure in front of him"). His man is a real coach with a
/// real tie to the program, one you could hire, and his card says so.
#[test]
fn a_booster_knows_his_giving_and_names_his_coach() {
    use afm_engine::world::coach::{Employer, Role as CRole};
    use afm_engine::world::folk::backers::{self, Tie};
    use afm_engine::world::folk::cast::{self, Want};
    let (mut g, _, _) = game("booster-names", false);
    let him = {
        let w = g.world.as_ref().unwrap();
        office::cast_them(w, CastRef::new(Team::seat(w).unwrap(), Role::Booster, 0))
    };
    let Them::Cast(r, _) = him else { panic!("your top booster") };
    let w = g.world.as_ref().unwrap();
    let team = Team::seat(w).unwrap();
    let mut c = cast::get(w, r);
    c.booster.as_mut().unwrap().wants = vec![Want::SayInHires];
    let (k, t) = backers::his_coach(w, &c).expect("a coach he has followed");
    let co = &w.coaches[k];
    assert!(!co.retired, "{}", co.name);
    assert!(co.job.is_none_or(|j| j.employer != team.employer()), "not on your staff already");
    assert!(
        co.job.is_none_or(|j| j.role != CRole::HeadCoach || matches!(j.employer, Employer::HighSchool(_))),
        "never another program's head coach"
    );
    match t {
        Tie::Coached(a, b) => assert!(
            co.history.iter().any(|s| s.employer == team.employer() && s.from == a && s.to == b),
            "he coached here"
        ),
        Tie::Played => {
            assert!(matches!(team, Team::College(p) if co.played.as_ref().is_some_and(|x| x.college == Some(p))))
        }
        Tie::State => assert_eq!(
            co.job.and_then(|j| match j.employer {
                Employer::HighSchool(h) => Some(w.high_schools[h].state),
                Employer::College(p) => Some(w.programs[p].state),
                _ => None,
            }),
            team.state(w)
        ),
    }
    let own = backers::his_own(w, &c).join("; ");
    assert!(own.contains(&co.name), "{own}");
    assert!(own.contains("you give the program about $"), "{own}");
    // His card carries his own facts as his background.
    let id = ok(&mut g, "people_sitdown", json!({ "cast": r.token() }))["id"].as_u64().unwrap() as u32;
    let s = scene_of(&g, id);
    let w = g.world.as_ref().unwrap();
    let room = office::room(w, &s).unwrap();
    let parts = office::parts();
    let line = "How much did you give this year?";
    let (_, keys) = cards::ear(w, &s, &room, &parts, line);
    let vc = cards::voice(w, &s, &room, &parts, &Turn::default(), line, &keys);
    let text = vc.text();
    assert!(text.contains("Background: you made your money in"), "{text}");
    assert!(text.contains("you give the program about $"), "{text}");
}
