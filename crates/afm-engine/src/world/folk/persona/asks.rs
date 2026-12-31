//! Asking people to do things (lane N3; `docs/design/live-talks-persona.md`,
//! sections 3.4 and 8.3, question 4).
//!
//! Whether he'll do it comes from his trust in you, his loyalty, his
//! leadership and what it costs or gains him (`willing`): a veteran asked
//! to mentor the kid who'll take his job weighs that, a friend asked to tell
//! on a friend weighs the friendship. When he agrees, the game runs the
//! action by its own rules (`run`), never the AI, and it can go wrong:
//!
//! - **Mentor a young player**: a real mentor tie (`ties::mentor`). The
//!   yearly mentor step then moves the young man's professionalism as any
//!   mentor's does, down as well as up (`ties::mentor_year`).
//! - **Talk to a teammate, calm a teammate**: the game plays the talk
//!   between them from their traits and their friendship. It lands or it
//!   doesn't: the teammate's mood moves (a dated reason, the locker room),
//!   and their friendship grows or strains. He reports back in his own
//!   words, honest or not, by his professionalism, loyalty and trust.
//! - **Recruit a friend, host a recruit**: a real point in your school's
//!   case with the recruit (`case.rs`, the people group), sized by today's
//!   pitch rule with the player as the man making it: how much the recruit's
//!   camp cares about people, how well the player knows him, how well he
//!   sells. An unhappy man sells it badly; a host with little
//!   professionalism can have the night go wrong.
//! - **Keep something quiet**: your secrets with him are marked as asked;
//!   the odds he passes one on are `passes_on`.
//! - **Tell you when something happens**: he's kept as a watcher
//!   (`memory::Watch`); `tells_you` says whether he tells you of a break he
//!   saw. A position coach told to watch a man gets your built line ("tell
//!   me if he's slipping"); told to work with one, "push him".
//!
//! The rest of 8.3 is weighed here and run by its facet lane (a position
//! move by your depth chart, a plan setting by the staff lane): `run` says so in `Ran::done` and changes nothing.
//! Every size here is Claude's (proposed, not confirmed).

use super::Them;
use super::ear::{Act, Confirm};
use super::makeup::{self, Makeup};
use super::memory::Watch;
use super::talk::lead::{self, Power};
use super::talk::leverage::{self, Frame};
use super::terms::{Counter, Give, Request};
use super::wants::Kind;
use super::wants::{Acting, Ran, Willing};
use crate::player::{PlayingTime, Trait};
use crate::world::folk::cast::Role as CastRole;
use crate::world::folk::claims::{Group, Tier};
use crate::world::folk::talks::{self, Reason};
use crate::world::folk::{Team, case, person, roll, ties};
use crate::world::{Stage, World};

/// A score at or over this is a yes; down to `IF` he'll do it for
/// something. Proposed, not confirmed.
pub const YES: f64 = 0.5;
pub const IF: f64 = 0.35;
/// Your own people start here (talk direction item 17): your players, and
/// your staff when you're the head coach. Proposed, not confirmed.
pub const OWN: f64 = 0.75;
/// One of them on his way out, or with his trust in you at the nasty bar
/// (`leverage::NASTY_TRUST`), takes this off. Proposed, not confirmed.
pub const OUT: f64 = 0.4;
/// A portal lean this high is a man on his way out: the bar at which
/// word of his leaving gets out (`college.rs`, the whisper).
pub const OUT_LEAN: f64 = 0.3;
/// Each trait that bears on an ask moves it up to this at its ends (item
/// 16). Proposed, not confirmed.
pub const TRAIT: f64 = 0.15;
/// Six weeks of a high schooler's summer in class take this off his yes to
/// summer school.
pub const HIS_SUMMER: f64 = 0.1;
/// What needing it adds, from the GPA it starts at to the one that puts
/// everything on it. Proposed, not confirmed.
pub const NEEDS_IT: f64 = 0.2;
pub const NEED_FROM: f64 = 2.8;
pub const NEED_ALL: f64 = 2.1;
/// The power between you moves it this much toward the side that decides.
/// Proposed, not confirmed.
pub const POWER: f64 = 0.1;
/// What you put up in the same line: a deal he'd take as it stands, one
/// he'd take with a little more or after a while. Proposed, not confirmed.
pub const PUT_UP: f64 = 0.3;
pub const PUT_UP_NEAR: f64 = 0.15;
/// A coach asked to work his own school's kid for you: the cost before
/// what's in it for him. Proposed, not confirmed.
pub const BETRAY: f64 = 0.3;
/// Asked to give his word he's staying (the bug of 2026-12-12): each tenth
/// of lean past the whisper's bar takes `STAY_LEAN` / 10 off his yes, and a
/// yes takes `STAY_WORD` off his lean for a typical man, more for a loyal
/// one, less for one who isn't. Proposed, not confirmed.
pub const STAY_LEAN: f64 = 0.5;
pub const STAY_WORD: f64 = 0.3;
/// A reporter asked to sit on his own story. Proposed, not confirmed.
pub const STORY: f64 = 0.2;
/// How well he does it (item 17): his trust in you counts this much a
/// point off 0.5, a council seat this much on an ask through his
/// teammates, and past the bar either way he makes it happen or goes
/// through the motions. Proposed, not confirmed.
pub const TRUST_EFFORT: f64 = 0.8;
pub const COUNCIL_STANDING: f64 = 0.05;
pub const EFFORT_BAR: f64 = 0.15;
/// What it does to what he runs: a teammate talk's odds and a pitch's
/// skill (as a share), and a mentor tie's strength (points).
pub const EFFORT_LIFT: f64 = 0.1;
pub const MENTOR_EFFORT: f64 = 8.0;

/// What a yes to more work on his own adds to his hours in an open career
/// (`training::hours`, as a logarithm: 0.3 is a third more), by how well he
/// does it, and what they lose when he lets them go. Proposed, not
/// confirmed.
pub fn own_work(more: bool, how: Effort) -> f64 {
    match how {
        _ if !more => -0.25,
        Effort::Owns => 0.4,
        Effort::Does => 0.3,
        Effort::Motions => 0.12,
    }
}

/// A teammate talk that lands moves the teammate's mood this much (more
/// with the speaker's leadership); one that fails costs this. Proposed, not
/// confirmed.
pub const TALK_UP: f32 = 0.06;
pub const TALK_DOWN: f32 = 0.04;
/// A failed talk strains their friendship this much; one that lands grows
/// it. Proposed, not confirmed.
pub const STRAIN: u8 = 8;
pub const GROW: u8 = 6;
/// A host whose night goes wrong: the recruit's case takes the point
/// floor (`case::POINT_RANGE`'s low end).
pub const BAD_NIGHT: f64 = 0.15;

