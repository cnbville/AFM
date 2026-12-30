//! Leverage for everyone else (lane LV9, `docs/design/leverage.md`, "Lane
//! LV9: everyone else"): every kind of person no other lane holds reads
//! what he holds in a talk. A graduate assistant in his last year holds a
//! weak hand and asks for nothing; a junior up for a full-time job is after
//! his first one; the trainer's medical call is the rules'; a strength
//! coach is on the line in your first weeks unless he came with you; a
//! candidate out of work needs the job; a high school coach holds his
//! players; a peer is a peer; officials and compliance speak for the rules;
//! a prospect reads the boards and a fair challenge hits home; a feeder
//! coach holds the boys he sends up; another school hiring you holds the
//! job; a reporter is left to the press's lane.

use super::legacy::seat;
use crate::world::coach::{Employer, Group, Junior, Post, Role};
use crate::world::folk::cast::{self, CastRef, Role as CastRole};
use crate::world::folk::persona::Them;
use crate::world::folk::persona::coaching;
use crate::world::folk::persona::ear::{Hit, How, Item};
use crate::world::folk::persona::makeup;
use crate::world::folk::persona::office::{asks, rules};
use crate::world::folk::persona::talk::leverage::{self, Decides, Frame, Hand, Leverage, Respect};
use crate::world::folk::persona::wants::{Kind as WhoKind, WantKind};
use crate::world::folk::scene::{self, Kind, Scene};
use crate::world::folk::{Team, facts, staffing, takeover};
use crate::world::people::{self, Who};
use crate::world::{DraftRead, Stage, World};

fn read(w: &World, s: Option<&Scene>, him: Them) -> Leverage {
    leverage::read(w, s, him).unwrap_or_else(|| panic!("a {:?} has a read", makeup::kind(w, him)))
}

fn card_of(w: &World, l: &Leverage) -> String {
    l.card(&makeup::makeup(w, l.him)).join(" | ")
}

fn has(l: &Leverage, words: &str) -> bool {
    l.factors.iter().any(|f| f.words.contains(words))
}

fn cast_of(w: &World, team: Team, role: CastRole) -> Them {
    let r = CastRef::new(team, role, 0);
    Them::Cast(r, cast::get(w, r).term)
}

/// A coach free to take a post: one out of work, else an assistant at
/// another team let go for the test.
fn spare(w: &mut World) -> usize {
    let me = makeup::your_coach(w).unwrap();
    let team = Team::seat(w).unwrap();
    let free = |w: &World, c: usize| c != me && !staffing::my_junior(w, c) && !coaching::interviewing(w, c);
    if let Some(c) = (0..w.coaches.len()).find(|&c| free(w, c) && w.coaches[c].job.is_none()) {
        return c;
    }
    let c = (0..w.coaches.len())
        .find(|&c| {
            free(w, c)
                && w.coaches[c]
                    .job
                    .is_some_and(|j| j.role != Role::HeadCoach && Team::from_employer(j.employer) != team)
        })
        .expect("an assistant at another team");
    w.coaches[c].job = None;
    c
}

/// A coach made a junior on your staff in his second season.
fn junior(w: &mut World, post: Post, group: Group) -> usize {
    let team = Team::seat(w).unwrap();
    let c = spare(w);
    w.coaches[c].junior = Some(Junior { employer: team.employer(), post, group, since: w.year - 1, until: None });
    c
}

/// An interview with him for `role` on your staff, open on your desk.
fn interview(w: &mut World, c: usize, role: Role) -> Scene {
    let mut s = Scene::new(Kind::Interview, w.today, "An interview");
    s.a = c as u64;
    s.b = staffing::role_code(role);
    s.team = Team::seat(w);
    let id = scene::add(w, s);
    w.folk.scenes.iter().find(|x| x.id == id).unwrap().clone()
}

