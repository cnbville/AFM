//! Leverage in talks (lane LV1, `docs/design/leverage.md`), on Cain's
//! holdover talk (2026-12-09): a defensive coordinator two seasons in the
//! job, the team 9-16 in them, his defense giving up 38 a game over the
//! last 12, his deal ending after this season. He reads a weak hand: his
//! card says so and how a man with it carries himself, he asks for
//! nothing, he'd take less to stay, a fair challenge on his numbers hits
//! home and costs no trust, and he respects you as the head coach. A man
//! whose record is strong keeps his doubts as doubts.

use afm_engine::world::coach::Role;
use afm_engine::world::folk::persona::ear::{Hit, How, Item};
use afm_engine::world::folk::persona::makeup;
use afm_engine::world::folk::persona::office::{self, asks};
use afm_engine::world::folk::persona::talk::leverage::{self, Hand};
use afm_engine::world::folk::persona::talk::stakes::{self, Holdover};
use afm_engine::world::folk::persona::talk::trust_of;
use afm_engine::world::folk::persona::terms::{DealKind, Give, Offer, Weighed};
use afm_engine::world::folk::persona::wants::WantKind;
use afm_engine::world::folk::persona::{Them, wanting};
use afm_engine::world::folk::scene::{self, Kind, Scene};
use afm_engine::world::folk::staffing::Deal;
use afm_engine::world::folk::{Team, facts, takeover};
use afm_engine::world::program::ProgramSeason;
use afm_engine::world::tally::{self, squads};
use serde_json::json;

use super::super::{cards, ear::EAR, voice::VOICE};
use super::tests::{ear, game, ok, say, voice};
use crate::Game;

/// Cain's holdover meeting: your defensive coordinator for the last two
/// seasons, the team 5-8 in the first and `last` in the second, his defense
/// giving up `against` points over the last season's 12 games, his deal
/// ending after this season, and the meeting about his job open on your
/// desk. Returns him and the meeting.
pub(super) fn mcneil(g: &mut Game, last: (u32, u32), against: u32) -> Option<(usize, u32)> {
    let w = g.world.as_mut()?;
    let team = Team::seat(w)?;
    let Team::College(p) = team else { return None };
    let me = w.career.as_ref()?.coach;
    let staff: Vec<usize> = facts::assistants(w, team).into_iter().map(|x| x.0).filter(|&c| c != me).collect();
    let dc = staff
        .iter()
        .copied()
        .find(|&c| w.coaches[c].job.is_some_and(|j| j.role == Role::DefensiveCoordinator))
        .or_else(|| staff.first().copied())?;
    let open = w.tally_open_season();
    {
        let j = w.coaches[dc].job.as_mut()?;
        j.role = Role::DefensiveCoordinator;
        j.first = open - 1;
        j.since = open - 2;
    }
    // His two seasons.
    w.programs[p].seasons.retain(|s| s.year < open - 1);
    for (year, wins, losses) in [(open - 1, 5, 8), (open, last.0, last.1)] {
        w.programs[p].seasons.push(ProgramSeason {
            year,
            wins,
            losses,
            conference_title: false,
            national_title: false,
            coach: None,
            strength: 0.0,
            totals: Default::default(),
            conference_won: None,
            conference: None,
            division: None,
            points: [0, 0],
            share: None,
            vacated: 0,
            post: Default::default(),
            sides: None,
            rooms: None,
        });
    }
    // The last season's games in the world's tallies.
    w.tallies.squads.seasons.insert(
        squads::key(tally::Level::College, p as u32),
        squads::Season {
            level: 0,
            team: p as u32,
            games: last.0 + last.1,
            wins: last.0,
            losses: last.1,
            points_for: 22 * (last.0 + last.1),
            points_against: against,
            ..Default::default()
        },
    );
    // His deal ends after this season. Paid well over any coordinator's
    // market, so a cut is his to take.
    let year = w.year;
    w.folk.staff.deals.retain(|d| d.coach != dc);
    w.folk.staff.deals.push(Deal { coach: dc, salary: 6_000_000.0, through: year, buyout: 0.25 });
    // The takeover: the man you replaced is gone, and nobody's kept yet.
    let old = (0..w.coaches.len()).find(|&k| k != me && k != dc && w.coaches[k].job.is_none()).unwrap_or(0);
    let today = w.today;
    let t = w.folk.takeover.get_or_insert_with(takeover::Takeover::default);
    t.team = Some(team);
    t.started = Some(today);
    t.old_coach = Some(old);
    t.kept.clear();
    t.let_go.clear();
    w.folk.staff.interviewed.retain(|x| x.0 != dc);
    let mut s = Scene::new(Kind::Holdover, today, "Meeting the defensive coordinator");
    s.a = dc as u64;
    s.stops = false;
    s.place = "Your office".into();
    let sid = scene::add(w, s);
    Some((dc, sid))
}