/// Runs requests.
#[derive(Clone, Copy, Debug, Default)]
pub struct Asks;

fn you(w: &World) -> Option<u32> {
    w.career.as_ref().map(|c| c.coach as u32)
}

/// A coach whose job is with your team (not you).
fn on_your_staff(w: &World, c: usize) -> bool {
    use crate::world::coach::Employer;
    let Some(job) = w.coaches.get(c).and_then(|x| x.job) else { return false };
    let you = w.career.as_ref().map(|x| x.coach);
    you != Some(c)
        && match (Team::seat(w), job.employer) {
            (Some(Team::College(p)), Employer::College(q)) => p == q,
            (Some(Team::Nfl(t)), Employer::Nfl(q)) => t == q,
            (Some(Team::High(h)), Employer::HighSchool(q)) => h == q,
            (Some(Team::Other(f)), Employer::Other(q)) => f == q,
            _ => false,
        }
}

/// His trust in you, 0-1: a stranger's is 0.4.
fn trust(w: &World, i: usize) -> f64 {
    let p = &w.people[i];
    if you(w).is_some_and(|c| c == p.trust_in) { p.trust as f64 } else { 0.4 }
}

fn z(w: &World, i: usize, t: Trait) -> f64 {
    w.people[i].player.personality.traits.z(t)
}

/// A core trait (1-20) as a z score.
fn core(x: f64) -> f64 {
    (x - 10.0) / 10.0
}

/// The kid's a threat to his job: same position, he starts, and the kid is
/// within five points of him or better.
fn threat(w: &World, i: usize, j: usize) -> bool {
    let (a, b) = (&w.people[i], &w.people[j]);
    a.player.position == b.player.position
        && a.last_role == Some(PlayingTime::Starter)
        && b.player.overall() >= a.player.overall() - 5.0
}

/// Whether an ask goes against his own interest (talk direction item 17:
/// a starter asked to change positions, playing hurt): weighed as for anyone,
/// from his trust in you, not from your word as his head coach.
fn against_interest(w: &World, i: usize, ask: &Request) -> bool {
    let p = &w.people[i];
    match *ask {
        Request::Position(_) | Request::PlayHurt | Request::Report => true,
        Request::SpecialTeams => p.last_role == Some(PlayingTime::Starter),
        Request::Mentor(kid) => person(w, kid).is_some_and(|j| threat(w, i, j)),
        _ => false,
    }
}

/// Your own people (talk direction item 17): your players, and your staff
/// when you're the head coach (beside you as an assistant, they're your
/// colleagues).
pub fn own(w: &World, him: Them) -> bool {
    match him {
        Them::Player(id) => person(w, id).is_some_and(|i| makeup::coached_by_you(w, i)),
        _ => makeup::kind(w, him) == Kind::Staff && lead::head_coach(w),
    }
}

/// One of your own on his way out (item 17): a player in the portal or
/// leaning to it past the whisper's bar, a coach who has said yes to
/// another school.
fn on_his_way_out(w: &World, him: Them) -> bool {
    match him {
        Them::Player(id) => person(w, id).is_some_and(|i| {
            let p = &w.people[i];
            p.cal.portal.is_some() || p.cal.lean >= OUT_LEAN
        }),
        Them::Coach(c) => w.ground.staff.courted.iter().any(|x| x.man as usize == c && x.state == 2),
        _ => false,
    }
}

/// His trust in you, 0-1, from the store that keeps it.
fn trust_of(w: &World, him: Them) -> f64 {
    match him {
        Them::Player(id) => person(w, id).map_or(0.4, |i| trust(w, i)),
        _ => makeup::trust(w, him),
    }
}

/// The power between you moves him toward the side that decides (item
/// 16): a man below you leans to yes, one over you to no.
fn power(w: &World, him: Them) -> f64 {
    match lead::power(w, him, leverage::read(w, None, him).as_ref()) {
        Power::Less => POWER,
        Power::Even => 0.0,
        Power::More => -POWER,
    }
}

/// Where his answer starts: your word to your own people, as their head
/// coach (0.75, less on his way out or with the bond broken), or his trust
/// in you and the power between you for anyone else, and for an ask
/// against his own interest.
fn base(w: &World, him: Them, ask: &Request) -> f64 {
    let against = match him {
        Them::Player(id) => person(w, id).is_some_and(|i| against_interest(w, i, ask)),
        _ => false,
    };
    if own(w, him) && !against {
        let broken = trust_of(w, him) <= f64::from(leverage::NASTY_TRUST);
        return OWN - if broken || on_his_way_out(w, him) { OUT } else { 0.0 };
    }
    0.5 + 0.5 * (trust_of(w, him) - 0.5) + power(w, him)
}

/// A coach who works for another college or pro team, asked to work one
/// of his school's kids for you: it's against the man who pays him.
fn works_against_his_school(w: &World, him: Them, ask: &Request) -> bool {
    matches!(ask, Request::Recruit(_) | Request::Host(_) | Request::Steer(_) | Request::Target(_) | Request::Bring(_))
        && makeup::kind(w, him) == Kind::OtherCoach
        && matches!(him, Them::Coach(c) if w.coaches.get(c).is_some_and(|x| x.job.is_some()))
}

/// What the ask weighs for anyone who isn't a player, from his makeup
/// (item 16): each trait up to `TRAIT` at its ends.
fn weighed_on(w: &World, him: Them, ask: &Request) -> f64 {
    let m = makeup::makeup(w, him);
    let z = Makeup::z;
    let (loyal, prof, honest, amb, greed, warm) =
        (z(m.loyalty), z(m.professionalism), z(m.honesty), z(m.ambition), z(m.greed), z(m.warmth));
    let mine = own(w, him);
    // A reporter asked to sit on something sits on his own story.
    let story = matches!(him, Them::Cast(r, _) if r.role == CastRole::Reporter);
    if works_against_his_school(w, him, ask) {
        // A driven man with little loyalty does it for what's in it; a
        // loyal or straight one won't work his own school's kid.
        return -BETRAY + TRAIT * amb + 0.1 * greed - TRAIT * loyal - TRAIT * honest - 0.1 * prof;
    }
    match ask {
        Request::KeepQuiet => TRAIT * loyal + 0.1 * prof - if story { STORY } else { 0.0 },
        Request::TellMe(_)
        | Request::HeadsUp(_)
        | Request::Evaluate(_)
        | Request::Plant(_)
        | Request::FindOut(..)
        | Request::Scout(_)
            if !mine =>
        {
            // Telling you what goes on at his own place costs him there.
            let his_side = matches!(makeup::kind(w, him), Kind::OtherCoach | Kind::Gm | Kind::OtherScout);
            0.1 * warm - if his_side { 0.1 * loyal.max(0.0) } else { 0.0 }
        }
        _ if mine => 0.1 * prof,
        _ => 0.1 * warm - if story { STORY } else { 0.0 },
    }
}

