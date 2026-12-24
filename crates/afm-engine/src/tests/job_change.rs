//! Sanity check Y1: when a job ends, the desk closes with it. Every seat
//! store has an owner: the old program's mail is filed under it, its Ground
//! and its stories let go; what is yours comes with you. A lead ends when
//! what it is about ends, and one nobody works goes cold.

use crate::calendar::{Date, Weekday};
use crate::positions::Position;
use crate::world::World;
use crate::world::coach::{Employer, Role};
use crate::world::data::Division;
use crate::world::desk::{Answer, DeskOf, Head, Mail};
use crate::world::folk::Team;
use crate::world::ground::leads::{self, End, How, Lead, Record};
use crate::world::ground::{Holder, Memory, Who, people};
use crate::world::stories::TeamKey;
use crate::world::storylines::{self as sl, K, Spot};

fn mail(id: u64, d: Date, answered: bool) -> Mail {
    Mail {
        id,
        date: d,
        minute: 8 * 60,
        head: Head::Memo,
        org: "Athletics".into(),
        org_line: String::new(),
        from: "Your staff".into(),
        role: "Staff".into(),
        to: "Coach".into(),
        subject: format!("Mail {id}"),
        body: vec!["A line.".into()],
        table: Vec::new(),
        attach: Vec::new(),
        sign: String::new(),
        keys: 1,
        about: None,
        answers: vec![Answer { label: "Yes".into(), does: "Says yes.".into(), act: 0, target: 0 }],
        answered: answered.then_some(0),
        answer_by: Some(d.add(5)),
        read: false,
        saved: false,
        loud: 1,
        ids: Vec::new(),
        org_team: None,
        why: Vec::new(),
        count: 0,
        leads: 0,
        if_not: String::new(),
        job: None,
    }
}

fn lead(kid: u32, d: Date) -> Lead {
    Lead {
        kid,
        since: d,
        how: How::Tape,
        from: None,
        tipper: None,
        man: None,
        level: 0,
        said: String::new(),
        height: None,
        forty: None,
        clock: None,
        claim: None,
        projected: false,
        news: Vec::new(),
        word: None,
        dropped: false,
        closed: None,
        again: None,
    }
}

/// Three college players sent back to high school as recruits, two-star
/// juniors with no offer and no commitment.
fn recruits(w: &mut World, prog: usize) -> Vec<u32> {
    let season = w.dates.season;
    let h = (0..w.high_schools.len()).find(|&h| w.high_schools[h].coach.is_some()).expect("a school with a coach");
    let picks: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].college != Some(prog)).take(3).collect();
    let mut kids = Vec::new();
    for &i in &picks {
        let q = &mut w.people[i];
        q.stage = crate::world::Stage::HighSchool;
        q.college = None;
        q.class_of = season + 2;
        q.hs = h;
        q.stars = 2;
        q.cal.signed = None;
        q.cal.commit = None;
        q.cal.offers.clear();
        q.cal.early_offers.clear();
        q.player.age = q.player.age.clamp(16, 17);
        kids.push(q.player.id);
    }
    kids
}

fn other_fbs(w: &World, not: &[usize]) -> usize {
    (0..w.programs.len()).find(|&p| w.programs[p].division == Division::FBS && !not.contains(&p)).unwrap()
}

