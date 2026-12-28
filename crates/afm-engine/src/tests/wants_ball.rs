//! The man who needs the ball (personality step 4, Cain 2026-12-26: "you'll
//! never truly change a player"): who he is, how his effort goes while he
//! waits, what a ball and a word give back, and your three choices.

use crate::game::live::{Ask, Input, LiveGame, Params, Settings, Situations, StopMode};
use crate::game::roster::{GameTeam, depth_chart};
use crate::game::synthetic::synthetic_team;
use crate::game::wants_ball::{Answer, Wait, choose, need_of, share};
use crate::game::{GameResult, GameSetup, OffScheme, play_game};
use crate::player::Level;
use crate::positions::Position;

const SKILL: [Position; 3] = [Position::WR, Position::TE, Position::RB];

/// Two teams whose backs, receivers and tight ends all have this makeup, and
/// the first receiver of the first team his own.
fn teams(seed: u32, all: (u8, u8), first: (u8, u8)) -> (GameTeam, GameTeam, u32) {
    let mut home = synthetic_team("Home", Level::FBS, 0.5, OffScheme::WestCoast, seed);
    let mut away = synthetic_team("Away", Level::FBS, 0.5, OffScheme::SpreadOption, seed + 77);
    for p in home.players.iter_mut().chain(away.players.iter_mut()).filter(|p| SKILL.contains(&p.position)) {
        (p.personality.traits.ego, p.personality.traits.professionalism) = all;
    }
    let i = depth_chart(&home, 99.0).list(Position::WR)[0];
    (home.players[i].personality.traits.ego, home.players[i].personality.traits.professionalism) = first;
    let id = home.players[i].id;
    (home, away, id)
}

fn star() -> Wait {
    let (home, _, id) = teams(5, (10, 10), (19, 5));
    let p = home.players.iter().find(|p| p.id == id).unwrap();
    Wait::of(0, p, 0, Level::FBS).expect("he needs the ball")
}

/// A big ego needs the ball and professionalism keeps it in: the usual man
/// needs nothing, a professional never enough for his sideline to see it
/// (`SHOWS`) whatever his ego, and no point of either is a step.
#[test]
fn his_makeup_decides() {
    assert_eq!(need_of(10.0, 10.0), 0.0);
    for ego in 1..=20 {
        assert!(need_of(ego as f64, 19.0) < 0.3, "a professional with an ego of {ego}");
    }
    assert!(need_of(18.0, 6.0) > 0.9 && need_of(15.0, 9.0) > 0.4 && need_of(12.0, 12.0) == 0.0);
    for ego in 1..20 {
        for prof in 1..20 {
            let (e, p) = (ego as f64, prof as f64);
            let (up, down) = (need_of(e + 1.0, p) - need_of(e, p), need_of(e, p) - need_of(e, p + 1.0));
            assert!((0.0..0.25).contains(&up) && (0.0..0.2).contains(&down), "{ego} {prof}: {up:.2} {down:.2}");
        }
    }
}

/// He goes slowly: nothing while he gets his share, more with every pass
/// that goes elsewhere, never past his need, and a fourth receiver waits
/// longer than a first one before it starts.
#[test]
fn he_coasts_the_longer_he_waits() {
    let mut w = star();
    let mut last = 0.0;
    let mut shown = None;
    for n in 1..=40 {
        w.play(true, None, false);
        assert!(w.sour() >= last && w.sour() - last < 0.25 && w.sour() <= w.need, "pass {n}");
        last = w.sour();
        if w.shows() == Some(true) {
            assert!(shown.is_none(), "his bench sees it once");
            shown = Some(n);
        }
    }
    let shown = shown.expect("his bench sees it");
    assert!((5..=11).contains(&shown), "after {shown} passes");
    assert!(last > 0.95 * w.need);
    for level in [Level::NFL, Level::FBS, Level::HS] {
        assert!(share(level, Position::WR, 0) > share(level, Position::WR, 3));
        assert_eq!(share(level, Position::OT, 0), 0.0);
    }
}

/// A ball gives him back whole, one he didn't get most of the way, a word
/// some of it, and it wears off; keeping the plan gives nothing.
#[test]
fn a_ball_gives_more_than_a_word() {
    let waiting = || {
        let mut w = star();
        (0..14).for_each(|_| w.play(true, None, false));
        w
    };
    let (before, mut ball, mut miss, mut word, mut keep) =
        (waiting().sour(), waiting(), waiting(), waiting(), waiting());
    ball.play(true, Some(true), false);
    miss.play(true, Some(false), false);
    word.answer(Answer::Word, 1.0);
    keep.answer(Answer::Keep, 1.0);
    println!("{before:.2}: ball {:.2}, a miss {:.2}, a word {:.2}", ball.sour(), miss.sour(), word.sour());
    assert_eq!((ball.sour(), keep.sour()), (0.0, before));
    assert!(miss.sour() < 0.5 * before && word.sour() < 0.6 * before && word.sour() > 0.3 * before);
    // A word that doesn't reach him does nothing.
    let mut deaf = waiting();
    deaf.answer(Answer::Word, 0.0);
    assert_eq!(deaf.sour(), before);
    // Ten passes later the word is mostly gone; the ball still holds better.
    for w in [&mut ball, &mut word] {
        (0..10).for_each(|_| w.play(true, None, false));
    }
    assert!(word.sour() > 0.8 * before && ball.sour() < word.sour());
    // The man never moves.
    assert_eq!((ball.need, word.need), (before.max(ball.need), before.max(word.need)));
}