/// How willing he is, as a score: where his answer starts (`base`), then
/// what the ask weighs for a man like him, then what you put up for it in
/// the same line (`put_up`, its worth to him by the deal weighing). None
/// when the man or the kid named isn't there.
fn score(w: &World, him: Them, ask: &Request, put_up: f64) -> Option<f64> {
    let base = base(w, him, ask);
    let Them::Player(id) = him else {
        return Some((base + weighed_on(w, him, ask) + put_up).clamp(0.0, 1.0));
    };
    let i = person(w, id)?;
    let p = &w.people[i];
    let per = &p.player.personality;
    let (lead, prof, loyal, ego, temper, adapt) = (
        z(w, i, Trait::Leadership),
        z(w, i, Trait::Professionalism),
        z(w, i, Trait::Loyalty),
        z(w, i, Trait::Ego),
        z(w, i, Trait::Temper),
        z(w, i, Trait::Adaptability),
    );
    let other = |x: u32| person(w, x);
    let s = match *ask {
        Request::Mentor(kid) => {
            let j = other(kid)?;
            if w.people[j].player.age >= p.player.age {
                return Some(0.0);
            }
            let cost = if threat(w, i, j) { 0.25 * (1.0 + ego.max(0.0)) } else { 0.0 };
            base + TRAIT * lead + 0.12 * prof + 0.08 * loyal - 0.1 * ego - cost
        }
        Request::TalkTo(mate) | Request::Calm(mate) => {
            let j = other(mate)?;
            let tie = ties::between(w, id, mate) as f64 / 100.0;
            let rival = if p.player.position == w.people[j].player.position { 0.1 } else { 0.0 };
            base + TRAIT * lead + 0.15 * tie + 0.05 * prof - 0.08 * ego - rival
        }
        Request::Recruit(_) | Request::Host(_) => {
            // A happy man sells his school; an unhappy one won't.
            base + 0.25 * p.mood as f64 + 0.1 * lead + 0.05 * core(per.love_of_game)
        }
        Request::KeepQuiet => base + 0.1 * loyal + 0.1 * prof,
        Request::TellMe(about) => {
            let tie = about.map_or(0.0, |x| ties::between(w, id, x) as f64 / 100.0);
            base + 0.1 * lead - tie * (0.5 + 0.3 * loyal.max(0.0))
        }
        Request::Position(_) => {
            let role = match p.last_role {
                Some(PlayingTime::Starter) => -0.2,
                Some(PlayingTime::Rotation) => 0.0,
                _ => 0.15,
            };
            base + TRAIT * adapt - TRAIT * ego + role
        }
        Request::SpecialTeams => {
            let star = if p.last_role == Some(PlayingTime::Starter) { 0.1 + 0.15 * ego.max(0.0) } else { 0.0 };
            base + 0.15 * core(per.love_of_game) + 0.1 * core(per.work_ethic) - star
        }
        Request::PlayHurt => {
            let tough = (p.player.attributes.get(crate::attributes::Attr::Toughness) - 60.0) / 30.0;
            base + 0.15 * tough + 0.12 * core(per.competitiveness) - 0.1 * z(w, i, Trait::Greed)
        }
        Request::Weight(_) | Request::Class | Request::OwnWork(_) => {
            base + TRAIT * core(per.work_ethic) + 0.1 * prof + for_himself(p, ask)
        }
        Request::Report => base + TRAIT * prof - TRAIT * z(w, i, Trait::Greed) - 0.05 * temper,
        // Only a man you pay takes less, and that is an offer on his deal
        // (`negotiate::pay_cut`): nobody owes it as a favor.
        Request::PayCut => 0.0,
        Request::Commit | Request::ShutDown | Request::EnrolEarly => base + 0.1 * loyal,
        // His word he's staying: where he leans now, his loyalty and his
        // drive, and what he has from you to stay for, your open word on his
        // playing time by how far he believes it, or the deal in this line,
        // whichever is more (the bug of 2026-12-12: "only if you stay" is a
        // deal, not a threat).
        Request::Stay => {
            let lean = (p.cal.lean - OUT_LEAN).max(0.0);
            let word = PUT_UP * stay_word(w, id);
            base + TRAIT * loyal - 0.1 * z(w, i, Trait::Ambition) - STAY_LEAN * lean + (word - put_up).max(0.0)
        }
        _ => base + 0.1 * prof + 0.05 * core(per.work_ethic),
    };
    Some((s + put_up).clamp(0.0, 1.0))
}

/// A high schooler asked to go to summer school hears it by how much he
/// needs it (2026-12-31): the class that keeps him from playing in the fall
/// or from the NCAA's line is worth his summer, whoever asks; one with good
/// grades does it as a favour to you.
fn for_himself(p: &crate::world::Person, ask: &Request) -> f64 {
    let summer = matches!(ask, Request::OwnWork(s) if crate::training::word::summer_school(s));
    if p.stage != Stage::HighSchool || !summer {
        return 0.0;
    }
    NEEDS_IT * ((NEED_FROM - p.bg.gpa) / (NEED_FROM - NEED_ALL)).clamp(0.0, 1.0) - HIS_SUMMER
}

/// What you put up in the same line, by how he weighs it as a deal (item
/// 16): one he'd take as it stands counts `PUT_UP`, one he'd take with a
/// little more or after a while `PUT_UP_NEAR`, anything less nothing.
pub fn put_up(wd: &super::terms::Weighed) -> f64 {
    use super::terms::Weighed as W;
    match wd {
        W::Yes => PUT_UP,
        W::Counter(_) | W::Later(_) => PUT_UP_NEAR,
        _ => 0.0,
    }
}

/// How well he does what he said yes to (item 17), from his trust in you,
/// how much he works and how straight he is with the job, how close his
/// yes was, and, for an ask that runs through his teammates, his standing
/// with them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effort {
    /// He says yes and goes through the motions.
    Motions,
    /// He does it.
    Does,
    /// He makes it happen.
    Owns,
}

