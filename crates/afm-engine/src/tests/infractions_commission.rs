//! Your part before the College Sports Commission (infractions lanes IF5 and
//! IF6, `infractions::commission_seat`): it asks and you answer for the
//! staff and the man who was paid, you accept its finding or go to the
//! neutral arbiter, what you did for it makes the ruling lighter, and how
//! its questions were met goes to the NCAA.

use crate::calendar::Date;
use crate::calendar::infractions::{Body, Pending, RuleId};
use crate::world::folk::Team;
use crate::world::folk::rules as team_rules;
use crate::world::folk::scene::{self, Kind, PickKind, Scene};
use crate::world::infractions::case::{self, Factor, Path, Stage};
use crate::world::infractions::commission_seat::{ASK, FINDING};
use crate::world::infractions::{self as inf, Channel, Forum, Org, Party, Penalty, arrive, knowers, yours};
use crate::world::{Stage as Life, World};

fn world() -> World {
    let mut w = super::legacy::seat("college");
    w.recording = true;
    crate::world::finance::ensure(&mut w);
    let d = w.today;
    crate::world::capital::day(&mut w, d);
    case::day(&mut w);
    w.today = Date::ymd(2026, 3, 2);
    // Forty of the world's last pros as players of yours.
    let j = mine(&w);
    let men: Vec<usize> = (0..w.people.len()).rev().filter(|&i| w.people[i].stage == Life::Pro).take(40).collect();
    for i in men {
        let p = &mut w.people[i];
        p.stage = Life::College;
        p.college = Some(j);
        p.path = vec![j];
        w.programs[j].roster.push(i);
    }
    w
}

fn mine(w: &World) -> usize {
    match Team::seat(w) {
        Some(Team::College(j)) => j,
        _ => panic!("a college seat"),
    }
}

fn steps(w: &World, c: u32) -> &case::Steps {
    w.infractions.cases[c as usize].steps.as_deref().expect("a desk's case")
}

fn scene_of(w: &World, b: u64, c: u32) -> Option<u32> {
    let its = |s: &&Scene| s.kind == Kind::Compliance && s.b == b && s.a == c as u64 && !s.done;
    w.folk.scenes.iter().find(its).map(|s| s.id)
}

fn codes(s: &Scene) -> Vec<u32> {
    s.picks.iter().map(|p| p.code).collect()
}

fn games(w: &World, c: u32, id: u32) -> Option<u8> {
    w.infractions.cases[c as usize].penalties.iter().find_map(|p| match *p {
        Penalty::Ineligible { player, games, .. } if player == id => Some(games),
        _ => None,
    })
}

/// A collective's deal with your `n`th player that NIL Go never cleared,
/// taken up by the Commission: the case, and him.
fn asked(w: &mut World, n: usize, by: Option<Party>, channel: Channel) -> (u32, u32) {
    let j = mine(w);
    let id = w.people[w.programs[j].roster[n]].player.id;
    for _ in 0..200 {
        let mut a = inf::Act::new(w, RuleId::UnclearedDeal, Org::Program(j), by.unwrap_or(Party::Collective(j)));
        a.dollars = 150_000.0;
        a.head = w.programs[j].head_coach;
        a.other = Some(Party::Player(id));
        let k = inf::act(w, a);
        if channel == Channel::Office {
            // Your own report, past your director's meeting.
            knowers::lead(w, k, channel, None);
            if let Some(s) = w.folk.scenes.iter().rev().find(|s| s.b == yours::BRING && !s.done).map(|s| s.id) {
                scene::open(w, s);
                scene::answer(w, s, 601).unwrap();
            }
        } else {
            knowers::lead(w, k, channel, None);
        }
        case::day(w);
        if let Some(c) = w.infractions.acts[k as usize].case {
            assert_eq!(w.infractions.cases[c as usize].forum, Forum::Rules(Body::Commission));
            assert!(yours::plays(w, c), "a Commission case at your program runs with your part");
            return (c, id);
        }
    }
    panic!("no lead was taken up");
}

