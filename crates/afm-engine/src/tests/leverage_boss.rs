//! Your boss's leverage (lane LV5, `docs/design/leverage.md`): your
//! athletic director, owner or principal reads your job from what truly
//! decides it. After two seasons far short of the roster, on a public hot
//! seat with a deal that runs out, he holds the cards and carries himself
//! that way; after a title with an offer in your hand and a buyout the
//! budget can't carry, you hold the better hand. Your record is his read
//! of you, never his own case, so a jab at him is never a fair challenge;
//! his respect for you is the head coach's he hired, or not; and your hand
//! moves his yes to what you ask for.

use crate::tests::legacy::seat;
use crate::world::World;
use crate::world::coach::{Contract, Employer, Job, Role};
use crate::world::folk::boss::{self, AskKind};
use crate::world::folk::cast::{self, CastRef, Role as CastRole};
use crate::world::folk::persona::Them;
use crate::world::folk::persona::ear::{Hit, How, Item};
use crate::world::folk::persona::makeup;
use crate::world::folk::persona::talk::leverage::{self, Decides, Hand, Leverage, Part, boss as lev_boss};
use crate::world::folk::staffing::{Seat, SeatAt};
use crate::world::folk::{Team, asked};
use crate::world::front_office::market::Offer;
use crate::world::program::ProgramSeason;

fn you(w: &World) -> usize {
    w.career.as_ref().expect("a career").coach
}