/// An ask he carries out through other men: a teammate, a recruit, the
/// room ("lead the linebackers in the weight room").
fn through_others(ask: &Request) -> bool {
    matches!(ask, Request::TalkTo(_) | Request::Calm(_) | Request::Recruit(_) | Request::Host(_) | Request::Mentor(_))
        || leads_a_group(ask)
}

/// An ask to take a group with him, in your words ("lead the room").
fn leads_a_group(ask: &Request) -> bool {
    let Request::Other(s) = ask else { return false };
    let s = s.to_lowercase();
    ["room", "unit", "guys", "team", "lead", "everyone", "teammates", "group", "the line", "the backs"]
        .iter()
        .any(|x| s.contains(x))
}

/// How well he does it. A keyed read of the world, the same on a reload.
pub fn effort(w: &World, him: Them, ask: &Request) -> Effort {
    let margin = score(w, him, ask, 0.0).unwrap_or(YES) - YES;
    let trust = trust_of(w, him);
    let e = match him {
        Them::Player(id) => {
            let Some(i) = person(w, id) else { return Effort::Does };
            let per = &w.people[i].player.personality;
            let standing = if through_others(ask) {
                TRAIT * z(w, i, Trait::Leadership)
                    + if w.folk.rules.council.contains(&id) { COUNCIL_STANDING } else { 0.0 }
            } else {
                0.0
            };
            TRUST_EFFORT * (trust - 0.5)
                + TRAIT * core(per.work_ethic)
                + 0.1 * z(w, i, Trait::Professionalism)
                + standing
                + 0.5 * margin
        }
        _ => {
            let m = makeup::makeup(w, him);
            TRUST_EFFORT * (trust - 0.5)
                + TRAIT * Makeup::z(m.professionalism)
                + 0.1 * Makeup::z(m.ambition)
                + if through_others(ask) { 0.1 * Makeup::z(m.leadership) } else { 0.0 }
                + 0.5 * margin
        }
    };
    if e >= EFFORT_BAR {
        Effort::Owns
    } else if e <= -EFFORT_BAR {
        Effort::Motions
    } else {
        Effort::Does
    }
}

/// His yes in words for the voice (item 17): what kind of yes it is.
pub fn yes_words(w: &World, him: Them, ask: &Request) -> String {
    match effort(w, him, ask) {
        Effort::Owns if leads_a_group(ask) => "He'll do it, and he'll bring the others with him.".into(),
        Effort::Owns => "He'll do it, and he'll see it through.".into(),
        Effort::Does => "He'll do it.".into(),
        Effort::Motions => "He says yes, but there isn't much behind it.".into(),
    }
}

/// What he'd want for it, when he'd do it for something: a role for a
/// backup, a council seat for a leader, else your word you'll stay; a
/// coach at another school, a job on your staff. None when there's nothing
/// he'd take for it, and then it's a no.
fn price(w: &World, him: Them) -> Option<Counter> {
    let give = match him {
        Them::Player(id) => {
            let i = person(w, id)?;
            let p = &w.people[i];
            if p.last_role != Some(PlayingTime::Starter) {
                Give::Role(1)
            } else if z(w, i, Trait::Leadership) > 0.2 && !w.folk.rules.council.contains(&p.player.id) {
                Give::Council
            } else {
                Give::Stay
            }
        }
        Them::Coach(_) if makeup::kind(w, him) == Kind::OtherCoach => Give::StaffJob(None),
        _ => return None,
    };
    // As he'd say it: the bare "a real role" was on his card as what he
    // says, and came back as "is that a real role for me?" (the talks
    // audit, 2026-11-16).
    Some(Counter {
        asks: vec![format!("He'll do it if he gets {} for it", give.words())],
        gives: vec![give],
        terms: vec![],
        why: None,
    })
}

/// The odds he passes on something you asked him to keep quiet (10.3):
/// a loyal, professional man who trusts you keeps it; an ego talks.
pub fn passes_on(w: &World, him: Them) -> f64 {
    let Them::Player(id) = him else { return 0.25 };
    let Some(i) = person(w, id) else { return 0.25 };
    (0.35 - 0.2 * z(w, i, Trait::Loyalty) - 0.15 * z(w, i, Trait::Professionalism) + 0.1 * z(w, i, Trait::Ego)
        - 0.5 * (trust(w, i) - 0.5))
        .clamp(0.03, 0.8)
}

/// Whether a watcher who was there tells you of a break he saw (N1's
/// unseen breaks read it): his trust in you against his friendship with the
/// man, by his loyalty. A keyed draw, the same on a reload.
pub fn tells_you(w: &World, player: u32, there: &[u32], day: crate::calendar::Date) -> Option<Them> {
    w.folk.live.persona.watch.iter().find_map(|x| {
        let Them::Player(id) = x.by else { return None };
        if !there.contains(&id) || x.about.is_some_and(|a| a != player) || x.day > day {
            return None;
        }
        let i = person(w, id)?;
        let tie = ties::between(w, id, player) as f64 / 100.0;
        let odds = (0.3 + 0.4 * trust(w, i) - tie * (0.5 + 0.3 * z(w, i, Trait::Loyalty).max(0.0))).clamp(0.02, 0.9);
        (roll(w, 0x7E11 ^ day.0 as u64 ^ (player as u64) << 20, id as u64) < odds).then_some(x.by)
    })
}

/// Whether the game asks you to confirm an act before it does anything
/// (question 4): an offer, a decision, and a request that spends your
/// money, time, staff or a man's health, or changes his role or the plan.
/// A promise counts the moment you say it; a favour asked of goodwill
/// (mentor, talk to, keep quiet, tell me) runs when he agrees.
pub fn confirm(act: &Act) -> Option<Confirm> {
    match act {
        Act::Offer(o) => Some(Confirm::Offer(o.clone())),
        Act::Decision(d) => Some(Confirm::Decision(*d)),
        Act::Request(r) if costs_you(r) => Some(Confirm::Request(r.clone())),
        _ => None,
    }
}

/// Whether an ask is about one man by name (a teammate to mentor, a
/// recruit to host, a prospect to look into). Put to a whole room, the man
/// who answers for it takes it on himself, at his own price and on your
/// confirm; any other ask is the room's, with no price, no confirm and
/// nothing of his own run (`talk::Conversation`).
pub fn names_a_man(r: &Request) -> bool {
    matches!(
        r,
        Request::Mentor(_)
            | Request::TalkTo(_)
            | Request::Recruit(_)
            | Request::Host(_)
            | Request::Steer(_)
            | Request::NotOurDivision(_)
            | Request::Scout(_)
            | Request::FindOut(..)
            | Request::Evaluate(_)
            | Request::Plant(_)
            | Request::Target(_)
            | Request::WorkWith(_)
            | Request::SecondOpinion(_)
            | Request::Clear(_)
            | Request::Waiver(_)
            | Request::Appeal(_)
            | Request::Calm(_)
            | Request::Bring(_)
            | Request::TellMe(Some(_))
            | Request::HeadsUp(Some(_))
    )
}