/// The desk runs until a case has its finding or its ruling. Whether it
/// came to anything.
fn on(w: &mut World, c: u32) -> bool {
    let from = steps(w, c).stage;
    for _ in 0..400 {
        if steps(w, c).stage != from {
            break;
        }
        w.today = w.today.add(1);
        case::day(w);
    }
    steps(w, c).stage != Stage::Closed
}

/// You answer its letter with `word`, then `man`; true when it finds.
fn answered(w: &mut World, c: u32, word: u32, man: u32) -> bool {
    let sid = scene_of(w, ASK, c).expect("your director brings you its letter");
    scene::open(w, sid);
    let s = scene::answer(w, sid, word).unwrap();
    assert_eq!(codes(&s), vec![921, 922, 923], "then the man who was paid");
    let s = scene::answer(w, sid, man).unwrap();
    if !s.done {
        assert_eq!(codes(&s), vec![922, 923], "he won't give it back: sit him or play him");
        scene::answer(w, sid, 923).unwrap();
    }
    on(w, c)
}

fn accept(w: &mut World, c: u32) {
    let sid = scene_of(w, FINDING, c).expect("its finding comes to you");
    scene::open(w, sid);
    let s = scene::answer(w, sid, 931).unwrap();
    if !s.done {
        scene::answer(w, sid, 923).unwrap();
    }
    assert!(on(w, c), "an accepted finding is ruled on");
}

#[test]
fn the_commission_asks_you_and_a_player_who_gives_it_back_keeps_his_games() {
    let mut w = world();
    let (mut kept, mut lost, mut warned) = (false, false, 0);
    for n in 0..24 {
        let (c, id) = asked(&mut w, n, None, Channel::Paper);
        assert!(scene_of(&w, yours::INTERVIEW, c).is_none(), "an ordinary deal is answered on paper");
        assert!(yours::yours(&w, c).is_none_or(|y| y.interview.is_none()));
        if n == 0 {
            let sid = scene_of(&w, ASK, c).unwrap();
            let s = scene::open(&mut w, sid).unwrap();
            assert_eq!(codes(&s), vec![911, 912, 913]);
            assert!(scene::takes_typed(&s), "a live talk with your director");
            let last = |code: u32| s.picks.iter().find(|p| p.code == code).unwrap().kind;
            assert_eq!((last(911) == PickKind::Final, last(912)), (false, PickKind::Final));
            let said: String = s.lines.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join(" ");
            assert!(said.contains("College Sports Commission") && !said.contains("NCAA"), "{said}");
        }
        if !answered(&mut w, c, 911, if n % 3 == 2 { 923 } else { 921 }) {
            continue;
        }
        assert_eq!(steps(&w, c).stage, Stage::Allegations, "nothing is ruled before you answer");
        assert!(w.infractions.cases[c as usize].penalties.is_empty());
        assert!(steps(&w, c).notice.is_some());
        let gave = yours::yours(&w, c).unwrap().repaid.contains(&id);
        accept(&mut w, c);
        assert_eq!(steps(&w, c).path, Some(Path::Accepted));
        let f = &steps(&w, c).factors;
        assert!(f.contains(&Factor::Cooperation));
        assert_eq!(f.contains(&Factor::Corrective), gave);
        assert_eq!(games(&w, c, id).is_none(), gave, "he sits out unless he gave it back");
        let pens = &w.infractions.cases[c as usize].penalties;
        if gave {
            // Cooperation and the money back: a repeat stays a warning.
            assert!(pens.contains(&Penalty::Warning) && !pens.contains(&Penalty::Referral), "{pens:?}");
            assert!(w.infractions.cases[c as usize].ruling.contains("for the school"));
        } else {
            assert_eq!(pens.contains(&Penalty::Referral), warned > 0, "a repeat goes to the NCAA");
        }
        warned += 1;
        kept |= gave;
        lost |= !gave;
        if kept && lost && warned >= 3 {
            return;
        }
    }
    panic!("no case came to a finding both ways");
}