fn scene_of(g: &Game, id: u32) -> Scene {
    g.world.as_ref().unwrap().folk.scenes.iter().find(|s| s.id == id).unwrap().clone()
}

#[test]
fn a_holdover_on_a_losing_record_reads_a_weak_hand() {
    let (mut g, _, _) = game("leverage-weak", false);
    let (dc, sid) = mcneil(&mut g, (4, 8), 456).expect("a defensive coordinator to meet");
    let w = g.world.as_ref().unwrap();
    let him = Them::Coach(dc);
    let s = scene_of(&g, sid);
    assert_eq!(stakes::holdover(w, dc), Some(Holdover::OnTheLine));
    let l = leverage::read(w, Some(&s), him).expect("a coach on your staff has a read");
    assert!(l.on_the_line);
    assert_eq!(l.case, Hand::Weak, "{:?}", l.factors);
    assert_eq!(l.hand, Hand::Weak, "{:?}", l.factors);
    let card = l.card(&makeup::makeup(w, him)).join(" | ");
    assert!(card.contains("What rides on this for you: your job, and he decides it"), "{card}");
    assert!(card.contains("you've been the defensive coordinator here 2 seasons"), "{card}");
    assert!(
        card.contains(
            "your defense gave up 38 a game over 12 games: far worse than a defense at this level usually does"
        ),
        "{card}"
    );
    assert!(card.contains("the team is 9-16 since you took the job"), "{card}");
    assert!(card.contains("your deal ends after this season"), "{card}");
    assert!(card.contains("Your hand is weak, and you know it. So you own your numbers first"), "{card}");
    assert!(card.contains("you'd take less to stay"), "{card}");
    assert!(!card.contains("What you can point to"), "his record is never framed as his case: {card}");

    // He asks for nothing: no raise, no title, no say.
    for k in [WantKind::Money, WantKind::Career, WantKind::Scheme] {
        assert!(asks::his_gives(w, him, k).is_empty(), "{k:?}");
    }
    // His job comes first.
    let parts = super::parts_of(s.kind);
    let all = parts.wanting.wants(w, him);
    assert_eq!(all[0].kind, WantKind::Security, "{all:?}");

    // He'd take less to keep his job, down to his floor, and names it when
    // you go under.
    let pay = w.folk.staff.deal(dc).unwrap().salary;
    let floor = l.floor(w, pay).expect("a weak hand has a floor");
    assert!(floor >= pay * leverage::FLOOR_WEAK - 1.0 && floor < pay, "{floor} of {pay}");
    let offer = |x: f64| Offer { kind: DealKind::Staff, gives: vec![Give::Money(x)], ..Offer::default() };
    assert!(matches!(office::deals::weigh(w, him, &offer(floor)), Some(Weighed::Yes)));
    match office::deals::weigh(w, him, &offer(floor * 0.8)) {
        Some(Weighed::Counter(c)) => {
            assert!(matches!(c.gives.as_slice(), [Give::Money(x)] if (*x - floor).abs() < 1.0), "{c:?}");
        }
        other => panic!("under his floor he names it: {other:?}"),
    }

    // His career weighs less while his job is on the line than once he's
    // kept.
    let career = |v: &[(WantKind, f32)]| v.iter().find(|x| x.0 == WantKind::Career).map_or(0.0, |x| x.1);
    let on_line = career(&wanting::raw(w, him));
    let w = g.world.as_mut().unwrap();
    let t = w.folk.takeover.take();
    let off = career(&wanting::raw(w, him));
    w.folk.takeover = t;
    assert!(on_line < off, "his career weighs less while his job is on the line: {on_line} against {off}");
}