/// A request that does something to your team or your money once he says
/// yes. One he keeps himself, special teams and playing hurt too, is his
/// word the moment he gives it (`work_word`).
pub fn costs_you(r: &Request) -> bool {
    matches!(
        r,
        Request::Position(_)
            | Request::GradesHold(_)
            | Request::PayCut
            | Request::Plan(_)
            | Request::Target(_)
            | Request::Scout(_)
            | Request::FindOut(..)
            | Request::Plant(_)
            | Request::Hire(_)
            | Request::Money(_)
            | Request::Time
            | Request::Fund
            | Request::SelfReport
            | Request::Waiver(_)
            | Request::Appeal(_)
            | Request::Steer(_)
            | Request::TakeOffer
            | Request::NotOurDivision(_)
            | Request::SecondOpinion(_)
            | Request::Clear(_)
    )
}

impl Confirm {
    /// The confirm card's line.
    pub fn words(&self) -> String {
        match self {
            Confirm::Offer(o) if !o.words.is_empty() => format!("Make the offer: {}", o.words),
            Confirm::Offer(o) => {
                let mut v: Vec<String> = o.gives.iter().map(|g| g.words()).collect();
                v.extend(o.terms.iter().map(|u| u.words()));
                format!("Make the offer: {}", v.join(", "))
            }
            Confirm::Decision(d) => format!("Go ahead: {}", decision_words(*d)),
            Confirm::Request(r) | Confirm::RequestOf(_, r) => format!("Ask him: {}", request_words(r)),
            Confirm::Action(a) => a.card.clone(),
        }
    }
}

/// A decision in words for the confirm card.
pub fn decision_words(d: super::terms::Decision) -> String {
    use super::terms::Decision as D;
    match d {
        D::Benched => "bench him".into(),
        D::Starting => "start him".into(),
        D::Suspended => "suspend him".into(),
        D::Cut => "cut him".into(),
        D::Traded => "trade him".into(),
        D::OfferPulled => "pull the offer".into(),
        D::CoachLetGo => "let the coach go".into(),
        D::Redshirt => "redshirt him".into(),
        D::PositionMoved(p) => format!(
            "move him to {}",
            crate::world::folk::claims::words::spot(
                crate::positions::Position::ALL[p as usize % crate::positions::POSITION_COUNT]
            )
        ),
    }
}

/// A request in words for the confirm card, read against your world: a
/// money ask names the bar you put up when it's on the table, the bar a
/// yes holds you to (`asked::on_table`, read at your level: a class rank
/// is college only).
pub fn request_words_in(w: &crate::world::World, r: &Request) -> String {
    use crate::world::folk::{Team, asked};
    if let (Request::Money(s), Some(team)) = (r, Team::seat(w)) {
        let what = super::office::asks::money_kind(asked::strip_goal(s)).words();
        return match asked::on_table(w, team, &asked::Case::read_in(w, team, s)).bar {
            Some(g) => format!("find {what}, and you're held to {}", asked::bar_words(g)),
            None => format!("find {what}"),
        };
    }
    request_words(r)
}

/// A request in words for the confirm card and the voice.
pub fn request_words(r: &Request) -> String {
    match r {
        Request::Mentor(_) => "take a young player under his wing".into(),
        Request::TalkTo(_) => "talk to a teammate for you".into(),
        Request::Recruit(_) => "recruit a friend".into(),
        Request::Host(_) => "host a recruit".into(),
        Request::KeepQuiet => "keep it between you".into(),
        Request::Stay => "give his word he's staying".into(),
        Request::Position(p) => format!(
            "move to {}",
            crate::world::folk::claims::words::spot(
                crate::positions::Position::ALL[*p as usize % crate::positions::POSITION_COUNT]
            )
        ),
        Request::SpecialTeams => "play special teams".into(),
        Request::Weight(_) => "make weight".into(),
        Request::Class => "go to class".into(),
        Request::TellMe(_) => "tell you when something happens".into(),
        Request::Report => "report to camp".into(),
        Request::PayCut => "take a pay cut".into(),
        Request::PlayHurt => "play through it".into(),
        Request::Commit => "commit".into(),
        Request::ShutDown => "shut his recruitment down".into(),
        Request::EnrolEarly => "enrol early".into(),
        Request::Calm(_) => "calm a teammate down".into(),
        Request::Plan(k) => format!("set the game plan: {k}"),
        Request::WorkWith(_) => "work with a player".into(),
        Request::FindOut(..) => "find something out about a prospect".into(),
        Request::Evaluate(_) => "give you his read on a player".into(),
        Request::Whiteboard => "go up to the whiteboard".into(),
        Request::Plant(_) => "let word out that you like a prospect".into(),
        Request::SecondOpinion(_) => "get an outside specialist's opinion".into(),
        Request::Clear(_) => "clear him to play sooner".into(),
        Request::Money(s) => {
            format!("find {}", super::office::asks::money_kind(crate::world::folk::asked::strip_goal(s)).words())
        }
        Request::Hire(_) => "find the money for a hire".into(),
        Request::Time => "give you more time".into(),
        Request::Backing => "back you with the big booster".into(),
        Request::Fund => "put more into the collective".into(),
        Request::Bring(None) => "bring his recruits with him".into(),
        Request::Bring(Some(_)) => "bring a recruit with him".into(),
        Request::GradesHold(s) => {
            let (games, you) = crate::world::folk::grades_rule::from_words(s);
            format!(
                "hold the players behind in class out of {} until they're caught up, {}",
                if games >= 2 { "practice and games" } else { "practice" },
                if you { "with the coach deciding who sits" } else { "with academic support deciding who sits" }
            )
        }
        Request::Steer(_) => "steer a kid your way".into(),
        Request::TakeOffer => "take your offer to his client".into(),
        Request::HoldOff => "hold off for now".into(),
        Request::GiveNumber => "give you his number".into(),
        Request::HeadsUp(_) => "give you a heads-up first".into(),
        Request::NotOurDivision(_) => "keep a player out of your division".into(),
        Request::Scout(_) => "get a look at a player".into(),
        Request::Target(_) => "go after a recruit".into(),
        Request::BackOff => "back off".into(),
        Request::SelfReport => "report it to the NCAA".into(),
        Request::RulesQuestion => "go through the rules with you".into(),
        Request::Waiver(_) => "file a waiver for a player".into(),
        Request::Appeal(_) => "file an appeal for a player".into(),
        Request::OwnWork(s) | Request::Other(s) => of_him(s),
    }
}

