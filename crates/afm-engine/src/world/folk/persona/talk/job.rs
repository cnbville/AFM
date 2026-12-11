//! The job he's up for (talk direction lane TD2, items 11 to 13, agreed by
//! Cain 2026-12-10): a candidate in an interview for your staff knows the
//! job he's interviewing for, knows you as the head coach who'd hire him,
//! and wants what this job gives him, not what his job today does. Before
//! this his card said "a job on his staff" and "a peer, not your boss",
//! so Kentucky's receivers coach, up for offensive coordinator, talked
//! about the receivers room (Cain's interview, `docs/design/talk-direction.md`).
//!
//! Every read here is one the hiring talks already weigh him by
//! (`hiring::weigh`): the step up the ladder and to your program, who calls
//! the plays, the job's pay against his own, a move for his family (lane
//! CL7's household), so what he says he wants is what decides his answer.
//! Only facts he'd know himself reach the words: no number but your team's
//! record. Every word and band is Claude's (proposed, not confirmed).

use super::super::Them;
use super::super::wants::WantKind;
use crate::world::World;
use crate::world::coach::{Employer, Group, Role};
use crate::world::folk::scene::Kind as SceneKind;
use crate::world::folk::{Team, coach_life, facts, hiring, staffing};

/// A step this far up the ladder or to a bigger program, in standing
/// (hiring's: one rung 0.2), reads as one. Proposed, not confirmed.
pub const STEP_UP: f64 = 0.1;

/// The job's going pay against his own: this far over reads as a raise,
/// this far under as a cut. Proposed, not confirmed.
pub const RAISE: f64 = 1.15;
pub const CUT: f64 = 0.95;

/// The job's pay against what he makes now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pay {
    Raise,
    About,
    Cut,
    /// He has no pay now: out of work.
    Back,
}

/// A move the job means for his family.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Move {
    /// Where they live now: his team's town, else the state.
    pub from: String,
    pub wife: bool,
    /// His children living at home.
    pub kids: usize,
    /// The oldest at home in high school, by age (14-17).
    pub teen: Option<i32>,
    /// Children who don't live with him: a move takes him farther from them.
    pub away: bool,
}

/// What he has now, against the job.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Now {
    /// A full-time job: its role and team.
    Job(Role, Team),
    /// A graduate assistant's, analyst's or quality-control post.
    Post,
    /// Out of work since the season that year.
    Out(i32),
    /// Never had a job in the game.
    None,
}

/// The job he's interviewing for, read against him.
#[derive(Clone, Debug, PartialEq)]
pub struct Job {
    pub coach: usize,
    pub role: Role,
    /// Your team: the job's.
    pub team: Team,
    pub now: Now,
    /// Rungs up the ladder (position coach 0, coordinator 1, head coach 2).
    pub rungs: f64,
    /// The whole step in standing: the rung and the program.
    pub step: f64,
    /// A coordinator's job, and he has never been one (or a head coach).
    pub first_coordinator: bool,
    /// Who calls the side's plays: Some(true) he would, Some(false) you
    /// call them yourself; None for a job that calls none.
    pub calls: Option<bool>,
    pub pay: Pay,
    pub moves: Option<Move>,
    /// The job brings him home: to the state he's from.
    pub home: Option<String>,
    /// He's on your staff already: your junior or one of your coaches.
    pub yours: bool,
    /// A high school coach with players of his.
    pub players: bool,
    /// A coordinator's job at a college or a club: he can ask to bring his
    /// own people (an assistant he picks, hiring's `PROMISE_ASSISTANT`).
    pub brings: bool,
}

/// The open interview with him, if any: the role it's for.
pub fn role_of(w: &World, c: usize) -> Option<Role> {
    w.folk
        .scenes
        .iter()
        .find(|s| s.kind == SceneKind::Interview && !s.done && s.a == c as u64)
        .map(|s| staffing::role_from(s.b))
}

/// The job, for anyone across from you who is interviewing for it.
pub fn of_them(w: &World, him: Them) -> Option<Job> {
    match him {
        Them::Coach(c) => of(w, c),
        _ => None,
    }
}

