//! The press's hand (leverage lane LV8, `persona/talk/leverage/press.rs`):
//! a reporter on your beat reads what he holds from the story, your seat and
//! your record, the access you give and his outlet's reach. The press
//! conference shows it under his question, and a no-comment doesn't cool a
//! story he has with or without you.

use super::legacy::seat;
use crate::world::World;
use crate::world::folk::Team;
use crate::world::folk::cast::{self, Role};
use crate::world::folk::persona::Them;
use crate::world::folk::persona::talk::leverage::{self, Hand, Part, press};
use crate::world::folk::scene::{self, Kind, Scene};
use crate::world::folk::staffing::{Seat, SeatAt};
use crate::world::storylines::moves::QUIET_COOL;
use crate::world::storylines::{self as sl, K, Spot, Who};

/// Your FBS program with your offensive coordinator's heat open at `heat`
/// (you decide it), your record in the job, your seat hot or not and your
/// media policy (0 the open door, 1 the closed shop). No games this season,
/// so the record is the job's and no game is fresh.
fn beat(heat: Option<f32>, wins: u32, losses: u32, hot: bool, policy: u8) -> (World, Team, Option<u32>) {
    let mut w = seat("college");
    let p = w.seat.and_then(|s| s.program).unwrap();
    let team = Team::College(p);
    w.seat_games.clear();
    let sid = heat.map(|h| {
        let c = w.programs[p].oc.expect("an offensive coordinator");
        let key = sl::team_key(team);
        let spot = Spot::new(K::CoordinatorHeat, sl::detect::s_coach(c)).team(key).lead(Who::Coach(c as u32)).public();
        let sid = sl::notice(&mut w, spot).expect("the story opens");
        let k = w.storylines.idx(sid).unwrap();
        w.storylines.open[k].you = Some(sl::Part::Decider);
        w.storylines.open[k].heat = h;
        sid
    });
    let you = w.career.as_ref().unwrap().coach;
    w.coaches[you].wins = wins;
    w.coaches[you].losses = losses;
    if hot {
        w.folk.staff.seats.push(Seat {
            team: p as u32,
            coach: you as u32,
            since: w.today,
            carried: false,
            at: SeatAt::College,
        });
    }
    w.folk.media_chosen = true;
    w.folk.media_policy = policy;
    (w, team, sid)
}

fn has(l: &leverage::Leverage, part: Part, by: f32) -> bool {
    l.factors.iter().any(|f| f.part == part && f.by == by)
}

#[test]
fn the_press_hand_reads_the_story_your_seat_and_your_record() {
    // A hot story, a hot seat, 2-9 and a closed shop: every reporter on the
    // beat has the story with or without you.
    let (w, team, _) = beat(Some(80.0), 2, 9, true, 1);
    let reps = cast::all(&w, team, Role::Reporter);
    assert!(reps.len() >= 5, "an FBS beat has five or six");
    for c in &reps {
        let l = leverage::read(&w, None, Them::Cast(c.r, c.term)).expect("a reporter on your beat has a read");
        assert!(press::is(&l));
        assert_eq!(l.hand, Hand::Strong, "{}: {:?}", c.title, l.factors);
        assert!(l.on_the_line, "a hot story is on the line");
        assert!(has(&l, Part::Needs, press::STORY_HOT_BY), "the story runs with or without you");
        assert!(has(&l, Part::Say, press::SEAT_BY), "your seat is hot");
        assert!(has(&l, Part::Say, press::YOUR_RECORD_BY), "2-9 needs good press");
        assert!(has(&l, Part::Cost, press::CLOSED_BY), "a closed shop leaves him little to lose");
        let info = c.reporter.as_ref().unwrap();
        assert_eq!(has(&l, Part::WayOut, press::NATIONAL_BY), info.national, "{}", c.title);
        // His own words on his card: his story and his access, the second
        // person, never a coach's.
        let card = l.card(&crate::world::folk::persona::makeup::makeup(&w, Them::Cast(c.r, c.term)));
        assert!(card[0].contains("your story, and your access to him"), "{card:?}");
        assert!(card.iter().any(|x| x.starts_with("You hold the cards")), "{card:?}");
        assert!(!card.iter().any(|x| x.contains("take less") || x.contains("your scheme")), "{card:?}");
    }
    // A quiet week, 10-2, no seat and an open door: none of them holds the
    // cards, and a beat that lives on your door, with no one inside your
    // building and no record of being right to lean on, needs you.
    let (w, team, _) = beat(None, 10, 2, false, 0);
    for c in cast::all(&w, team, Role::Reporter) {
        let info = c.reporter.clone().unwrap();
        let l = leverage::read(&w, None, Them::Cast(c.r, c.term)).unwrap();
        assert!(!l.on_the_line);
        assert_ne!(l.hand, Hand::Strong, "{}: {:?}", c.title, l.factors);
        assert!(has(&l, Part::Say, -press::YOUR_RECORD_BY), "10-2 buys you room");
        assert!(has(&l, Part::Needs, -press::QUIET_BY), "a quiet week");
        assert!(has(&l, Part::Cost, -press::OPEN_BY), "your open door");
        let lives = !info.national && info.beat != "radio host";
        assert_eq!(has(&l, Part::Needs, -press::BEAT_BY), lives, "{}", c.title);
        if lives && !info.leaks && info.accuracy <= press::CAREFUL {
            assert_eq!(l.hand, Hand::Weak, "{}: {:?}", c.title, l.factors);
        }
    }
}