impl Asks {
    /// A teammate talk the game plays between them: whether it lands, from
    /// the speaker's leadership, their friendship, the teammate's
    /// coachability and how hot or proud he runs. A keyed draw.
    fn talk_lands(w: &World, i: usize, j: usize, calm: bool, lift: f64) -> bool {
        let (a, b) = (&w.people[i], &w.people[j]);
        let tie = ties::between(w, a.player.id, b.player.id) as f64 / 100.0;
        let temper = z(w, j, Trait::Temper);
        let odds =
            0.35 + 0.25 * z(w, i, Trait::Leadership) + 0.2 * tie + 0.15 * core(b.player.personality.coachability)
                - if calm { 0.25 } else { 0.15 } * temper
                - 0.1 * z(w, j, Trait::Ego)
                + if w.folk.rules.council.contains(&a.player.id) { 0.05 } else { 0.0 }
                + lift;
        roll(w, 0x7A1C ^ w.today.0 as u64 ^ (b.player.id as u64) << 24, a.player.id as u64) < odds.clamp(0.05, 0.95)
    }

    /// He reports a talk that went badly as it went: by his
    /// professionalism, loyalty and trust in you.
    fn honest(w: &World, i: usize) -> bool {
        let odds =
            0.5 + 0.25 * z(w, i, Trait::Professionalism) + 0.2 * z(w, i, Trait::Loyalty) + 0.5 * (trust(w, i) - 0.5);
        roll(w, 0x40E5 ^ w.today.0 as u64, w.people[i].player.id as u64) < odds.clamp(0.1, 0.95)
    }

    /// A point a player makes to a recruit for your school: today's pitch
    /// rule (`case::RATE` x skill x (care x (0.3 + 0.7 x proof) - CLEAR)),
    /// with the player's own skill and how well he knows the recruit as the
    /// proof.
    fn pitch(w: &World, i: usize, r: usize, host: bool, lift: f64) -> f64 {
        let p = &w.people[i];
        let t = &p.player.personality.traits;
        let skill = ((0.6 + 0.04 * (t.leadership as f64 - 10.0) + 0.03 * (t.aura as f64 - 10.0)) * (1.0 + lift))
            .clamp(0.3, 1.5);
        let tie = ties::between(w, p.player.id, w.people[r].player.id);
        let mut proof = if tie >= 45 {
            Tier::Strong
        } else if tie >= 15 || p.hs == w.people[r].hs {
            Tier::Fair
        } else {
            Tier::Weak
        };
        if p.mood < 0.0 {
            proof = match proof {
                Tier::Elite => Tier::Strong,
                Tier::Strong => Tier::Fair,
                _ => Tier::Weak,
            };
        }
        let ear = crate::world::folk::pulls::deciding_ear(w, r);
        let care = crate::world::folk::claims::group_cares(&w.people[r], ear)[Group::People as usize] as f64;
        let lean = case::RATE * skill * (care * (0.3 + 0.7 * proof.value() as f64) - case::CLEAR);
        let lean = if host { lean * 0.75 } else { lean };
        if host {
            let bad = (BAD_NIGHT - 0.1 * z(w, i, Trait::Professionalism)).max(0.02);
            if roll(w, 0x4057 ^ w.today.0 as u64 ^ (r as u64) << 20, p.player.id as u64) < bad {
                return case::POINT_RANGE.0 as f64;
            }
        }
        lean.clamp(case::POINT_RANGE.0 as f64, case::POINT_RANGE.1 as f64)
    }
}

impl Asks {
    /// Whether he'll do it with what you put up in the same line counted
    /// (item 16, `put_up`). Everyone is weighed: your own people from your
    /// word as their head coach, anyone else from his trust, the power
    /// between you and what's in it, a coach at another school too. When
    /// the rules decide (an official, the league's or the NCAA's people),
    /// no ask moves them.
    pub fn willing_given(&self, w: &World, him: Them, ask: &Request, put_up: f64) -> Willing {
        if leverage::read(w, None, him).is_some_and(|l| l.frame == Frame::Rules) {
            return Willing::No;
        }
        let Some(s) = score(w, him, ask, put_up) else { return Willing::No };
        if s >= YES {
            return Willing::Yes;
        }
        if s < IF {
            return Willing::No;
        }
        // Nothing he'd take for it (your own staff only get here on their
        // way out or with the bond broken): a no.
        price(w, him).map_or(Willing::No, Willing::If)
    }
}

impl Acting for Asks {
    fn willing(&self, w: &World, him: Them, ask: &Request) -> Willing {
        self.willing_given(w, him, ask, 0.0)
    }

    fn willing_given(&self, w: &World, him: Them, ask: &Request, put_up: f64) -> Willing {
        Asks::willing_given(self, w, him, ask, put_up)
    }

