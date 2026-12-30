//! Early entry in an Open development career (Cain, 2026-12-29: more good
//! juniors leave, "but depends on their personality"). A junior weighs the
//! same things as in a standard career (`super::parts`), and who he is
//! decides how much each of them counts: two men told the same round, from
//! homes alike, choose differently.
//!
//! What men who had the choice say decided them: the grade, the money and
//! the family's need for it, how sure they are of themselves, their ties to
//! coaches and teammates, a degree they promised to finish, a season that
//! fell short, an injury (Humphreys, Chikish and von Allmen, Journal of
//! Sports Economics 2024; a University of Tennessee study of players who
//! left and stayed, 1997; players' own words, 2017-2026). Winning teams
//! lose more of theirs: each win raises a man's odds by 2 to 3 in 100.
//!
//! Every part is centred on the usual good junior, so it moves who goes and
//! hardly how many. Every size is proposed, not confirmed.

use super::super::{Person, World, folk};
use super::{Facts, NIL_HALF, NIL_MOST, Why, along};
use crate::player::Trait;
use crate::positions::Position;
use crate::rng::clamp;
use crate::same::Same;

/// Log-odds of going by the round he hears, as `super::BY_ROUND`: here he
/// hears where he would go among the men who will be there ([`places`]), and
/// hardly anyone told the first two rounds goes back.
const BY_ROUND: [f64; 8] = [3.5, 1.5, 0.5, -0.6, -1.5, -2.1, -2.8, -3.45];

fn by_round(round: f64) -> f64 {
    along(&BY_ROUND, round)
}

/// What his makeup is worth, on the log-odds of going, from an average man
/// to one at the end of the scale (a usual man stands a third of that way).
const AMBITION: f64 = 1.4;
/// Believing he will go higher than they tell him. A man told he is a top
/// pick needs no such belief.
const EGO: f64 = 1.0;
/// Wanting money: toward whichever pays him, the league or his school.
const GREED: f64 = 1.2;
/// The NIL pay against his slot at which the two pull a greedy man alike.
const GREED_EVEN: f64 = 0.5;
const LOYALTY: f64 = 1.1;
/// How close he is to his coaches and how far he trusts them, end to end.
const TIES: f64 = 1.4;
/// What a new head coach leaves of both.
const NEW_COACH_KEEPS: f64 = 0.5;
/// School, for a man who cares for it and has no degree yet.
const SCHOOL: f64 = 1.0;
/// Believing another year of coaching would make him better.
const LEARNER: f64 = 0.9;
/// A competitor whose team came close and didn't win it.
const BUSINESS: f64 = 0.9;
/// Each win over the usual season.
const WIN: f64 = 0.025;
/// Having lost a season to an injury.
const HURT: f64 = 0.35;

/// The usual good junior, where each read is centred: the men on December's
/// board with a year left in two worlds, 2025 to 2027.
const USUAL_TIES: f64 = 0.34;
const USUAL_SCHOOL: f64 = 0.28;
const USUAL_LEARNER: f64 = 0.16;
const USUAL_FIRE: f64 = 0.0;
const USUAL_WINS: f64 = 8.4;

/// What else he weighs: who he is and what his years here were.
#[derive(Clone, Copy, Debug)]
pub(super) struct Man {
    /// His ties to his coaches, 0-1: trust in the head coach, how close he
    /// is to him, his mood.
    pub ties: f64,
    /// How much school means to him, about -1 to 1: his grades, how he goes
    /// about his work, what he wants from a school.
    pub school: f64,
    /// How much he takes from coaching, about -1 to 1.
    pub learner: f64,
    /// How hard he competes, about -1 to 1.
    pub fire: f64,
    pub wins: f64,
    /// His team won a lot and no title.
    pub fell_short: bool,
    pub hurt: bool,
}