/// An AI staff goes by its own makeup: a strict head coach keeps his plan
/// more, one who motivates men has the word more, and a better receiver gets
/// the call more.
#[test]
fn a_staff_chooses_by_its_makeup() {
    let (home, _, _) = teams(5, (10, 10), (10, 10));
    let count = |strict: f64, moves: f64, edge: f64, a: Answer| {
        let mut s = home.staff;
        (s.strictness, s.motivation) = (strict, moves);
        (0..1000).filter(|&k| choose(&s, edge, k as f64 / 1000.0) == a).count()
    };
    assert!(count(18.0, 10.0, 0.0, Answer::Keep) > count(4.0, 10.0, 0.0, Answer::Keep) + 150);
    assert!(count(10.0, 18.0, 0.0, Answer::Word) > count(10.0, 4.0, 0.0, Answer::Word) + 150);
    assert!(count(10.0, 10.0, 12.0, Answer::Feed) > count(10.0, 10.0, -12.0, Answer::Feed) + 80);
}

fn plays(r: &GameResult) -> Vec<(String, i32)> {
    r.stats.plays.iter().map(|p| (p.why.clone(), p.yards as i32)).collect()
}

/// A professional costs nobody a thing: whatever his staff would do about
/// it, the game is the same to the last play as with the usual man.
#[test]
fn a_professional_changes_nothing() {
    let play = |first: (u8, u8)| {
        let (h, a, _) = teams(31, (10, 10), first);
        play_game(&GameSetup::new(&h, &a, Level::FBS, 31))
    };
    let (usual, pro) = (play((10, 10)), play((10, 19)));
    assert!(usual.talks.balls.is_empty() && pro.talks.balls.is_empty());
    assert_eq!(plays(&usual), plays(&pro));
}

/// He comes to you on the sideline once he has waited too long: you call
/// one for him, have a word or keep your plan, each is written down as yours
/// and the same snap goes on; left alone, your staff decides.
#[test]
fn he_comes_to_you_on_the_sideline() {
    let only = Situations {
        third_down: false,
        fourth_down: false,
        red_zone: false,
        goal_line: false,
        two_minute: false,
        decisions: true,
    };
    let mut met = [false; 4];
    let mut fed = 0;
    for seed in 41..81 {
        let k = (seed as usize) % 4;
        let how = [Some(Answer::Feed), Some(Answer::Word), Some(Answer::Keep), None][k];
        if met[k] && (k > 0 || fed > 0) {
            continue;
        }
        let (h, a, id) = teams(seed, (10, 10), (19, 5));
        let setup = GameSetup::new(&h, &a, Level::FBS, seed as u64);
        let settings = Settings { stop: StopMode::Situations, situations: only, ..Settings::default() };
        let mut live = LiveGame::new(h.clone(), a.clone(), Params::of(&setup), 0, settings);
        let mut step = live.run();
        let mut asked = None;
        while let Some(p) = step.pending.clone() {
            let input = match p.ball {
                Some(b) if asked.is_none() => {
                    assert_eq!((b.id, p.ask), (id, Ask::Defense), "he is off the field while they have the ball");
                    assert!(b.feed && b.chances >= 5);
                    asked = Some((p.view.plays, b.chances));
                    how.map_or(Input::Staff, |how| Input::Ball { id, how })
                }
                Some(_) if asked.is_some_and(|x| x.0 == p.view.plays) => panic!("asked twice at one stoppage"),
                _ => Input::Staff,
            };
            live.answer(input);
            step = live.run();
        }
        let r = step.result;
        let Some((_, chances)) = asked else {
            assert!(r.talks.balls.iter().all(|n| n.id != id), "seed {seed}: the staff saw to him and you never heard");
            continue;
        };
        met[k] = true;
        let n = r.talks.balls.iter().find(|n| n.id == id).expect("it is written down");
        assert_eq!((n.yours, n.chances), (how.is_some(), chances));
        assert!(how.is_none_or(|h| h == n.how));
        assert!(r.log.iter().any(|l| l.2.contains("That's who he is")), "the line from the sideline");
        if n.how == Answer::Feed {
            fed += r
                .stats
                .plays
                .iter()
                .filter(|p| p.first_look.as_ref().is_some_and(|l| l.why == feed() && l.card == id))
                .count();
        }
    }
    assert!(met.iter().all(|&m| m), "{met:?}");
    assert!(fed > 0, "the passer looks at him first");
}

fn feed() -> crate::game::first_look::LookWhy {
    crate::game::first_look::LookWhy::Tag(crate::game::first_look::Tag::Feed)
}