#[test]
fn a_graduate_assistant_in_his_last_year_holds_a_weak_hand() {
    let mut w = seat("college");
    let c = junior(&mut w, Post::GradAssistant, Group::Specialists);
    // The least known of the young coaches: nobody's talking about him.
    w.coaches[c].reputation = 0.0;
    let him = Them::Coach(c);
    assert_eq!(makeup::kind(&w, him), WhoKind::Staff);
    let l = read(&w, None, him);
    assert_eq!((l.frame, l.decides, l.on_the_line), (Frame::Job, Decides::You, false));
    assert_eq!(l.hand, Hand::Weak, "{:?}", l.factors);
    let card = card_of(&w, &l);
    assert!(
        card.contains(
            "What rides on this for you: your post here as a graduate assistant, and your next step: a full-time job, and he decides it"
        ),
        "{card}"
    );
    assert!(card.contains("young coaches line up for posts like yours as a graduate assistant"), "{card}");
    assert!(card.contains("your post is year to year, so letting you go costs him nothing"), "{card}");
    assert!(card.contains("your two years as a graduate assistant run out after this season"), "{card}");
    assert!(card.contains("You're in no position to push for anything"), "{card}");
    // A weak hand asks for nothing, not even a raise.
    assert!(asks::his_gives(&w, him, WantKind::Money).is_empty());
    assert_eq!(leverage::respect(&w, him), Respect::Deep);

    // An analyst the young coaches' world talks about isn't weak: he can
    // still ask for a raise.
    let a = junior(&mut w, Post::Analyst, Group::QB);
    w.coaches[a].reputation = 20.0;
    let l = read(&w, None, Them::Coach(a));
    assert!(has(&l, "one of the young coaches people talk about"), "{:?}", l.factors);
    assert!(!has(&l, "your two years as a graduate assistant"), "{:?}", l.factors);
    assert_ne!(l.hand, Hand::Weak, "{:?}", l.factors);
    if staffing::junior_salary(&w, a).is_some() {
        assert!(!asks::his_gives(&w, Them::Coach(a), WantKind::Money).is_empty());
    }
}

#[test]
fn a_junior_up_for_a_full_time_job_is_after_his_first_one() {
    let mut w = seat("college");
    let c = junior(&mut w, Post::QualityControl, Group::LB);
    let s = interview(&mut w, c, Role::PositionCoach(Group::LB));
    let l = read(&w, Some(&s), Them::Coach(c));
    assert_eq!((l.frame, l.decides, l.on_the_line), (Frame::After, Decides::You, true));
    let card = card_of(&w, &l);
    assert!(card.contains("job on his staff: your first full-time job, and he decides it"), "{card}");
    assert!(card.contains("you know his system and his players already"), "{card}");
    // The read finds the interview on its own too (his wants and asks read
    // it without the scene).
    assert!(read(&w, None, Them::Coach(c)).on_the_line);
}