    fn run(&self, w: &mut World, him: Them, ask: &Request) -> Ran {
        let mut ran = Ran { honest: true, ..Ran::default() };
        let today = w.today;
        // How well he does it (item 17), read before anything changes.
        let how = effort(w, him, ask);
        let lift = match how {
            Effort::Owns => EFFORT_LIFT,
            Effort::Does => 0.0,
            Effort::Motions => -EFFORT_LIFT,
        };
        match (him, ask) {
            (Them::Player(id), Request::Mentor(kid)) => {
                let Some(i) = person(w, id) else { return ran };
                let strength = (40.0
                    + 2.0 * (w.people[i].player.personality.traits.leadership as f64 - 10.0)
                    + MENTOR_EFFORT * lift / EFFORT_LIFT)
                    .clamp(20.0, 70.0);
                ties::mentor(w, id, *kid, strength as u8);
                ties::bond(w, id, *kid, 5);
                let kid_name = person(w, *kid).map_or_else(|| "the kid".into(), |j| w.people[j].name.clone());
                ran.done.push(format!("{} mentors {kid_name}.", w.people[i].name));
                ran.report.push("I'll take him under my wing.".into());
            }
            (Them::Player(id), Request::TalkTo(mate) | Request::Calm(mate)) => {
                let (Some(i), Some(j)) = (person(w, id), person(w, *mate)) else { return ran };
                let calm = matches!(ask, Request::Calm(_));
                let lands = Self::talk_lands(w, i, j, calm, lift);
                let (a, b) = (w.people[i].name.clone(), w.people[j].name.clone());
                if lands {
                    let up = TALK_UP * (1.0 + z(w, i, Trait::Leadership).max(0.0) as f32);
                    talks::mood_event(w, *mate, Reason::Room, up);
                    ties::bond(w, id, *mate, GROW);
                    ran.done.push(format!("{a} talked to {b}. It helped."));
                    ran.report.push("We talked. He heard me.".into());
                } else {
                    talks::mood_event(w, *mate, Reason::Room, -TALK_DOWN);
                    ties::strain(w, id, *mate, STRAIN);
                    ran.done.push(format!("{a} talked to {b}. It went badly."));
                    ran.honest = Self::honest(w, i);
                    ran.report.push(if ran.honest {
                        "Honestly? It didn't go well. He didn't want to hear it from me.".into()
                    } else {
                        "We're good, coach. He's fine.".into()
                    });
                }
            }
            (Them::Player(id), Request::Recruit(rid) | Request::Host(rid)) => {
                let (Some(i), Some(r)) = (person(w, id), person(w, *rid)) else { return ran };
                let Some(Team::College(j)) = Team::seat(w) else { return ran };
                if w.people[r].stage != Stage::HighSchool && w.people[r].cal.portal.is_none() {
                    return ran;
                }
                let host = matches!(ask, Request::Host(_));
                let lean = Self::pitch(w, i, r, host, lift) as f32;
                let moved = case::case_mut(w, r, j).add(Group::People, lean, 1.0, today);
                let (a, b) = (w.people[i].name.clone(), w.people[r].name.clone());
                ran.done.push(if lean < 0.0 {
                    format!("{a} {} {b}. It hurt your case.", if host { "hosted" } else { "talked to" })
                } else if moved > 0.0 {
                    format!("{a} {} {b}. It helped your case.", if host { "hosted" } else { "talked to" })
                } else {
                    format!("{a} {} {b}. It added nothing new.", if host { "hosted" } else { "talked to" })
                });
                ran.honest = lean >= 0.0 || Self::honest(w, i);
                ran.report.push(if lean >= 0.0 || !ran.honest {
                    "He liked it here. I told him how it is.".into()
                } else {
                    "It got out of hand. I'm sorry, coach.".into()
                });
            }
            // His word he's staying: his lean to leave drops by what his word
            // is worth, and the reason goes on his lean's history.
            (Them::Player(id), Request::Stay) => {
                let Some(i) = person(w, id) else { return ran };
                let name = w.people[i].name.clone();
                if w.people[i].cal.portal.is_some() {
                    ran.done
                        .push(format!("{name} says he's staying, but his name is in the portal until he pulls it."));
                    ran.report.push("I'm staying, Coach.".into());
                    return ran;
                }
                let f = 1.0 - STAY_WORD * (1.0 + 0.5 * z(w, i, Trait::Loyalty)).clamp(0.5, 1.5);
                let p = &mut w.people[i];
                if p.cal.lean > 0.0 {
                    p.cal.lean *= f;
                    p.cal.lean_events.push((today, "gave his head coach his word he's staying", f));
                }
                ran.done.push(format!("{name} gave you his word he's staying."));
                ran.report.push("I'm staying, Coach.".into());
            }
            // "Promise me one thing": he said yes before you said what.
            (_, Request::Other(s) | Request::OwnWork(s)) if says_nothing(s) => {
                ran.done.push("He said yes, but you haven't told him to what yet.".into());
            }
            // His word on his own work: real sessions every week, done or
            // skipped by who he is, and your staff keeps count
            // (`training::word`).
            // A man holding out who agreed to report ends it today.
            (Them::Player(id), Request::Report)
                if person(w, id).is_some_and(|i| super::negotiate::acts::holding(w, i).is_some()) =>
            {
                let i = person(w, id).expect("checked above");
                ran.done.extend(super::negotiate::acts::reports(w, i));
                ran.report.push("I'll be there, Coach.".into());
            }
            (Them::Player(id), ask) if !work_word(w, id, ask).is_empty() => {
                let on = work_word(w, id, ask);
                use crate::training::word::On;
                let says = match on[..] {
                    [On::Hurt] => "If they clear me, I'm playing.",
                    _ if on.iter().all(|x| x.school() || x.with_team()) => "I'll be there, Coach.",
                    _ => "I'll put the time in.",
                };
                for on in on {
                    ran.done.extend(crate::training::word::give(w, id, on, how));
                }
                ran.report.push(says.into());
            }
            // He agreed to something there is nothing to hold him to: summer
            // school in his last year here, playing on a broken leg.
            (Them::Player(id), ask) if moot(w, id, ask).is_some() => ran.done.extend(moot(w, id, ask)),
            (_, Request::KeepQuiet) => {
                for s in w.folk.live.persona.secrets.iter_mut().filter(|s| s.yours && s.to == him && !s.out) {
                    s.asked_quiet = true;
                }
                ran.done.push("He said he'd keep it between you.".into());
                ran.report.push("It stays with me.".into());
            }
            // A coach you're hiring gave you his word to bring his
            // recruits (talk direction item 20): kept until he's hired,
            // when his push counts on each kid (`his_word`). A driven,
            // disloyal man may start now, and his school can find out.
            (Them::Coach(c), Request::Bring(_)) if !on_your_staff(w, c) => {
                ran.done.push("He gave you his word to bring them. It counts once he's on your staff.".into());
                ran.done.extend(super::his_word::give(w, c, ask, false));
                ran.report.push("They'll come if I'm coming.".into());
            }
            (Them::Coach(_), Request::Bring(_)) => {
                ran.done
                    .push("He's on your staff already: the kids who followed him came the day he was hired.".into());
            }
            // Any other word from a coach at another school runs nothing on
            // its own; made a deal's condition, it's kept and judged
            // (`his_word`, item 18).
            (Them::Coach(c), other) if !on_your_staff(w, c) => ran.done.push(not_run(other)),
            (Them::Coach(_), Request::TellMe(Some(pid))) => {
                talks::set_line(w, *pid, Some(talks::Line::Watch));
                ran.done.push("Your position coach will tell you if he's slipping.".into());
            }
            // His read is said in the line itself (`evaluate::words`).
            (Them::Coach(_), Request::Evaluate(pid)) => {
                let name = person(w, *pid).map_or_else(|| "the player".into(), |j| w.people[j].name.clone());
                ran.done.push(format!("He gave you his read on {name}."));
            }
            (Them::Coach(_), Request::WorkWith(pid)) => {
                talks::set_line(w, *pid, Some(talks::Line::Push));
                ran.done.push("Your position coach will push him.".into());
            }
            (_, Request::TellMe(about)) => {
                w.folk.live.persona.watch.retain(|x| !(x.by == him && x.about == *about));
                w.folk.live.persona.watch.push(Watch { by: him, about: *about, day: today });
                ran.done.push("He'll tell you when something happens.".into());
                ran.report.push("I'll let you know.".into());
            }
            // Nothing the game runs: the ask is his word, and the card says
            // where the real thing is made, or that nothing holds him to it
            // (talk replies item 13: the catch-all "He agreed to ..." ran
            // nothing).
            (_, other) => {
                ran.done.push(not_run(other));
                // Your own people: how well he does it.
                if own(w, him) {
                    ran.done.push(effort_words(how).into());
                }
            }
        }
        ran
    }
}