/// The job he's interviewing for, read against him.
pub fn of(w: &World, c: usize) -> Option<Job> {
    let role = role_of(w, c)?;
    let team = Team::seat(w)?;
    let co = w.coaches.get(c)?;
    let now = match (co.job, co.junior_now()) {
        (Some(j), _) => Now::Job(j.role, Team::from_employer(j.employer)),
        (None, Some(_)) => Now::Post,
        (None, None) => co.history.last().map_or(Now::None, |s| Now::Out(s.to)),
    };
    let rung_now = match now {
        Now::Job(r, _) => hiring::rung(Some(r), hiring::title_of(w, c), false),
        Now::Post => hiring::rung(None, None, true),
        Now::Out(_) => co.history.last().map_or(-0.3, |s| hiring::rung(Some(s.role), None, false)),
        Now::None => hiring::rung(None, None, false),
    };
    let rungs = hiring::rung(Some(role), None, false) - rung_now;
    let coordinator = matches!(role, Role::OffensiveCoordinator | Role::DefensiveCoordinator);
    let was = |r: Role| matches!(r, Role::OffensiveCoordinator | Role::DefensiveCoordinator | Role::HeadCoach);
    let first_coordinator =
        coordinator && !co.job.is_some_and(|j| was(j.role)) && !co.history.iter().any(|s| was(s.role));
    let you = w.career.as_ref().and_then(|k| w.coaches.get(k.coach)).and_then(|y| y.yours);
    let calls = match role {
        Role::OffensiveCoordinator => Some(!you.is_some_and(|y| y.calls_offense)),
        Role::DefensiveCoordinator => Some(!you.is_some_and(|y| y.calls_defense)),
        _ => None,
    };
    let paid = hiring::pay_now(w, c);
    let going = crate::world::staff::salary(w, team.employer(), role);
    let pay = if paid <= 0.0 {
        Pay::Back
    } else if going >= RAISE * paid {
        Pay::Raise
    } else if going >= CUT * paid {
        Pay::About
    } else {
        Pay::Cut
    };
    let there = coach_life::family_state(w, team.employer(), w.year);
    let h = coach_life::household(w, c);
    let moved = there.is_some() && h.state.is_some() && there != h.state;
    let moves = moved.then(|| {
        let from = match co.job {
            Some(j) => town(w, j.employer),
            None => None,
        }
        .or_else(|| h.state.and_then(|s| w.states.get(s)).map(|s| facts::state_name(&s.code).to_string()))
        .unwrap_or_default();
        let at_home: Vec<i32> = h.kids.iter().filter(|&&b| h.at_home(b, w.year)).map(|&b| w.year - b).collect();
        let teen = at_home.iter().copied().filter(|a| (14..=17).contains(a)).max();
        let away = !h.married && !h.with_him && h.kids.iter().any(|&b| (0..=17).contains(&(w.year - b)));
        Move { from, wife: h.married, kids: at_home.len(), teen, away }
    });
    let home = (moved && co.home_state.is_some() && co.home_state == there)
        .then(|| there.and_then(|s| w.states.get(s)).map(|s| facts::state_name(&s.code).to_string()))
        .flatten();
    let yours = super::super::makeup::kind(w, Them::Coach(c)) == super::super::wants::Kind::Staff;
    let players = super::super::makeup::kind(w, Them::Coach(c)) == super::super::wants::Kind::HsCoach
        && !super::super::coaching::his_players(w, c).is_empty();
    let brings = coordinator && matches!(team, Team::College(_) | Team::Nfl(_));
    Some(Job {
        coach: c,
        role,
        team,
        now,
        rungs,
        step: hiring::step(w, c, role, 0),
        first_coordinator,
        calls,
        pay,
        moves,
        home,
        yours,
        players,
        brings,
    })
}

/// The town a team plays in: a college's city, a high school's town, an
/// NFL club's city in this era.
fn town(w: &World, e: Employer) -> Option<String> {
    match e {
        Employer::College(p) => w.programs.get(p).map(|x| x.city.clone()).filter(|x| !x.is_empty()),
        Employer::HighSchool(h) => w.high_schools.get(h).map(|x| x.town.clone()).filter(|x| !x.is_empty()),
        Employer::Nfl(t) => crate::world::franchise::era_in(w, t, w.year).map(|x| x.city.to_string()),
        Employer::Other(_) => None,
    }
}

/// "four", "three": a small count in words.
fn count(n: usize) -> String {
    match n {
        1 => "one".into(),
        2 => "two".into(),
        3 => "three".into(),
        4 => "four".into(),
        5 => "five".into(),
        n => n.to_string(),
    }
}

impl Job {
    /// "the offensive coordinator job".
    pub fn words(&self) -> String {
        format!("the {} job", self.role.name())
    }

    /// The job in a question's few words: "the coordinator job", "the
    /// receivers job".
    pub fn short(&self) -> String {
        match self.role {
            Role::OffensiveCoordinator | Role::DefensiveCoordinator => "the coordinator job".into(),
            Role::PositionCoach(Group::Specialists) => "the special teams job".into(),
            Role::PositionCoach(g) => format!("the {} job", g.name()),
            Role::HeadCoach => "the job".into(),
        }
    }