#[test]
fn support_staff_read_their_job_and_the_rules() {
    let mut w = seat("college");
    let team = Team::seat(&w).unwrap();
    let Team::College(p) = team else { unreachable!() };
    let me = makeup::your_coach(&w).unwrap();
    let (year, today) = (w.year, w.today);

    // The trainer: the medical call is his and the doctors' by rule.
    let trainer = cast_of(&w, team, CastRole::Trainer);
    assert_eq!(makeup::kind(&w, trainer), WhoKind::Staff);
    let l = read(&w, None, trainer);
    assert_eq!((l.frame, l.decides), (Frame::Rules, Decides::Rules));
    let card = card_of(&w, &l);
    assert!(card.contains("the rules decide it, not him"), "{card}");
    assert!(card.contains("a coach can't overrule a medical hold"), "{card}");
    assert!(card.contains("This is the rules' call"), "{card}");
    assert_eq!(leverage::respect(&w, trainer), Respect::Deep);
    // A week off he asks for a man who can play is yours to decide: no
    // medical hold comes into it (2026-12-30: told "He plays", he answered
    // that the call was medical).
    let mut ask = Scene::new(Kind::Proposal, w.today, "Your trainer wants a player rested");
    (ask.b, ask.c) = (w.people[0].player.id as u64, 2);
    let l = read(&w, Some(&ask), trainer);
    assert_eq!((l.frame, l.decides), (Frame::After, Decides::You));
    let card = card_of(&w, &l);
    assert!(card.contains("the week off you're asking the coach for") && card.contains("he decides it"), "{card}");
    assert!(!card.contains("can't overrule"), "{card}");

    // Academic support works the eligibility rules for the athletic
    // department; communications answers above you.
    let l = read(&w, None, cast_of(&w, team, CastRole::Academic));
    assert_eq!(l.frame, Frame::Rules);
    assert!(has(&l, "you answer to the athletic department, not to him"), "{:?}", l.factors);
    let l = read(&w, None, cast_of(&w, team, CastRole::Comms));
    assert_eq!((l.frame, l.decides), (Frame::Job, Decides::Above));

    // The strength coach in your first weeks: the last head coach's man.
    let other = (0..w.coaches.len()).find(|&c| c != me).unwrap();
    {
        let st = &mut people::support_mut(&mut w, Who::Prog(p)).strength;
        if st.name.is_empty() {
            st.name = "Dale Hurst".into();
            st.rating = 10;
            st.since = year - 3;
        }
        st.coach = Some(other);
    }
    let t = w.folk.takeover.get_or_insert_with(takeover::Takeover::default);
    t.team = Some(team);
    t.started = Some(today);
    let strength = cast_of(&w, team, CastRole::Strength);
    let l = read(&w, None, strength);
    assert!(l.on_the_line, "{:?}", l.factors);
    assert!(has(&l, "a new head coach usually brings his own man"), "{:?}", l.factors);
    assert!(card_of(&w, &l).contains("What rides on this for you: your job, and he decides it"));
    // The man who came with you is yours.
    people::support_mut(&mut w, Who::Prog(p)).strength.coach = Some(me);
    let l = read(&w, None, strength);
    assert!(!l.on_the_line);
    assert!(has(&l, "you came here with him: you're his man"), "{:?}", l.factors);
}

#[test]
fn a_candidate_out_of_work_needs_the_job() {
    let mut w = seat("college");
    let team = Team::seat(&w).unwrap();
    let me = makeup::your_coach(&w).unwrap();
    let free = spare(&mut w);
    w.coaches[free].junior = None;
    let s = interview(&mut w, free, Role::DefensiveCoordinator);
    let him = Them::Coach(free);
    assert_eq!(makeup::kind(&w, him), WhoKind::OtherCoach);
    let l = read(&w, Some(&s), him);
    assert_eq!((l.frame, l.decides, l.on_the_line), (Frame::After, Decides::Both, true));
    assert_ne!(l.hand, Hand::Strong, "{:?}", l.factors);
    let card = card_of(&w, &l);
    assert!(
        card.contains(
            "What rides on this for you: the defensive coordinator job on his staff, and it takes both of you"
        ),
        "{card}"
    );
    assert!(card.contains("you're out of work, and this is a job"), "{card}");
    // He talks to the head coach he'd work for.
    assert_eq!(leverage::respect(&w, him), Respect::Deep);
    if l.hand == Hand::Weak {
        assert!(l.wants_share() < 1.0);
        assert!(card.contains("You need this more than he needs you, and you know it"), "{card}");
    }

    // A graduate assistant at another school would be taking his first
    // full-time job.
    let ga = spare(&mut w);
    let elsewhere = (0..w.programs.len()).find(|&q| Team::College(q) != team).unwrap();
    let year = w.year;
    w.coaches[ga].junior = Some(Junior {
        employer: Employer::College(elsewhere),
        post: Post::GradAssistant,
        group: Group::DB,
        since: year,
        until: None,
    });
    interview(&mut w, ga, Role::PositionCoach(Group::DB));
    let l = read(&w, None, Them::Coach(ga));
    assert!(has(&l, "you're a graduate assistant at"), "{:?}", l.factors);
    assert!(has(&l, "this would be your first full-time job"), "{:?}", l.factors);
    assert!(!has(&l, "you're out of work"), "{:?}", l.factors);

    // A coordinator with a job of his own doesn't need yours.
    let hired = (0..w.coaches.len())
        .find(|&c| {
            c != me
                && w.coaches[c].job.is_some_and(|j| {
                    matches!(j.employer, Employer::College(_)) && Team::from_employer(j.employer) != team
                })
        })
        .expect("a coach at another school");
    interview(&mut w, hired, Role::DefensiveCoordinator);
    let l = read(&w, None, Them::Coach(hired));
    assert_eq!(l.frame, Frame::After);
    assert!(has(&l, "you have a job of your own: you don't need this one"), "{:?}", l.factors);
}