#[test]
fn a_fair_challenge_on_his_numbers_hits_home_and_costs_no_trust() {
    let (mut g, f, _) = game("leverage-home", true);
    let f = f.unwrap();
    let (dc, sid) = mcneil(&mut g, (4, 8), 456).expect("a defensive coordinator to meet");
    ok(&mut g, "people_scene", json!({ "id": sid }));
    let him = Them::Coach(dc);
    let pride = {
        let w = g.world.as_ref().unwrap();
        let s = scene_of(&g, sid);
        let room = super::room_of(w, &s);
        let (c, _) = cards::ear(w, &s, &room, &super::parts_of(s.kind), "");
        c.items.iter().find(|i| i.text.starts_with("his pride")).map(|i| i.tag.clone()).expect("his pride on the card")
    };
    f.push(EAR, Ok(ear(vec![], vec![json!({"on": "", "item": pride, "how": "doubted"})], false)));
    f.push(VOICE, Ok(voice("Thirty-eight a game is on me. Here's what I'd change.", "")));
    let before = trust_of(g.world.as_ref().unwrap(), him);
    let v = say(
        &mut g,
        sid,
        "How do you justify your 9-16 record ? or the fact that you gave up fucking 38 points a game.",
    );
    assert_eq!(v["state"], "done", "{v}");
    let heard = v["heard"].as_str().unwrap();
    assert!(heard.contains("a fair challenge on"), "{heard}");
    assert!(heard.contains("it hit home"), "{heard}");
    let after = trust_of(g.world.as_ref().unwrap(), him);
    assert!(after >= before - 1e-6, "a fair question costs no trust: {before} -> {after}");
    // The voice had his hand, how the line landed, and his respect for you.
    let asked = f.asked();
    let vo = &asked.iter().rev().find(|r| r.label == VOICE).unwrap().user;
    assert!(vo.contains("Your leverage (true"), "{vo}");
    assert!(vo.contains("Your hand is weak, and you know it"), "{vo}");
    assert!(vo.contains("your defense gave up 38 a game"), "{vo}");
    assert!(vo.contains("he presses you"), "{vo}");
    assert!(vo.contains("he's right about it, and you know it"), "{vo}");
    assert!(
        vo.contains("Respect: You respect him and his job the way people in the college game respect a head coach"),
        "{vo}"
    );
    assert!(!vo.contains("What you can point to"), "{vo}");
}

#[test]
fn a_strong_record_keeps_a_doubt_a_doubt() {
    let (mut g, _, _) = game("leverage-strong", false);
    let (dc, sid) = mcneil(&mut g, (10, 3), 216).expect("a defensive coordinator to meet");
    let w = g.world.as_ref().unwrap();
    let him = Them::Coach(dc);
    let s = scene_of(&g, sid);
    let l = leverage::read(w, Some(&s), him).expect("a read");
    assert_eq!(l.case, Hand::Strong, "{:?}", l.factors);
    let card = l.card(&makeup::makeup(w, him)).join(" | ");
    assert!(card.contains("far better than a defense at this level usually does"), "{card}");
    assert!(!card.contains("Your hand is weak"), "{card}");
    let wants = super::parts_of(s.kind).wanting.wants(w, him);
    let doubt = Hit { on: him, item: Item::Pride, how: How::Doubted };
    assert_eq!(leverage::judge(Some(&l), &wants, &doubt).how, How::Doubted, "his numbers don't back it");
    // On a weak record an insult stays an insult.
    let (mut g, _, _) = game("leverage-insult", false);
    let (dc, sid) = mcneil(&mut g, (4, 8), 456).unwrap();
    let w = g.world.as_ref().unwrap();
    let him = Them::Coach(dc);
    let l = leverage::read(w, Some(&scene_of(&g, sid)), him).unwrap();
    let insult = Hit { on: him, item: Item::Pride, how: How::Insulted };
    assert_eq!(leverage::judge(Some(&l), &wants, &insult).how, How::Insulted);
    let doubt = Hit { on: him, item: Item::Pride, how: How::Doubted };
    assert_eq!(leverage::judge(Some(&l), &wants, &doubt).how, How::Pressed);
}
