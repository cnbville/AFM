//! Leverage lane LV7: a booster's hand (`folk::persona::talk::booster`).
//! A big giver with the AD's ear and a coach on the hot seat holds a strong
//! hand; a small giver whose coach is winning holds a weak one, and a fair
//! challenge on his standing hits home. His pass in the locker room test is
//! in your hands; a booster club president's kids play for you; payments
//! under the table are his secret and his fear.

use crate::calendar::infractions::RuleId;
use crate::world::World;
use crate::world::bar::Marked;
use crate::world::capital::donors::Bond;
use crate::world::capital::pledges::Pledge;
use crate::world::folk::Team;
use crate::world::folk::backers;
use crate::world::folk::cast::{self, Cast, Role};
use crate::world::folk::persona::Them;
use crate::world::folk::persona::ear::{Hit, How, Item};
use crate::world::folk::persona::makeup;
use crate::world::folk::persona::talk::leverage::{self, Decides, Hand, Leverage, Part};
use crate::world::folk::persona::wants::{Want, WantKind};
use crate::world::folk::scene::{Kind, Scene};
use crate::world::infractions::{Act, Org, Party};
use crate::world::program::{NilTrend, ProgramSeason};

/// The tiny college seat with its donors built: the world, your program
/// and you.
fn college() -> (World, usize, usize) {
    let mut w = super::legacy::seat("scholarship");
    let p = w.seat.and_then(|s| s.program).unwrap();
    let you = w.career.as_ref().unwrap().coach;
    if w.capital.year == 0 {
        let d = w.today;
        crate::world::capital::day(&mut w, d);
    }
    // Nothing the tests don't set: no drive counting on anyone, no
    // pledges, the collective's money steady.
    for x in w.capital.drives.iter_mut() {
        x.lead.clear();
    }
    w.capital.pledges.clear();
    w.programs[p].collective.trend = NilTrend::Steady;
    (w, p, you)
}