#[test]
fn the_clubs_own_reporter_works_for_you() {
    let w = seat("nfl");
    let team = Team::seat(&w).expect("your club");
    let reps = cast::all(&w, team, Role::Reporter);
    let house = reps.iter().find(|c| c.reporter.as_ref().unwrap().beat == "team reporter").expect("the club's site");
    let l = leverage::read(&w, None, Them::Cast(house.r, house.term)).unwrap();
    assert_eq!(l.hand, Hand::Weak, "{:?}", l.factors);
    assert!(has(&l, Part::Cost, -press::HOUSE_BY));
    assert!(l.factors.iter().all(|f| matches!(f.part, Part::Case | Part::Cost)), "nothing else arms him");
    // The league's media policy keeps you from shutting the others out.
    for c in reps.iter().filter(|c| c.r != house.r) {
        let l = leverage::read(&w, None, Them::Cast(c.r, c.term)).unwrap();
        assert!(has(&l, Part::YourWayOut, press::LEAGUE_BY), "{}", c.title);
    }
    // Someone else's reporter, or a reporter from another term, has no read.
    let gone = Them::Cast(house.r, house.term + 1);
    assert!(leverage::read(&w, None, gone).is_none());
}

#[test]
fn a_no_comment_cools_a_story_only_when_he_needs_you() {
    for (heat, wins, losses, hot, policy, anyway) in [(80.0, 2, 9, true, 1, true), (30.0, 10, 2, false, 0, false)] {
        let (mut w, team, sid) = beat(Some(heat), wins, losses, hot, policy);
        let sid = sid.unwrap();
        let was = w.storylines.get(sid).unwrap().last_beat;
        let mut s = Scene::new(Kind::Press, w.today, "Press conference");
        s.team = Some(team);
        s.c = 1;
        s.stops = false;
        let id = scene::add(&mut w, s);
        let s = scene::open(&mut w, id).expect("the press conference opens");
        // The story is the first question, with a no-comment on offer.
        let deflect = s.picks.iter().find(|p| p.code / 100 == 1 && p.mv == "Deflect").expect("a no-comment").clone();
        let q = s.lines.iter().rev().find(|l| l.by == 2).expect("a question");
        let asker = cast::all(&w, team, Role::Reporter).into_iter().find(|c| q.name.starts_with(&c.name)).unwrap();
        let tell = q.tell.clone().unwrap_or_default();
        let he = if asker.she { "She" } else { "He" };
        assert_eq!(tell.contains(&format!("{he} holds the cards here")), anyway, "{tell}");
        assert_eq!(deflect.hint.contains("with or without you"), anyway, "{}", deflect.hint);
        let s = scene::answer(&mut w, id, deflect.code).expect("an answer");
        let st = w.storylines.get(sid).unwrap();
        let said = s.outcome.iter().any(|x| x.contains("has the story with or without you"));
        assert_eq!(said, anyway, "{:?}", s.outcome);
        if anyway {
            assert_eq!(st.heat, heat, "his story runs as hot as before");
            assert_eq!(st.last_beat, w.today, "\"declined to comment\" is news in it");
        } else {
            assert!((st.heat - heat * QUIET_COOL).abs() < 1e-3, "{} from {heat}", st.heat);
            assert_eq!(st.last_beat, was, "a no-comment is no news");
        }
    }
}