#[test]
fn a_new_job_files_the_old_desk_and_closes_its_ground() {
    let mut w = super::legacy::seat("college");
    let old = w.seat.and_then(|s| s.program).unwrap();
    let you = w.career.as_ref().unwrap().coach;
    let me = you as u32;
    assert_eq!(w.career.as_ref().unwrap().desk.of, DeskOf::Job(Team::College(old)), "the desk is the job's");
    let d = w.today;
    crate::world::ground::day(&mut w, d);
    assert_eq!(w.ground.seeded, Some((me, old as u32)), "day one read for the job");
    let kids = recruits(&mut w, old);
    let h = w.people[crate::world::scouting::place(&w, kids[0]).unwrap()].hs;
    let coach = people::head_coach_of(&w, h).unwrap();
    // The old job's desk: an unanswered letter and an answered one.
    {
        let desk = &mut w.career.as_mut().unwrap().desk;
        desk.mails.push(mail(1, d, false));
        desk.mails.push(mail(2, d, true));
        desk.through = Some(d.add(-1));
    }
    // The program's stores, and yours.
    leads::add(&mut w, lead(kids[0], d));
    let n = crate::world::ground::news::make(
        &w,
        kids[1],
        crate::world::ground::news::What::Grew(25),
        "Grew.".into(),
        d,
        Some(coach),
        h,
        None,
        1,
    );
    crate::world::ground::news::keep(&mut w, n);
    let g = &mut w.ground;
    g.records.push(Record { who: coach, held: 1, of: 1 });
    g.lists.push((coach, d));
    g.notq.push(kids[2]);
    g.heads.push((h as u32, 1));
    g.set_told(coach, 2);
    g.ups.push((d, coach, 2));
    g.campaign.feb.push((1, 30.0));
    g.campaign.guide.on = true;
    g.finder = 3.0;
    let key = crate::world::ground::key(&[0x7E57, 1]);
    assert!(g.once(key));
    let other = other_fbs(&w, &[old]);
    let man = w.programs[old].oc.or(w.programs[old].dc).map(|c| c as u32);
    for (who, holder) in [
        (coach, Holder::Program(old as u32)),
        (coach, Holder::Coach(me)),
        (Who::Coach(me), Holder::Program(other as u32)),
    ]
    .into_iter()
    .chain(man.map(|m| (coach, Holder::Coach(m))))
    {
        w.ground.entry(who, holder, || Memory::new(who, holder, 40.0, d));
    }
    w.ground.finds.push(crate::world::ground::finds::Find {
        kid: kids[2],
        name: "A find".into(),
        pos: Position::WR,
        school: h as u32,
        class_of: w.dates.season + 2,
        prog: old as u32,
        date: d,
        stars: 2,
        offers: 0,
        top: 0,
        pay: 1.0,
        teller: None,
        tipper: None,
        man: None,
        you: me,
        steps: 0,
        blooms: Vec::new(),
        lost: None,
        setback: None,
    });

    // A move to another program, three days on.
    let d1 = d.add(3);
    w.today = d1;
    crate::world::staff::take_job(&mut w, Employer::College(other), Role::HeadCoach);
    assert_eq!(w.seat.and_then(|s| s.program), Some(other));
    let desk = &w.career.as_ref().unwrap().desk;
    assert_eq!(desk.of, DeskOf::Job(Team::College(other)));
    assert_eq!(desk.of_since, Some(d1));
    assert_eq!(desk.through, Some(d1.add(-1)), "the new desk files from its first day");
    assert_eq!(desk.unread(), 0, "the old job's mail is out of the unread count");
    let m1 = desk.mails.iter().find(|m| m.id == 1).unwrap();
    assert_eq!(m1.job, Some(Team::College(old)));
    assert!(m1.read && m1.answers.is_empty() && m1.answer_by.is_none(), "nothing to answer at a job you left");
    let m2 = desk.mails.iter().find(|m| m.id == 2).unwrap();
    assert_eq!((m2.job, m2.answered, m2.answers.len()), (Some(Team::College(old)), Some(0), 1), "an answer stays");
    // Every program store is empty; yours stay.
    let g = &w.ground;
    assert_eq!(g.seeded, None);
    assert!(g.leads.is_empty() && g.news.is_empty() && g.records.is_empty() && g.lists.is_empty());
    assert!(g.notq.is_empty() && g.heads.is_empty() && g.told.is_empty() && g.ups.is_empty());
    assert!(g.misses.is_empty() && g.men.is_empty() && g.travel.is_empty());
    assert!(g.campaign.feb.is_empty() && g.campaign.guide.on, "the program's campaign goes; your guide stays");
    assert_eq!((g.finds.len(), g.finder), (1, 3.0), "your finds and your name as a finder come with you");
    assert!(g.memories.iter().all(|m| m.holder == Holder::Coach(me) || m.who == Who::Coach(me)));
    assert!(g.get(coach, Holder::Coach(me)).is_some(), "your own tie comes with you");
    assert!(g.get(Who::Coach(me), Holder::Program(other as u32)).is_some(), "what others hold of you stays");
    assert!(!w.ground.clone().once(key), "a moment paid stays paid");
    // The new job reads its own day one, and nothing of the old program's
    // comes back.
    crate::world::ground::day(&mut w, d1);
    assert_eq!(w.ground.seeded, Some((me, other as u32)));
    let olds = crate::world::ground::standing::holders(&w, old);
    assert!(
        !w.ground.memories.iter().any(|m| olds.contains(&m.holder) && m.holder != Holder::Coach(me)),
        "no row held by the old program or its men"
    );

    // A promotion at the same team keeps its desk.
    w.career.as_mut().unwrap().desk.mails.push(mail(3, d1, false));
    crate::world::staff::leave(&mut w, you, "promoted");
    crate::world::staff::hire(&mut w, you, Employer::College(other), Role::HeadCoach);
    let desk = &w.career.as_ref().unwrap().desk;
    assert_eq!((desk.of, desk.of_since), (DeskOf::Job(Team::College(other)), Some(d1)));
    assert!(desk.mails.iter().any(|m| m.id == 3 && m.job.is_none() && !m.read), "the same team's mail stays yours");

    // Fired: out of work, the desk is your own.
    let d2 = d1.add(10);
    w.today = d2;
    crate::world::staff::leave(&mut w, you, "fired");
    let desk = &w.career.as_ref().unwrap().desk;
    assert_eq!((desk.of, desk.of_since), (DeskOf::Nobody, Some(d2)));
    assert!(desk.mails.iter().find(|m| m.id == 3).is_some_and(|m| m.job == Some(Team::College(other)) && m.read));
    assert_eq!(w.ground.seeded, None, "out of work, the Ground lets go too");
    assert!(w.ground.leads.is_empty() && w.ground.news.is_empty());
    // What comes while you're out of work is yours: a new job doesn't take it.
    w.career.as_mut().unwrap().desk.mails.push(mail(4, d2, false));
    let d3 = d2.add(20);
    w.today = d3;
    let third = other_fbs(&w, &[old, other]);
    crate::world::staff::hire(&mut w, you, Employer::College(third), Role::HeadCoach);
    let desk = &w.career.as_ref().unwrap().desk;
    assert_eq!((desk.of, desk.of_since), (DeskOf::Job(Team::College(third)), Some(d3)));
    assert!(desk.mails.iter().any(|m| m.id == 4 && m.job.is_none()));
    crate::world::staff::leave(&mut w, you, "fired");
    let desk = &w.career.as_ref().unwrap().desk;
    assert!(desk.mails.iter().any(|m| m.id == 4 && m.job.is_none()), "out-of-work mail is never a job's");
}