#[test]
fn a_high_school_coach_holds_his_players() {
    let mut w = seat("college");
    let (c, h) = (0..w.coaches.len())
        .find_map(|c| match w.coaches[c].job {
            Some(j) if j.role == Role::HeadCoach => match j.employer {
                Employer::HighSchool(h) => Some((c, h)),
                _ => None,
            },
            _ => None,
        })
        .expect("a high school head coach");
    let him = Them::Coach(c);
    assert_eq!(makeup::kind(&w, him), WhoKind::HsCoach);
    let kids = Team::High(h).roster(&w);
    for &k in &kids {
        w.people[k].stars = 2;
    }
    let l = read(&w, None, him);
    assert_eq!((l.frame, l.on_the_line), (Frame::Holds, false));
    assert!(has(&l, "you have no player most colleges are after right now"), "{:?}", l.factors);
    let card = card_of(&w, &l);
    assert!(
        card.contains(
            "What rides on this for you: your players' recruitment, and your players and their families decide it, and your word counts with them"
        ),
        "{card}"
    );
    assert_eq!(leverage::respect(&w, him), Respect::Deep);
    // A blue chip on his roster is something every college wants.
    if let Some(&k) = kids.first() {
        w.people[k].stars = 4;
        let l = read(&w, None, him);
        assert!(has(&l, "is one every school wants"), "{:?}", l.factors);
        assert!(card_of(&w, &l).contains("What you hold, as it stands"));
    }
}

#[test]
fn coaches_elsewhere_read_as_peers() {
    let mut w = seat("college");
    let team = Team::seat(&w).unwrap();
    let me = makeup::your_coach(&w).unwrap();
    let c = (0..w.coaches.len())
        .find(|&c| {
            c != me
                && w.coaches[c].job.is_some_and(|j| {
                    j.role == Role::HeadCoach
                        && matches!(j.employer, Employer::College(_))
                        && Team::from_employer(j.employer) != team
                })
        })
        .expect("a head coach at another school");
    w.coaches[c].reputation = w.coaches[me].reputation + 5.0;
    let him = Them::Coach(c);
    assert_eq!(makeup::kind(&w, him), WhoKind::OtherCoach);
    let l = read(&w, None, him);
    assert_eq!((l.frame, l.decides, l.on_the_line), (Frame::Peer, Decides::Him, false));
    assert!(has(&l, "your name in the game is bigger than his"), "{:?}", l.factors);
    let stance = l.stance(&makeup::makeup(&w, him));
    match l.hand {
        Hand::Strong => assert!(stance.contains("You're the bigger name of the two"), "{stance}"),
        Hand::Even => assert_eq!(stance, "You talk as equals"),
        Hand::Weak => panic!("the bigger name reads weak: {:?}", l.factors),
    }
    assert_eq!(leverage::respect(&w, him), Respect::Professional);
    // On a reference call, his word on a man you'd hire is his to give.
    let s = Scene::new(Kind::Reference, w.today, "A reference call");
    let l = read(&w, Some(&s), him);
    assert!(card_of(&w, &l).contains("your word on a coach you know, given as fairly as you would, and you decide it"));

    // When you're an assistant, a coach beside you on the staff: the head
    // coach decides both your standings.
    let other = facts::assistants(&w, team).into_iter().map(|x| x.0).find(|&x| x != me).expect("an assistant");
    w.coaches[me].job.as_mut().unwrap().role = Role::OffensiveCoordinator;
    let l = read(&w, None, Them::Coach(other));
    assert_eq!((l.frame, l.decides), (Frame::Job, Decides::Above));
    assert!(card_of(&w, &l).contains("your standing on the staff beside him, and it's decided above him"));
}