/// A man whose word on his own work you can hold him to: your player, or a
/// recruit, whose summer school reaches you through his counselor.
fn works(w: &World, id: u32) -> Option<usize> {
    person(w, id).filter(|&i| own(w, Them::Player(id)) || crate::training::word::recruited(w, i))
}

/// What he gave you his word to work on, when the ask is work of his own
/// (`training::word::all`).
fn work_word(w: &World, id: u32, ask: &Request) -> Vec<crate::training::word::On> {
    works(w, id).map_or_else(Vec::new, |i| crate::training::word::all(w, i, ask))
}

fn moot(w: &World, id: u32, ask: &Request) -> Option<String> {
    let i = works(w, id)?;
    crate::training::word::moot(w, i, ask)
}

/// An ask with nothing in it yet: "promise me one thing", "do me a favor".
fn says_nothing(ask: &str) -> bool {
    const FILLER: [&str; 24] = [
        "promise",
        "me",
        "you",
        "one",
        "a",
        "thing",
        "something",
        "do",
        "favor",
        "favour",
        "give",
        "your",
        "word",
        "just",
        "this",
        "that",
        "for",
        "only",
        "if",
        "can",
        "need",
        "i",
        "on",
        "it",
    ];
    // Lowered only to match words.
    let low = ask.to_lowercase();
    let mut words = low.split(|c: char| !c.is_alphanumeric()).filter(|x| !x.is_empty()).peekable();
    words.peek().is_some() && words.all(|x| FILLER.contains(&x))
}

/// What you asked him in your own words, told of him: "work on your hands"
/// is "work on his hands", and you ("me", "my") are "you".
fn of_him(ask: &str) -> String {
    let turned = |x: &str| {
        Some(match x {
            "your" => "his",
            "yours" => "his",
            "yourself" => "himself",
            "you're" => "he's",
            "you'll" => "he'll",
            "you've" => "he's",
            "my" => "your",
            "me" => "you",
            _ => return None,
        })
    };
    let mut out = String::with_capacity(ask.len());
    for part in ask.split_inclusive(|c: char| !(c.is_alphanumeric() || c == '\'')) {
        let word = part.trim_end_matches(|c: char| !(c.is_alphanumeric() || c == '\''));
        out.push_str(turned(word).unwrap_or(word));
        out.push_str(&part[word.len()..]);
    }
    out
}

/// Whether what he'd want for an ask is already among what you put up in
/// the line: the same kind of thing, and for a coach any job's terms
/// (money, years, a title, the play-calling) are the job.
pub fn covered(g: &Give, put: &[Give]) -> bool {
    let job = |x: &Give| matches!(x, Give::StaffJob(_) | Give::Money(_) | Give::Years(_) | Give::Title | Give::Calling);
    put.iter()
        .any(|x| std::mem::discriminant(x) == std::mem::discriminant(g) || (matches!(g, Give::StaffJob(_)) && job(x)))
}

/// How well he does it, for the card's "what happened".
pub fn effort_words(e: Effort) -> &'static str {
    match e {
        Effort::Owns => "He'll make it happen.",
        Effort::Does => "He'll do it.",
        Effort::Motions => "He'll go through the motions.",
    }
}

/// Why an ask that he agreed to runs nothing here (talk replies item 13):
/// where the screens make the real thing, or that nothing in the game
/// holds him to it. The game's side runs the asks a screen can make
/// (`afm-game`, `persona::actions::of_request`) before this.
pub fn not_run(r: &Request) -> String {
    let what = request_words(r);
    match r {
        Request::Position(_) => format!("He agreed to {what}. The move itself is made on his practice plan."),
        Request::SpecialTeams => {
            format!("He agreed to {what}. His spot on a unit is set on the depth chart's special teams boards.")
        }
        Request::Weight(_) => format!("He agreed to {what}. His target is set on his practice plan."),
        Request::Target(_) => format!("He agreed to {what}. The recruit goes on your board from the recruiting desk."),
        _ => format!("He gave you his word to {what}. Nothing in the game holds him to it."),
    }
}

/// His belief in your best open word on his playing time, 0 for none: what
/// he has from you to stay for when you ask his word he's staying.
pub fn stay_word(w: &World, id: u32) -> f64 {
    w.folk
        .promises
        .iter()
        .filter(|p| p.to == talks::PromiseTo::Player(id) && p.kept.is_none())
        .filter(|p| crate::world::folk::promise::playing_time(p.kind))
        .map(|p| f64::from(p.belief))
        .fold(0.0, f64::max)
}

/// His answer to "give me your word you're staying", with his reasons, for
/// the voice: what he leans to, his trust in you and your word to him.
/// Empty for any other ask.
pub fn stay_why(w: &World, him: Them, ask: &Request, wl: &Willing) -> Vec<String> {
    let (Request::Stay, Them::Player(id)) = (ask, him) else { return Vec::new() };
    let Some(i) = person(w, id) else { return Vec::new() };
    let p = &w.people[i];
    let word = stay_word(w, id) > 0.0;
    match wl {
        Willing::Yes => vec![if word {
            "He gives you his word he's staying: with your word on his playing time, it's a deal he'll take.".into()
        } else {
            "He gives you his word he's staying.".into()
        }],
        // A counter says what he'd want for it.
        Willing::If(_) => Vec::new(),
        Willing::No | Willing::Later(_) => {
            let why = if p.cal.portal.is_some() {
                "his name is already in the portal"
            } else if p.cal.lean >= OUT_LEAN {
                "he's been weighing the portal and isn't ready to close that door"
            } else if trust(w, i) <= f64::from(leverage::NASTY_TRUST) {
                "he doesn't trust your word enough to give you his"
            } else {
                "he won't tie himself down with a promise yet"
            };
            vec![format!(
                "He won't give you his word he's staying yet: {why}.{}",
                if word { " Your word on his playing time counts with him all the same." } else { "" }
            )]
        }
    }
}