#[test]
fn an_old_save_past_a_job_change_files_what_the_old_job_kept() {
    let mut w = super::legacy::seat("college");
    let old = w.seat.and_then(|s| s.program).unwrap();
    let you = w.career.as_ref().unwrap().coach;
    let d = w.today;
    crate::world::ground::day(&mut w, d);
    let kids = recruits(&mut w, old);
    let d1 = d.add(40);
    w.today = d1;
    let other = other_fbs(&w, &[old]);
    crate::world::staff::take_job(&mut w, Employer::College(other), Role::HeadCoach);
    // As a save from before the job hook kept it: nothing filed, the old
    // job's leads at the new job, no owner on the desk.
    leads::add(&mut w, lead(kids[0], d));
    leads::add(&mut w, lead(kids[1], d1));
    {
        let desk = &mut w.career.as_mut().unwrap().desk;
        desk.mails.push(mail(1, d, false));
        desk.mails.push(mail(2, d1, false));
        desk.of = DeskOf::Unknown;
        desk.of_since = None;
    }
    w.job_after_load();
    let desk = &w.career.as_ref().unwrap().desk;
    assert_eq!(desk.of, DeskOf::Job(Team::College(other)));
    let job = |id| desk.mails.iter().find(|m| m.id == id).and_then(|m| m.job);
    assert_eq!(job(1), Some(Team::College(old)), "the old job's letter is filed under it");
    assert_eq!(job(2), None, "the new job's stays");
    assert!(leads::lead(&w, kids[0]).is_none() && leads::lead(&w, kids[1]).is_some(), "the old job's lead goes");
    // Out of work in an old save: the Ground the job had lets go.
    crate::world::ground::day(&mut w, d1);
    crate::world::staff::leave(&mut w, you, "fired");
    w.ground.seeded = Some((you as u32, other as u32));
    w.career.as_mut().unwrap().desk.of = DeskOf::Unknown;
    w.job_after_load();
    assert_eq!(w.ground.seeded, None);
    assert_eq!(w.career.as_ref().unwrap().desk.of, DeskOf::Nobody);
}