/// Reads him.
pub(super) fn man(w: &World, p: &Person) -> Man {
    let q = &p.player.personality;
    let t = &q.traits;
    let program = p.college.map(|c| &w.programs[c]);
    let close = program.and_then(|c| c.head_coach).map_or(0.0, |c| folk::bonds::close(w, p.player.id, Some(c)));
    let season = program.and_then(|c| c.seasons.last()).filter(|s| s.year == w.year);
    let wins = season.map_or(USUAL_WINS, |s| s.wins as f64);
    let z = |v: f64| (v - 10.0) / 10.0;
    Man {
        ties: clamp(0.4 * p.trust as f64 + 0.35 * close as f64 + 0.25 * p.mood as f64, 0.0, 1.0),
        school: 0.5 * clamp((p.bg.gpa - 3.0) / 0.8, -1.0, 1.0)
            + 0.5 * t.z(Trait::Professionalism)
            + clamp(2.0 * (p.family.own_wants.academics - 0.12), -0.3, 0.5),
        learner: 0.6 * z(q.coachability) + 0.4 * z(q.work_ethic),
        fire: z(q.competitiveness),
        wins,
        fell_short: season.is_some_and(|s| s.wins >= 8 && s.losses > 0 && !s.conference_title && !s.national_title),
        hurt: p.roads.injury_seasons > 0,
    }
}

/// The parts of his choice, each a term on the log-odds of going.
pub(super) fn parts(f: &Facts, m: &Man) -> Vec<(f64, Why)> {
    let mut parts: Vec<(f64, Why)> = Vec::with_capacity(14);
    parts.push((by_round(f.round) - by_round(3.5), Why::Slot));
    parts.push((0.55 * clamp(f.years - 3.0, 0.0, 1.0) + 0.35 * clamp(f.years - 4.0, 0.0, 1.0), Why::Age));
    parts.push((1.6 * (f.need - 0.35), Why::Family));
    let position = match f.pos {
        Position::RB => 0.45,
        Position::QB => -0.3,
        Position::K | Position::P | Position::LS => -0.9,
        _ => 0.0,
    };
    parts.push((position, Why::Position));
    parts.push((AMBITION * f.ambition, Why::Drive));
    parts.push((EGO * f.ego * clamp(f.round - 1.0, 0.0, 1.0), Why::Sure));
    // Money: his school's pay holds everybody (`NIL_MOST`), and a man who
    // wants money leans further toward whoever pays more.
    let mut greed = GREED * f.greed * (GREED_EVEN - f.nil) / (GREED_EVEN + f.nil);
    let mut nil = 0.0;
    if f.nil > 0.0 {
        nil = -NIL_MOST * f.nil / (f.nil + NIL_HALF);
        if greed < 0.0 && f.greed > 0.0 {
            nil += greed;
            greed = 0.0;
        }
    }
    parts.push((nil, Why::Nil));
    parts.push((greed, Why::Money));
    // His ties: loyalty, and what the men he plays for mean to him.
    let keeps = if f.new_coach { NEW_COACH_KEEPS } else { 1.0 };
    parts.push((-keeps * (LOYALTY * f.loyalty + TIES * (m.ties - USUAL_TIES)), Why::Loyal));
    if f.new_coach {
        parts.push((0.4, Why::Coach));
    }
    // His degree: nothing left to stay for once it is done; before that it
    // holds a man who cares for it.
    parts.push((0.6 * f.degree, Why::Degree));
    parts.push((-SCHOOL * (1.0 - f.degree) * (m.school - USUAL_SCHOOL), Why::School));
    // Another year: a true junior outside the top rounds can still climb,
    // and a man who takes to coaching believes it.
    let climb = clamp((f.round - 1.5) / 1.5, 0.0, 1.0);
    let young = if f.years <= 3.0 && f.round > 2.5 { 0.25 } else { 0.0 };
    parts.push((-climb * LEARNER * (m.learner - USUAL_LEARNER) - young, Why::Young));
    // The season behind him: winners go a little more, and a competitor
    // whose team came close wants it finished.
    let short = if m.fell_short { BUSINESS * (m.fire - USUAL_FIRE) } else { 0.0 };
    parts.push((WIN * (m.wins - USUAL_WINS) - short, Why::Season));
    if m.hurt {
        parts.push((HURT, Why::Hurt));
    }
    parts
}

/// The chance he goes, and what weighs most on each side.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Pull {
    pub chance: f64,
    pub go: Why,
    pub stay: Why,
}