#[test]
fn officials_and_compliance_speak_for_the_rules() {
    let w = seat("college");
    let team = Team::seat(&w).unwrap();
    let official = Them::Drawn(WhoKind::Official, 7);
    let l = read(&w, None, official);
    assert_eq!((l.frame, l.decides, l.hand), (Frame::Rules, Decides::Rules, Hand::Strong));
    let card = card_of(&w, &l);
    assert!(
        card.contains("What rides on this for you: the call on the field, and the rules decide it, not him"),
        "{card}"
    );
    assert!(card.contains("the conference's coordinator of officials"), "{card}");
    assert!(card.contains("unsportsmanlike conduct, 15 yards"), "{card}");
    assert!(card.contains("This is the rules' call"), "{card}");
    // Nothing of his is against him: a doubt stays a doubt.
    let doubt = Hit { on: official, item: Item::Pride, how: How::Doubted };
    assert_eq!(leverage::judge(Some(&l), &[], &doubt).how, How::Doubted);

    let compliance = rules::director(&w, team).expect("a college's compliance director");
    let l = read(&w, None, compliance);
    assert_eq!((l.frame, l.decides), (Frame::Rules, Decides::Rules));
    assert!(has(&l, "you answer to the athletic director and the rules, not to him"), "{:?}", l.factors);
    assert_eq!(leverage::respect(&w, compliance), Respect::Professional);
}

#[test]
fn a_prospect_reads_where_the_boards_have_him() {
    let mut w = seat("nfl");
    // A young man who has declared for the draft.
    if !w.people.iter().any(|p| matches!(p.stage, Stage::College | Stage::HighSchool)) {
        w.add_class_aged(21);
    }
    let i = (0..w.people.len())
        .find(|&i| matches!(w.people[i].stage, Stage::College | Stage::HighSchool) && w.people[i].cal.portal.is_none())
        .expect("a young player");
    w.people[i].stage = Stage::Declared;
    let id = w.people[i].player.id;
    let him = Them::Player(id);
    assert_eq!(makeup::kind(&w, him), WhoKind::Prospect);
    w.people[i].cal.draft_read = Some(DraftRead { grade: 80.0, score: 80.0, round: 1 });
    let l = read(&w, None, him);
    assert_eq!((l.frame, l.hand, l.on_the_line), (Frame::After, Hand::Strong, false));
    let m = makeup::makeup(&w, him);
    assert!(l.card(&m).join(" | ").contains("the boards have you going in the first round"));
    assert!(l.stance(&m).starts_with("You know you're wanted"));

    // Undrafted on the boards, at his combine interview: a fair challenge
    // on him hits home.
    w.people[i].cal.draft_read = None;
    let mut s = Scene::new(Kind::CombineTalk, w.today, "Combine interview");
    s.a = id as u64;
    let l = read(&w, Some(&s), him);
    assert_eq!((l.case, l.hand, l.on_the_line), (Hand::Weak, Hand::Weak, true));
    let card = card_of(&w, &l);
    assert!(
        card.contains(
            "What rides on this for you: where his club takes you in the draft, and his club decides it in its draft room"
        ),
        "{card}"
    );
    assert!(card.contains("You need this more than he needs you, and you know it"), "{card}");
    let doubt = Hit { on: him, item: Item::Pride, how: How::Doubted };
    assert_eq!(leverage::judge(Some(&l), &[], &doubt).how, How::Pressed);
    assert_eq!(leverage::respect(&w, him), Respect::Deep);
}