#[test]
fn a_story_whose_only_tie_was_the_team_you_left_lets_you_go() {
    let mut w = super::legacy::seat("nfl");
    let t = w.seat.and_then(|s| s.nfl_team).unwrap();
    let mut qbs: Vec<usize> =
        w.clubs[t].roster.iter().copied().filter(|&i| w.people[i].player.position == Position::QB).collect();
    qbs.extend(w.clubs[t].roster.iter().copied().filter(|i| !qbs.contains(i)).collect::<Vec<_>>());
    let (a, b) = (w.people[qbs[0]].player.id, w.people[qbs[1]].player.id);
    let team = TeamKey::Nfl(t as u16);
    let spot = Spot::new(K::QbBattle, sl::subj(sl::tcode(team), w.year as u64))
        .team(team)
        .lead(sl::Who::Player(a))
        .rival(sl::Who::Player(b))
        .public();
    let id = sl::notice(&mut w, spot).expect("the battle opens");
    assert!(w.storylines.get(id).unwrap().you.is_some(), "your team's battle is yours");
    let other = (0..w.clubs.len())
        .find(|&c| c != t && crate::world::franchise::active_in(&w, c, w.year))
        .expect("another club");
    crate::world::staff::take_job(&mut w, Employer::Nfl(other), Role::OffensiveCoordinator);
    assert_eq!(w.storylines.get(id).unwrap().you, None, "the old team's battle isn't yours now");
    assert!(!sl::view::mine(&w).iter().any(|s| s.id == id));
    // Monday's pass doesn't take it back.
    let mut monday = w.today;
    while monday.weekday() != Weekday::Mon {
        monday = monday.add(1);
    }
    w.today = monday;
    sl::day(&mut w, monday);
    assert!(w.storylines.get(id).is_none_or(|s| s.you.is_none()));
}