#[test]
fn a_man_you_sit_is_held_out_and_an_arbiter_can_clear_you() {
    let mut w = world();
    let (mut fell, mut stood) = (false, false);
    for n in 0..40 {
        let (c, id) = asked(&mut w, n, None, Channel::Paper);
        let found = answered(&mut w, c, 913, 922);
        assert!(yours::yours(&w, c).unwrap().sat.is_some());
        if !found {
            continue;
        }
        let i = crate::world::folk::person(&w, id).unwrap();
        assert!(team_rules::sitting(&w, id, w.today) || w.people[i].college != Some(mine(&w)), "you sat him");
        let sid = scene_of(&w, FINDING, c).unwrap();
        let s = scene::open(&mut w, sid).unwrap();
        assert_eq!(codes(&s), vec![931, 932]);
        assert!(s.picks.iter().all(|p| p.kind == PickKind::Final));
        let s = scene::answer(&mut w, sid, 932).unwrap();
        assert!(s.done);
        assert_eq!((steps(&w, c).stage, steps(&w, c).path), (Stage::Resolution, Some(Path::Arbiter)));
        if on(&mut w, c) {
            stood = true;
            assert!(!w.infractions.cases[c as usize].penalties.is_empty());
        } else {
            fell = true;
            assert!(!w.infractions.cases[c as usize].ruled, "nothing is left to rule on");
        }
        if fell && stood {
            return;
        }
    }
    assert!(stood, "most findings hold before the arbiter");
}

#[test]
fn a_coach_s_deal_brings_an_investigator_and_a_lie_goes_to_the_ncaa() {
    let mut w = world();
    let j = mine(&w);
    let oc = w.programs[j].oc.or(w.programs[j].dc).expect("a coordinator");
    for n in 0..24 {
        let (c, _) = asked(&mut w, n, Some(Party::Coach(oc)), Channel::Paper);
        // He told you: what you say about it can be a lie.
        let k = w.infractions.cases[c as usize].acts[0];
        w.infractions.acts[k as usize].knew.push(inf::Knower { who: Party::You, part: inf::Part::Knew });
        let iv = scene_of(&w, yours::INTERVIEW, c).expect("a coach was in it: its investigator sits down with you");
        let who = yours::investigator(c);
        assert_eq!(yours::investigator_body(&w, who), "the College Sports Commission");
        let sid = scene_of(&w, ASK, c).unwrap();
        scene::open(&mut w, sid);
        scene::answer(&mut w, sid, 911).unwrap();
        scene::answer(&mut w, sid, 923).unwrap();
        let s = scene::open(&mut w, iv).unwrap();
        assert!(s.title.contains("College Sports Commission"), "{}", s.title);
        scene::answer(&mut w, iv, 622).unwrap();
        if !on(&mut w, c) {
            continue;
        }
        let lie = |w: &World, x: u32| {
            let a = &w.infractions.acts[x as usize];
            a.by == Party::You && a.rule == RuleId::UnethicalConduct
        };
        let acts = w.infractions.cases[c as usize].acts.clone();
        assert!(acts.iter().any(|&x| lie(&w, x)), "it was proven anyway: a lie of its own");
        let sid = scene_of(&w, FINDING, c).unwrap();
        scene::hand(&mut w, sid).expect("handed on");
        assert_eq!(steps(&w, c).path, Some(Path::Accepted), "left alone, the school accepts it");
        assert!(on(&mut w, c));
        assert!(!steps(&w, c).factors.contains(&Factor::Cooperation));
        assert!(w.infractions.cases[c as usize].penalties.contains(&Penalty::Referral));
        let ncaa = w.infractions.cases.iter().rposition(|x| x.forum == Forum::Rules(Body::Ncaa)).expect("its own case");
        let acts = &w.infractions.cases[ncaa].acts;
        assert!(!acts.is_empty() && acts.iter().any(|&x| lie(&w, x)), "how you answered goes to the NCAA");
        assert!(!acts.contains(&k), "the deal stays the Commission's");
        let y = yours::yours(&w, ncaa as u32).expect("what you told it goes along");
        assert!(y.said.is_some() && y.path.is_none());
        return;
    }
    panic!("no case came to a finding");
}