pub(super) fn weigh(f: &Facts, m: &Man) -> Pull {
    let parts = parts(f, m);
    // The rookie scale (`super::parts`): a second contract's clock starts on
    // draft day for everyone, so it is nobody's own reason.
    let clock = if f.round >= 1.5 { 1.5 * f.scale } else { 0.0 };
    let odds = by_round(3.5) + clock + parts.iter().map(|x| x.0).sum::<f64>();
    let top = |sign: f64| {
        parts.iter().filter(|x| x.0 * sign > 0.0).max_by(|a, b| (a.0 * sign).same_cmp(&(b.0 * sign))).map(|x| x.1)
    };
    Pull {
        chance: clamp(1.0 / (1.0 + (-odds).same_exp()), 0.0, 0.97),
        go: top(1.0).unwrap_or(Why::Slot),
        stay: top(-1.0).unwrap_or(Why::Slot),
    }
}

/// Where the men of a list, best first, would go in the draft: each one's
/// place on the draft's scale (1.0 the top pick, 8.0 just past the last)
/// among the men who will be in it, and the chance he is. Most good juniors
/// ahead of him go back to school, so a man's place in the draft is far
/// better than his place on the list of everyone who could come out; told
/// the second, too many good juniors stayed (2026-12-30).
pub(crate) fn places(w: &World, list: impl Iterator<Item = usize>, draft_year: i32, slots: f64) -> Vec<(f64, f64)> {
    let mut ahead = 0.0;
    list.map(|i| {
        let p = &w.people[i];
        let place = 1.0 + 7.0 * ahead / slots;
        let sure =
            p.stage == super::super::Stage::Declared || super::super::recruiting::exhausted(p, &w.programs, draft_year);
        let chance = if sure { 1.0 } else { super::choice(w, p, place, draft_year).chance };
        ahead += chance;
        (place, chance)
    })
    .collect()
}