/// Talk arguments lane WA5: at the podium "they're wrong about me" is an
/// argument and the room knows your record, so firing back costs less with
/// it behind you and more against it; and a man who has his story whatever
/// you say takes it harder than one who lives on your door.
#[test]
fn firing_back_costs_by_your_record_and_his_hand() {
    use crate::world::folk::facts;
    let costs = |wins: u32, losses: u32, hot: bool, policy: u8| {
        let (mut w, team, _) = beat(None, wins, losses, hot, policy);
        let Team::College(p) = team else { panic!("a college seat") };
        // The season on the program's record is what the room reads.
        let year = w.year - 1;
        w.programs[p].seasons.retain(|s| s.year != year);
        w.programs[p].seasons.push(crate::world::program::ProgramSeason {
            year,
            wins,
            losses,
            conference_title: false,
            national_title: false,
            // Your season: another man's record backs nothing of yours.
            coach: w.career.as_ref().map(|c| c.coach),
            strength: 0.0,
            totals: Default::default(),
            conference_won: None,
            conference: None,
            division: None,
            points: [0, 0],
            vacated: 0,
            post: Default::default(),
            share: None,
            sides: None,
            rooms: None,
        });
        assert_eq!(facts::seasons(&w, team, 1).last().map(|x| (x.wins, x.losses)), Some((wins, losses)));
        let mut s = Scene::new(Kind::Press, w.today, "Press conference");
        s.team = Some(team);
        // The hot seat question alone (`Q::HotSeat`), and its fiery answer.
        s.a = 7;
        s.pick(101, "They're wrong about me.", "Defend", "fiery", "");
        let fire = s.picks[0].clone();
        let reps = cast::all(&w, team, Role::Reporter);
        let hands: Vec<Hand> = reps.iter().map(|c| press::hand_of(&w, &s, c)).collect();
        let was: Vec<f32> = reps.iter().map(|c| w.folk.mine.trust_of(c.key()).unwrap_or(0.5)).collect();
        crate::world::folk::press::answer(&mut w, &mut s, fire.code, &fire);
        let by: Vec<f32> =
            reps.iter().zip(&was).map(|(c, x)| w.folk.mine.trust_of(c.key()).unwrap_or(0.5) - x).collect();
        (hands, by, s.outcome.join(" "))
    };
    let (good_hands, good, said) = costs(10, 2, false, 0);
    assert!(said.contains("your record backs you up"), "{said}");
    let (bad_hands, bad, said) = costs(2, 10, true, 1);
    assert!(said.contains("made it worse with them"), "{said}");
    let mean = |v: &[f32]| v.iter().sum::<f32>() / v.len() as f32;
    assert!(mean(&bad) < mean(&good) && mean(&good) < 0.0, "{good:?} against {bad:?}");
    // On one record, the stronger the hand the harder he takes it.
    for (hands, by) in [(good_hands, good), (bad_hands, bad)] {
        for (a, x) in hands.iter().zip(&by) {
            for (b, y) in hands.iter().zip(&by) {
                if (*a as u8) > (*b as u8) {
                    assert!(x < y, "{hands:?}: {by:?}");
                }
            }
        }
    }
}