/// Once the agreement binds, your refusal has the school sit you until you
/// answer: the investigator is back in a week, and your answer ends it.
#[test]
fn refusing_the_commission_sits_you_until_you_answer() {
    let mut w = world();
    let j = mine(&w);
    let oc = w.programs[j].oc.or(w.programs[j].dc).expect("a coordinator");
    w.infractions.passed.push((Pending::CommissionAgreement, w.today));
    let (c, _) = asked(&mut w, 0, Some(Party::Coach(oc)), Channel::Paper);
    let open = |w: &World| w.infractions.cases[c as usize].penalties.clone();
    let iv = scene_of(&w, yours::INTERVIEW, c).expect("a coach was in it");
    scene::open(&mut w, iv);
    let s = scene::answer(&mut w, iv, 623).unwrap();
    assert!(s.outcome.iter().any(|x| x.contains("until you answer")), "{:?}", s.outcome);
    let me = w.programs[j].head_coach;
    let until = inf::suspension::UNTIL_HE_ANSWERS;
    assert!(matches!(open(&w)[..], [Penalty::Suspension { games, coach, .. }] if games == until && coach == me));
    let again = scene_of(&w, yours::INTERVIEW, c).expect("the investigator asks again");
    scene::open(&mut w, again);
    scene::answer(&mut w, again, 621).unwrap();
    assert_eq!(yours::yours(&w, c).unwrap().said, Some(yours::Said::Truth));
    assert!(open(&w).is_empty(), "no game was played: nothing is left of it");
}

#[test]
fn a_fine_is_lighter_for_what_the_school_did_and_your_report_counts() {
    let mut w = world();
    w.infractions.passed.push((Pending::CommissionAgreement, w.today));
    for n in 0..24 {
        let (c, _) = asked(&mut w, n, None, Channel::Office);
        assert_eq!(w.infractions.cases[c as usize].channel, Channel::Office, "your own report");
        if !answered(&mut w, c, 911, 921) {
            continue;
        }
        accept(&mut w, c);
        let eased = steps(&w, c).factors.len();
        assert!(steps(&w, c).factors.contains(&Factor::SelfReport) && eased >= 2);
        let pens = &w.infractions.cases[c as usize].penalties;
        let fine = pens.iter().find_map(|p| if let Penalty::Fine { dollars, .. } = p { Some(*dollars) } else { None });
        // A base fine and the deal's own money, a quarter off for each.
        assert!(fine.is_some_and(|f| f < 200_000.0 * (1.0 - 0.25 * eased as f64) + 1.0), "{pens:?}");
        assert!(!pens.iter().any(|p| matches!(p, Penalty::Postseason { .. })), "{pens:?}");
        return;
    }
    panic!("no case came to a finding");
}

#[test]
fn a_commission_case_open_when_you_arrive_is_yours_to_answer() {
    for stage in [Stage::Investigation, Stage::Allegations] {
        let mut w = world();
        let j = mine(&w);
        let id = w.people[w.programs[j].roster[0]].player.id;
        let mut a = inf::Act::new(&w, RuleId::UnclearedDeal, Org::Program(j), Party::Collective(j));
        a.dollars = 90_000.0;
        a.other = Some(Party::Player(id));
        a.date = Some(w.today.add(-120));
        let k = inf::act(&mut w, a);
        let mut x = inf::Case::new(&w, Forum::Rules(Body::Commission), Org::Program(j), Channel::Paper);
        x.opened = Some(w.today.add(-60));
        let mut s = case::Steps::at(stage, w.today.add(40));
        s.notice = (stage == Stage::Allegations).then(|| w.today.add(-3));
        x.steps = Some(Box::new(s));
        let c = inf::open(&mut w, x, &[k]);
        w.infractions.open.push(c);
        w.infractions.cases[c as usize].yours = false;
        arrive::arrive(&mut w, true);
        assert!(yours::plays(&w, c), "it is yours from the day you take the job");
        let b = if stage == Stage::Investigation { ASK } else { FINDING };
        let sid = scene_of(&w, b, c).expect("the step it is at waits for you");
        let s = scene::open(&mut w, sid).unwrap();
        assert!(!s.picks.is_empty());
        assert!(!arrive::disclose(&w, Org::Program(j), true).iter().any(|l| l.contains("notice of allegations")));
    }
}