/// The reason in words, as the end of "what weighs most is ...", for the man
/// himself (`you`) or about him, by the side it is on.
pub(crate) fn words(why: Why, goes: bool, you: bool) -> String {
    let text = match (why, goes) {
        (Why::Slot, _) => "where {he} hear{s} {he}'d be picked",
        (Why::Age, _) => "{his} age and the clock to a second contract",
        (Why::Degree, _) => "{his} degree being done",
        (Why::Family, true) => "{his} family's need for the money",
        (Why::Family, false) => "{his} family doing fine without the money",
        (Why::Coach, _) => "the head coaching change",
        (Why::Position, true) => "how short careers at {his} position run",
        (Why::Position, false) => "how much another year of playing helps at {his} position",
        (Why::Drive, true) => "{his} own drive to get to the league",
        (Why::Drive, false) => "being in no hurry to get to the league",
        (Why::Nil, _) => "the NIL money {he} would give up",
        (Why::Young, true) => "not believing another year here would make {him} better",
        (Why::Young, false) => "how much better another year could make {him}",
        (Why::Loyal, true) => "how little ties {him} to the program",
        (Why::Loyal, false) => "{his} ties to the program",
        (Why::Service, _) => "what {he} owe{s} the academy",
        (Why::Sure, true) => "how sure {he} {is} {he}'ll go higher than they say",
        (Why::Sure, false) => "doubts that {he} {is} ready",
        (Why::Money, true) => "the money waiting for {him} in the league",
        (Why::Money, false) => "money not being what drives {him}",
        (Why::School, true) => "how little school means to {him}",
        (Why::School, false) => "the degree {he} want{s} to finish",
        (Why::Season, true) => "the season {his} team just had",
        (Why::Season, false) => "the title {his} team just missed",
        (Why::Hurt, _) => "the season an injury took from {him}",
        (Why::Word, _) => "what {his} head coach told {him}",
    };
    let set: [(&str, &str); 5] = if you {
        [("{his}", "your"), ("{him}", "you"), ("{he}", "you"), ("{is}", "are"), ("{s}", "")]
    } else {
        [("{his}", "his"), ("{him}", "him"), ("{he}", "he"), ("{is}", "is"), ("{s}", "s")]
    };
    set.iter().fold(text.to_string(), |t, (a, b)| t.replace(a, b))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(round: f64) -> Facts {
        Facts {
            round,
            years: 3.0,
            degree: 0.0,
            need: 0.35,
            nil: 0.3,
            scale: 1.0,
            pos: Position::WR,
            new_coach: false,
            ambition: 0.0,
            ego: 0.0,
            greed: 0.0,
            loyalty: 0.0,
        }
    }
    const USUAL: Man = Man {
        ties: USUAL_TIES,
        school: USUAL_SCHOOL,
        learner: USUAL_LEARNER,
        fire: USUAL_FIRE,
        wins: USUAL_WINS,
        fell_short: false,
        hurt: false,
    };

    #[test]
    fn two_men_told_the_same_round_choose_by_who_they_are() {
        // Each a third of the scale from the middle, as one man in six is.
        let sure = Facts { ambition: 0.35, ego: 0.35, greed: 0.35, loyalty: -0.35, ..told(3.5) };
        let tied = Facts { ambition: -0.35, ego: -0.35, greed: -0.35, loyalty: 0.35, ..told(3.5) };
        let (go, stay) = (weigh(&sure, &USUAL), weigh(&tied, &USUAL));
        assert!(go.chance > 0.8 && stay.chance < 0.5, "{go:?} {stay:?}");
        assert_eq!((go.go, stay.stay), (Why::Drive, Why::Drive));
        // The top pick goes whoever he is, but for one man in ten.
        let top = Facts { round: 1.1, ..tied };
        assert!(weigh(&top, &USUAL).chance > 0.8, "{:?}", weigh(&top, &USUAL));
    }

    #[test]
    fn every_side_of_him_pulls_its_way() {
        let f = told(3.5);
        let usual = weigh(&f, &USUAL).chance;
        let close = Man { ties: 0.9, ..USUAL };
        assert!(weigh(&f, &close).chance < usual);
        // A new coach takes the tie with him.
        let new = Facts { new_coach: true, ..f };
        assert!(weigh(&new, &USUAL).chance - weigh(&new, &close).chance < usual - weigh(&f, &close).chance);
        assert!(weigh(&f, &Man { school: 0.8, ..USUAL }).chance < usual);
        // The degree in hand, school holds him no more.
        let done = Facts { degree: 1.0, ..f };
        assert_eq!(weigh(&done, &Man { school: 0.8, ..USUAL }).chance, weigh(&done, &USUAL).chance);
        assert!(weigh(&f, &Man { learner: 0.6, ..USUAL }).chance < usual);
        assert!(weigh(&f, &Man { wins: 12.0, ..USUAL }).chance > usual);
        assert!(weigh(&f, &Man { fire: 0.7, fell_short: true, ..USUAL }).chance < usual);
        assert!(weigh(&f, &Man { hurt: true, ..USUAL }).chance > usual);
        // Greed goes where the money is: to the league, or back to school.
        let greed = |nil: f64| {
            let f = Facts { nil, ..f };
            weigh(&Facts { greed: 0.5, ..f }, &USUAL).chance - weigh(&f, &USUAL).chance
        };
        assert!(greed(0.1) > 0.02 && greed(2.0) < -0.02);
        assert_eq!(weigh(&Facts { greed: 0.9, nil: 3.0, ..told(6.0) }, &USUAL).stay, Why::Nil);
    }

    #[test]
    fn every_reason_has_words_and_lines() {
        let bank = folk::voice::bank();
        for c in 1..=17 {
            let why = Why::from_code(c).unwrap();
            for goes in [true, false] {
                for you in [true, false] {
                    let t = words(why, goes, you);
                    assert!(!t.contains('{') && (you || !t.contains("you")), "{t}");
                }
            }
        }
        let key = |why: Why| format!("{why:?}").to_lowercase();
        use Why::*;
        for why in
            [Slot, Age, Degree, Family, Coach, Position, Drive, Sure, Money, Loyal, School, Young, Season, Hurt, Word]
        {
            assert!(bank.versions(&format!("story.quote.declare.go.{}", key(why))).len() >= 3, "go {why:?}");
        }
        for why in [Slot, Family, Position, Drive, Nil, Young, Loyal, Sure, Money, School, Season, Word] {
            assert!(bank.versions(&format!("story.quote.declare.stay.{}", key(why))).len() >= 3, "stay {why:?}");
        }
    }
}