/// A season of yours here, well before this one.
fn coached(w: &mut World, p: usize, you: usize, wins: u32, losses: u32) {
    let year = w.dates.season - 3;
    w.programs[p].seasons.push(ProgramSeason {
        year,
        wins,
        losses,
        conference_title: false,
        national_title: false,
        coach: Some(you),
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

/// The season `coached` wrote left you two marks short of the bar with no
/// goodwill to cover it (`World::bars`), your second season here.
fn heated(w: &mut World, p: usize, you: usize, heat: f32) {
    let year = w.programs[p].seasons.last().unwrap().year;
    if let Some(j) = &mut w.coaches[you].job {
        j.since = year - 2;
        j.first = year - 1;
    }
    let n = w.programs.len();
    if w.bars.college.len() < n {
        w.bars.college.resize_with(n, Default::default);
    }
    w.bars.college[p].seasons.push(Marked {
        year,
        mark: 0.0,
        bar: Some(heat),
        means: None,
        coach: Some(you as u32),
        heat: Some(heat),
        bank: 0.0,
        lift: 0.0,
    });
}

/// The booster in a slot and his donor's id.
fn booster(w: &World, p: usize, slot: u8) -> (Cast, u32) {
    let c = cast::all(w, Team::College(p), Role::Booster)
        .into_iter()
        .find(|c| c.r.slot == slot)
        .unwrap_or_else(|| panic!("a booster in slot {slot}"));
    let id = crate::world::capital::donors::of_booster(w, c.r, c.term).expect("the booster is a donor");
    (c, id)
}

/// His donor with nothing the tests don't set: no other school, an even
/// lean, no circle, an ordinary bond with the school, no dealings with you.
fn plain(w: &mut World, id: u32, you: usize, capacity: f64) {
    let d = w.capital.donor_mut(id).unwrap();
    d.capacity = capacity;
    d.also = None;
    d.nil_lean = 0.0;
    d.circle = Some(0);
    d.affinity = 0.5;
    d.bonds.retain(|b| b.coach != you as u32);
}

fn read(w: &World, s: Option<&Scene>, c: &Cast) -> Leverage {
    leverage::read(w, s, Them::Cast(c.r, c.term)).expect("a booster of your team has a read")
}

fn has(l: &Leverage, part: Part, words: &str) -> bool {
    l.factors.iter().any(|x| x.part == part && x.words.contains(words))
}

/// The program's biggest giver, with a pledge still to come and the AD's
/// ear, while your seat is hot after a 3-9 year: a strong case and a strong
/// hand; a challenge on his standing doesn't hit home.
#[test]
fn the_biggest_giver_with_a_hot_seat_holds_a_strong_hand() {
    let (mut w, p, you) = college();
    w.programs[p].collective.big_booster = Some(2_000_000.0);
    coached(&mut w, p, you, 3, 9);
    heated(&mut w, p, you, 2.0);
    let (c, id) = booster(&w, p, 0);
    plain(&mut w, id, you, 1.0e12);
    w.capital.pledges.push(Pledge {
        id: 900,
        donor: id,
        program: p as u32,
        total: 1_000_000.0,
        paid: 100_000.0,
        room: Some(1),
        ..Default::default()
    });
    let l = read(&w, None, &c);
    println!("{:#?}", l.factors);
    assert_eq!(l.decides, Decides::Him);
    assert!(!l.on_the_line);
    assert!(has(&l, Part::Case, "the team is 3-9 since he took over"));
    assert!(has(&l, Part::Case, "and it gives you a voice here"));
    assert!(!l.factors.iter().any(|x| x.words.contains("his name")), "his gift in his own words");
    assert!(has(&l, Part::Cost, "you're the collective's biggest single giver"));
    assert!(has(&l, Part::Cost, "you've pledged money to the weight room, and most of it is still to come"));
    assert!(has(&l, Part::YourWayOut, "no one else here gives on your level"));
    assert!(has(&l, Part::Say, "his seat is hot"));
    assert_eq!(l.case, Hand::Strong);
    assert_eq!(l.hand, Hand::Strong);
    let m = makeup::makeup(&w, l.him);
    let card = l.card(&m).join("\n");
    println!("{card}");
    assert!(card.contains("What rides on this for you: your money"));
    assert!(card.contains("Your case with him, as it stands: you gave "));
    assert!(card.contains("Your hand is strong, and you know it"));
    assert!(card.contains("never how to coach"));
    assert!(!card.contains(['{', '}']));
    // His case is strong: pushing back on his standing is a jab, not a
    // fair challenge.
    let doubt = Hit { on: l.him, item: Item::Pride, how: How::Doubted };
    assert_eq!(leverage::judge(Some(&l), &[], &doubt).how, How::Doubted);
}

/// A second-tier giver, sold on a coach who went 10-2, with a small share
/// of the money and plenty of donors on his level: a weak case and a weak
/// hand; a challenge on his standing or on what he wants for his money
/// hits home, an insult stays an insult.
#[test]
fn a_small_giver_with_a_winning_coach_holds_a_weak_hand() {
    let (mut w, p, you) = college();
    w.programs[p].collective.base = 1_000_000.0;
    w.programs[p].collective.big_booster = Some(50_000_000.0);
    coached(&mut w, p, you, 10, 2);
    w.coaches[you].recent = vec![0.3];
    let (c, id) = booster(&w, p, 1);
    plain(&mut w, id, you, 1.0);
    let d = w.capital.donor_mut(id).unwrap();
    d.bonds.push(Bond { coach: you as u32, warmth: 0.85, met: 3, ..Default::default() });
    let l = read(&w, None, &c);
    println!("{:#?}", l.factors);
    assert!(has(&l, Part::Case, "the team is 10-2 since he took over"));
    assert!(has(&l, Part::Case, "you're sold on him"));
    assert!(has(&l, Part::Cost, "what you give is a small part of the collective's money"));
    assert!(has(&l, Part::YourWayOut, "other donors here give on your level"));
    assert!(has(&l, Part::Say, "his job is safe"));
    assert_eq!(l.case, Hand::Weak);
    assert_eq!(l.hand, Hand::Weak);
    let m = makeup::makeup(&w, l.him);
    assert!(l.card(&m).join("\n").contains("Your hand is weak, and you know it"));
    let doubt = Hit { on: l.him, item: Item::Pride, how: How::Doubted };
    assert_eq!(leverage::judge(Some(&l), &[], &doubt).how, How::Pressed);
    let access = [Want { kind: WantKind::Booster(cast::Want::Access), weight: 1.0, met: false }];
    let sting = Hit { on: l.him, item: Item::Want(0), how: How::Stung };
    assert_eq!(leverage::judge(Some(&l), &access, &sting).how, How::Pressed);
    let insult = Hit { on: l.him, item: Item::Pride, how: How::Insulted };
    assert_eq!(leverage::judge(Some(&l), &[], &insult).how, How::Insulted);
    // His money isn't in your hands: naming it as on the line is a threat.
    let threat = Hit { on: l.him, item: Item::Want(0), how: How::Threatened };
    assert_eq!(leverage::judge(Some(&l), &access, &threat).how, How::Threatened);
}

/// The locker room test: his pass is in your hands, so it is on the line
/// and you decide it; telling him so is pressing, not a threat.
#[test]
fn his_pass_is_yours_to_decide() {
    let (mut w, p, you) = college();
    coached(&mut w, p, you, 10, 2);
    w.coaches[you].recent = vec![0.3];
    let (c, id) = booster(&w, p, 1);
    plain(&mut w, id, you, 1.0);
    let mut s = Scene::new(Kind::Booster, w.today, "In the locker room");
    s.a = c.r.slot as u64;
    s.b = backers::PASS_TEST;
    s.team = Some(Team::College(p));
    assert!(backers::is_pass_test(&s));
    let l = read(&w, Some(&s), &c);
    assert!(l.on_the_line);
    assert_eq!(l.decides, Decides::You);
    assert!(l.stake.starts_with("your pass"));
    let m = makeup::makeup(&w, l.him);
    let card = l.card(&m).join("\n");
    assert!(card.contains("he decides it"));
    assert!(card.contains("He's deciding whether you keep your pass"));
    assert_ne!(l.case, Hand::Strong);
    let access = [Want { kind: WantKind::Booster(cast::Want::Access), weight: 1.0, met: false }];
    let threat = Hit { on: l.him, item: Item::Want(0), how: How::Threatened };
    assert_eq!(leverage::judge(Some(&l), &access, &threat).how, How::Pressed);
}

/// Payments to recruits under the table on your watch: his secret and a
/// hold on you, and his own fear; once they come out, he has no standing.
#[test]
fn payments_under_the_table_are_his_secret_until_they_come_out() {
    let (mut w, p, you) = college();
    let (c, id) = booster(&w, p, 1);
    plain(&mut w, id, you, 1.0);
    let mut a = Act::new(&w, RuleId::RecruitInducement, Org::Program(p), Party::Donor(id));
    a.head = Some(you);
    w.infractions.acts.push(a);
    let l = read(&w, None, &c);
    assert!(has(&l, Part::Cost, "on his watch"));
    assert!(has(&l, Part::Cost, "you'd never say a word of it to him"));
    assert!(has(&l, Part::Needs, "if your payments ever came out"));
    // They came out: no standing, nothing left to hide.
    w.infractions.acts.last_mut().unwrap().case = Some(0);
    let l = read(&w, None, &c);
    assert!(has(&l, Part::Case, "your payments to recruits came out"));
    assert!(!has(&l, Part::Cost, "under the table"));
    assert!(l.factors.iter().any(|x| x.part == Part::Case && x.by < 0.0));
}

/// A high school's booster club president: the club's money and what it
/// buys, and his kids on your team.
#[test]
fn a_booster_club_president_needs_you_on_his_kids_side() {
    let w = super::legacy::seat("hs");
    let team = Team::seat(&w).unwrap();
    let c = cast::all(&w, team, Role::ClubPresident).into_iter().next().expect("a booster club president");
    let l = read(&w, None, &c);
    println!("{:#?}", l.factors);
    assert_eq!(l.stake, "the booster club's money and what it buys the team");
    assert!(has(&l, Part::Case, "you run the booster club"));
    assert!(has(&l, Part::Cost, "the booster club's money pays for what the district won't"));
    assert!(has(&l, Part::Needs, "your kids play for him"));
    let m = makeup::makeup(&w, l.him);
    assert!(!l.card(&m).join("\n").contains(['{', '}']));
}

/// Another team's booster has no read with you.
#[test]
fn another_teams_booster_has_no_read() {
    let (w, p, _) = college();
    let other =
        (0..w.programs.len()).find(|&q| q != p && !cast::all(&w, Team::College(q), Role::Booster).is_empty()).unwrap();
    let c = cast::all(&w, Team::College(other), Role::Booster).remove(0);
    assert!(leverage::read(&w, None, Them::Cast(c.r, c.term)).is_none());
}