#[test]
fn a_lead_ends_with_what_it_is_about_and_one_nobody_works_goes_cold() {
    let mut w = super::legacy::seat("college");
    let prog = w.seat.and_then(|s| s.program).unwrap();
    let d = w.today;
    crate::world::ground::day(&mut w, d);
    let kids = recruits(&mut w, prog);
    let other = other_fbs(&w, &[prog]);
    for &k in &kids {
        leads::add(&mut w, lead(k, d));
    }
    let i0 = crate::world::scouting::place(&w, kids[0]).unwrap();
    let i1 = crate::world::scouting::place(&w, kids[1]).unwrap();
    let why = |w: &World, k: u32| leads::lead(w, k).and_then(|l| l.closed.as_ref().map(|c| c.why));
    // He commits elsewhere: the lead closes, off your board.
    w.people[i0].cal.commit = Some((other, d, false));
    let d1 = d.add(1);
    w.today = d1;
    leads::day(&mut w, d1);
    assert_eq!(why(&w, kids[0]), Some(End::Committed));
    assert_eq!(leads::lead(&w, kids[0]).unwrap().closed.as_ref().unwrap().to, Some(other as u32));
    assert!(!leads::open(&w).iter().any(|l| l.kid == kids[0]));
    assert_eq!(leads::Board::of(&w, prog).unwrap().lead(kids[0]), 0.0, "a closed lead weighs nothing");
    assert!(leads::Board::of(&w, prog).unwrap().lead(kids[2]) > 0.0);
    // He decommits: back on your leads.
    w.people[i0].cal.commit = None;
    leads::day(&mut w, d1);
    assert_eq!(why(&w, kids[0]), None);
    // A fourth star, then a signing, then high school ends.
    w.people[i1].stars = 4;
    leads::day(&mut w, d1);
    assert_eq!(why(&w, kids[1]), Some(End::Rated));
    w.people[i1].cal.signed = Some(crate::world::Signed {
        program: other,
        walk_on: false,
        date: d1,
        early_enrollee: false,
        flipped: false,
        committed: None,
    });
    leads::day(&mut w, d1);
    assert_eq!(why(&w, kids[1]), Some(End::Signed));
    // Your offer moves him to your board.
    w.people[i0].cal.offers.push(prog);
    leads::day(&mut w, d1);
    assert_eq!(why(&w, kids[0]), Some(End::Offered));
    // Nobody works the third for two months: cold, with your man's why.
    let d2 = d.add(leads::COLD_DAYS + 1);
    w.today = d2;
    leads::day(&mut w, d2);
    let c = leads::lead(&w, kids[2]).unwrap().closed.clone().expect("gone cold");
    assert_eq!(c.why, End::Cold);
    assert!(!c.said.is_empty(), "the man says why");
    // News brings him back.
    let n = crate::world::ground::news::make(
        &w,
        kids[2],
        crate::world::ground::news::What::Grew(25),
        "Grew.".into(),
        d2,
        None,
        w.people[crate::world::scouting::place(&w, kids[2]).unwrap()].hs,
        None,
        7,
    );
    let mut back = lead(kids[2], d2);
    back.how = How::Paper;
    back.news = vec![n.key];
    leads::add(&mut w, back);
    assert_eq!(why(&w, kids[2]), None, "new news brings a cold lead back");
    leads::day(&mut w, d2);
    assert_eq!(why(&w, kids[2]), None, "and it counts as work");
    // A look you asked for keeps a lead warm while it waits.
    let d3 = d2.add(leads::COLD_DAYS + 1);
    w.today = d3;
    w.scouting.dept.asks.push((kids[2], crate::world::scouting::Kind::Camp, d2));
    leads::day(&mut w, d3);
    assert_eq!(why(&w, kids[2]), None);
}

#[test]
fn the_cap_never_drops_an_open_lead() {
    let mut w = super::legacy::seat("college");
    let d = w.today;
    // The store doesn't read the kids, so the ids needn't be the small
    // world's people.
    let ids: Vec<u32> = (0..leads::KEPT as u32 + 2).map(|i| 9_000_000 + i).collect();
    for &k in &ids[..leads::KEPT] {
        leads::add(&mut w, lead(k, d));
    }
    // Every lead open: the next one is kept and none goes.
    leads::add(&mut w, lead(ids[leads::KEPT], d));
    assert_eq!(w.ground.leads.len(), leads::KEPT + 1);
    // With a closed one, the closed one goes first.
    let gone = ids[5];
    let k = w.ground.leads.binary_search_by_key(&gone, |l| l.kid).unwrap();
    w.ground.leads[k].closed =
        Some(leads::Closed { why: End::Cold, on: d, at: d, to: None, by: None, said: String::new() });
    leads::add(&mut w, lead(ids[leads::KEPT + 1], d));
    assert_eq!(w.ground.leads.len(), leads::KEPT + 1);
    assert!(leads::lead(&w, gone).is_none());
}