/// Your college job in its `nth` season, with your finished seasons here
/// (wins, losses, against what the roster should have won), oldest first.
fn college(nth: i32, seasons: &[(u32, u32, f64)]) -> (World, usize, usize) {
    let mut w = seat("college");
    let Some(Team::College(p)) = Team::seat(&w) else { panic!("a college seat") };
    let c = you(&w);
    let year = w.year;
    let first = year - nth + 1;
    w.coaches[c].job = Some(Job { employer: Employer::College(p), role: Role::HeadCoach, since: first - 1, first });
    w.coaches[c].recent.clear();
    w.programs[p].seasons.retain(|s| s.year < first);
    for (k, &(wins, losses, vs)) in seasons.iter().enumerate() {
        let y = year - seasons.len() as i32 + k as i32;
        w.programs[p].seasons.push(ProgramSeason {
            year: y,
            wins,
            losses,
            conference_title: false,
            national_title: false,
            coach: Some(c),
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
        w.coaches[c].recent.push(vs);
    }
    (w, p, c)
}

fn your_ad(w: &World) -> Them {
    let b = boss::boss(w, Team::seat(w).unwrap());
    Them::Cast(b.r, b.term)
}

fn read(w: &World, him: Them) -> Leverage {
    leverage::read(w, None, him).expect("your boss has a read")
}

fn has(l: &Leverage, part: Part, words: &str) -> bool {
    l.factors.iter().any(|x| x.part == part && x.words.contains(words))
}

/// Two seasons far short of what the roster should win, a public hot seat,
/// a name nobody's calling after seasons like those, and a deal that runs
/// out after this one.
fn on_the_rocks() -> (World, usize, usize) {
    let (mut w, p, c) = college(4, &[(3, 9, -0.25), (4, 8, -0.2)]);
    // The tiny world's coach keeps his drawn standing: set it to what two
    // such seasons leave (`Coach::season_reputation` moves it there).
    w.coaches[c].reputation = 3.0;
    w.coaches[c].stat_buzz = 0.0;
    let (today, year) = (w.today, w.year);
    w.folk.staff.seats.push(Seat {
        team: p as u32,
        coach: c as u32,
        since: today.add(-30),
        carried: false,
        at: SeatAt::College,
    });
    w.coaches[c].contract = Some(Contract { through: year, salary: 3.0e6, buyout_share: 0.6 });
    (w, p, c)
}

#[test]
fn after_two_poor_seasons_on_a_hot_seat_your_boss_holds_the_cards() {
    let (w, _, _) = on_the_rocks();
    let him = your_ad(&w);
    let l = read(&w, him);
    assert!(l.judges() && l.on_the_line, "{l:?}");
    assert_eq!(l.decides, Decides::Him);
    assert_eq!(l.case, Hand::Even, "his own case doesn't ride on it");
    assert_eq!(l.hand, Hand::Strong, "{:?}", l.factors);
    assert!(has(&l, Part::YourCase, "far short of what his rosters should win"), "{:?}", l.factors);
    assert!(has(&l, Part::YourCase, "he's on the hot seat"), "{:?}", l.factors);
    assert!(has(&l, Part::Clock, "his deal ends after this season"), "{:?}", l.factors);
    let card = l.card(&makeup::makeup(&w, him)).join(" | ");
    assert!(card.starts_with("What rides on this: his job, his goals and his budget, and you decide it"), "{card}");
    assert!(
        card.contains("His record here, as you read it: he's in his 4th season here; his teams went 3-9 in"),
        "{card}"
    );
    assert!(card.contains("His job is on the line and you hold the cards"), "{card}");
    assert!(!card.contains("Your record here"), "{card}");
}

#[test]
fn a_title_an_offer_and_a_buyout_the_budget_cant_carry_give_you_the_better_hand() {
    let (mut w, p, c) = college(4, &[(11, 2, 0.25), (12, 1, 0.3)]);
    let (today, year) = (w.today, w.year);
    w.programs[p].seasons.last_mut().unwrap().national_title = true;
    w.coaches[c].contract = Some(Contract { through: year + 5, salary: 40.0e6, buyout_share: 1.0 });
    let other = (0..w.programs.len()).find(|&q| q != p).unwrap();
    w.career.as_mut().unwrap().market.offers.push(Offer {
        employer: Employer::College(other),
        role: Role::HeadCoach,
        prestige: 0.9,
        made: today,
        until: today.add(10),
        pay: 1.0,
        years: 5,
        why: String::new(),
        family: String::new(),
    });
    let him = your_ad(&w);
    let l = read(&w, him);
    assert!(!l.on_the_line);
    assert_eq!(l.hand, Hand::Weak, "{:?}", l.factors);
    assert!(has(&l, Part::YourCase, "far past what his rosters should win"), "{:?}", l.factors);
    assert!(has(&l, Part::YourCase, "he won the national title here in"), "{:?}", l.factors);
    assert!(has(&l, Part::YourWayOut, "has offered him its head coach job"), "{:?}", l.factors);
    assert!(has(&l, Part::WayOut, "firing him means a buyout big enough"), "{:?}", l.factors);
    let card = l.card(&makeup::makeup(&w, him)).join(" | ");
    assert!(card.contains("What works against you: "), "{card}");
    assert!(card.contains("He holds the better hand right now"), "{card}");
}

#[test]
fn a_first_season_is_too_soon_to_judge() {
    let (w, _, _) = college(1, &[]);
    let l = read(&w, your_ad(&w));
    let first = l.factors.iter().find(|x| x.part == Part::YourCase).expect("his season in the job");
    assert_eq!(first.by, -lev_boss::FIRST_BY);
    assert!(first.words.contains("too soon to judge him"), "{}", first.words);
    assert!(!l.on_the_line);
    assert_ne!(l.hand, Hand::Strong, "{:?}", l.factors);
}

/// The clock reads the world's own review: the season over with the review
/// ahead, the decision is due; past it, a change would cost a year.
#[test]
fn the_season_over_the_decision_on_his_job_is_due() {
    let (mut w, p, c) = college(3, &[(5, 7, -0.1), (6, 6, 0.0)]);
    let mut row = w.programs[p].seasons.last().expect("a season").clone();
    row.year = w.year;
    w.programs[p].seasons.push(row);
    w.coaches[c].recent.push(0.0);
    w.today = w.dates.fbs_regular_end;
    let l = read(&w, your_ad(&w));
    assert!(has(&l, Part::Clock, "the decision on his job is due now"), "{:?}", l.factors);
    w.today = w.dates.fbs_regular_end.add(2);
    let l = read(&w, your_ad(&w));
    assert!(has(&l, Part::Clock, "the season's review is behind him"), "{:?}", l.factors);
    assert!(!has(&l, Part::Clock, "is due now"), "{:?}", l.factors);
}

#[test]
fn a_jab_at_your_boss_is_never_a_fair_challenge_and_his_wants_stay_his() {
    let (w, _, _) = on_the_rocks();
    let him = your_ad(&w);
    let l = read(&w, him);
    for how in [How::Doubted, How::Stung, How::Threatened] {
        let hit = Hit { on: him, item: Item::Pride, how };
        assert_eq!(leverage::judge(Some(&l), &[], &hit).how, how, "your record isn't his case");
    }
    assert_eq!(l.wants_share(), 1.0);
    assert_eq!(l.floor(&w, 1.0e6), None, "he takes no cut: it's your job on the line");
}

#[test]
fn his_respect_is_for_the_head_coach_he_hired_or_found_and_wears_only_near_nasty() {
    let (mut w, p, c) = college(4, &[(7, 5, 0.0), (6, 6, 0.0)]);
    // An athletic director who came after you (his term is part of who he
    // is, so read him again after each change).
    let since = w.coaches[c].job.unwrap().since;
    w.programs[p].ad.as_mut().expect("an athletic director").since = since + 2;
    let him = your_ad(&w);
    let words = leverage::respect_words(&w, him);
    assert!(words.contains("the head coach here and the face of the program"), "{words}");
    assert!(words.contains("never talk down to him"), "{words}");
    assert!(has(&read(&w, him), Part::Needs, "you didn't hire him"));
    let to_you = lev_boss::to_you(&w, him);
    assert!(to_you.contains("you didn't hire him"), "{to_you}");
    // The one who hired you says so.
    w.programs[p].ad.as_mut().unwrap().since = since;
    let him = your_ad(&w);
    assert!(leverage::respect_words(&w, him).contains("the head coach you hired"));
    assert!(lev_boss::to_you(&w, him).contains("you hired him"));
    // Bordering on nasty, it wears thin.
    let key = boss::boss(&w, Team::College(p)).key();
    w.folk.mine.set_trust(key, 0.1);
    assert_eq!(leverage::respect(&w, him), leverage::Respect::Worn);
}

#[test]
fn your_hand_moves_his_yes_and_a_hot_seat_closes_the_extension() {
    let (w, _, _) = on_the_rocks();
    let team = Team::seat(&w).unwrap();
    let l = lev_boss::yours(&w, team).expect("a read");
    assert_eq!(l.hand, Hand::Strong);
    let k = AskKind::StaffMoney;
    let base = boss::chance(&w, team, k);
    assert!(boss::chance_with(&w, team, k, Some(&l)) < base || base <= 0.03, "{base}");
    let ext = boss::chance_with(&w, team, AskKind::Extension, Some(&l));
    assert!(ext <= lev_boss::ASK_SEAT, "{ext}");
    let a = asked::money(&w, team, AskKind::Extension, &asked::Case::default());
    assert!(!a.yes && a.why.first() == Some(&asked::Why::Seat), "{a:?}");
    // The better hand is yours: he leans to yes.
    let (w, p, c) = college(4, &[(11, 2, 0.25), (12, 1, 0.3)]);
    let mut w = w;
    w.programs[p].seasons.last_mut().unwrap().national_title = true;
    w.coaches[c].contract = Some(Contract { through: w.year + 5, salary: 40.0e6, buyout_share: 1.0 });
    let l = lev_boss::yours(&w, team).expect("a read");
    if l.hand == Hand::Weak {
        let base = boss::chance(&w, team, k);
        assert!(boss::chance_with(&w, team, k, Some(&l)) >= base, "{base}");
    }
}

#[test]
fn an_owner_decides_and_his_general_manager_has_a_say() {
    let w = seat("nfl");
    let Some(Team::Nfl(t)) = Team::seat(&w) else { panic!("an NFL seat") };
    let owner = boss::boss(&w, Team::Nfl(t));
    let l = read(&w, Them::Cast(owner.r, owner.term));
    assert_eq!(l.decides, Decides::Him);
    let gm = cast::get(&w, CastRef::new(Team::Nfl(t), CastRole::Gm, 0));
    let l = read(&w, Them::Cast(gm.r, gm.term));
    assert_eq!(l.decides, Decides::Above);
    let card = l.card(&makeup::makeup(&w, Them::Cast(gm.r, gm.term))).join(" | ");
    assert!(card.contains("it's decided above you, and your word counts in it"), "{card}");
    assert!(lev_boss::to_you(&w, Them::Cast(gm.r, gm.term)).contains("your word counts"));
}

#[test]
fn a_principal_reads_a_stipend_and_the_people_beside_him() {
    let mut w = seat("hs");
    let Some(Team::High(_)) = Team::seat(&w) else { panic!("a high school seat") };
    let him = your_ad(&w);
    let l = read(&w, him);
    assert_eq!(l.decides, Decides::Him);
    assert!(has(&l, Part::WayOut, "a stipend renewed year to year"), "{:?}", l.factors);
    // The athletic director has lost faith in you too.
    let ad = w.front_office.school.ad.cast;
    w.front_office.school.ad.trust = 0.1;
    if ad != 0 {
        w.folk.mine.set_trust(ad, 0.1);
    }
    let l = read(&w, him);
    assert!(has(&l, Part::Say, "your athletic director has lost faith in him too"), "{:?}", l.factors);
    let words = leverage::respect_words(&w, him);
    assert!(words.contains("a colleague"), "{words}");
}

#[test]
fn the_reads_need_your_seat_and_a_head_coach() {
    let (mut w, _, c) = college(4, &[(7, 5, 0.0)]);
    let him = your_ad(&w);
    assert!(leverage::read(&w, None, him).is_some());
    // An outside athletic director doesn't judge your work: his read, if
    // any, is another school's (lane LV9), never a boss's.
    let Some(Team::College(p)) = Team::seat(&w) else { unreachable!() };
    let other = (0..w.programs.len()).find(|&q| q != p).unwrap();
    let outside = cast::get(&w, CastRef::new(Team::College(other), CastRole::AthleticDirector, 0));
    assert!(leverage::read(&w, None, Them::Cast(outside.r, outside.term)).is_none_or(|l| !l.judges()));
    // Nor does a boss once you're not the head coach.
    w.coaches[c].job.as_mut().unwrap().role = Role::OffensiveCoordinator;
    assert!(leverage::read(&w, None, him).is_none());
}
