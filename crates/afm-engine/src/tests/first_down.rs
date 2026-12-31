//! First downs ("First downs gain what real ones do" in
//! `docs/match-engine.md`): a line that holds its ground, a runner who
//! churns on after he is hit, tosses that take their time, and options that
//! leave the pass rate alone.

use crate::game::flow::{PracticeSnap, practice_film};
use crate::game::quick_game;
use crate::game::roster::OffScheme;
use crate::game::scrimmage::Drill;
use crate::game::sim::Frame;
use crate::game::stats::PlayType;
use crate::game::synthetic::synthetic_team;
use crate::player::Level;
use crate::positions::Position;

const LINE: f64 = 35.0;

/// What first-and-ten runs between ten pairs of teams look like.
#[derive(Default)]
struct Runs {
    /// How far past the line each interior defender stands two seconds in.
    inside: Vec<f64>,
    /// Yards after the first man hit the runner.
    after: Vec<f64>,
    /// The runs that gained exactly nothing in the book.
    zeros: usize,
    /// When each toss was in the back's hands.
    tosses: Vec<f64>,
}

fn mean(x: &[f64]) -> f64 {
    x.iter().sum::<f64>() / x.len() as f64
}

fn runs(level: Level, scheme: OffScheme) -> Runs {
    let snap = PracticeSnap {
        down: 1,
        togo: 10.0,
        yardline_100: 100.0 - LINE,
        half_left: 1200.0,
        run: Some(true),
        drill: Drill::Team,
    };
    let team = |name, seed| synthetic_team(name, level, 0.0, scheme, seed);
    let mut r = Runs::default();
    for k in 0..10 {
        let (off, def) = (team("A", 11 + k), team("B", 91 + k));
        let (stats, film) = practice_film(&off, &def, level, &vec![snap; 200], 40 + u64::from(k), true);
        for (play, frames) in stats.plays.iter().zip(film) {
            let Some(frames) = frames.filter(|_| !play.nullified && play.kind == PlayType::Run) else { continue };
            if !play.tacklers.is_empty() {
                r.after.push(play.yards - play.before_contact);
            }
            r.zeros += usize::from((play.yards - 0.31).ceil() == 0.0);
            let has_it = |f: &&Frame| f.players.get(usize::from(f.holder)).map(|p| p.0) == play.carrier;
            if play.call.contains(" toss") && !play.call.contains("rocket") {
                r.tosses.extend(frames.iter().find(has_it).map(|f| f.t));
            }
            let Some(f) = frames.iter().find(|f| f.t >= 2.0) else { continue };
            let inside = |id| def.players.iter().any(|x| x.id == id && x.position == Position::DT);
            r.inside.extend(f.players.iter().filter(|p| inside(p.0)).map(|p| f64::from(p.1) - LINE));
        }
    }
    r
}

/// The line holds even: real interior defenders stand 0.2 yards past the
/// line two seconds into a run (2022 tracking). Every blocker drove his man
/// from the snap, so they stood 2.2 past it. A runner hit keeps his feet and
/// churns (real backs gain half a yard more at the tenth percentile): a
/// quarter of them stopped dead in the instant they were hit.
#[test]
fn the_line_holds_and_the_runner_churns_on() {
    let r = runs(Level::NFL, OffScheme::SpreadOption);
    let n = r.after.len() as f64;
    let (inside, dead) = (mean(&r.inside), r.after.iter().filter(|y| **y < 0.1).count() as f64 / n);
    let zeros = r.zeros as f64 / n;
    println!("{n} runs: inside men {inside:.2} yards past the line, {dead:.3} stopped dead, {zeros:.3} for nothing");
    assert!(n > 1500.0, "{n} runs");
    assert!(inside < 1.9, "the line drove them {inside:.2} yards back");
    assert!(dead < 0.1, "{dead:.3} of runners stopped where they were hit");
}

/// A toss is caught on the way outside, 1.6 seconds after the snap, not
/// half a yard from the quarterback at once.
#[test]
fn a_toss_is_caught_on_the_way_outside() {
    let r = runs(Level::FBS, OffScheme::PowerGap);
    let at = mean(&r.tosses);
    println!("{} tosses, caught {at:.2} s after the snap", r.tosses.len());
    assert!(r.tosses.len() > 20, "{} tosses", r.tosses.len());
    assert!((1.2..2.0).contains(&at), "caught {at:.2} s after the snap");
}

/// Run-pass options leave a staff's pass rate where the score puts it: the
/// throws they make of called runs replace the handoffs they make of called
/// passes. They took both at one rate, so college's share of them cost an FBS
/// team two points of passes on early downs and three when it trailed late.
#[test]
fn run_pass_options_keep_the_pass_rate() {
    let team = |name, seed| synthetic_team(name, Level::FBS, 0.0, OffScheme::SpreadOption, seed);
    let (mut thrown, mut handed) = (0.0, 0.0);
    for k in 0..360 {
        let r = quick_game(&team("A", 11 + k), &team("B", 91 + k), Level::FBS, 500 + u64::from(k));
        for p in &r.stats.plays {
            let ran = p.kind == PlayType::Run;
            thrown += f64::from(u8::from(!ran && p.call_why.contains("a run with a throw tagged on")));
            handed += f64::from(u8::from(ran && p.call_why.contains("a quick throw with a run tagged on")));
        }
    }
    println!("{thrown} throws off called runs, {handed} handoffs off called passes");
    assert!(thrown + handed > 600.0, "{thrown} and {handed}");
    assert!((0.75..1.33).contains(&(thrown / handed)), "{thrown} throws for {handed} handoffs");
}