#[test]
fn a_scout_and_a_school_hiring_you_hold_what_you_want() {
    let w = seat("college");
    let team = Team::seat(&w).unwrap();
    let scout = Them::ProScout(0);
    assert_eq!(makeup::kind(&w, scout), WhoKind::OtherScout);
    let l = read(&w, None, scout);
    assert_eq!(l.frame, Frame::Holds);
    assert!(card_of(&w, &l).contains(
        "his players' place on your club's board, and your club's room decides it, and your read counts there"
    ));
    assert_eq!(leverage::respect(&w, scout), Respect::Professional);

    let other = (0..w.programs.len()).find(|&q| Team::College(q) != team && w.programs[q].plays(w.year)).unwrap();
    let ad = cast_of(&w, Team::College(other), CastRole::AthleticDirector);
    assert_eq!(makeup::kind(&w, ad), WhoKind::Outside);
    let l = read(&w, None, ad);
    assert_eq!((l.frame, l.decides), (Frame::Holds, Decides::Both));
    assert!(card_of(&w, &l).contains(
        "What rides on this for you: your head coaching job: whether he's your man, and it takes both of you"
    ));
    assert!(has(&l, "he has a job, so he doesn't need yours"), "{:?}", l.factors);

    // A reporter on your beat is the press's read (lane LV8), not this
    // lane's; another school's trainer has no read.
    assert!(leverage::read(&w, None, cast_of(&w, team, CastRole::Reporter)).is_some_and(|l| leverage::press::is(&l)));
    assert!(leverage::read(&w, None, cast_of(&w, Team::College(other), CastRole::Trainer)).is_none());
}

#[test]
fn a_feeder_coach_and_a_college_coach_calling_a_high_school_coach() {
    let mut w = seat("hs");
    let team = Team::seat(&w).unwrap();
    let feeder = cast_of(&w, team, CastRole::Feeder);
    assert_eq!(makeup::kind(&w, feeder), WhoKind::Circle);
    let l = read(&w, None, feeder);
    assert_eq!(l.frame, Frame::Holds);
    assert!(card_of(&w, &l).contains("What rides on this for you: the boys you send up to his program"));
    assert_eq!(leverage::respect(&w, feeder), Respect::Deep);

    // A college coach calls you about a kid: his shot at him, the kid and
    // his family decide, and he defers to you.
    if !w.people.iter().any(|p| p.stage == Stage::HighSchool) {
        w.add_class_aged(17);
    }
    let i = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).unwrap();
    let (c, p) = (0..w.coaches.len())
        .find_map(|c| match w.coaches[c].job.map(|j| j.employer) {
            Some(Employer::College(p)) => Some((c, p)),
            _ => None,
        })
        .expect("a college coach");
    let mut s = Scene::new(Kind::CollegeCall, w.today, "A college calls");
    s.a = w.people[i].player.id as u64;
    s.b = p as u64;
    let him = Them::Coach(c);
    assert_eq!(makeup::kind(&w, him), WhoKind::OtherCoach);
    let l = read(&w, Some(&s), him);
    assert_eq!((l.frame, l.on_the_line), (Frame::After, true));
    let card = card_of(&w, &l);
    let kid = w.people[i].name.clone();
    assert!(
        card.contains(&format!(
            "What rides on this for you: your shot at {kid}, and the kid and his family decide it, and his high school coach's word counts with them"
        )),
        "{card}"
    );
    assert_eq!(leverage::respect(&w, him), Respect::Deep);
}

#[test]
fn a_coach_on_your_staff_keeps_his_own_read() {
    // LV1's read is untouched: a full-time assistant stands on his job.
    let w = seat("college");
    let team = Team::seat(&w).unwrap();
    let me = makeup::your_coach(&w).unwrap();
    let c = facts::assistants(&w, team).into_iter().map(|x| x.0).find(|&x| x != me).expect("an assistant");
    let l = read(&w, None, Them::Coach(c));
    assert_eq!((l.frame, l.decides), (Frame::Job, Decides::You));
    assert!(l.stake == "your job" || l.stake.starts_with("your standing on his staff"), "{}", l.stake);
}