    /// The side of the ball the job runs or coaches, if one.
    pub fn side(&self) -> Option<&'static str> {
        self.role.offense().map(|o| if o { "offense" } else { "defense" })
    }

    /// What the job is to him on the ladder, in the second person: "your
    /// first as a coordinator", "the same job at a bigger program".
    pub fn step_words(&self) -> String {
        let to_college = matches!(self.team, Team::College(_) | Team::Nfl(_));
        match self.now {
            Now::Post => "your first full-time job".into(),
            Now::None => "your first job in the game".into(),
            Now::Out(y) => format!("a way back in: you've been out of work since the {y} season"),
            _ if self.first_coordinator => "your first as a coordinator".into(),
            Now::Job(_, Team::High(_)) if to_college => {
                if matches!(self.team, Team::Nfl(_)) {
                    "a job in the NFL, out of high school ball".into()
                } else {
                    "a college job, the step up from high school ball".into()
                }
            }
            Now::Job(..) if self.rungs >= 0.75 => "a step up the ladder from the job you have now".into(),
            Now::Job(..) if self.rungs <= -0.75 && self.step >= STEP_UP => {
                "a bigger program, though a rung down from the job you have now".into()
            }
            Now::Job(..) if self.rungs <= -0.75 => "a step down from the job you have now".into(),
            Now::Job(r, _) if r == self.role && self.step >= STEP_UP => "the same job at a bigger program".into(),
            Now::Job(r, _) if r == self.role && self.step <= -STEP_UP => "the same job at a smaller program".into(),
            Now::Job(..) if self.step >= STEP_UP => "a step up from the job you have now".into(),
            Now::Job(..) if self.step <= -STEP_UP => "a step down from the job you have now".into(),
            Now::Job(..) => "about the job you have now, at a program like yours".into(),
        }
    }

    /// Who'd call the side's plays, in the second person.
    fn calls_words(&self) -> Option<String> {
        let side = self.side()?;
        Some(match self.calls? {
            true => format!("you'd call the plays and run the {side}"),
            false => format!("he calls the {side}'s plays himself"),
        })
    }

    /// The job's pay against his own, in the second person.
    fn pay_words(&self) -> String {
        match self.pay {
            Pay::Raise => "it pays more than you make now".into(),
            Pay::About => "it pays about what you make now".into(),
            Pay::Cut => "the going rate for it is less than you make now".into(),
            Pay::Back => "a paycheck again".into(),
        }
    }

    /// The move, in the second person: "a move from Lexington with three
    /// kids at home, one of them a junior in high school".
    fn move_words(&self) -> Option<String> {
        let m = self.moves.as_ref()?;
        let mut out = format!("a move from {}", m.from);
        if m.kids > 0 {
            out += &format!(" with {} {} at home", count(m.kids), if m.kids == 1 { "child" } else { "kids" });
            if let Some(a) = m.teen {
                let one = if m.kids == 1 { "" } else { "one of them " };
                out += &match a {
                    17 => format!(", {one}a senior in high school"),
                    16 => format!(", {one}a junior in high school"),
                    15 => format!(", {one}a sophomore in high school"),
                    _ => format!(", {}starting high school in the fall", if m.kids == 1 { "" } else { "one " }),
                };
            }
        } else if m.wife {
            out += ", and your wife's life is there";
        } else if m.away {
            out += ", farther from your children";
        } else {
            return None;
        }
        if let Some(h) = &self.home {
            out += &format!(": it would bring you home to {h}");
        }
        Some(out)
    }

    /// A want of his, in the second person, read against the job (item 12):
    /// None for a want this job doesn't touch, which drops for the talk.
    pub fn want(&self, w: &World, k: WantKind) -> Option<String> {
        Some(match k {
            WantKind::Career => match self.calls {
                Some(true) if self.first_coordinator => {
                    format!("{}: {}, and you want to call plays", self.words(), self.step_words())
                }
                _ => format!("{}: {}", self.words(), self.step_words()),
            },
            WantKind::Scheme => match self.calls_words() {
                Some(x) => format!("your say in the {}: {x}", self.side().unwrap_or("scheme")),
                None => return None,
            },
            WantKind::Money => format!("the pay: {}", self.pay_words()),
            WantKind::Security => match self.now {
                Now::Job(..) => "years on the deal: you'd be leaving a job to take this one".into(),
                Now::Post => "years on the deal, past a post that runs year to year".into(),
                _ => "years on the deal".into(),
            },
            WantKind::Winning => match facts::seasons(w, self.team, 1).last() {
                Some(s) => format!("winning: the team went {}", facts::season_words(s)),
                None => "winning".into(),
            },
            WantKind::Family => format!("your family: {}", self.move_words()?),
            WantKind::Players if self.players => "your best players recruited here as part of the hire".into(),
            WantKind::Friends if self.brings => {
                "bringing your own people: an assistant you trust, on the staff with you".into()
            }
            WantKind::Loyalty if self.yours => "staying with this program: the job keeps you here".into(),
            _ => return None,
        })
    }

    /// Whether the job touches a want of his at all (item 12): the play
    /// calling only a coordinator's job, his family only a move, his
    /// players only a high school coach's, his own people only a
    /// coordinator's.
    pub fn touches(&self, w: &World, k: WantKind) -> bool {
        self.want(w, k).is_some()
    }

    /// A want of his as your read puts it on the panel, in the third
    /// person: by name (`sharp` false) or his own specifics.
    pub fn after(&self, k: WantKind, sharp: bool) -> Option<String> {
        let side = self.side().unwrap_or("scheme");
        Some(match (k, sharp) {
            (WantKind::Career, false) => self.words(),
            (WantKind::Career, true) => match self.calls {
                Some(true) => format!("{} and calling plays", self.words()),
                _ if self.first_coordinator => format!("{}, his first as a coordinator", self.words()),
                _ => match self.now {
                    Now::Post => format!("{}, his first full-time job", self.words()),
                    Now::Out(_) => format!("{}, a way back in", self.words()),
                    _ => format!("{} as a step up", self.words()),
                },
            },
            (WantKind::Scheme, _) => match self.calls? {
                true => "calling the plays".into(),
                false => format!("a say in the {side}"),
            },
            (WantKind::Money, false) => "the pay".into(),
            (WantKind::Money, true) => match self.pay {
                Pay::Raise | Pay::Back => "a raise to take the job".into(),
                Pay::About => "at least what he makes now".into(),
                Pay::Cut => "pay over the going rate".into(),
            },
            (WantKind::Security, false) => "years on the deal".into(),
            (WantKind::Security, true) => "a deal with years on it".into(),
            (WantKind::Winning, _) => "a program that can win".into(),
            (WantKind::Family, false) => "a move that works for his family".into(),
            (WantKind::Family, true) => match &self.moves {
                Some(m) if m.teen.is_some() => {
                    "a move that works for his family, with a teenager in high school".into()
                }
                Some(m) if m.kids > 0 => "a move that works for his wife and kids".into(),
                _ if self.home.is_some() => "a job that brings his family home".into(),
                _ => "a move that works for his family".into(),
            },
            (WantKind::Players, _) if self.players => "his best players recruited as part of the hire".into(),
            (WantKind::Friends, _) if self.brings => "bringing his own assistant".into(),
            (WantKind::Loyalty, _) if self.yours => "staying with this program".into(),
            _ => return None,
        })
    }

    /// His ask in words, against the job (the voice's `HisAsk.asks`).
    pub fn ask(&self, k: WantKind) -> Option<String> {
        Some(match k {
            WantKind::Career => {
                format!("he asks what {} would be: what would be his to run, and where it could take him", self.words())
            }
            WantKind::Scheme => match self.calls {
                Some(_) => "he asks who calls the plays".into(),
                None => return None,
            },
            WantKind::Money => format!("he asks what {} pays", self.words()),
            WantKind::Security => "he asks how many years the job comes with".into(),
            WantKind::Family => "he asks what a move here would mean for his family".into(),
            WantKind::Winning => "he asks where the program is and whether it can win".into(),
            WantKind::Friends if self.brings => "he asks whether he can bring his own assistant".into(),
            _ => return None,
        })
    }

    /// What rides on this talk for him (item 11), for the card's stake.
    pub fn stake(&self) -> String {
        let mut out = format!("You're interviewing for {} on his staff", self.words());
        if self.yours {
            out += ", while you keep your work here";
        }
        out += ": you want to show him you're the right man, if the job is right for you";
        out
    }

    /// Who you are to him in this talk (item 13), by your name.
    pub fn to_you(&self, w: &World) -> String {
        let you = crate::world::folk::scene::your_name(w);
        let role = super::stakes::your_role(w);
        if self.yours {
            format!(
                "{you}, the man talking with you, is your boss, the {role}: you work for him now, and he decides whether you get {}",
                self.words()
            )
        } else {
            format!(
                "{you}, the man talking with you, is the {role} at {}: he'd be your boss, and he decides whether you get {}",
                self.team.name(w),
                self.words()
            )
        }
    }
}
