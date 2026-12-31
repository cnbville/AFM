//! Coordinators call the game (section 3 topics 3 and 4.2, plays and tactics
//! topics 2-7). They start from how real teams call plays by situation
//! (nflverse, cfbfastR), bend it by scheme and aggressiveness, study the
//! other side's film, learn what works during the game, and pick concepts
//! that beat what the other side keeps showing. How sharp all of it is
//! comes from the coach's hidden skills: reading, situational knowledge,
//! creativity and adjustment (topic 6.2). A good call wins only through
//! the battles it sets up on the field, never through a bonus.

use super::answers;
use super::groups;
use super::guess::{self, Guess};
use super::option::Mix;
use super::playbook::*;
use super::roster::{
    Caller, Front, NICKEL_RANGE, NICKEL_SPREAD, NICKEL_TYPICAL, OffScheme, Prep, SheetCall, Shell, Staff,
};
use super::standing::Standing;
use super::tables::{self, Book, Clock};
use super::win_chance::{Params, State, fourth_ends};
use crate::player::Level;
use crate::rng::{Rng, clamp};
use crate::same::Same;

/// What a team has shown this season (topics 5.1 and 7.1): the trail the
/// other staff studies.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Film {
    pub off_snaps: f32,
    pub def_snaps: f32,
    /// Runs and passes by look (personnel, backfield and set).
    #[serde(deserialize_with = "looks")]
    pub look: Vec<[f32; 2]>,
    /// Pass concepts and run concepts called.
    #[serde(deserialize_with = "plays")]
    pub concepts: Vec<f32>,
    /// How many of each pass concept's throws came off a run fake (minor
    /// bug 412): they count as play action in the film's families.
    #[serde(default = "no_fakes", deserialize_with = "plays")]
    pub faked: Vec<f32>,
    #[serde(deserialize_with = "padded")]
    pub runs: [f32; RUN_CONCEPTS.len()],
    /// Coverages, blitzes and fronts shown.
    pub cov: [f32; COVERAGE_COUNT],
    pub blitz: f32,
    pub fronts: [f32; 6],
    /// Passes and plays by down.
    pub by_down: [[f32; 2]; 4],
    /// Whom the passer looked at first, by player id, and on how many
    /// dropbacks (lane D06).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub firsts: Vec<(u32, f32)>,
}

/// An array saved before its list grew (run concepts, lane OP1) reads as it
/// was, with nothing yet at the new places.
pub(crate) fn padded<'de, D, T, const N: usize>(d: D) -> Result<[T; N], D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::Deserialize<'de> + Copy + Default,
{
    let v: Vec<T> = serde::Deserialize::deserialize(d)?;
    Ok(std::array::from_fn(|k| v.get(k).copied().unwrap_or_default()))
}

/// The same for the looks (`LOOK_COUNT`; the flexbone's came last).
fn looks<'de, D, T>(d: D) -> Result<Vec<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::Deserialize<'de> + Clone + Default,
{
    let mut v: Vec<T> = serde::Deserialize::deserialize(d)?;
    v.resize(v.len().max(LOOK_COUNT), T::default());
    Ok(v)
}

/// The same for the library's plays (the tight end's screen came last).
fn plays<'de, D>(d: D) -> Result<Vec<f32>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let mut v: Vec<f32> = serde::Deserialize::deserialize(d)?;
    v.resize(v.len().max(PASS_CONCEPTS.len()), 0.0);
    Ok(v)
}

/// First looks on film before a staff reads whom an offense throws to: about
/// two games.
const FIRSTS_SEEN: f32 = 50.0;

fn no_fakes() -> Vec<f32> {
    vec![0.0; PASS_CONCEPTS.len()]
}

impl Default for Film {
    fn default() -> Film {
        Film {
            off_snaps: 0.0,
            def_snaps: 0.0,
            look: vec![[0.0; 2]; LOOK_COUNT],
            concepts: vec![0.0; PASS_CONCEPTS.len()],
            faked: no_fakes(),
            runs: [0.0; RUN_CONCEPTS.len()],
            cov: [0.0; COVERAGE_COUNT],
            blitz: 0.0,
            fronts: [0.0; 6],
            by_down: [[0.0; 2]; 4],
            firsts: Vec::new(),
        }
    }
}

impl Film {
    pub fn add(&mut self, o: &Film) {
        self.off_snaps += o.off_snaps;
        self.def_snaps += o.def_snaps;
        for (a, b) in self.look.iter_mut().zip(&o.look) {
            a[0] += b[0];
            a[1] += b[1];
        }
        for (a, b) in self.concepts.iter_mut().zip(&o.concepts) {
            *a += b;
        }
        for (a, b) in self.faked.iter_mut().zip(&o.faked) {
            *a += b;
        }
        for (a, b) in self.runs.iter_mut().zip(&o.runs) {
            *a += b;
        }
        for (a, b) in self.cov.iter_mut().zip(&o.cov) {
            *a += b;
        }
        for (a, b) in self.fronts.iter_mut().zip(&o.fronts) {
            *a += b;
        }
        for (a, b) in self.by_down.iter_mut().zip(&o.by_down) {
            a[0] += b[0];
            a[1] += b[1];
        }
        self.blitz += o.blitz;
        for &(id, n) in &o.firsts {
            self.looked(id, n);
        }
    }
    /// The passer looked at him first on `n` dropbacks.
    pub fn looked(&mut self, id: u32, n: f32) {
        match self.firsts.iter_mut().find(|x| x.0 == id) {
            Some(x) => x.1 += n,
            None => self.firsts.push((id, n)),
        }
    }
    /// A man's share of the first looks on film, 0 before there are enough of
    /// them to say.
    pub fn first_share(&self, id: u32) -> f64 {
        let all: f32 = self.firsts.iter().map(|x| x.1).sum();
        let his = self.firsts.iter().find(|x| x.0 == id).map_or(0.0, |x| x.1);
        if all < FIRSTS_SEEN { 0.0 } else { (his / all) as f64 }
    }
    /// Last season's film as this season starts: staffs still study it, at
    /// less weight (topic 7.7).
    pub fn fade(&mut self, k: f32) {
        self.off_snaps *= k;
        self.def_snaps *= k;
        self.look.iter_mut().flatten().for_each(|x| *x *= k);
        self.concepts.iter_mut().for_each(|x| *x *= k);
        self.faked.iter_mut().for_each(|x| *x *= k);
        self.runs.iter_mut().for_each(|x| *x *= k);
        self.cov.iter_mut().for_each(|x| *x *= k);
        self.fronts.iter_mut().for_each(|x| *x *= k);
        self.by_down.iter_mut().flatten().for_each(|x| *x *= k);
        self.blitz *= k;
        self.firsts.iter_mut().for_each(|x| x.1 *= k);
        self.firsts.retain(|x| x.1 >= 1.0);
    }
    /// The share of snaps in each concept family (topic 9.9): offense
    /// families over offensive snaps, defense over defensive ones.
    pub fn families(&self) -> [f64; FAMILY_COUNT] {
        let mut f = [0.0; FAMILY_COUNT];
        for (i, &n) in self.concepts.iter().enumerate() {
            let fam = pass_family(pass_concept(i));
            // A throw off a run fake is play action, not its concept's
            // family (minor bug 412); a screen stays a screen.
            let faked = self.faked.get(i).map_or(0.0, |&x| x as f64).min(n as f64);
            let faked = if faked > 0.0 && faked_family(pass_concept(i), true) != fam { faked } else { 0.0 };
            f[Family::PlayAction as usize] += faked;
            f[fam as usize] += n as f64 - faked;
        }
        for (i, &n) in self.runs.iter().enumerate() {
            f[RUN_CONCEPTS[i].family() as usize] += n as f64;
        }
        let off: f64 = f[..Family::Front as usize].iter().sum();
        for x in f[..Family::Front as usize].iter_mut() {
            *x /= off.max(1.0);
        }
        let d = (self.def_snaps as f64).max(1.0);
        for c in Coverage::ALL {
            f[c.family() as usize] += self.cov[c as usize] as f64 / d;
        }
        f[Family::Pressure as usize] = self.blitz as f64 / d;
        // Fronts beyond the base four-man look (odd, tite, bear).
        f[Family::Front as usize] = self.fronts[3..].iter().map(|&x| x as f64).sum::<f64>() / d;
        f
    }
    /// The offense's snap on film.
    pub fn offense(&mut self, call: &OffCall, down: u8) {
        self.off_snaps += 1.0;
        let pass = !matches!(call.kind, PlayKind::Run(_));
        self.look[call.formation.look()][pass as usize] += 1.0;
        match call.kind {
            PlayKind::Pass(i) => {
                let c = film_concept(i);
                if let Some(x) = self.concepts.get_mut(c) {
                    *x += 1.0;
                }
                if call.fake
                    && let Some(x) = self.faked.get_mut(c)
                {
                    *x += 1.0;
                }
            }
            PlayKind::Run(r) => self.runs[r as usize] += 1.0,
            PlayKind::Rpo(r, i) => {
                self.runs[r as usize] += 0.5;
                if let Some(x) = self.concepts.get_mut(i) {
                    *x += 0.5;
                }
            }
            _ => {}
        }
        let d = (down.clamp(1, 4) - 1) as usize;
        self.by_down[d][1] += 1.0;
        self.by_down[d][0] += pass as u8 as f32;
    }
    /// The defense's snap on film.
    pub fn defense(&mut self, d: &DefCall) {
        self.def_snaps += 1.0;
        self.cov[d.coverage as usize] += 1.0;
        self.blitz += (d.pressure.extra() > 0) as u8 as f32;
        self.fronts[d.front as usize] += 1.0;
    }
}

/// A staff's matchup plan for one opponent (topic 5.4): their corner to
/// attack, their receiver to bracket, whether to spy their quarterback.
/// Player indexes are into the other team's players.
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Plan {
    pub target_cb: Option<usize>,
    /// You set `target_cb`: it goes on the cards of the passes you call
    /// (`first_look`), where a corner your staff would attack doesn't.
    #[serde(default)]
    pub cb_yours: bool,
    pub bracket: Option<usize>,
    /// How often two men go with `bracket` on an ordinary down
    /// (`bracket_rate`); every snap when you set him yourself.
    #[serde(default)]
    pub bracket_rate: f64,
    /// Only on third and fourth down with 4 or more to go, and there every
    /// time (`live::BracketWhen::Long`).
    #[serde(default)]
    pub bracket_long: bool,
    pub spy: bool,
    /// Their pass rusher to slide to, chip and double (A8).
    #[serde(default)]
    pub help_on: Option<usize>,
    /// Moves against the other team's tendencies (tendencies topic 4.4),
    /// each 0-1 by how sure the staff is.
    pub vs: VsHabits,
    /// Your answer to each of their personnel groups (update 2, G16): 11,
    /// 12, 10, 21 and the flexbone (option offense lane OP3).
    #[serde(default, deserialize_with = "padded")]
    pub answers: [Answer; ANSWERS],
    /// Moves an "if this, then that" line made during the game (G20): a
    /// safety down in the box, and how much more to run.
    #[serde(default)]
    pub box_up: bool,
    #[serde(default)]
    pub run_more: f64,
    /// Their deep threat (speed update S10a-S10d): the receiver whose speed
    /// our corners can't run with as the film shows it (an offense player
    /// index), and how much the staff fears him, 0-1.
    #[serde(default)]
    pub burner: Option<usize>,
    #[serde(default)]
    pub fear: f64,
    /// The man coverage share your word promised a corner (the promises
    /// on usage): the coordinator plays at least about this much (0 none).
    #[serde(default)]
    pub man_floor: f32,
    /// The shells your word promised (lane N2): at least about this share
    /// two-high (help over the top), single-high (a post safety) and Cover
    /// 1 robber (0 none).
    #[serde(default)]
    pub shell_floor: [f32; 3],
    /// How heavy a box the coordinator wants against this opponent, made
    /// before kickoff (`answers::box_plan`): on the log odds of the strong
    /// safety walking down, and against it the fifth back and the two-high
    /// shells (0 the typical plan).
    #[serde(default)]
    pub load: f64,
    /// And on the odds of a fifth back on the field, his plan for their
    /// groups this week apart from the box.
    #[serde(default)]
    pub light: f64,
    /// And on the two-high shells' weight, his plan for the shell.
    #[serde(default)]
    pub high: f64,
    /// What this team shows more and less of this week (`week`): its
    /// personnel, gun and motion, its man coverage and its blitzes.
    #[serde(default)]
    pub week: super::week::WeekPlan,
}

/// Your defense's answer to one of their personnel groups (update 2,
/// G16): the package (0 the staff's, 1 base, 2 nickel, 3 dime), the man
/// coverage share and the share with five or more rushers.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Answer {
    pub pkg: u8,
    pub man: Option<f32>,
    pub rush: Option<f32>,
}

/// The personnel groups you can answer.
pub const ANSWERS: usize = 5;

/// The slot of a personnel group among the answers.
pub fn answer_slot(p: Personnel) -> Option<usize> {
    match p {
        Personnel::P11 => Some(0),
        Personnel::P12 => Some(1),
        Personnel::P10 => Some(2),
        Personnel::P21 => Some(3),
        Personnel::Flex => Some(4),
        _ => None,
    }
}

/// Matchup moves that target the other team's habits (tendencies topic
/// 4.4): hard counts against a snap guesser, double moves and pump fakes
/// against route jumpers, kicking short of the goal line to a returner who
/// brings everything out, draws against edges who rush upfield. Each is
/// 0-1: how much the staff leans on it.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct VsHabits {
    pub hard_count: f64,
    pub double_moves: f64,
    pub kick_deep: f64,
    pub draws: f64,
}

/// What a staff's film study makes of a group's habit: the true mean with
/// an error that shrinks with study, and how hard it leans on a move
/// against it (none below about 13 on the scale).
pub fn read_habit(true_mean: f64, film_study: f64, rng: &mut Rng) -> f64 {
    let seen = true_mean + rng.normal(0.0, 0.15 * (21.0 - film_study).max(1.0));
    clamp((seen - 12.5) / 4.0, 0.0, 1.0)
}

/// What a coordinator has learned about this game.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Memory {
    pub run_epa: f64,
    pub runs: f64,
    pub pass_epa: f64,
    pub passes: f64,
    pub deep_epa: f64,
    pub deeps: f64,
    /// What the other defense has shown.
    pub blitzes: f64,
    /// Snaps of each coverage, in `Coverage` order.
    pub cov_seen: [f64; COVERAGE_COUNT],
    pub fronts_seen: [f64; 6],
    pub snaps_seen: f64,
    /// What the other offense has done.
    pub opp_pass: f64,
    pub opp_plays: f64,
    /// The passes the league would throw on the downs of the prep snaps in
    /// `opp_plays` (their film's downs, `film_pass_expected`): what they
    /// threw past it is how much they lean to the pass (`answers::box_plan`).
    #[serde(default)]
    pub opp_pass_xp: f64,
    pub opp_deep_epa: f64,
    pub opp_runs: f64,
    pub opp_quick: f64,
    /// The yards of their last runs (`answers::RECENT`) and their EPA on
    /// dropbacks in this game (`answers::Today`).
    #[serde(default)]
    pub opp_run_log: Vec<f32>,
    #[serde(default)]
    pub opp_pass_epa: f64,
    /// Their dropbacks today, one by one, and the drive they are on
    /// (`repeat::expect`).
    #[serde(default)]
    pub opp_pass_log: Vec<super::repeat::Seen>,
    #[serde(default)]
    pub opp_series: u16,
    /// What the defense has been sitting on, as this offense's booth sees
    /// it: how hard, by pass concept (`repeat::notice`).
    #[serde(default, deserialize_with = "padded")]
    pub sat_on: [f32; PASS_CONCEPTS.len()],
    /// The passes your staff has already told you about (`flow::sat_notes`).
    #[serde(default)]
    pub sat_told: Vec<u8>,
    /// The other offense's plays in this game alone, without the prep
    /// snaps in `opp_plays` (update 3, F32-F33).
    #[serde(default)]
    pub opp_game_plays: f64,
    /// Pass concepts the other offense has run, in `PASS_CONCEPTS` order.
    #[serde(deserialize_with = "padded")]
    pub opp_concepts: [f64; PASS_CONCEPTS.len()],
    /// How the other offense's looks part from its system's, on film and in
    /// this game (topic 7): for each look, how much its snaps could teach
    /// and how much more it ran than everyone's tape says (`guess::lesson`).
    #[serde(default)]
    pub opp_tell: Vec<[f64; 2]>,
    /// This offense's own runs and passes by look this game (self-scouting,
    /// topic 7.6).
    #[serde(deserialize_with = "looks")]
    pub own_look: Vec<[f64; 2]>,
    /// Run concepts: own (EPA sum, count) and the other offense's.
    #[serde(deserialize_with = "padded")]
    pub run_res: [[f64; 2]; RUN_CONCEPTS.len()],
    #[serde(deserialize_with = "padded")]
    pub opp_run_res: [[f64; 2]; RUN_CONCEPTS.len()],
    /// Snaps of film studied on the other side (topic 7.7: little early in
    /// the season, a lot by the playoffs).
    pub film: f64,
    pub plan: Plan,
    /// The system the other offense is known for (`guess`).
    #[serde(default)]
    pub opp_scheme: Option<OffScheme>,
}

impl Default for Memory {
    fn default() -> Memory {
        Memory {
            run_epa: 0.0,
            runs: 0.0,
            pass_epa: 0.0,
            passes: 0.0,
            deep_epa: 0.0,
            deeps: 0.0,
            blitzes: 0.0,
            cov_seen: [0.0; COVERAGE_COUNT],
            fronts_seen: [0.0; 6],
            snaps_seen: 0.0,
            opp_pass: 0.0,
            opp_plays: 0.0,
            opp_pass_xp: 0.0,
            opp_deep_epa: 0.0,
            opp_runs: 0.0,
            opp_quick: 0.0,
            opp_run_log: Vec::new(),
            opp_pass_epa: 0.0,
            opp_pass_log: Vec::new(),
            opp_series: 0,
            sat_on: [0.0; PASS_CONCEPTS.len()],
            sat_told: Vec::new(),
            opp_game_plays: 0.0,
            opp_concepts: [0.0; PASS_CONCEPTS.len()],
            opp_tell: vec![[0.0; 2]; LOOK_COUNT],
            own_look: vec![[0.0; 2]; LOOK_COUNT],
            run_res: [[0.0; 2]; RUN_CONCEPTS.len()],
            opp_run_res: [[0.0; 2]; RUN_CONCEPTS.len()],
            film: 0.0,
            plan: Plan::default(),
            opp_scheme: None,
        }
    }
}

/// The passes the league throws on a film's downs: each down's plays at the
/// level's pass rate on its typical distance (first and 10, second and 7,
/// third and 6, fourth and 3), level score, the second quarter. Film keeps
/// no distances, so this stands for its situations.
pub fn film_pass_expected(f: &Film, book: Book) -> f64 {
    const TOGO: [f64; 4] = [10.0, 7.0, 6.0, 3.0];
    f.by_down
        .iter()
        .enumerate()
        .map(|(d, x)| x[1] as f64 * tables::real_pass_rate((d as u8 + 1).min(3), TOGO[d], 0, 2, 900.0, book))
        .sum()
}

impl Memory {
    pub fn saw_defense(&mut self, d: &DefCall) {
        self.snaps_seen += 1.0;
        self.blitzes += (d.pressure.extra() > 0) as u8 as f64;
        self.cov_seen[d.coverage as usize] += 1.0;
        self.fronts_seen[d.front as usize] += 1.0;
    }

    /// Game prep (topic 5.1): the staff breaks down the other team's film,
    /// as deep as its film study allows and with errors. A team with no
    /// film yet (the opener) is studied from its staff's habits. The scheme
    /// a staff has always run is on everyone's tape: a few snaps' worth of
    /// it is known from day one (proposed, not confirmed).
    pub fn prepare(&mut self, opp: &Staff, opp_film: &Film, own: &Staff, book: Book, rng: &mut Rng) {
        let nfl = book == Book::Nfl;
        let study = clamp(own.film_study / 20.0, 0.05, 1.0);
        // How many of their snaps the staff can break down well: about 60
        // for a top staff, 20 for a poor one, never more than exist.
        let cap = 20.0 + 45.0 * study;
        // Habits: the shell and the scheme everyone knows.
        let habit = 12.0 * (0.4 + 0.6 * study);
        let mix = shell_mix(opp.shell);
        let tot: f64 = mix.iter().map(|x| x.1).sum();
        for &(cov, w) in &mix {
            self.cov_seen[cov as usize] += habit * w / tot;
        }
        self.blitzes += habit * clamp(0.24 + 0.012 * (opp.defense.aggressiveness - 10.0), 0.05, 0.6);
        self.snaps_seen += habit;
        self.opp_scheme = Some(opp.off_scheme);
        // Before the tape, a staff expects the usual offense it meets: a high
        // school one runs far more than the NFL's (high school sacks lane).
        // College staffs still start from the NFL's share.
        let usual = if book == Book::School { super::guide::usual_pass(book) } else { 0.58 };
        self.opp_pass += habit * (usual + opp.off_scheme.pass_lean());
        self.opp_plays += habit;
        self.opp_pass_xp += habit * usual;
        // The tape itself, scaled to what the staff can break down, with a
        // count error that grows as study falls.
        let noisy = |x: f32, rng: &mut Rng| (x as f64 * (1.0 + rng.normal(0.0, 0.35 * (1.0 - study)))).max(0.0);
        if opp_film.def_snaps > 0.0 {
            let k = (cap / opp_film.def_snaps as f64).min(1.0);
            for c in 0..COVERAGE_COUNT {
                self.cov_seen[c] += k * noisy(opp_film.cov[c], rng);
            }
            for f in 0..6 {
                self.fronts_seen[f] += k * noisy(opp_film.fronts[f], rng);
            }
            self.blitzes += k * noisy(opp_film.blitz, rng);
            self.snaps_seen += k * opp_film.def_snaps as f64;
        }
        if opp_film.off_snaps > 0.0 {
            let k = (cap / opp_film.off_snaps as f64).min(1.0);
            // The flexbone's looks (option offense OP1) are only on the
            // tape of a team that lined up in it: nothing to miscount, and
            // no draw, for the rest.
            let flex = LOOK_COUNT - 3 * SET_COUNT;
            let looks: Vec<[f64; 2]> = (opp_film.look.iter().enumerate())
                .map(|(i, b)| b.map(|x| if i >= flex && x == 0.0 { 0.0 } else { k * noisy(x, rng) }))
                .collect();
            self.learn_looks(&looks, nfl);
            for (a, b) in self.opp_concepts.iter_mut().zip(&opp_film.concepts) {
                *a += k * noisy(*b, rng);
            }
            let passes: f32 = opp_film.by_down.iter().map(|x| x[0]).sum();
            self.opp_pass += k * passes as f64;
            self.opp_plays += k * opp_film.off_snaps as f64;
            self.opp_pass_xp += k * film_pass_expected(opp_film, book);
            self.film = k * opp_film.off_snaps as f64;
        }
    }

    /// Film studied with your own eyes (game day topic 1): every snap of
    /// it read as it really was, no cap and no count error.
    pub fn study(&mut self, f: &Film, book: Book) {
        let nfl = book == Book::Nfl;
        for c in 0..COVERAGE_COUNT {
            self.cov_seen[c] += f.cov[c] as f64;
        }
        for k in 0..6 {
            self.fronts_seen[k] += f.fronts[k] as f64;
        }
        self.blitzes += f.blitz as f64;
        self.snaps_seen += f.def_snaps as f64;
        let looks: Vec<[f64; 2]> = f.look.iter().map(|b| [b[0] as f64, b[1] as f64]).collect();
        self.learn_looks(&looks, nfl);
        for (a, b) in self.opp_concepts.iter_mut().zip(&f.concepts) {
            *a += *b as f64;
        }
        self.opp_pass += f.by_down.iter().map(|x| x[0] as f64).sum::<f64>();
        self.opp_plays += f.off_snaps as f64;
        self.opp_pass_xp += film_pass_expected(f, book);
        self.film += f.off_snaps as f64;
    }

    fn rate(&self, x: f64) -> f64 {
        (x + 1.0) / (self.snaps_seen + 4.0)
    }

    /// The share of the coverages seen, on film and today, with two deep
    /// safeties.
    pub fn two_high(&self) -> f64 {
        self.cov_seen.iter().enumerate().filter(|(k, _)| Coverage::ALL[*k].high() == 2).map(|x| x.1).sum::<f64>()
            / self.cov_seen.iter().sum::<f64>().max(1.0)
    }

    /// Their looks on film, against how their system lines up (`guess`).
    fn learn_looks(&mut self, looks: &[[f64; 2]], nfl: bool) {
        let scheme = self.opp_scheme.unwrap_or(OffScheme::WestCoast);
        let usual = guess::film_odds(looks);
        self.opp_tell.resize(LOOK_COUNT, [0.0; 2]);
        for (k, (a, &[r, p])) in self.opp_tell.iter_mut().zip(looks).enumerate() {
            if r + p > 0.0 {
                let [v, more] = guess::film_lesson(scheme, nfl, k, usual, r, p);
                a[0] += v;
                a[1] += more;
            }
        }
    }
}

/// The quarterback's check to a pass at the line (topic 3.3): a quick
/// answer every offense carries, slant-flat on short yardage, curl-flat on
/// longer.
pub fn quick_check(togo: f64) -> usize {
    if togo <= 4.0 { concept("slant-flat") } else { concept("curl-flat") }
}

/// The game situation a call is made in.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Situation {
    pub down: u8,
    pub togo: f64,
    pub yardline_100: f64,
    pub score_diff: i32,
    pub quarter: u8,
    /// Seconds left in the half and in the game.
    pub half_left: f64,
    pub game_left: f64,
    pub timeouts: u8,
    pub opp_timeouts: u8,
    /// Garbage time (`garbage`): how much the offense plays to end a won
    /// game (0-1), whether it has given up on a lost one, and the same for
    /// the defense.
    pub ease: f64,
    pub concede: bool,
    pub def_ease: f64,
    pub def_concede: bool,
    /// The typical coach's read at the same score and time (`garbage::Read`):
    /// the real calls already hold it, so the offense's own read counts
    /// only as far as it parts from it.
    #[serde(default)]
    pub typical_ease: f64,
    #[serde(default)]
    pub typical_concede: bool,
    /// Below the NFL: calls start from the real college habits.
    pub college: bool,
    /// High school: `college` too, but its own share of throws (`Book`).
    #[serde(default)]
    pub school: bool,
    /// The league's lean toward passing (the other leagues' books, X7).
    pub lean: f64,
    /// How far the weather moves the call toward the run (minor bug 144).
    #[serde(default)]
    pub weather: f64,
    /// In the second quarter's last two minutes, whether the offense goes
    /// for points before the half (engine gaps item 17): the game's sum of
    /// its spot, the score and both sides' timeouts. A side that doesn't
    /// plays the half out.
    #[serde(default)]
    pub half_go: bool,
    /// What the staff reads into its fourth-down sums from the two teams and
    /// the level (engine gaps item 20); the default on every other down.
    #[serde(default)]
    pub fourth: FourthRead,
    /// A try after a touchdown, played from scrimmage. It is no down: it
    /// calls from the real tries' mix (`TRY_PASS`), and the short field's
    /// lean by down (`RED_ZONE_PASS`) passes it by (lane EG6).
    #[serde(default)]
    pub trying: bool,
    /// How many yards farther than the level's typical kicker his own kicks
    /// from today (`Game::kick_reach`), for a one-score game's last drive.
    #[serde(default)]
    pub kick_reach: f64,
    /// A field goal wins the game, the ball is in his kicker's range and
    /// the offense plays for the kick (`Game::plays_for_kick`): it runs the
    /// clock down instead of hurrying.
    #[serde(default)]
    pub for_kick: bool,
}

/// The two teams and the level in a fourth-down sum (engine gaps item 20):
/// how far this matchup's short yardage moves the chance to convert (on its
/// log odds), the punt's expected net yards, and how far behind the line of
/// scrimmage a missed field goal gives the ball over. The default is the
/// NFL's typical teams: no edge, a 41-yard net punt and the spot of the
/// kick, 7 yards back.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FourthRead {
    pub conv: f64,
    pub punt: f64,
    pub miss_back: f64,
    /// In overtime, what this possession has to do (`Overtime4th`); None in
    /// regulation and on a timed overtime's first possession, which plays
    /// like any other.
    pub ot: Option<Overtime4th>,
}

/// What a possession in overtime needs, for the side with the ball. Overtime
/// has no clock to read it from in college and high school, and in the NFL's
/// a punt can end the game, so the game says it outright.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum OvertimeBall {
    /// The first series of a round that starts from a spot (college and high
    /// school): the other side answers.
    First,
    /// Level, and the other side has had its chance: any score wins.
    AnyScoreWins,
    /// Behind on its last possession: without the points it has lost.
    MustScore,
}

/// A fourth down in overtime (`FourthRead::ot`).
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Overtime4th {
    pub ball: OvertimeBall,
    /// Series start from a spot, so a punt only ends this one.
    pub untimed: bool,
    /// The chance the field goal is good, 0 from past the kicker's range.
    pub make: f64,
    /// The win chance of going for it, punting and kicking
    /// (`win_chance::overtime_fourth`).
    pub win: [f64; 3],
}

impl Default for FourthRead {
    fn default() -> FourthRead {
        FourthRead { conv: 0.0, punt: 41.0, miss_back: 7.0, ot: None }
    }
}

/// What a fourth down is worth to the side with the ball, on one scale: win
/// chances in a game (`Game::fourth_worth`), expected points from the spot
/// alone (`fourth_ev`). Kept and lost are the first down made and missed.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FourthWorth {
    pub conv: f64,
    pub kept: f64,
    pub lost: f64,
    pub punt: f64,
    /// The field goal, its make counted; None from past the kicker's range.
    pub kick: Option<f64>,
    /// How much more the field goal is worth than the punt in points, the
    /// other side's next ball counted (0 where the whole scale is points).
    pub points: f64,
    /// The same fourth down for the typical sides behind the real go rates:
    /// how far the chance to convert stands above what going needs
    /// (`FourthWorth::room`).
    pub typical: f64,
}

impl FourthWorth {
    pub fn go(&self) -> f64 {
        self.conv * self.kept + (1.0 - self.conv) * self.lost
    }
    /// The better of the punt and the field goal.
    pub fn best(&self) -> f64 {
        self.kick.map_or(self.punt, |k| k.max(self.punt))
    }
    /// How far the chance to convert stands above the chance going for it
    /// needs to beat the better kick. Nothing when the call hardly matters.
    pub fn room(&self) -> f64 {
        let swing = self.kept - self.lost;
        if swing < 0.002 {
            return 0.0;
        }
        clamp(self.conv - (self.best() - self.lost) / swing, -1.0, 1.0)
    }
}

/// The log odds of converting by the exact yards to go, as the engine's own
/// fourth downs go (NFL then below it, 3,200 games each, straight between
/// the steps): 70% and 75% with a yard to go, 60% and 61% with two, 44% and
/// 40% with five, 24% and 22% with ten. The real NFL's go 70, 60, 54 and
/// 31%. The old curve stood above the engine's own from three yards out.
const CONV_YARDS: [f64; 12] = [0.4, 1.0, 1.75, 2.5, 3.5, 5.0, 7.0, 9.0, 11.5, 14.0, 18.0, 25.0];
const CONV_ODDS: [[f64; 12]; 2] = [
    [1.02, 0.87, 0.47, 0.33, 0.04, -0.25, -0.72, -0.98, -1.4, -1.8, -2.6, -3.2],
    [1.38, 1.1, 0.55, 0.28, 0.0, -0.4, -0.82, -1.0, -1.6, -2.0, -2.6, -3.5],
];

/// The chance to convert on fourth down from the exact yards to go, moved on
/// its log odds by the matchup (`FourthRead::conv`).
pub fn fourth_conv(togo: f64, edge: f64, college: bool) -> f64 {
    let odds = &CONV_ODDS[college as usize];
    let t = clamp(togo, CONV_YARDS[0], CONV_YARDS[11]);
    let k = CONV_YARDS[1..11].iter().filter(|&&y| t > y).count();
    let f = (t - CONV_YARDS[k]) / (CONV_YARDS[k + 1] - CONV_YARDS[k]);
    let lo = odds[k] + f * (odds[k + 1] - odds[k]) + edge;
    clamp(1.0 / (1.0 + (-lo).same_exp()), 0.02, 0.93)
}

impl Situation {
    /// Whose real pass rates the calls here start from.
    pub fn book(&self) -> Book {
        match (self.college, self.school) {
            (false, _) => Book::Nfl,
            (true, false) => Book::College,
            (true, true) => Book::School,
        }
    }
    pub fn clock(&self) -> Clock {
        if self.half_left <= 120.0 {
            Clock::TwoMinute
        } else if self.quarter >= 4 && self.half_left <= 420.0 {
            Clock::Late
        } else {
            Clock::Normal
        }
    }
    /// The offense needs to stop the clock. A team that has decided the game
    /// is won, or lost, doesn't. Behind late, the clock is short for the
    /// scores it still needs (late-game calling, realism audit item 11): one
    /// score needs only the last two minutes' drill, and each more score
    /// needs another drive and the ball back (`HURRY_SCORE`). Real NFL sides
    /// down one score throw 50-61% of first and second downs from 7:00 to
    /// 3:00 and go no-huddle about one snap in ten, and down two scores
    /// 82-90% and 40% from 5:00 (nflverse 2021-25).
    pub fn hurry(&self) -> bool {
        if self.ease >= 0.5 || self.concede || self.for_kick {
            return false;
        }
        let scores = (-self.score_diff + 7).div_euclid(8);
        (self.half_left <= 120.0 && self.score_diff <= 0 && self.quarter >= 4)
            || (self.quarter >= 4 && self.score_diff < 0 && self.half_left <= 120.0 + HURRY_SCORE * (scores - 1) as f64)
            || (self.quarter == 2 && self.half_left <= 120.0 && self.half_go)
    }
    /// Where the ball is for a last drive's calls: the yards to go to the end
    /// zone less what his kicker's leg has on the level's typical one.
    pub fn kick_spot(&self) -> f64 {
        self.yardline_100 - self.kick_reach
    }
    /// The pressure a caller feels (topic 6.5): behind in the second half.
    pub fn pressure(&self) -> f64 {
        if self.quarter >= 3 && self.score_diff < 0 {
            clamp(-self.score_diff as f64 / 14.0, 0.0, 1.0) * if self.quarter >= 4 { 1.0 } else { 0.6 }
        } else {
            0.0
        }
    }
}

/// What the offense has to call with.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct OffCtx {
    pub has_fb: bool,
    pub te_count: usize,
    /// How much of a runner the quarterback is, 0-1.
    pub qb_run: f64,
    /// His legs against his league's typical starter, in points
    /// (`flow::qb_legs`): below the NFL his runs are called on it.
    #[serde(default)]
    pub qb_legs: f64,
    pub level: Level,
    /// This week's game plan as a share of the playbook (calendar T6.2).
    pub plan: f64,
    /// Designed plays on this week's sheet (update 3, F27): playbook
    /// number and the look it was drawn from.
    #[serde(default)]
    pub designs: [Option<(u16, Personnel, Backfield, Set)>; 8],
    /// How much the offense leans on its raw burner (speed update S10),
    /// 0-1; 0 without one who can go.
    #[serde(default)]
    pub burner: f64,
    /// How much more the caller goes deep for the man promised shots (the
    /// promises on usage), 0 without one.
    #[serde(default)]
    pub shots: f64,
    /// The game plan keeping your word (the promises on usage, lane N2):
    /// nothing for a team whose plan holds none (every AI team).
    #[serde(default)]
    pub lean: Lean,
    /// Players a side under this game's rule book: 11, the CFL's 12 or
    /// arena football's 8. The call is made in 11-man groups and the game
    /// fields the book's own set for them (`Personnel::for_players`), so
    /// the concept is picked among the ones that set can run (lane SF2).
    #[serde(default = "eleven")]
    pub players: u8,
    /// What each call gains from the offense's own men (lane SF10,
    /// `roster_fit`): nothing for the typical team, and nothing where no
    /// roster is read (a draft of your call sheet before the week).
    #[serde(skip)]
    pub fit: super::roster_fit::OffFit,
    /// The share of throws his quarterback will take to a run at the line
    /// on a kill down (`flow::kill_share`).
    #[serde(default)]
    pub kill: f64,
    /// How much of a sack sits in the caller's head on this snap: 1 on the
    /// dropback after one, `talk::HIT_FELT` after a hit as his man threw,
    /// with what last week's hits left (`after_hit`).
    #[serde(default)]
    pub shaken: f64,
}

impl OffCtx {
    /// A typical roster with nothing asked of the caller.
    pub(crate) fn plain() -> OffCtx {
        OffCtx {
            has_fb: true,
            te_count: 3,
            qb_run: 0.0,
            qb_legs: 0.0,
            level: Level::NFL,
            plan: 1.0,
            designs: [None; 8],
            burner: 0.0,
            shots: 0.0,
            lean: Lean::default(),
            players: 11,
            fit: Default::default(),
            kill: 0.0,
            shaken: 0.0,
        }
    }
}

fn eleven() -> u8 {
    11
}

/// How the game plan leans the calls to keep your promises on usage
/// (`roster::Keep`, set from your open promises; lane N2). Each part is 0
/// (or None) unless a promise asks for it, so a plan without one calls
/// exactly as before. Sizes are Claude's (proposed, not confirmed).
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Lean {
    /// Added to the pass rate (throws for the quarterback promised them).
    pub pass: f64,
    /// The run fake's odds weigh 1 + this (`fake_chance`).
    pub play_action: f64,
    /// Added to the gun lean: more shotgun (+) or under center (-).
    pub gun: f64,
    /// A personnel group the caller goes to more (21 for a back promised a
    /// fullback, 12 for a tight end promised the Y).
    pub personnel: Option<Personnel>,
    /// Run families (inside zone, outside zone, gap, option) weigh 1 + this.
    pub family: [f64; 4],
    /// The quarterback's designed runs weigh 1 + this; below 0, none.
    pub qb_runs: f64,
    /// Screens, the quick game (and RPO throws), jet sweeps and seven-man
    /// protections weigh 1 + this.
    pub screens: f64,
    pub quick: f64,
    pub jet: f64,
    pub protect: f64,
    /// You drew up a goal line offense: at the 3 or closer the caller
    /// brings out the heavy sets it plays from (`groups::short_book`).
    pub goal_line: bool,
}

/// A run concept's family for the promises on usage (8.4): 0 inside zone
/// (with the zone read), 1 outside zone (with the toss), 2 gap (power,
/// counter, duo, trap, iso, buck sweep, QB power), 3 option; None for the
/// draw, the sneak and the jet sweep.
pub fn run_family(rc: RunConcept) -> Option<usize> {
    use RunConcept::*;
    match rc {
        InsideZone | ZoneRead => Some(0),
        OutsideZone | Toss | RocketToss => Some(1),
        Power | Counter | Duo | Trap | Iso | BuckSweep | QbPower => Some(2),
        SpeedOption | TripleOption | Midline => Some(3),
        Draw | Sneak | JetSweep => None,
    }
}

/// The quarterback carries by design (a sneak, QB power, the zone read's
/// keep, the speed option): what "no designed runs" takes off the sheet.
pub fn qb_designed(rc: RunConcept) -> bool {
    matches!(
        rc,
        RunConcept::Sneak | RunConcept::QbPower | RunConcept::ZoneRead | RunConcept::SpeedOption | RunConcept::Midline
    )
}

/// How hard the caller goes to the personnel group your word needs, as a
/// head coach's firm guideline does (proposed, not confirmed).
pub const PERSONNEL_LEAN: f64 = 0.8;

/// The designed plays on a team's sheets, dry and wet, first eight.
pub fn sheet_designs(prep: &Prep) -> [Option<(u16, Personnel, Backfield, Set)>; 8] {
    let mut out: [Option<(u16, Personnel, Backfield, Set)>; 8] = [None; 8];
    let mut n = 0;
    for &SheetCall(p, b, set, kind, ..) in prep.sheet.iter().chain(&prep.wet).flat_map(|x| &x.1) {
        if let PlayKind::Pass(i) = kind
            && i >= PASS_CONCEPTS.len()
            && n < out.len()
            && !out[..n].iter().flatten().any(|d| d.0 as usize == i)
        {
            out[n] = Some((i as u16, p, b, set));
            n += 1;
        }
    }
    out
}

fn weigh<T: Copy>(rng: &mut Rng, items: &[(T, f64)]) -> T {
    weigh_where(rng, items, |_| true).expect("weigh: no positive weight")
}

/// `weigh` over only the items `keep` passes, as if they were copied out
/// first: the same sum, the same draw and the same walk. None, with no
/// draw taken, when none of them has a positive weight.
fn weigh_where<T: Copy>(rng: &mut Rng, items: &[(T, f64)], keep: impl Fn(T) -> bool) -> Option<T> {
    // Rng::weighted over only the positive weights, without copying them
    // out.
    let total: f64 = items.iter().filter(|x| x.1 > 0.0 && keep(x.0)).map(|(_, w)| w).sum();
    if total <= 0.0 {
        return None;
    }
    let mut roll = rng.next() * total;
    let mut last = None;
    for &(item, w) in items.iter().filter(|x| x.1 > 0.0 && keep(x.0)) {
        roll -= w;
        if roll < 0.0 {
            return Some(item);
        }
        last = Some(item);
    }
    last
}

/// What a memo is keyed on: the situation's slot in the caller's own list,
/// then only what the weights read of the snap.
type ConceptKey = (usize, bool, bool, Option<Personnel>, u8, bool);
type RunKey = (usize, bool, bool, bool, u8);
type CoverageKey = (usize, usize, Personnel, DefPersonnel);

/// The weights a play caller has already worked out for a snap like this
/// one (the coordinators' draft at kickoff calls thousands of snaps from
/// one memory in a few situations). A memo holds for one staff, memory and
/// context only. It keeps the weights as they were worked out, so a call
/// draws from the same list with or without it.
#[derive(Default)]
pub struct CallMemo {
    concepts: Vec<(ConceptKey, Vec<(usize, f64)>)>,
    /// What the fake adds against the looks this caller expects
    /// (`fake_gain`): the same for every snap of one memory.
    fake_gain: Option<f64>,
    runs: Vec<(RunKey, Vec<(RunConcept, f64)>)>,
    coverages: Vec<(CoverageKey, [(Coverage, f64); COVERAGE_COUNT])>,
}

/// Where a memo keeps the weights of an option staff's Wing-T snaps: past
/// every slot of its caller's list of situations.
const WING_SLOTS: usize = 1 << 16;

/// How far into the modern game the season is (topic 9.1): motion, RPOs
/// and empty sets grew through the 2010s.
fn era(year: i32, from: i32, years: f64) -> f64 {
    clamp((year - from) as f64 / years, 0.0, 1.0)
}

/// How hard the caller leans on what the numbers say (topic 6.3): about
/// nothing for a poor one, a strong lean for an elite one. Fitted on
/// `dynasty_check value` so an 18 against a 4 swings the real 3-7 points a
/// game (proposed, not confirmed).
pub const TRUST: f64 = 0.55;

/// How far a caller of the usual creativity leans to the plays that look at
/// his best man first (lane D06), on the log of a pass's weight a 10 points
/// the man it looks at first is behind his best man on the field, both as
/// receivers over their league's typical man (`roster_fit::Hands`). Fitted
/// last, on both call tables, to how real NFL clubs spread their targets
/// over their top five men (32.2, 23.6, 17.8, 14.5 and 11.9 of 100;
/// `docs/match-engine.md`, "Your call sets the passer's first look").
/// Proposed, not confirmed.
pub const LOOK_LEAN: f64 = 0.9;

/// The lean of each pass's weight (its log) toward the plays that look at the
/// caller's best man first, about the mean of the plays that are read in
/// order, so a screen is called as often as without it.
fn look_leans(ctx: &OffCtx, p: Personnel, cr: f64) -> impl Fn(usize) -> f64 + use<> {
    let hands = ctx.fit.hands;
    let size = LOOK_LEAN * cr / trust(12.0) / 10.0;
    let behind = move |i: usize| hands.first(i, p).map(|[man, best]| man - best);
    let own: Vec<f64> = if size > 0.0 && hands != Default::default() {
        (0..PASS_CONCEPTS.len()).filter(|&i| !is_rpo_half(&PASS_CONCEPTS[i])).filter_map(behind).collect()
    } else {
        Vec::new()
    };
    let mean = own.iter().sum::<f64>() / own.len().max(1) as f64;
    let on = !own.is_empty();
    move |i| if on { behind(i).map_or(0.0, |b| size * (b - mean)) } else { 0.0 }
}

fn trust(skill: f64) -> f64 {
    let x = clamp((skill - 1.0) / 19.0, 0.0, 1.0);
    TRUST * x * x
}

/// A straight drop's share under center, of the system's own under-center
/// lean, how far the caller's tell moves it for each point it is off the
/// typical caller's, and the hurry-up's share of it (proposed, not
/// confirmed: 5.9% of the test league's straight drops, a league with more
/// under-center systems than the world's, 4.5% on the world's mix; real
/// 4.0% of straight drops and 18.7% of screens, 5.6% together, FTN 2022-25).
const DROP_UC_SHARE: f64 = 0.08;
const DROP_UC_TELL: f64 = 4.0;
const TELL_TYPICAL: f64 = 0.2;
const DROP_UC_HURRY: f64 = 0.25;

/// The offensive call.
pub fn call_offense(staff: &Staff, mem: &Memory, sit: &Situation, ctx: &OffCtx, rng: &mut Rng) -> OffCall {
    call_offense_memo(staff, mem, sit, ctx, rng, None)
}

/// The offensive call with a memo of the weights already worked out for
/// this staff, memory and context (`CallMemo`), and this snap's slot in
/// the caller's list of situations.
pub fn call_offense_memo(
    staff: &Staff,
    mem: &Memory,
    sit: &Situation,
    ctx: &OffCtx,
    rng: &mut Rng,
    memo: Option<(&mut CallMemo, usize)>,
) -> OffCall {
    // An option staff that mixes in the Wing-T calls some of its snaps out
    // of that book (option offense OP2), its weights kept apart.
    if staff.off_scheme == OffScheme::Option && staff.option.wing > 0.0 && rng.chance(staff.option.wing) {
        let wing = Staff { off_scheme: OffScheme::WingT, ..*staff };
        return call_offense_memo(&wing, mem, sit, ctx, rng, memo.map(|(m, slot)| (m, slot + WING_SLOTS)));
    }
    let c = &staff.offense;
    let scheme = staff.off_scheme;
    let year = staff.year;
    let mut p_pass = league_pass(sit);
    // Pressure changes coaches (topic 6.5): behind late a gambler throws
    // more, a tight one sticks to the run.
    // Every lean of his below moves the odds of the call, not a fixed share
    // of snaps: sized as shares at even odds (a lean of 0.09 there is 0.09),
    // it moves a snap the situation has nearly decided far less (late-game
    // calling, realism audit item 11: added as shares, the leans took NFL
    // sides up 9 or more with 8:00 to 2:00 left from the table's 17% to 21%;
    // an air raid coach protecting a lead late still runs it out).
    let agg = c.aggressiveness + 4.0 * c.nerve * sit.pressure();
    let mut lean = scheme.pass_lean() + 0.006 * (agg - 10.0) + sit.lean;
    // In-game learning (topic 3.2): lean toward what has worked, faster
    // and more accurately for a sharp coordinator.
    if mem.runs + mem.passes >= 8.0 {
        // Passing always averages more EPA than running (about +0.12 a play in
        // the NFL) and coaches still run 42%: only a gap beyond that moves them.
        let diff = mem.pass_epa / mem.passes.max(1.0) - mem.run_epa / mem.runs.max(1.0) - 0.12;
        let sharp = c.adaptation / 20.0;
        let noise = rng.normal(0.0, 0.25 * (1.0 - sharp));
        lean += clamp((diff + noise) * 0.22 * sharp, -0.12, 0.12);
    }
    // The head coach's run share (update 2, G2): the caller leans toward it
    // by its firmness on every down; the clock and the score still rule.
    if let Some((run, k)) = staff.guide.run.pull() {
        // His habit as he calls it here: the league's book leans too.
        let own = super::guide::habit_pass(sit.book(), scheme, c.aggressiveness) + sit.lean;
        lean += k * ((1.0 - run) - own);
    }
    // A line in your plan (G20): run it more.
    lean -= mem.plan.run_more;
    // Your word to the quarterback (the promises on usage): throw more.
    lean += ctx.lean.pass;
    // Bad weather: more runs, the same throws (`Game::weather_lean`).
    lean -= sit.weather;
    p_pass = lean_odds(clamp(p_pass, 0.01, 0.99), EVEN_ODDS * lean);
    // The hurry-up before the half when going for points. In the fourth
    // quarter the table's late and two-minute rows already hold how real
    // sides that must hurry call it (late-game calling, realism audit item
    // 11: a floor of 0.85 there took NFL sides down one score with 5:00 to
    // 2:00 left to 77% on first and second down, real 58-64%).
    if sit.hurry() && sit.quarter == 2 {
        p_pass = p_pass.max(0.85);
    }
    // Garbage time (late-game calling, realism audit item 11): the table
    // already holds how the typical coach calls a decided game at this
    // score and time, the leader running it out and a beaten side that stops
    // forcing it. His own read moves the call only as far as it parts from
    // the typical coach's (`garbage::Read::typical_ease`): a bad sport who
    // reads a rout as still alive keeps throwing, a good one who sees it won
    // sooner runs, a coach who gives up sooner than most stops forcing it.
    let off_typical = EASE_RUN * (sit.ease - sit.typical_ease)
        + CONCEDE_RUN * (sit.concede as u8 as f64 - sit.typical_concede as u8 as f64);
    if off_typical != 0.0 {
        p_pass = lean_odds(clamp(p_pass, 0.01, 0.99), -off_typical);
    }
    if sit.togo <= 1.0 && sit.down >= 3 {
        p_pass = p_pass.min(0.45);
    }
    // The table counts plays as they were run. With the check to a run
    // against two high on, some of his throws end as runs, so he sends in
    // more of them: the look decides which snaps are the runs, not how many
    // there are.
    if kill_down(sit) {
        p_pass /= 1.0 - ctx.kill;
    }
    let p_pass = clamp(p_pass, 0.03, 0.97);
    let mut pass = rng.chance(p_pass);
    let strength = if rng.chance(0.5) { 1.0 } else { -1.0 };
    let short = short_call(sit);
    let hurry = sit.hurry();
    let tell = tell_of(c);
    // The run fake (scheme-fit item 3): decided with the throw, before the
    // look, so a fake comes from the run's own personnel and backfield (real
    // NFL 2024: 53% of play-action dropbacks under center, as 51% of runs;
    // 4% of straight drops). A straight drop is `drop`.
    let mut memo = memo;
    let p_fake = fake_chance(staff, mem, sit, ctx, memo.as_mut().map(|(m, _)| &mut **m));
    let mut fake = pass && rng.chance(p_fake);
    let drop = pass && !fake;
    let want = wanted(staff, ctx);
    let week = &mem.plan.week;
    let spot = Spot::at(sit, ctx);
    // The group fits the call (lane SF2, item 1): the fake comes from the
    // run's groups, not the dropback's. 2024 NFL on 1st and 10, screens,
    // RPOs and sneaks left out: 12 personnel on 34% of runs, 37% of play
    // action and 24% of straight dropbacks; 13 on 5.5%, 5.8% and 2.9%
    // (nflverse with FTN charting).
    let personnel = weigh(rng, Groups::of(staff, spot, drop, tell, ctx, want, pass, trust(c.creativity), week).all());
    let gun = rng.chance(gun_chance(scheme, staff.option, ctx, drop, tell, hurry, week.gun));
    // As `backfield_chance` reads it back. A two-back package goes under
    // center on a run or a fake; on a straight drop it lines up in the gun
    // as the draw above says (minor bug 411).
    let backfield = if matches!(personnel, Personnel::P21 | Personnel::P22) && !hurry && !drop {
        Backfield::UnderCenter
    } else if gun {
        if matches!(scheme, OffScheme::WideZone | OffScheme::SpreadOption) && rng.chance(0.2) {
            Backfield::Pistol
        } else {
            Backfield::Shotgun
        }
    } else if scheme == OffScheme::WideZone && rng.chance(0.3) {
        Backfield::Pistol
    } else {
        Backfield::UnderCenter
    };
    // No fake from empty (no back to fake to): the straight drops carry the
    // empty sets, so a dropback is in empty as often as before.
    let set =
        pick_set(scheme, personnel, drop, short, year, if drop { 1.0 / (1.0 - p_fake).max(0.1) } else { 1.0 }, rng);
    let mut formation = Formation { personnel, backfield, set, strength, motion: Motion::None };
    // Self-scouting (topic 7.6): a creative caller who sees he has become
    // predictable from a look breaks it on purpose, where the snap leaves
    // him the choice: as often as either call fits it (4 p (1 - p), all of
    // it at even odds). When the clock and the score have made the call,
    // protecting a lead late or chasing one, he doesn't trade it to break a
    // tendency (late-game calling, realism audit item 11: before, a leader's
    // run-heavy looks flipped about one run in nine to a pass late, so NFL
    // sides up 9 or more with 8:00 to 2:00 left threw 25%, real 12-18%).
    let [r0, p0] = mem.own_look[formation.look()];
    let n0 = r0 + p0;
    let mut why = "";
    if n0 >= 4.0 && !hurry && !short {
        let p_run = r0 / n0;
        let flip = 0.45 * c.creativity / 20.0 * 4.0 * p_pass * (1.0 - p_pass);
        if !pass && p_run >= 0.75 && rng.chance(flip) {
            pass = true;
            fake = formation.set != Set::Empty && rng.chance(p_fake);
            why = "breaking our run tendency from this look";
        } else if pass && p_run <= 0.15 && rng.chance(flip) {
            pass = false;
            fake = false;
            why = "breaking our pass tendency from this look";
        }
    }
    formation.motion = pick_motion(scheme, &formation, pass, year, ctx, week.motion, rng);
    let mut call = if pass {
        let concept = pick_concept(staff, mem, sit, &formation, ctx, fake, rng, memo);
        // A designed play runs from the set it was drawn in.
        if let Some(&(_, _, b, set)) = ctx.designs.iter().flatten().find(|d| d.0 as usize == concept) {
            formation.backfield = b;
            formation.set = set;
        }
        // Empty needs a quick answer or a full progression; it can't use
        // six- or seven-man protection.
        if formation.set == Set::Empty && pass_concept(concept).protection != Protection::Standard {
            formation.set = Set::Trips;
        }
        let mut call = OffCall::new(formation, PlayKind::Pass(concept), strength, hurry);
        call.fake = fake && takes_fake(pass_concept(concept)) && formation.set != Set::Empty;
        // An RPO comes off the pass side of the sheet too: real ones
        // replace runs and quick throws alike, and the real pass rates
        // count their throws as passes and their handoffs as runs. Drawn
        // from runs alone, their throws came on top of the real rate (FBS
        // teams up 28+ passed 32% in the fourth quarter, real 28%; minor
        // bug 142, proposed, not confirmed).
        let pc = pass_concept(concept);
        // How often one takes a pass's place depends on how much he is
        // passing (`rpo_for_pass`).
        if !call.play_action()
            && pc.depth != PassDepth::Screen
            && let Some(p) = rpo_chance(staff, sit, &formation, RunConcept::InsideZone, ctx, short)
            && let Some(i) = pick_rpo(p * rpo_for_pass(p_pass), &formation, ctx, rng)
        {
            call.kind = PlayKind::Rpo(RunConcept::InsideZone, i);
            run_away(&mut call);
            why = "a quick throw with a run tagged on for the defender in conflict";
        }
        call
    } else {
        if formation.set == Set::Empty {
            formation.set = Set::Trips;
        }
        let rc = pick_run(staff, mem, sit, &mut formation, ctx, short, rng, memo);
        // A jet sweep goes the way the motion man runs: across, away from
        // where he lined up.
        let dir = if rc == RunConcept::JetSweep || rc == RunConcept::Counter || rng.chance(0.3) {
            -strength
        } else {
            strength
        };
        let mut call = OffCall::new(formation, PlayKind::Run(rc), dir, hurry);
        option_look(&mut call);
        // An RPO (topic 1): the same run with a quick throw attached.
        if let Some(p) = rpo_chance(staff, sit, &call.formation, rc, ctx, short)
            && let Some(i) = pick_rpo(p, &call.formation, ctx, rng)
        {
            call.kind = PlayKind::Rpo(rc, i);
            run_away(&mut call);
            why = "a run with a throw tagged on for the defender in conflict";
        }
        call
    };
    // A kill call (topic 3.3): two plays in the huddle, the quarterback
    // picks at the line. Coaches who give the quarterback that freedom do
    // it on early downs.
    if !hurry && sit.down <= 2 && !short {
        call.alt = Some(match call.kind {
            PlayKind::Run(_) | PlayKind::Rpo(..) => {
                PlayKind::Pass(if sit.togo >= 8.0 { concept("curl-flat") } else { concept("slant-flat") })
            }
            _ => PlayKind::Run(RunConcept::InsideZone),
        });
    }
    if why.is_empty() {
        why = call_why(staff, mem, sit, &call);
    }
    call.why = why;
    call
}

/// A run with a bubble tagged on it goes away from the bubble, as staffs
/// draw it: the linebackers flow with the run and leave the throw, where a
/// run to the same side brought them to it.
pub fn run_away(call: &mut OffCall) {
    if let PlayKind::Rpo(_, i) = call.kind
        && pass_concept(i).depth == PassDepth::Screen
        && let Some(&r) = pass_concept(i).reads.first()
    {
        call.dir = if align(&call.formation, r, 0.0, 0.0).y > 0.0 { -1.0 } else { 1.0 };
    }
}

/// How often the league throws here, from the down, the distance, the
/// score, the clock and the field: where every caller starts, and where
/// every defense's guess does (`guess`).
pub(super) fn league_pass(sit: &Situation) -> f64 {
    // A try from scrimmage is no down: it calls from the real tries' mix
    // (`TRY_PASS`, lane EG6), not from first and goal.
    if sit.trying {
        return TRY_PASS;
    }
    let p = tables::real_pass_rate(sit.down, sit.togo, sit.score_diff, sit.quarter, sit.half_left, sit.book());
    // A one-score game's last five minutes: what a field goal does and where
    // the ball is decide it as much as the clock (the red zone's lean is in
    // the same fit).
    if sit.quarter == 4 && (-8..=0).contains(&sit.score_diff) && sit.game_left <= 300.0 {
        let lean = tables::last_drive_pass(sit.score_diff, sit.game_left, sit.kick_spot(), sit.college);
        return lean_odds(clamp(p, 0.01, 0.99), lean);
    }
    // The short field (lane EG6): inside the 20 real offenses run more than
    // the table's down, distance, score and clock say, most on first down.
    if sit.yardline_100 > 20.0 {
        return p;
    }
    let z = if sit.yardline_100 <= 5.0 {
        0
    } else if sit.yardline_100 <= 10.0 {
        1
    } else if sit.yardline_100 <= 15.0 {
        2
    } else {
        3
    };
    let leans = if sit.book() == tables::Book::College { &COLLEGE_RED_ZONE_PASS } else { &RED_ZONE_PASS };
    lean_odds(p, leans[z][usize::from(sit.down.clamp(1, 3) - 1)])
}

/// How often a defense expects an offense of this system to throw here:
/// the league's habit, the system's own lean, the league's book and the
/// weather, as the typical caller of the system reads them. Nothing of the
/// call itself, nor of who this caller is.
pub(super) fn expected_pass(sit: &Situation, scheme: OffScheme) -> f64 {
    let lean = scheme.pass_lean() + sit.lean - sit.weather;
    let mut p = lean_odds(clamp(league_pass(sit), 0.01, 0.99), EVEN_ODDS * lean);
    if sit.hurry() && sit.quarter == 2 {
        p = p.max(0.85);
    }
    if sit.togo <= 1.0 && sit.down >= 3 {
        p = p.min(0.45);
    }
    clamp(p, 0.03, 0.97)
}

/// The share of a typical caller's straight drops (`drop`), or of his runs
/// and fakes, that line up in this look in this system: what everyone's
/// tape says about it (`guess`).
pub(super) fn look_share(scheme: OffScheme, ctx: &OffCtx, f: &Formation, short: bool, hurry: bool, drop: bool) -> f64 {
    let share = |of: f64, all: f64| if all > 0.0 { of / all } else { 0.0 };
    // The situation moves his runs' and his drops' groups alike, so it tells
    // nothing here.
    let spot = Spot { short: short.then(|| groups::short_book_of(ctx.level)), hurry, h: 1.0 };
    let g = Groups::of_table(scheme, spot, drop, TELL_COMMON, ctx, None);
    let group =
        share(g.all().iter().filter(|x| x.0 == f.personnel).map(|x| x.1).sum(), g.all().iter().map(|x| x.1).sum());
    let gun = gun_chance(scheme, Mix::default(), ctx, drop, TELL_COMMON, hurry, 0.0);
    let back = backfield_chance(scheme, f.personnel, hurry, drop, gun, f.backfield);
    let sets = set_weights(scheme, f.personnel, drop, short, TELLS_YEAR, 1.0);
    let set = share(sets.iter().filter(|x| x.0 == f.set).map(|x| x.1).sum(), sets.iter().map(|x| x.1).sum());
    group * back * set
}

/// The typical caller's tell (creativity about 14) and the year whose sets
/// everyone's tape shows (only the empty set tells anything).
const TELL_COMMON: f64 = 0.15;
const TELLS_YEAR: i32 = 2026;

/// A down the check to a run against two high fits: a run can keep the
/// offense on schedule there. Longer than that a run gives the down away
/// whatever the shell: real NFL runs on second and 8 or more lose 0.08 to
/// 0.12 points against any box while throws gain 0.09 to 0.13, and offenses
/// throw on 91% of them into a five-man box, 71% into six (11 personnel in
/// the gun, close games, nflverse participation data 2023-25).
pub(crate) fn kill_down(sit: &Situation) -> bool {
    sit.down <= 2 && sit.togo <= if sit.down == 1 { 10.0 } else { 6.0 }
}

/// A short-yardage call: third or fourth and two or less, or the ball
/// inside the three.
pub(crate) fn short_call(sit: &Situation) -> bool {
    sit.togo <= 2.0 && sit.down >= 3 || sit.yardline_100 <= 3.0
}

/// A tell (topic 7.1): how far a predictable caller's personnel and
/// formation give the play away; a creative one shows the same looks for
/// both.
fn tell_of(c: &Caller) -> f64 {
    clamp(0.33 - 0.013 * c.creativity, 0.07, 0.33)
}

/// The group the call leans to: the head coach's personnel identity
/// (update 2, G2), else the one your word needs. The flexbone is the
/// option's: asked for of another offense, it waits until the option is in.
fn wanted(staff: &Staff, ctx: &OffCtx) -> Option<(Personnel, f64)> {
    let asked = staff.guide.personnel.pull();
    asked
        .filter(|x| x.0 != Personnel::Flex || staff.off_scheme == OffScheme::Option)
        .or(ctx.lean.personnel.map(|p| (p, PERSONNEL_LEAN)))
}

/// His chance of lining up in the gun or the pistol from it: the scheme's
/// lean, more below the NFL and in the hurry-up; a run or a fake away from
/// it by his tell. A straight drop is nearly always from the gun whatever
/// the system (minor bug 411; real NFL 2022-25: 4% under center for drops,
/// 58% for runs and play action): the system's share of snaps under
/// center, a tenth of it, led by the caller's tell. The week's plan moves
/// the runs and fakes on the odds (`WeekPlan::gun`). The option's share is
/// its own staff's (`own`, `option::Mix`), runs and throws alike, and at
/// least three in five in the hurry-up.
fn gun_chance(scheme: OffScheme, own: Mix, ctx: &OffCtx, drop: bool, tell: f64, hurry: bool, week: f64) -> f64 {
    let lean = match scheme {
        OffScheme::AirRaid | OffScheme::SpreadOption => 0.92,
        OffScheme::WestCoast => 0.6,
        OffScheme::WideZone => 0.35,
        OffScheme::PowerGap => 0.4,
        OffScheme::WingT => 0.05,
        OffScheme::Option => {
            let gun = if hurry { own.gun.max(0.6) } else { own.gun };
            return if gun <= 0.0 { 0.0 } else { lean_odds(gun.min(0.98), week) };
        }
    } + if ctx.level == Level::NFL { 0.0 } else { 0.08 }
        + ctx.lean.gun;
    if drop {
        let uc = DROP_UC_SHARE
            * (1.0 - lean)
            * clamp(1.0 + DROP_UC_TELL * (TELL_TYPICAL - tell), 0.3, 1.8)
            * if hurry { DROP_UC_HURRY } else { 1.0 };
        return 1.0 - clamp(uc, 0.0, 0.6);
    }
    lean_odds(clamp(lean - tell + if hurry { 0.3 } else { 0.0 }, 0.0, 0.98), week)
}

/// The chance of the backfield the call draws (`call_offense_memo`) when
/// he leans to the gun with chance `gun`: 21 and 22 under center but in the
/// hurry-up and on a straight drop (`drop`), a fifth of the gun's snaps from the pistol in the wide-zone
/// and spread-option schemes, and three in ten of wide zone's other snaps.
fn backfield_chance(scheme: OffScheme, p: Personnel, hurry: bool, drop: bool, gun: f64, b: Backfield) -> f64 {
    if matches!(p, Personnel::P21 | Personnel::P22) && !hurry && !drop {
        return if b == Backfield::UnderCenter { 1.0 } else { 0.0 };
    }
    let gun_pistol = if matches!(scheme, OffScheme::WideZone | OffScheme::SpreadOption) { 0.2 } else { 0.0 };
    let under_pistol = if scheme == OffScheme::WideZone { 0.3 } else { 0.0 };
    match b {
        Backfield::Shotgun => gun * (1.0 - gun_pistol),
        Backfield::Pistol => gun * gun_pistol + (1.0 - gun) * under_pistol,
        Backfield::UnderCenter => (1.0 - gun) * (1.0 - under_pistol),
    }
}

/// The chance a throw the call sheet names comes off a run fake
/// (scheme-fit item 3, lane SF2): the chance the drafted call that put it
/// on the sheet had one, from what a sheet line keeps of it (its group,
/// backfield, set and concept; it keeps no fake). The call decides the fake
/// with the throw, then fits the group, the backfield and the set to it and
/// draws the concept, so each tells: Bayes' rule on the call's own chances
/// in this snap's situation (`call_offense_memo`). A typical NFL caller's
/// throw from 13 personnel under center comes off a fake far more often
/// than one from 11 in the gun. Before, every sheet throw took his chance
/// of a fake on any throw here, or the fake of his own call when it was a
/// throw, whatever the line's look. Two rare turns are left out: the
/// self-scout flip, which a draft never makes, and an empty set's switch to
/// trips for a concept that needs six or seven to protect.
pub fn sheet_fake_chance(
    staff: &Staff,
    mem: &Memory,
    sit: &Situation,
    ctx: &OffCtx,
    f: &Formation,
    concept: usize,
) -> f64 {
    let pc = pass_concept(concept);
    if !takes_fake(pc) || f.set == Set::Empty {
        return 0.0;
    }
    let p_fake = fake_chance(staff, mem, sit, ctx, None);
    let scheme = staff.off_scheme;
    let short = short_call(sit);
    let hurry = sit.hurry();
    let tell = tell_of(&staff.offense);
    let want = wanted(staff, ctx);
    let share = |items: &[(Personnel, f64)], p: Personnel| {
        let total: f64 = items.iter().map(|x| x.1).sum();
        if total > 0.0 { items.iter().filter(|x| x.0 == p).map(|x| x.1).sum::<f64>() / total } else { 0.0 }
    };
    let week = &mem.plan.week;
    let spot = Spot::at(sit, ctx);
    // How likely the line's look and concept are from a drop (`drop`) or a
    // fake.
    let like = |drop: bool| {
        let cr = trust(staff.offense.creativity);
        let group = share(Groups::of(staff, spot, drop, tell, ctx, want, true, cr, week).all(), f.personnel);
        let gun = gun_chance(scheme, staff.option, ctx, drop, tell, hurry, week.gun);
        let back = backfield_chance(scheme, f.personnel, hurry, drop, gun, f.backfield);
        let empty = if drop { 1.0 / (1.0 - p_fake).max(0.1) } else { 1.0 };
        let sets = set_weights(scheme, f.personnel, drop, short, staff.year, empty);
        let total: f64 = sets.iter().map(|x| x.1).sum();
        let set = sets.iter().find(|x| x.0 == f.set).map_or(0.0, |x| x.1) / total.max(1e-12);
        // A straight drop's throw past the screens can still turn into an
        // RPO, and then the sheet would name the RPO.
        let rpo = if drop && pc.depth != PassDepth::Screen {
            rpo_chance(staff, sit, f, RunConcept::InsideZone, ctx, short).unwrap_or(0.0)
        } else {
            0.0
        };
        group * back * set * (1.0 - rpo) * concept_share(staff, mem, sit, f, ctx, !drop, concept)
    };
    let faked = p_fake * like(false);
    let straight = (1.0 - p_fake) * like(true);
    if faked + straight > 0.0 { faked / (faked + straight) } else { p_fake }
}

/// How often this caller throws off a run fake here (scheme-fit item 3;
/// Cain, 2026-11-17: any dropback play can carry the fake): the league's
/// real habit for the down, distance, score, clock and field
/// (`tables::real_play_action_rate`), leaned by the scheme and your word to
/// a back or quarterback promised play action, on the odds.
/// A sharp caller fakes more against the looks the fake beats (soft zones
/// whose linebackers read the run) and less against the ones it doesn't (a
/// blitz meets a quarterback with his back turned): the coaches' table's
/// faked rows against the straight ones, as he reads the defense.
fn fake_chance(staff: &Staff, mem: &Memory, sit: &Situation, ctx: &OffCtx, memo: Option<&mut CallMemo>) -> f64 {
    let real = tables::real_play_action_rate(sit.down, sit.togo, sit.yardline_100, sit.score_diff, sit.clock());
    let c = &staff.offense;
    let gain = match memo {
        Some(m) => *m.fake_gain.get_or_insert_with(|| fake_gain(mem, (c.reading + c.adaptation) / 40.0)),
        None => fake_gain(mem, (c.reading + c.adaptation) / 40.0),
    };
    let odds = real / (1.0 - real).max(1e-6)
        * fake_lean(staff.off_scheme)
        * (1.0 + ctx.lean.play_action)
        * (trust(c.reading) * gain).same_exp();
    odds / (1.0 + odds)
}

/// What the fake adds against the looks this caller expects, beyond what
/// it adds on average: the mean over the concepts that carry it. What it
/// adds on average is the league's habit (`tables::real_play_action_rate`).
fn fake_gain(mem: &Memory, sharp: f64) -> f64 {
    let (with, without) = (expected_values(mem, sharp, true), expected_values(mem, sharp, false));
    let avg = &values().fake_gain;
    let (mut sum, mut n) = (0.0, 0.0);
    for (i, pc) in PASS_CONCEPTS.iter().enumerate() {
        if takes_fake(pc) {
            sum += with[i] - without[i] - avg[i];
            n += 1.0;
        }
    }
    sum / f64::max(n, 1.0)
}

/// How much more than the league each system fakes, on the odds: wide zone
/// lives off play action and the boot, the Air Raid and the spread barely
/// sell a run, and the option throws off its own run action nearly every time
/// it isn't third and long (option offense OP1). Sized so the systems spread over the real teams' range
/// (NFL 2022-25 team seasons: 15% to 35% of dropbacks; proposed, not
/// confirmed).
pub(super) fn fake_lean(scheme: OffScheme) -> f64 {
    match scheme {
        OffScheme::WestCoast => 1.0,
        OffScheme::AirRaid => 0.55,
        OffScheme::WideZone => 1.75,
        OffScheme::PowerGap => 1.35,
        OffScheme::SpreadOption => 0.7,
        OffScheme::WingT => 1.6,
        OffScheme::Option => 15.0,
    }
}

/// The coordinator's reason, as he'd say it (topic 6.6).
fn call_why(staff: &Staff, mem: &Memory, sit: &Situation, call: &OffCall) -> &'static str {
    let cover_two = mem.two_high();
    let blitz = mem.rate(mem.blitzes);
    match call.kind {
        PlayKind::Run(_) if sit.for_kick => "a field goal wins it from here: keep the ball safe and the clock moving",
        PlayKind::Run(_) if cover_two > 0.55 => "they keep two safeties deep, so the box is light",
        PlayKind::Run(_) if sit.down == 1 => "first down: stay ahead of the chains",
        PlayKind::Run(_) => "our run game is the call here",
        PlayKind::Pass(i) => {
            let c = pass_concept(i);
            if c.depth == PassDepth::Screen && blitz > 0.3 {
                "they're blitzing, so a screen behind it"
            } else if call.play_action() {
                "they've been biting on the run"
            } else if sit.down >= 3 && staff.offense.situational >= 12.0 {
                "routes past the sticks on third down"
            } else if cover_two > 0.55 {
                "a concept built to beat two-high"
            } else {
                "the concept that beats what they've shown"
            }
        }
        _ => "",
    }
}

/// Where the call is made, as the groups read it: a short-yardage call's own
/// groups, the hurry-up, and the situation's lean (`groups::situation`).
#[derive(Clone, Copy)]
struct Spot {
    short: Option<&'static [(Personnel, f64)]>,
    hurry: bool,
    h: f64,
}

impl Spot {
    fn at(sit: &Situation, ctx: &OffCtx) -> Spot {
        Spot {
            short: short_call(sit).then(|| groups::short_book(sit, ctx.level, ctx.lean.goal_line)),
            hurry: sit.hurry(),
            h: groups::situation(sit),
        }
    }
}

/// The groups a call draws its personnel from (lane SF2, item 1), each one
/// the roster can field (`available`), with its weight: at most eight, on
/// the stack, since every call works them out.
struct Groups {
    items: [(Personnel, f64); 8],
    n: usize,
}

impl Groups {
    /// The call's groups (lane SF2, item 1). Short yardage and the
    /// hurry-up keep their own. On other downs: the scheme's weights, the
    /// head coach's personnel identity (update 2, G2) or the group your
    /// word needs as a lean on top (its firmness times the table's whole
    /// weight), then each group's fit to the call. Each wide receiver a
    /// group trades for a blocker (`Personnel::heavy_fit`) leans it toward
    /// the run's looks, runs and throws off a run fake alike, by the
    /// caller's tell, and away from a straight dropback (`drop`) by the
    /// same: a predictable caller matches his groups to his calls, a
    /// creative one shows the same looks for both. The fit is the fielded
    /// group's, so a lean to 13 with two healthy tight ends fits like 12.
    ///
    /// Then each group leans to what his own men win in it (lane SF10, item
    /// 23: `roster_fit`), the call's runs or passes (a fake is a pass), by
    /// the caller's creativity (`cr`): tight ends who block add to 12, 13
    /// and 22 on runs, a third receiver who gets open to 11 and 10 on
    /// throws.
    ///
    /// The coordinator's own habit with tight ends (`groups::habit`) and,
    /// last, on a down that isn't short yardage or the hurry-up, the week's
    /// plan (`WeekPlan::heavy`). A system without a two-tight-end set of its
    /// own puts one in for a week that asks for it.
    #[allow(clippy::too_many_arguments)]
    fn of(
        staff: &Staff,
        spot: Spot,
        drop: bool,
        tell: f64,
        ctx: &OffCtx,
        want: Option<(Personnel, f64)>,
        pass: bool,
        cr: f64,
        week: &super::week::WeekPlan,
    ) -> Groups {
        let scheme = staff.off_scheme;
        let mut g = Groups::of_table(scheme, spot, drop, tell, ctx, want);
        if spot.short.is_none() && !spot.hurry {
            let own = groups::habit(staff, ctx.level);
            for x in &mut g.items[..g.n] {
                x.1 *= (own * groups::blockers(x.0)).same_exp();
            }
        }
        if cr > 0.0 && ctx.fit != super::roster_fit::OffFit::default() {
            for x in &mut g.items[..g.n] {
                x.1 *= (cr * ctx.fit.group_of(x.0, pass)).same_exp();
            }
        }
        if week.heavy != 0.0 && spot.short.is_none() && !spot.hurry {
            for x in &mut g.items[..g.n] {
                x.1 *= week.group(x.0).same_exp();
            }
            if week.heavy > 0.0 && available(Personnel::P12, ctx) == Personnel::P12 && !g.has(Personnel::P12) {
                let total: f64 = g.all().iter().map(|x| x.1).sum();
                g.add(Personnel::P12, PUT_IN_12 * total * week.heavy.same_exp_m1());
            }
        }
        g
    }

    /// The call's groups before the roster's lean.
    #[allow(clippy::too_many_arguments)]
    fn of_table(
        scheme: OffScheme,
        spot: Spot,
        drop: bool,
        tell: f64,
        ctx: &OffCtx,
        want: Option<(Personnel, f64)>,
    ) -> Groups {
        // The option keeps its own set in short yardage and the hurry-up.
        if scheme == OffScheme::Option && ctx.players == 11 {
            return Groups::new(groups::book(scheme, ctx.level, ctx.players), ctx);
        }
        if spot.hurry {
            return Groups::new(groups::hurry_book(ctx.level), ctx);
        }
        if let Some(short) = spot.short {
            return Groups::new(short, ctx);
        }
        let table = groups::book(scheme, ctx.level, ctx.players);
        let mut g = Groups::new(table, ctx);
        if let Some((p, k)) = want {
            let total: f64 = table.iter().map(|x| x.1).sum();
            g.add(available(p, ctx), k * total);
        }
        // The wing-T plays from its own sets whatever the call. For any
        // other caller, a group's share of the straight dropbacks over its
        // share of the runs and fakes, against 11's, is 0.47 for 12 and
        // 21, 0.34 for 13 and 0.19 for 22 for the NFL's typical caller
        // (creativity 14, tell 0.15). Real 2024 NFL on first and ten, where
        // the down doesn't pick the group (nflverse with FTN charting;
        // screens, RPOs and sneaks left out): 0.46 for 12, 0.47 for 21,
        // 0.34 for 13 and 0.20 for 22. Over every normal down real teams
        // also line up light to run on passing downs (0.31, 0.22, 0.19 and
        // 0.09), which the situation's own lean holds (`groups::situation`;
        // minor bug 418).
        if scheme != OffScheme::WingT {
            let h = (1.0 + if drop { -2.0 * tell } else { 2.0 * tell }).max(0.2);
            for x in &mut g.items[..g.n] {
                x.1 *= x.0.heavy_fit(h) * groups::here(x.0, spot.h);
            }
        }
        g
    }

    /// The table's groups as the roster can field them, the same group's
    /// weights together.
    fn new(table: &[(Personnel, f64)], ctx: &OffCtx) -> Groups {
        let mut g = Groups { items: [(Personnel::P11, 0.0); 8], n: 0 };
        for &(p, w) in table {
            // A group with a fullback or a third tight end the team doesn't
            // have is left out, not made into another.
            let fielded = match p {
                Personnel::P21 | Personnel::P22 => ctx.has_fb,
                Personnel::P13 => ctx.te_count >= 3,
                _ => true,
            };
            if fielded {
                g.add(available(p, ctx), w);
            }
        }
        g
    }

    fn add(&mut self, p: Personnel, w: f64) {
        match self.items[..self.n].iter_mut().find(|x| x.0 == p) {
            Some(x) => x.1 += w,
            None => {
                self.items[self.n] = (p, w);
                self.n += 1;
            }
        }
    }

    fn all(&self) -> &[(Personnel, f64)] {
        &self.items[..self.n]
    }

    fn has(&self, p: Personnel) -> bool {
        self.all().iter().any(|x| x.0 == p)
    }
}

/// Two tight ends in a system that has none (high school's Air Raid and
/// spread option), as a share of its groups for a week leaned to them by e - 1 on
/// the weight (proposed, not confirmed).
const PUT_IN_12: f64 = 0.1;

/// The group the roster can field: fewer than two healthy tight ends make
/// 12, 22 and 13 into 11, fewer than three make 13 into 12, and 21 and 22
/// need a fullback.
fn available(personnel: Personnel, ctx: &OffCtx) -> Personnel {
    let has_fb = ctx.has_fb;
    let te = ctx.te_count;
    let personnel = if te < 2 && matches!(personnel, Personnel::P12 | Personnel::P22 | Personnel::P13) {
        Personnel::P11
    } else {
        personnel
    };
    let personnel = if te < 3 && personnel == Personnel::P13 { Personnel::P12 } else { personnel };
    if !has_fb && matches!(personnel, Personnel::P21 | Personnel::P22) { Personnel::P11 } else { personnel }
}

/// The set (topic 1). Real 2020s NFL: trips on about a third of three-wide
/// snaps, bunch and stack sets near a tenth, empty on about one dropback in
/// twelve; wings with two tight ends in wide zone and gap schemes
/// (proposed, not confirmed shares).
fn pick_set(
    scheme: OffScheme,
    p: Personnel,
    pass: bool,
    short: bool,
    year: i32,
    empty_scale: f64,
    rng: &mut Rng,
) -> Set {
    if short {
        return if matches!(p, Personnel::P12 | Personnel::P21 | Personnel::P22) && rng.chance(0.4) {
            Set::Wing
        } else {
            Set::Doubles
        };
    }
    weigh(rng, &set_weights(scheme, p, pass, short, year, empty_scale))
}

/// Each set's weight in `pick_set` (short yardage's chance of the wing as
/// one), for the call and for reading a drafted look back
/// (`sheet_fake_chance`).
fn set_weights(
    scheme: OffScheme,
    p: Personnel,
    pass: bool,
    short: bool,
    year: i32,
    empty_scale: f64,
) -> [(Set, f64); SET_COUNT] {
    // The flexbone is its own set.
    if p == Personnel::Flex {
        return [
            (Set::Doubles, 1.0),
            (Set::Trips, 0.0),
            (Set::Bunch, 0.0),
            (Set::Stack, 0.0),
            (Set::Empty, 0.0),
            (Set::Wing, 0.0),
        ];
    }
    if short {
        let wing = if matches!(p, Personnel::P12 | Personnel::P21 | Personnel::P22) { 0.4 } else { 0.0 };
        return [
            (Set::Doubles, 1.0 - wing),
            (Set::Trips, 0.0),
            (Set::Bunch, 0.0),
            (Set::Stack, 0.0),
            (Set::Empty, 0.0),
            (Set::Wing, wing),
        ];
    }
    let wr = p.wide_receivers();
    let modern = era(year, 2008, 14.0);
    let spread = matches!(scheme, OffScheme::AirRaid | OffScheme::WestCoast | OffScheme::SpreadOption);
    let empty = if pass && wr >= 3 && spread { (0.06 + 0.06 * modern) * empty_scale } else { 0.0 };
    let bunch = if wr >= 3 || p == Personnel::P11 { 0.03 + 0.06 * modern } else { 0.0 };
    let stack = if wr >= 2 { 0.02 + 0.04 * modern } else { 0.0 };
    let trips = if wr >= 3 { 0.3 } else { 0.0 };
    let wing = if matches!(p, Personnel::P12 | Personnel::P21 | Personnel::P22)
        && matches!(scheme, OffScheme::WideZone | OffScheme::PowerGap | OffScheme::WingT)
    {
        0.3
    } else {
        0.0
    };
    let doubles = (1.0 - empty - bunch - stack - trips - wing).max(0.05);
    [
        (Set::Doubles, doubles),
        (Set::Trips, trips),
        (Set::Bunch, bunch),
        (Set::Stack, stack),
        (Set::Empty, empty),
        (Set::Wing, wing),
    ]
}

/// Motion (topic 3.1): about a quarter of snaps before 2015, more than half
/// by the 2020s (NFL Next Gen Stats); jet motion is about a third of it.
/// High school teams motion less (proposed, not confirmed). The week's plan
/// moves it on the odds (`WeekPlan::motion`).
fn pick_motion(
    scheme: OffScheme,
    f: &Formation,
    pass: bool,
    year: i32,
    ctx: &OffCtx,
    week: f64,
    rng: &mut Rng,
) -> Motion {
    if f.set == Set::Empty || f.personnel == Personnel::Flex {
        return Motion::None;
    }
    let rate = (0.22 + 0.33 * era(year, 2014, 9.0)) * if ctx.level == Level::HS { 0.6 } else { 1.0 };
    if !rng.chance(lean_odds(rate, week)) {
        return Motion::None;
    }
    // A team with a burner runs more jet motion to get him the ball (S10).
    let jet =
        if matches!(scheme, OffScheme::WideZone | OffScheme::WingT | OffScheme::SpreadOption) { 1.5 } else { 1.0 }
            * (1.0 + ctx.burner);
    weigh(
        rng,
        &[
            (Motion::Jet, jet),
            (Motion::Orbit, if pass { 0.4 } else { 0.2 }),
            (Motion::Across, 1.6),
            (Motion::Shift, 0.8),
        ],
    )
}

/// How far a coach's own read of a decided game moves his call off the
/// typical coach's, on its log odds, for a whole step of difference: one
/// fully playing to end it where the typical coach isn't yet (or the other
/// way), and one who has given up where the typical coach hasn't. Sized on
/// what the old pulls did to the real table's middle rows (playing it out
/// took first and ten to third and long about 1.2 off, giving up about
/// 0.9; proposed, not confirmed).
const EASE_RUN: f64 = 1.2;
const CONCEDE_RUN: f64 = 0.9;
/// A lean is a share of snaps at even odds; on the log odds it is 4 times
/// that (the log odds' slope at a half), so a lean of 0.09 moves a 50% call
/// to 59% and a 17% call to 19.6%, not to 26% (`call_offense_memo`).
const EVEN_ODDS: f64 = 4.0;
/// Behind late, the time each score past the first needs (`Situation::hurry`):
/// a drive and the ball back, 3:00 (sized on nflverse 2021-25: down two
/// scores real sides hurry from about 5:00, down three from about 8:00;
/// proposed, not confirmed).
const HURRY_SCORE: f64 = 180.0;

#[allow(clippy::too_many_arguments)]
fn pick_run(
    staff: &Staff,
    mem: &Memory,
    sit: &Situation,
    f: &mut Formation,
    ctx: &OffCtx,
    short: bool,
    rng: &mut Rng,
    memo: Option<(&mut CallMemo, usize)>,
) -> RunConcept {
    use RunConcept::*;
    let backfield = f.backfield;
    // A promise of no designed runs (`Lean::qb_runs` below zero) takes the
    // sneak away too; the draw stays, so every other game is the same.
    if short && rng.chance(0.25) && backfield == Backfield::UnderCenter && ctx.lean.qb_runs >= 0.0 {
        return Sneak;
    }
    let rc = match memo {
        None => weigh(rng, &run_weights(staff, mem, f, ctx, short)),
        Some((m, slot)) => {
            // The weights read the formation only for the gun, a fullback's
            // personnel, the option's men (`option_set`) and jet motion; `short` comes from the situation.
            let fb = ctx.has_fb && matches!(f.personnel, Personnel::P21 | Personnel::P22);
            let key = (slot, backfield != Backfield::UnderCenter, fb, f.motion == Motion::Jet, option_set(f.personnel));
            let k = match m.runs.iter().position(|x| x.0 == key) {
                Some(k) => k,
                None => {
                    m.runs.push((key, run_weights(staff, mem, f, ctx, short)));
                    m.runs.len() - 1
                }
            };
            weigh(rng, &m.runs[k].1)
        }
    };
    // A jet sweep needs the jet motion; a sneak or QB power is called from
    // the gun or under center as it comes.
    if rc == JetSweep {
        f.motion = Motion::Jet;
    }
    // The flexbone's backs go in motion only for the option's own plays
    // (`option_look`).
    let _ = sit;
    rc
}

/// College quarterbacks' runs (realism audit item 3, 2026-11-27): how far a
/// staff below the NFL leans to the runs its quarterback can keep, a point
/// of his legs against his league's typical starter (`flow::qb_legs`). The
/// lean is `exp(QB_LEGS_LEAN * legs)`: 3.3 times the calls for a man 10
/// points quicker than the typical starter, 0.3 times for one 10 points
/// slower. Sized on world seed 321's FBS teams, whose designed quarterback
/// runs went from 1.20 to 4.45 a team game with the sneaks (real about 4.3,
/// cfbfastR 2024 less an estimate of the scrambles). Proposed, not confirmed.
const QB_LEGS_LEAN: f64 = 0.12;
/// The share of a college staff's inside zone from the gun it runs as a
/// zone read with a typical runner at quarterback, times his lean: all of
/// it for a man about 9 points quicker than the typical starter. Proposed,
/// not confirmed.
const ZONE_READ_SHARE: f64 = 0.35;
/// The quarterback's power from the gun below the NFL, times his lean: the
/// spread option builds its runs on it (`QB_POWER_SPREAD`), every other
/// college system has it in its book. Proposed, not confirmed.
const QB_POWER_SPREAD: f64 = 3.5;
const QB_POWER_BOOK: f64 = 1.5;

/// What the option can run from a group: 0 nobody to pitch to, 1 a pitch
/// man, 2 the flexbone.
fn option_set(p: Personnel) -> u8 {
    match p {
        Personnel::Flex => 2,
        p if p.roles().iter().any(|r| matches!(r, ORole::FB | ORole::Slot)) => 1,
        _ => 0,
    }
}

/// Whether a group can run it: the triple option needs a pitch man beside
/// the diving back, the rocket toss a slotback to run it. Every other run
/// goes from any group.
pub fn run_fits(p: Personnel, rc: RunConcept) -> bool {
    match rc {
        RunConcept::TripleOption => option_set(p) > 0,
        RunConcept::RocketToss => p.roles().contains(&ORole::Slot),
        _ => true,
    }
}

/// The option's look (lane OP1): with no fullback beside a second back, the
/// pitch man on the triple option, and the runner on the rocket toss, is the
/// slotback away from the play, in tail motion at the snap, and the play
/// goes away from the side he came from. Every way a call is made comes
/// through here before the snap (`flow`).
pub fn option_look(call: &mut OffCall) {
    let PlayKind::Run(rc) = call.kind else { return };
    let f = &mut call.formation;
    let tail = match rc {
        RunConcept::TripleOption => !f.personnel.roles().contains(&ORole::FB),
        RunConcept::RocketToss => true,
        _ => false,
    };
    if tail && f.personnel.roles().contains(&ORole::Slot) {
        if f.set != Set::Doubles {
            f.set = Set::Doubles;
        }
        f.motion = Motion::Tail;
        call.dir = -f.tail_side();
    }
}

/// Each run concept's weight on this snap, before `weigh` draws from them.
/// It draws nothing and reads only the staff, memory, context, `short` and
/// the formation's gun, personnel and motion.
fn run_weights(staff: &Staff, mem: &Memory, f: &Formation, ctx: &OffCtx, short: bool) -> Vec<(RunConcept, f64)> {
    use RunConcept::*;
    let scheme = staff.off_scheme;
    let c = &staff.offense;
    let backfield = f.backfield;
    let gun = backfield != Backfield::UnderCenter;
    let fb = ctx.has_fb && matches!(f.personnel, Personnel::P21 | Personnel::P22);
    let qb = ctx.qb_run;
    // Each level's own plays (topic 1): the triple option lives in high
    // school wing-T and flexbone offenses; speed option in spread offenses
    // below the NFL.
    let below_nfl = ctx.level != Level::NFL;
    let hs = ctx.level == Level::HS;
    // Somebody to pitch to, and the flexbone itself (`option_set`).
    let (option, flex) = (option_set(f.personnel) > 0, option_set(f.personnel) == 2);
    let mut w: Vec<(RunConcept, f64)> = match scheme {
        OffScheme::WideZone => vec![
            (OutsideZone, 5.0),
            (InsideZone, 3.0),
            (Counter, 0.8),
            (Toss, 0.6),
            (Draw, 0.4),
            (Duo, 0.6),
            (Trap, 0.3),
        ],
        OffScheme::PowerGap => vec![
            (Power, 4.0),
            (Counter, 2.5),
            (InsideZone, 2.0),
            (Duo, 1.5),
            (Trap, 0.8),
            (Toss, 0.6),
            (Draw, 0.6),
            (Iso, if fb { 1.5 } else { 0.0 }),
        ],
        OffScheme::SpreadOption => vec![
            (ZoneRead, if gun { 5.0 } else { 0.0 }),
            (InsideZone, 3.0),
            (Draw, 1.5),
            (Counter, 1.0),
            (Power, 1.0),
            (SpeedOption, if gun && below_nfl { 1.0 } else { 0.0 }),
            (QbPower, if gun { 2.5 * qb } else { 0.0 }),
            (TripleOption, if hs && option { 1.0 } else { 0.0 }),
        ],
        OffScheme::WingT => vec![
            (BuckSweep, 4.0),
            (Counter, 2.5),
            (Power, 2.0),
            (Toss, 1.5),
            (InsideZone, 1.0),
            (Trap, 1.5),
            (TripleOption, if below_nfl && option { 1.5 } else { 0.0 }),
        ],
        // The option's own book (lane OP1): the triple option first, the
        // midline and the rocket toss off the same look, the fullback's own
        // runs and the quarterback behind him. From a set without the
        // slotbacks (the hurry-up) the quarterback's runs from the gun.
        // Sized on Army, Navy and Air Force 2014-25: the quarterback 41% of
        // the carries, the rushes 5.3 yards each (proposed, not confirmed).
        OffScheme::Option if flex => {
            vec![(TripleOption, 6.0), (Midline, 1.4), (RocketToss, 1.6), (QbPower, 4.5), (InsideZone, 0.3), (Trap, 0.8)]
        }
        OffScheme::Option => vec![
            (TripleOption, if option { 3.0 } else { 0.0 }),
            (InsideZone, 1.5),
            (ZoneRead, if gun { 2.5 } else { 0.0 }),
            (QbPower, 2.0),
            (Draw, 0.5),
        ],
        OffScheme::WestCoast => {
            vec![(InsideZone, 4.0), (OutsideZone, 2.0), (Draw, 1.2), (Power, 1.0), (Toss, 0.6), (Duo, 0.8), (Trap, 0.4)]
        }
        OffScheme::AirRaid => vec![
            (InsideZone, 4.0),
            (Draw, 2.0),
            (ZoneRead, if gun { 1.5 } else { 0.0 }),
            (Counter, 1.0),
            (QbPower, if gun { 1.0 * qb } else { 0.0 }),
        ],
    };
    // College quarterbacks' runs (realism audit item 3, 2026-11-27): below
    // the NFL every system has the quarterback's runs in its book from the
    // gun, and calls them by his legs against his league's typical starter,
    // where the table above gave them only to the spread option and the air
    // raid on the pros' scale (`flow::qb_run`). Part of the inside zone from
    // the gun is read at the mesh, more of it the more he can hurt an end who
    // crashes on the back, and every run he can keep leans by his legs. The
    // NFL keeps its own book.
    // The option's own book already holds his runs.
    if below_nfl && scheme != OffScheme::Option {
        let lean = (QB_LEGS_LEAN * ctx.qb_legs).same_exp();
        for x in w.iter_mut() {
            match x.0 {
                ZoneRead | SpeedOption | TripleOption => x.1 *= lean,
                QbPower => x.1 = 0.0,
                _ => {}
            }
        }
        if gun {
            let share = (ZONE_READ_SHARE * lean).min(1.0);
            let iz: f64 = w.iter().filter(|x| x.0 == InsideZone).map(|x| x.1).sum();
            for x in w.iter_mut() {
                if x.0 == InsideZone {
                    x.1 *= 1.0 - share;
                }
            }
            w.push((ZoneRead, iz * share));
            let power = if scheme == OffScheme::SpreadOption { QB_POWER_SPREAD } else { QB_POWER_BOOK };
            w.push((QbPower, power * lean));
        }
    }
    if fb {
        w.push((Power, 1.5));
        w.push((Iso, 1.0));
    }
    // A jet man in motion can take it.
    if f.motion == Motion::Jet {
        w.push((JetSweep, 2.5));
    }
    // Draws against edges who rush upfield (tendencies topic 4.4).
    for x in w.iter_mut() {
        if x.0 == Draw {
            x.1 *= 1.0 + 1.5 * mem.plan.vs.draws;
        }
    }
    if short {
        for x in w.iter_mut() {
            if matches!(x.0, Toss | Draw | OutsideZone | JetSweep | SpeedOption | RocketToss) {
                x.1 *= 0.3;
            }
        }
    }
    // Your word (the promises on usage): the run family built on him, the
    // quarterback's designed runs, jet sweeps for the man in motion.
    let l = &ctx.lean;
    if l.family != [0.0; 4] || l.qb_runs != 0.0 || l.jet != 0.0 {
        let others = w.iter().filter(|x| !qb_designed(x.0) && x.1 > 0.0).count();
        for x in w.iter_mut() {
            if let Some(k) = run_family(x.0) {
                x.1 *= 1.0 + l.family[k];
            }
            if qb_designed(x.0) {
                if l.qb_runs < 0.0 && others > 0 {
                    x.1 = 0.0;
                } else if l.qb_runs > 0.0 {
                    x.1 *= 1.0 + l.qb_runs;
                }
            }
            if x.0 == JetSweep {
                x.1 *= 1.0 + l.jet;
            }
        }
    }
    // What the numbers say works against the fronts this defense shows
    // (topic 2), and what has worked today (topic 3.2), at his skill.
    // And what each run gains from his own men (lane SF10, items 10 and
    // 23: `roster_fit`), in the same yards, by his creativity: linemen and
    // tight ends who drive their men add most to the runs that lean on
    // them, a fast back to the toss and duo, a quarterback who can run to
    // his own runs.
    let fronts = &mem.fronts_seen;
    let ft: f64 = fronts.iter().sum::<f64>() + 1.0;
    let tr = trust(c.reading);
    let ad = c.adaptation / 20.0;
    let cr = trust(c.creativity);
    let table = run_values();
    for x in w.iter_mut() {
        let k = x.0 as usize;
        let v = table.get(k).copied().unwrap_or([0.0; 6]);
        let ev: f64 = (0..6).map(|f| (fronts[f] + 1.0 / 6.0) / ft * v[f]).sum();
        let [sum, n] = mem.run_res[k];
        let today = if n >= 3.0 { sum / n } else { 0.0 };
        let own = ctx.fit.run.get(k).copied().unwrap_or(0.0) as f64;
        x.1 *= (tr * 1.5 * ev + ad * 0.8 * today + cr * 1.5 * own).same_exp();
    }
    w
}

/// The pass half of an RPO (topic 1): real college spread offenses tag a
/// throw on a large share of their runs since the 2010s; NFL teams far
/// fewer (their linemen may not be past one yard downfield). His chance of
/// tagging one onto this call, or None when the call takes none: short
/// yardage, the hurry-up, a run that isn't a downhill one, a group short of
/// two wide receivers as the rule book fields it, an empty set, or a group
/// that can run none of the RPO throws (`readable`). The zone read is
/// inside zone with the backside end left to read, and real spread
/// offenses tag the same throws on it (the three-way option: give, keep or
/// throw); the snap reads the throw at the mesh and the end after it
/// (`scrimmage`). It used to take none, so a college staff that turned its
/// inside zone into zone reads for a quarterback who runs (`QB_LEGS_LEAN`)
/// lost its RPO throws with them, and his Speed cost the FBS typical team
/// 0.6 RPO throws and 0.4 expected points a game for 30 points (value
/// model gaps, 2026-12-08).
fn rpo_chance(
    staff: &Staff,
    sit: &Situation,
    formation: &Formation,
    rc: RunConcept,
    ctx: &OffCtx,
    short: bool,
) -> Option<f64> {
    let fielded = formation.personnel.for_players(ctx.players);
    // Running out a lead (the four-minute offense or a decided game) the
    // read's throw is off: the ball stays on the ground and the clock runs
    // (late-game calling, realism audit item 11).
    if short
        || sit.hurry()
        || super::sheet::four_minute(sit)
        || sit.ease > 0.0
        || !matches!(
            rc,
            RunConcept::InsideZone | RunConcept::ZoneRead | RunConcept::Duo | RunConcept::Power | RunConcept::Counter
        )
        || fielded.wide_receivers() < 2
        || formation.set == Set::Empty
        || !rpo_throws().iter().any(|t| readable_library(fielded) >> t.0 & 1 == 1)
    {
        return None;
    }
    // A college spread tags most of the runs that can take a throw, and every
    // other staff there far more than its pro namesake. At the pros' sizes
    // an RPO was 4% of FBS plays, the NFL's share, and too few throws went
    // at or behind the line (`COLLEGE_SCREENS`; first downs, 2026-12-31;
    // proposed, not confirmed).
    let college = !matches!(ctx.level, Level::NFL | Level::HS);
    let scheme = match (staff.off_scheme, college) {
        (OffScheme::SpreadOption, true) => 0.75,
        (OffScheme::AirRaid, true) => 0.7,
        (OffScheme::WestCoast | OffScheme::PowerGap, true) => 0.45,
        (OffScheme::WideZone, true) => 0.25,
        (OffScheme::SpreadOption, false) => 0.4,
        (OffScheme::AirRaid, false) => 0.35,
        (OffScheme::WestCoast | OffScheme::PowerGap, false) => 0.15,
        (OffScheme::WideZone, false) => 0.08,
        (OffScheme::WingT | OffScheme::Option, _) => 0.0,
    };
    let level = match ctx.level {
        Level::NFL => 0.4,
        Level::HS => 0.8,
        _ => 1.0,
    };
    let chance = scheme * level * rpo_down(sit) * era(staff.year, 2010, 8.0) * (1.0 + ctx.lean.quick);
    Some(chance.min(1.0))
}

/// How often an RPO is called for the down and distance, against first down:
/// the ball is handed off on two in three, so with a long way to go on third
/// down, when the run doesn't reach the sticks, staffs call the throw alone.
/// Real NFL RPOs a play (FTN, 2022-25, `data/real-world/rpo.json`): first and
/// second down with 10 or less to go 0.059, second and 11 or more 0.037,
/// third and 3 to 6 0.023, third and 7 or more 0.013, fourth and 3 or more
/// 0.002. They were called at first down's rate on every down, off third
/// down's passes, and their handoffs lost 0.3 points a play.
fn rpo_down(sit: &Situation) -> f64 {
    match (sit.down, sit.togo) {
        (..=1, _) => 1.0,
        (2, t) => {
            if t > 10.5 {
                0.63
            } else {
                1.0
            }
        }
        (3, t) => {
            if t > 6.5 {
                0.22
            } else {
                0.39
            }
        }
        _ => 0.03,
    }
}

/// The RPO throws (their concept numbers) and their weights: mostly behind
/// the line, as real ones go (57% of real NFL RPO throws land at or behind
/// it, 8% more than 12 yards past it; FTN, 2022-25). The glance was as likely
/// as the bubble, so half the throws went 14 yards downfield. Groups with
/// no slots share it out between the glance and the slant. Proposed, not
/// confirmed.
fn rpo_throws() -> [(usize, f64); 3] {
    static THROWS: std::sync::OnceLock<[(usize, f64); 3]> = std::sync::OnceLock::new();
    *THROWS.get_or_init(|| [(concept("RPO glance"), 0.06), (concept("RPO bubble"), 0.74), (concept("RPO slant"), 0.2)])
}

/// How often an RPO takes a pass's place, against a run's, so that RPOs leave
/// his pass rate where the score and the down put it: the throws they make of
/// called runs replace the handoffs they make of called passes. Taken at one
/// rate from both, each point more of RPOs cost passes, and most of all where
/// a staff throws most: with college's share of RPOs an FBS team down 17 or
/// more late threw on 50% of its early downs (53% before, real 64%). Three
/// runs in five can take a tag, and about as many of the passes
/// (first downs, 2026-12-31; proposed, not confirmed).
fn rpo_for_pass(p_pass: f64) -> f64 {
    (RPO_THROWN / (1.0 - RPO_THROWN) * (1.0 - p_pass) / p_pass.max(0.05)).min(1.5)
}

/// RPOs that end in a throw: 0.42 of them in FBS games, real NFL 0.32.
const RPO_THROWN: f64 = 0.42;

/// The throw tagged onto the call, if he tags one (`p`, `rpo_chance`): among the
/// RPO throws the group can run as the rule book fields it (`readable`, one
/// of its reads on the field). Before, 12 and 21 personnel drew the bubble,
/// whose slots they don't have, and the snap played as a plain run filmed
/// as an RPO.
fn pick_rpo(p: f64, formation: &Formation, ctx: &OffCtx, rng: &mut Rng) -> Option<usize> {
    if !rng.chance(p.min(1.0)) {
        return None;
    }
    let library = readable_library(formation.personnel.for_players(ctx.players));
    weigh_where(rng, &rpo_throws(), |i| library >> i & 1 == 1)
}

/// Third or fourth down past short yardage: the caller weighs the routes
/// that reach the sticks (topic 6.2).
fn reads_sticks(sit: &Situation) -> bool {
    sit.down >= 3 && sit.togo > 3.0
}

/// How deep a concept's first two reads break as the group lines up, for
/// third down: a second or third tight end in a missing receiver's place
/// is read where he stands and runs his own route (lane SF2, `reads_in`,
/// `route_in`).
pub(crate) fn sticks_depth(c: &PassConcept, f: &Formation) -> f64 {
    reads_of(c, f.personnel)
        .take(2)
        .map(|r| {
            let rt = route_in(c, f, r);
            match rt {
                Route::Go | Route::Seam | Route::Fade | Route::Post(_) | Route::Corner(_) | Route::Wheel => 15.0,
                Route::Slant => 6.0,
                Route::Flat | Route::Swing | Route::Bubble | Route::Screen | Route::Tunnel | Route::Drag => 2.0,
                Route::Angle => 5.0,
                r => r.depth(),
            }
        })
        .fold(0.0, f64::max)
}

/// The pass concept, among the concepts the group can run as the rule
/// book fields it (lane SF2): at least one of its reads on the field (13
/// and 22 personnel have no flanker for the tunnel screen; the CFL's and
/// arena football's sets for them do).
#[allow(clippy::too_many_arguments)]
fn pick_concept(
    staff: &Staff,
    mem: &Memory,
    sit: &Situation,
    f: &Formation,
    ctx: &OffCtx,
    fake: bool,
    rng: &mut Rng,
    memo: Option<(&mut CallMemo, usize)>,
) -> usize {
    let fielded = Formation { personnel: f.personnel.for_players(ctx.players), ..*f };
    // The library's concepts by their bits (every pass call reads them);
    // designed plays as they are.
    let library = readable_library(fielded.personnel);
    let fits = |i: usize| {
        if i < PASS_CONCEPTS.len() { (library >> i) & 1 == 1 } else { readable(pass_concept(i), &fielded) }
    };
    // Most groups can run every concept and design: then the draw is the
    // plain one, the same draw without asking each concept.
    let every =
        library == LIBRARY_ALL && ctx.designs.iter().flatten().all(|d| readable(pass_concept(d.0 as usize), &fielded));
    let draw = |rng: &mut Rng, w: &[(usize, f64)]| {
        if every { weigh(rng, w) } else { weigh_where(rng, w, fits).unwrap_or_else(|| weigh(rng, w)) }
    };
    let Some((m, slot)) = memo else {
        return draw(rng, &concept_weights(staff, mem, sit, f, ctx, fake));
    };
    // The weights read the formation only for a boot from the gun, an empty
    // set, the personnel (the man each play looks at first, `look_leans`)
    // and, on third and fourth down (the routes that reach the sticks), the
    // set of a group whose extra tight ends run missing receivers' routes
    // (`route_set`: 22's second tight end runs the flanker's route from the
    // wing, his own from across the ball).
    let sticks = reads_sticks(sit);
    let group = Some(f.personnel);
    let set = if sticks { route_set(&fielded) } else { 0 };
    let key = (slot, f.backfield == Backfield::Shotgun, f.set == Set::Empty, group, set, fake);
    let k = match m.concepts.iter().position(|x| x.0 == key) {
        Some(k) => k,
        None => {
            m.concepts.push((key, concept_weights(staff, mem, sit, f, ctx, fake)));
            m.concepts.len() - 1
        }
    };
    draw(rng, &m.concepts[k].1)
}

/// The concept's chance in `pick_concept`'s draw (its weight over the
/// weights of the concepts the group can run), for reading a drafted throw
/// back (`sheet_fake_chance`).
fn concept_share(
    staff: &Staff,
    mem: &Memory,
    sit: &Situation,
    f: &Formation,
    ctx: &OffCtx,
    fake: bool,
    concept: usize,
) -> f64 {
    let fielded = Formation { personnel: f.personnel.for_players(ctx.players), ..*f };
    let library = readable_library(fielded.personnel);
    let fits = |i: usize| {
        if i < PASS_CONCEPTS.len() { (library >> i) & 1 == 1 } else { readable(pass_concept(i), &fielded) }
    };
    let w = concept_weights(staff, mem, sit, f, ctx, fake);
    let own = |keep: &dyn Fn(usize) -> bool| {
        let total: f64 = w.iter().filter(|x| x.1 > 0.0 && keep(x.0)).map(|x| x.1).sum();
        let mine: f64 = w.iter().filter(|x| x.0 == concept && x.1 > 0.0 && keep(x.0)).map(|x| x.1).sum();
        (total > 0.0).then_some(mine / total)
    };
    // As the draw: among the concepts the group can run, else among all.
    own(&fits).or_else(|| own(&|_| true)).unwrap_or(0.0)
}

/// The boot's lean among the play-action calls (the escape lane, 2026-12-21;
/// proposed, not confirmed). Real offenses move the pocket by design: on
/// FTN's charting (NFL 2023-25, screens and RPOs left out) a play-action
/// passer ends out of the pocket on 32.8% of his dropbacks and a passer
/// with no fake on 15.9%, so about a fifth of play action is a boot or a
/// naked roll ((0.328 - 0.159) / (1 - 0.159)), a quarter under center
/// (37.5% out) and an eighth from the gun (26.6%), the gun's half below.
/// The boot drew 6.5% of the play action on the NFL test league; 3.5 times
/// its weight drew 19%. (8 since the rush's timing lane, 2026-12-29: the
/// coaches' table, measured again, has the boot worth less. On today's test
/// league it draws 5.5%, 4.4% before the lane, so it is still too rare. 10
/// since the red zone throws lane, 2026-12-31: its passer reads as he comes out
/// of the fake, so the table has it worth two yards more.)
const BOOT_CALL: f64 = 10.0;
/// As much more again from the 10 in, none from the 25 out: a third of the
/// NFL's play action there gets the passer out of the pocket for a boot's quick
/// throw, against a sixth in the field (FTN 2022-25; the red zone throws lane,
/// 2026-12-31). Proposed, not confirmed.
const BOOT_NEAR: f64 = 1.5;

/// How often each screen is called, straight and off a play fake, sized on
/// the real NFL's (`data/real-world/screens.json`, of 100 dropbacks: a
/// back's 2.4 and 0.9, a tight end's 0.6 and 0.45, a receiver's 2.4 and
/// 0.6). They weigh on top of what the coaches' table says each is worth, so
/// a rebuilt table (`call_values`) asks for them again (last on the table of
/// 2026-12-31). College staffs call
/// about an eighth more on the same sizes, as PFF counts them. Every size
/// here is proposed, not confirmed.
fn screen_kind(name: &str, fake: bool) -> f64 {
    let (straight, faked) = match name {
        "bubble screen" => (1.0, 1.5),
        "tunnel screen" => (0.62, 0.8),
        "RB screen" => (1.1, 1.0),
        _ => (0.42, 1.55),
    };
    if fake { faked } else { straight }
}

/// The same by down and distance, against first down: real staffs call one
/// on 3% of third downs with 7 or less to go, on 6% with 8 to 11 and on 15%
/// with 12 or more.
fn screen_down(sit: &Situation) -> f64 {
    let by = |sizes: [f64; 4]| match sit.togo {
        t if t <= 3.0 => sizes[0],
        t if t < 8.0 => sizes[1],
        t if t < 12.0 => sizes[2],
        _ => sizes[3],
    };
    match sit.down {
        3 | 4 => by([0.42, 0.65, 0.98, 1.88]),
        2 => by([1.05, 0.82, 0.83, 0.9]),
        _ => 1.0,
    }
}

/// College staffs throw more of them than the pros, receivers' screens most,
/// a back's and a tight end's a little (first downs, 2026-12-31). With their
/// RPOs (`rpo_chance`) FBS teams throw 20% of their first-and-10 passes at
/// or behind the line (16% before, real 24%, cfbfastR 2023-25), so fewer
/// fall incomplete and leave second and 10. Proposed, not confirmed.
const COLLEGE_SCREENS: (f64, f64) = (1.4, 1.2);

/// High school staffs weigh them this much less, to land on college's
/// share: their sheets have fewer other throws off a fake. No open file
/// counts high school screens.
const HS_SCREENS: f64 = 0.68;

/// The deep concepts' weight by down (the FBS passing lane, 2026-12-22):
/// first down, second and 8 or more, third and fourth and 8 or more, and as
/// much more again from the 40 to the 21, where a shot reaches the end zone.
/// Real staffs take their shots on first and 10: 15.9% of FBS throws and
/// 11.9% of the NFL's go 20 or more yards there, 10.9% and 9.2% on second
/// and 7 to 10, 13.6% and 14.7% on third and 7 to 10; and 18.9% and 14.2%
/// from the 40 to the 21 (`data/real-world/fbs_depth.json`). The sheet had
/// it the wrong way round, 0.6 on first down and 1.1 on second and long.
/// Sizes proposed, not confirmed.
///
/// Half again as many since the completions lane (2026-12-29): the ball is in
/// the air a quarter second less, so the same routes are caught two to three
/// yards shorter and throws of 20 yards and more fell to 8% of the NFL's (real
/// 11.5%). `SHOT_SHORT` on short yardage, `SHOT_ELSE` on every other down.
///
/// Three fifths of that since the rush's timing lane (2026-12-29): a rush
/// that takes as long as a real one lets the deep routes get there, so the
/// same calls threw 15 of 100 deep. A shot off a play fake is weighed again
/// by `SHOT_FAKE`.
const SHOT_FIRST: f64 = 0.82;
const SHOT_SECOND_LONG: f64 = 0.73;
const SHOT_THIRD_LONG: f64 = 0.94;
const SHOT_SHORT: f64 = 0.34;
const SHOT_ELSE: f64 = 0.51;
const SHOT_FAKE: f64 = 0.7;
const SHOT_FIELD: f64 = 1.4;
/// College staffs' lean to the shot on first down over the NFL's: they throw
/// deep there a third more often, and about as often as the pros on third
/// down. Every level called the pros' mix. High school has no real count of
/// it, so its staffs keep the pros' (proposed, not confirmed).
const COLLEGE_SHOT: f64 = 1.6;

/// Plays called less or more so the routes thrown come out at the real NFL's
/// shares (nflverse participation, 2023-25), now that the passer looks first
/// where the play says (lane D06): the back's angle route is 1.0% of real
/// throws (6.1% with Texas called as often as before, 2.1% so), shallow
/// crosses 6.8% (10.3%, 8.3%) and slants 6.2% (4.5%, 5.4%). Proposed, not
/// confirmed.
fn by_route(name: &str) -> f64 {
    match name {
        "Texas" => 0.25,
        "shallow cross" | "drive" => 0.7,
        "slant-flat" => 1.2,
        "play-action shot" => SHOT_FAKE,
        _ => 1.0,
    }
}

/// What a pass concept is worth near the goal by the routes it throws (the
/// red zone lane, 2026-12-30): each route's lean by yards to the goal line
/// (1-5, 6-10, 11-15 and 16-20), drawn between the bands' middles and back to
/// nothing at the 23. Sized until the engine's NFL passers throw each route as
/// often as real ones do there (nflverse participation data 2023-25,
/// `data/real-world/red_zone.json`, `routes`): corners three times as often
/// inside the 10 as in the field, drags and quick outs more, curls and hitches
/// half as often. One flat rule doubled the quick game and the fades from the
/// 20 in, so 58 of 100 dropbacks inside the 10 were quick game (32 in the
/// field), the ball was out before the rush got there and too much of it was
/// caught. Proposed, not confirmed.
mod near {
    pub const VERTICAL: [f64; 4] = [0.4, 0.55, 0.95, 2.2];
    pub const SLANT: [f64; 4] = [0.9, 0.95, 0.85, 0.8];
    pub const QUICK_OUT: [f64; 4] = [2.4, 2.0, 1.5, 1.3];
    pub const DEEP_OUT: [f64; 4] = [1.5, 2.0, 1.6, 1.2];
    pub const DIG: [f64; 4] = [1.3, 1.0, 0.8, 0.5];
    pub const CURL: [f64; 4] = [0.07, 0.13, 0.22, 0.22];
    pub const POST: [f64; 4] = [2.5, 2.5, 3.5, 1.4];
    pub const CORNER: [f64; 4] = [10.0, 8.0, 3.0, 1.7];
    pub const DRAG: [f64; 4] = [6.0, 2.6, 1.5, 1.45];
    pub const SCREEN: [f64; 4] = [0.22, 0.76, 1.25, 1.59];
    /// What each later read counts against the one before it.
    pub const NEXT_READ: f64 = 0.6;
    /// The end zone fade: rare in the field, and this much more at the goal line.
    pub const FADE: f64 = 0.15;
    pub const FADE_MORE: f64 = 1.0;
}

/// Where the bands of `near` sit, yards to the goal line, and where they end.
const NEAR_AT: [f64; 4] = [3.0, 8.0, 13.0, 18.0];
const NEAR_FROM: f64 = 23.0;

/// A lean of `near` this many yards from the goal line.
fn near_at(row: &[f64; 4], yl: f64) -> f64 {
    if yl <= NEAR_AT[0] {
        return row[0];
    }
    let k = NEAR_AT.iter().filter(|&&x| x < yl).count();
    let (x1, v1) = if k < 4 { (NEAR_AT[k], row[k]) } else { (NEAR_FROM, 1.0) };
    row[k - 1] + (v1 - row[k - 1]) * clamp((yl - NEAR_AT[k - 1]) / (x1 - NEAR_AT[k - 1]), 0.0, 1.0)
}

/// A pass concept's weight by how near the goal is (`near`): its reads'
/// routes, the first most, and less of a deep concept as the field runs out.
pub(crate) fn near_goal(pc: &PassConcept, yl: f64) -> f64 {
    let gone = clamp(1.0 - yl / 20.0, 0.0, 1.0);
    let fades = if pc.name == "fades" { near::FADE * (1.0 + near::FADE_MORE * gone) } else { 1.0 };
    if yl >= NEAR_FROM {
        return fades;
    }
    if pc.depth == PassDepth::Screen {
        return near_at(&near::SCREEN, yl);
    }
    let (mut sum, mut all, mut w) = (0.0, 0.0, 1.0);
    for r in pc.reads {
        let route = pc.routes.iter().find(|x| x.0 == *r).map(|x| x.1);
        let row = match route {
            Some(Route::Go | Route::Fade | Route::Seam) => Some(&near::VERTICAL),
            Some(Route::Slant) => Some(&near::SLANT),
            Some(Route::Out(d)) if d > 8.0 => Some(&near::DEEP_OUT),
            Some(Route::Out(_) | Route::Flat) => Some(&near::QUICK_OUT),
            Some(Route::In(_)) => Some(&near::DIG),
            Some(Route::Curl(_) | Route::Hitch(_) | Route::Sit(_) | Route::Comeback(_)) => Some(&near::CURL),
            Some(Route::Post(_)) => Some(&near::POST),
            Some(Route::Corner(_)) => Some(&near::CORNER),
            Some(Route::Drag) => Some(&near::DRAG),
            _ => None,
        };
        if let Some(row) = row {
            sum += w * near_at(row, yl).same_ln();
            all += w;
        }
        w *= near::NEXT_READ;
    }
    let routes = if all > 0.0 { (sum / all).same_exp() } else { 1.0 };
    let deep = if pc.depth == PassDepth::Deep { (1.0 - gone).max(0.02).sqrt() } else { 1.0 };
    routes * deep * fades
}

/// What a concept is worth for the men it sends over the goal line (the red
/// zone throws lane, 2026-12-31): `END_ZONE_CALL` on the log scale when every
/// read's route gets there, and `COLLEGE_END_ZONE` more for a college staff.
/// Leaned by route alone (`near_goal`), staffs called as many slants and flats
/// from the 11 to the 20 as real ones, but few plays with a man in the end zone
/// behind them. Real passers throw into it on 46%, 29% and 19% of their throws
/// from the 6-10, 11-15 and 16-20 in the NFL and on 53%, 38% and 24% at FBS
/// (`data/real-world/goal_passing.json`), so college staffs lean further.
/// Proposed, not confirmed.
pub(crate) fn over_the_line(pc: &PassConcept, yl: f64, college: bool) -> f64 {
    if pc.depth == PassDepth::Screen {
        return 1.0;
    }
    let (mut over, mut all, mut w) = (0.0, 0.0, 1.0);
    for r in pc.reads {
        // How deep he is when the ball gets to him, on the engine's own throws.
        let deep = match pc.routes.iter().find(|x| x.0 == *r).map(|x| x.1) {
            Some(Route::Go | Route::Seam) => 26.0,
            Some(Route::Fade) => 20.0,
            Some(Route::Corner(d) | Route::Post(d)) => d + 9.0,
            Some(Route::Wheel) => 14.0,
            Some(Route::Slant) => 7.0,
            Some(Route::Drag) => 4.5,
            Some(x) => x.depth(),
            None => 0.0,
        };
        over += w * clamp((deep - yl) / 4.0 + 0.5, 0.0, 1.0);
        all += w;
        w *= near::NEXT_READ;
    }
    let size = END_ZONE_CALL + if college { COLLEGE_END_ZONE } else { 0.0 };
    (size * over / all).same_exp()
}
const END_ZONE_CALL: f64 = 0.6;
const COLLEGE_END_ZONE: f64 = 0.4;

/// Each pass concept's weight on this snap, before `weigh` draws from them.
/// It draws nothing and reads only the staff, memory, situation, context,
/// the formation's backfield, set and (for designs, and on third and
/// fourth down past short yardage) personnel, and whether the throw comes
/// off a run fake: then every concept that can carry the fake and the
/// play-action concepts, else every other.
fn concept_weights(
    staff: &Staff,
    mem: &Memory,
    sit: &Situation,
    f: &Formation,
    ctx: &OffCtx,
    fake: bool,
) -> Vec<(usize, f64)> {
    let c = &staff.offense;
    let scheme = staff.off_scheme;
    let long = sit.togo >= 8.0 && sit.down >= 2;
    let short = sit.togo <= 3.0;
    let college = matches!(ctx.level, Level::FBS | Level::FCS | Level::SmallCollege);
    let hurry = sit.hurry();
    // What the defense has been showing, as well as this coordinator can
    // read it, and what each concept is worth against that.
    let sharp = (c.reading + c.adaptation) / 40.0;
    let ev = expected_values(mem, sharp, fake);
    let mean = ev.iter().sum::<f64>() / ev.len() as f64;
    let tr = trust(c.reading);
    let cr = trust(c.creativity);
    let sit_skill = clamp((c.situational - 4.0) / 14.0, 0.0, 1.0);
    // Third and fourth down read the routes as the group lines up and the
    // rule book fields it (`sticks_depth`).
    let sticks = reads_sticks(sit);
    let fielded = Formation { personnel: f.personnel.for_players(ctx.players), ..*f };
    let looks = look_leans(ctx, fielded.personnel, cr);
    // Designed plays on this week's sheet (update 3, F27), drawn for this
    // personnel, are weighed like the library concept each looks like,
    // without the scheme's favorite lean.
    let designs =
        ctx.designs.iter().flatten().filter(|d| d.1 == f.personnel).map(|d| (d.0 as usize, pass_concept(d.0 as usize)));
    PASS_CONCEPTS
        .iter()
        .enumerate()
        .chain(designs)
        .map(|(i, pc)| {
            if is_rpo_half(pc) || pc.play_action && !fake {
                return (i, 0.0);
            }
            let like = film_concept(i);
            let own = like == i;
            let name = PASS_CONCEPTS[like].name;
            let mut w = by_route(name);
            match pc.depth {
                // Screens are a staple, called on 8.8 of 100 real NFL
                // dropbacks whatever their average gain: they slow the rush
                // and punish blitzes.
                PassDepth::Screen => {
                    w *= screen_kind(name, fake) * screen_down(sit);
                    if college {
                        w *= match name {
                            "bubble screen" | "tunnel screen" => COLLEGE_SCREENS.0,
                            _ => COLLEGE_SCREENS.1,
                        };
                    }
                    if ctx.level == Level::HS {
                        w *= HS_SCREENS;
                    }
                }
                PassDepth::Quick => {
                    w *= if short {
                        2.2
                    } else if long {
                        0.7
                    } else {
                        1.5
                    }
                }
                PassDepth::Medium => w *= if long { 1.4 } else { 0.9 },
                PassDepth::Deep => {
                    w *= if sit.down == 1 && !short {
                        SHOT_FIRST * if college { COLLEGE_SHOT } else { 1.0 }
                    } else if long {
                        if sit.down == 2 { SHOT_SECOND_LONG } else { SHOT_THIRD_LONG }
                    } else if short {
                        SHOT_SHORT
                    } else {
                        SHOT_ELSE
                    };
                    if sit.yardline_100 > 20.0 && sit.yardline_100 <= 40.0 {
                        w *= SHOT_FIELD;
                    }
                }
            }
            // The boot rolls from under center more than from the gun.
            if name == "play-action boot" {
                w *= BOOT_CALL * (1.0 + BOOT_NEAR * clamp((25.0 - sit.yardline_100) / 15.0, 0.0, 1.0));
                if f.backfield == Backfield::Shotgun {
                    w *= 0.5;
                }
            }
            w *= near_goal(pc, sit.yardline_100) * over_the_line(pc, sit.yardline_100, college);
            if hurry {
                if pc.depth == PassDepth::Screen {
                    w *= 0.3;
                }
                if matches!(name, "flood" | "curl-flat" | "smash" | "speed outs") {
                    w *= 1.8;
                }
            }
            // Empty: a quick answer or a full progression; a back route needs
            // a back in the backfield.
            if f.set == Set::Empty && (pc.protection != Protection::Standard || pc.play_action) {
                w *= 0.05;
            }
            if f.set == Set::Empty && pc.routes.iter().any(|r| r.0 == ORole::RB) {
                w *= 0.3;
            }
            // The scheme's bread and butter.
            let fav: &[&str] = match scheme {
                OffScheme::AirRaid => {
                    &["mesh", "four verticals", "stick", "Y-cross", "hitches", "shallow cross", "spacing"]
                }
                OffScheme::WestCoast => &["slant-flat", "curl-flat", "stick", "RB screen", "drive", "spacing", "Texas"],
                OffScheme::WideZone => {
                    &["play-action boot", "play-action shot", "play-action dig", "flood", "drive", "tunnel screen"]
                }
                OffScheme::PowerGap => &["play-action shot", "curl-flat", "dagger", "smash", "mills", "Y-option"],
                OffScheme::SpreadOption => {
                    &["bubble screen", "hitches", "four verticals", "RB screen", "snag", "levels"]
                }
                OffScheme::WingT => &["play-action boot", "play-action shot", "flood"],
                OffScheme::Option => &["play-action shot", "play-action boot", "slot wheel", "four verticals", "flood"],
            };
            if own && fav.contains(&name) {
                w *= 2.2;
            }
            // No receiver to bubble or tunnel for beside two split ends and
            // two slotbacks in the backfield.
            if f.personnel == Personnel::Flex && matches!(name, "bubble screen" | "tunnel screen") {
                w *= 0.15;
            }
            // What beats what (topic 2): the caller leans toward the
            // concepts that gain the most against the looks he expects, and
            // (lane SF10, item 10) toward the ones his own men win, by his
            // creativity: the arm and the deep ball on the shots, the quick
            // game behind a shaky line, the concepts whose reads his best
            // route runners win (`roster_fit`).
            // A play-action concept's own row is its faked play.
            let faked = fake && takes_fake(&PASS_CONCEPTS[like]);
            let mine = if faked { ctx.fit.fake[like] } else { ctx.fit.pass[like] } as f64;
            w *= (tr * (ev[like] - mean) + cr * mine).same_exp();
            // Toward the plays that look at his best man first (lane D06).
            w *= looks(i).same_exp();
            // Away from the play the defense has been sitting on, and to
            // the ones that start like it (`repeat`).
            w *= super::repeat::answer_back(mem, c, i).same_exp();
            // Third and fourth down (topic 6.2): a caller who knows the
            // situation calls routes that reach the sticks.
            if sticks {
                let reach = sticks_depth(pc, &fielded) >= sit.togo;
                w *= 1.0 + 0.8 * sit_skill * if reach { 1.0 } else { -0.6 };
            }
            if pc.depth == PassDepth::Deep && mem.deeps >= 3.0 {
                let e = mem.deep_epa / mem.deeps;
                w *= clamp(1.0 + e * 0.4 * c.adaptation / 20.0, 0.5, 1.6);
            }
            let agg = c.aggressiveness + 4.0 * c.nerve * sit.pressure();
            w *= 1.0 + 0.03 * (agg - 10.0) * if pc.depth == PassDepth::Deep { 1.0 } else { -0.3 };
            // A few more shots with a burner to throw them to (S10).
            if pc.depth == PassDepth::Deep {
                w *= (1.0 + 0.3 * ctx.burner) * (1.0 + ctx.shots);
            }
            // Your word (the promises on usage): screens, the quick game and
            // max protection for the men promised them (play action leans
            // the fake, `fake_chance`).
            let l = &ctx.lean;
            match pc.depth {
                PassDepth::Screen => w *= 1.0 + l.screens,
                PassDepth::Quick => w *= 1.0 + l.quick,
                _ => {}
            }
            // His passer just went down: a screen or a quick one before
            // another seven-step drop.
            if ctx.shaken != 0.0 {
                w *= after_hit(pc.depth, ctx.shaken);
            }
            if pc.protection != Protection::Standard {
                w *= 1.0 + l.protect;
            }
            // Up big, a little less going deep (real NFL: 11.7% of throws
            // travel 20+ yards up 28+, 13.6% in close games).
            if pc.depth == PassDepth::Deep || name == "play-action shot" {
                w *= 1.0 - 0.3 * sit.ease;
            }
            // A small book carries fewer concepts (topic 4.6), and the week's
            // plan sets how far past his favorites the caller reaches (T6.2):
            // a small plan is predictable, a big one varied.
            let book = staff.playbook * ctx.plan / super::roster::INSTALL;
            if !(own && fav.contains(&name)) {
                w *= book.clamp(0.2, 1.4);
            }
            (i, w.max(0.01))
        })
        .collect()
}

/// What a caller does with his passes on the dropback after a sack
/// (`shaken` 1, `talk::HIT_FELT` after a hit as his man threw): more
/// screens, a little more of the quick game, three in ten of the deep
/// drops gone. Real NFL callers after a sack: screens +2.1 points of all
/// dropbacks, throws of 20 yards and more -1.7, and about half of it after
/// a hit (a battered passer, Gen 2 D07). Never a call you make yourself.
/// Proposed, not confirmed.
pub fn after_hit(depth: PassDepth, shaken: f64) -> f64 {
    let by = match depth {
        PassDepth::Screen => 0.22,
        PassDepth::Quick => 0.05,
        PassDepth::Deep => -0.30,
        _ => return 1.0,
    };
    (1.0 + by * shaken).max(0.1)
}

/// Football knowledge: what each concept gains against each look, measured
/// on the match engine (`call_values` in afm-tools). Pass concepts by
/// coverage and pressure; runs by front.
const CALL_VALUES_CSV: &str = include_str!("../../data/call_values.csv");

/// Column of a coverage and pressure in the table: Cover 0 with its own
/// rush (`cover0_pressure`'s mix; the column keeps its old name,
/// `Cover0/DoubleA`), then each other coverage with four rushers and with
/// a linebacker blitz.
pub(crate) fn col(cov: Coverage, blitz: bool) -> usize {
    match cov {
        Coverage::Cover0 => 0,
        c => {
            let k = Coverage::ALL.iter().position(|x| *x == c).unwrap_or(1);
            2 * k - 1 + blitz as usize
        }
    }
}

const LOOK_COLS: usize = 2 * COVERAGE_COUNT - 1;

/// What a pass concept gains against a linebacker blitz in this coverage
/// past what it gains against four rushers, less what every concept does.
fn blitz_value(concept: usize, cov: Coverage) -> f64 {
    let t = call_values();
    let more = |k: usize| t[k][col(cov, true)] - t[k][col(cov, false)];
    let live = live_concepts();
    more(concept) - live.iter().map(|&k| more(k)).sum::<f64>() / live.len() as f64
}

struct Values {
    pass: Vec<[f64; LOOK_COLS]>,
    /// Each concept off a run fake (its "play-action" row; a play-action
    /// concept's own row, and the straight row where the table has none),
    /// and what the fake adds to it on average.
    fake: Vec<[f64; LOOK_COLS]>,
    fake_gain: Vec<f64>,
    run: Vec<[f64; 6]>,
}

fn values() -> &'static Values {
    static T: std::sync::OnceLock<Values> = std::sync::OnceLock::new();
    T.get_or_init(|| {
        let mut lines = CALL_VALUES_CSV.lines();
        let head: Vec<String> = lines.next().unwrap_or_default().split(',').map(|s| s.to_string()).collect();
        let mut rows = std::collections::HashMap::new();
        for line in lines {
            let mut f = line.split(',');
            let name = f.next().unwrap_or_default().to_string();
            let vals: Vec<f64> = f.map(|s| s.trim().parse().unwrap_or(0.0)).collect();
            rows.insert(name, vals);
        }
        // Columns by header name, so the table can grow.
        let at = |name: &str| head.iter().position(|h| h == name).map(|k| k - 1);
        let pass_cols: Vec<Option<usize>> = Coverage::ALL
            .iter()
            .flat_map(|&c| {
                if c == Coverage::Cover0 {
                    vec![at("Cover0/DoubleA")]
                } else {
                    vec![at(&format!("{c:?}/Four")), at(&format!("{c:?}/LbBlitz"))]
                }
            })
            .collect();
        let front_cols: Vec<Option<usize>> =
            ["Over", "Under", "Wide", "Odd", "Tite", "Bear"].iter().map(|f| at(&format!("Front:{f}"))).collect();
        let get = |row: Option<&Vec<f64>>, k: Option<usize>| {
            row.and_then(|r| k.and_then(|k| r.get(k).copied())).unwrap_or(0.0)
        };
        // Centered like the runs (minor bug 135): a concept is chosen
        // against a look by how much better it does there than its own
        // average, so a sharp caller calls what beats the look, not the
        // concepts that gain the most everywhere. Uncentered, the deep
        // concepts' extra yards drew the world's play callers (about 14 of
        // 20, who trust the table twice as much as a 10) to 19% of NFL
        // throws at 20+ air yards (real 11.5%).
        let read = |name: &str| {
            let row = rows.get(name)?;
            let mut v = [0.0; LOOK_COLS];
            for (j, x) in v.iter_mut().enumerate() {
                *x = get(Some(row), pass_cols[j]);
            }
            Some(v)
        };
        let pass: Vec<[f64; LOOK_COLS]> =
            PASS_CONCEPTS.iter().map(|p| read(p.name).unwrap_or([0.0; LOOK_COLS])).collect();
        let fake: Vec<[f64; LOOK_COLS]> = PASS_CONCEPTS
            .iter()
            .zip(&pass)
            .map(|(p, v)| if takes_fake(p) { read(&format!("play-action {}", p.name)).unwrap_or(*v) } else { *v })
            .collect();
        let mean = |v: &[f64; LOOK_COLS]| v.iter().sum::<f64>() / LOOK_COLS as f64;
        let all = pass.iter().map(mean).sum::<f64>() / pass.len().max(1) as f64;
        // A faked row is centered as its straight row is: off the fake, the
        // caller weighs what the fake adds to each concept (a deep cross
        // gains from linebackers who bit, a quick slant loses the time the
        // fake took) as well as what it adds against the look.
        //
        // The play-action concepts fake on every snap and have no straight
        // row, so their own level used to go out with it, and each weighed
        // like any other concept (minor bug 410): the boot, the shot and the
        // dig were about 2% of play action each, and the boot gained more
        // than play action as a whole. Their straight row is the other
        // straight concepts of their depth, the weights' own yardstick.
        let straight = |p: &PassConcept| {
            let same: Vec<f64> = PASS_CONCEPTS
                .iter()
                .zip(&pass)
                .filter(|(q, _)| takes_fake(q) && q.depth == p.depth)
                .map(|(_, v)| mean(v))
                .collect();
            same.iter().sum::<f64>() / same.len().max(1) as f64
        };
        let base: Vec<f64> = PASS_CONCEPTS
            .iter()
            .zip(&pass)
            .map(|(p, v)| if p.play_action && !is_rpo_half(p) { straight(p) } else { mean(v) })
            .collect();
        let fake_gain = fake.iter().zip(&base).map(|(f, b)| mean(f) - b).collect();
        let fake = fake.iter().zip(&base).map(|(f, b)| f.map(|x| x - (b - all))).collect();
        let pass: Vec<[f64; LOOK_COLS]> = pass.iter().map(|v| v.map(|x| x - (mean(v) - all))).collect();
        let run = RUN_CONCEPTS
            .iter()
            .map(|r| {
                let row = rows.get(&format!("{r:?}"));
                let mut v = [0.0; 6];
                for (j, x) in v.iter_mut().enumerate() {
                    *x = get(row, front_cols[j]);
                }
                // Centered: a run is chosen against a front by how much
                // better it does there than its own average.
                let m = v.iter().sum::<f64>() / 6.0;
                v.map(|x| x - m)
            })
            .collect();
        Values { pass, fake, fake_gain, run }
    })
}

fn call_values() -> &'static Vec<[f64; LOOK_COLS]> {
    &values().pass
}

fn fake_values() -> &'static Vec<[f64; LOOK_COLS]> {
    &values().fake
}

fn run_values() -> &'static Vec<[f64; 6]> {
    &values().run
}

/// The league's coverage mix, the starting belief before any film.
fn league_mix() -> [f64; COVERAGE_COUNT] {
    let mut m = [0.0; COVERAGE_COUNT];
    for shell in [Shell::Cover3, Shell::Quarters, Shell::ManPressure, Shell::Cover2] {
        let mix = shell_mix(shell);
        let tot: f64 = mix.iter().map(|x| x.1).sum();
        for (cov, w) in mix {
            m[cov as usize] += w / tot / 4.0;
        }
    }
    m
}

/// Expected value of each pass concept against the looks this caller
/// expects, off a run fake or not. A sharp caller trusts what he has seen;
/// a poor one falls back on the league's habits.
fn expected_values(mem: &Memory, sharp: f64, fake: bool) -> Vec<f64> {
    let prior = league_mix();
    let blitz = mem.rate(mem.blitzes) * sharp + 0.25 * (1.0 - sharp);
    let p: Vec<f64> = (0..COVERAGE_COUNT)
        .map(|k| sharp * (mem.cov_seen[k] + 4.0 * prior[k]) / (mem.snaps_seen + 4.0) + (1.0 - sharp) * prior[k])
        .collect();
    if fake { fake_values() } else { call_values() }
        .iter()
        .map(|v| {
            let mut e = p[0] * v[0];
            for (k, &c) in Coverage::ALL.iter().enumerate().skip(1) {
                e += p[k] * ((1.0 - blitz) * v[col(c, false)] + blitz * v[col(c, true)]);
            }
            e
        })
        .collect()
}

/// The pass concepts a coverage is weighed against: every library concept
/// but the RPO halves. Worked out once: the table and the library never
/// change, so it is the same list on every call (world speed lane).
fn live_concepts() -> &'static [usize] {
    static LIVE: std::sync::OnceLock<Vec<usize>> = std::sync::OnceLock::new();
    LIVE.get_or_init(|| (0..call_values().len()).filter(|&i| !is_rpo_half(pass_concept(i))).collect())
}

/// What each coverage gives up (four rushers) against the pass concepts a
/// defensive coordinator expects. A sharp one trusts what he has seen; a
/// poor one assumes every concept is as likely.
///
/// After a hit on the passer (`shaken`) he looks for the short game too, as
/// far as he reads: each concept's share moves the way the caller's own
/// weights do (`after_hit`). He sends no more men: real defenses don't.
fn coverage_values(mem: &Memory, sharp: f64, shaken: f64) -> [f64; COVERAGE_COUNT] {
    let t = call_values();
    let seen: f64 = mem.opp_concepts.iter().sum();
    let live = live_concepts();
    let n = live.len() as f64;
    let mut out = [0.0; COVERAGE_COUNT];
    let share = |i: usize| sharp * (mem.opp_concepts[i] + 4.0 / n) / (seen + 4.0) + (1.0 - sharp) / n;
    let now = |i: usize| 1.0 + sharp * (after_hit(pass_concept(i).depth, shaken) - 1.0);
    let all = if shaken == 0.0 { 1.0 } else { live.iter().map(|&i| share(i) * now(i)).sum() };
    for (k, o) in out.iter_mut().enumerate() {
        let c = col(Coverage::ALL[k], false);
        *o = live
            .iter()
            .map(|&i| {
                let q = if shaken == 0.0 { share(i) } else { share(i) * now(i) / all };
                q * t[i][c]
            })
            .sum();
    }
    out
}

/// A defensive coordinator's family of coverages: how often he calls each.
/// The robber and pattern-matched Cover 3 are the modern versions of each
/// family's single-high calls. Sized on real calls (the two-high lane,
/// 2026-12-21): the four families' guessed weights played the NFL test
/// league in two-high on 47.1% of dropbacks, Cover 2 and Tampa 2 on 24.5%
/// and Cover 3 on 18.2%, where real defenses play two-high on 41.5%, Cover 2
/// (Tampa 2 charted with it) on 19.1% and Cover 3 on 24.6% of the dropbacks
/// charted one-high or two-high (`data/real-world/shells.json`, nflverse
/// with FTN's coverage, 2022-25). Each family's Cover 3 and Cover 3 match
/// were scaled by 1.45, Cover 6 by 1.29, Cover 2, Tampa 2 and 2-man by 0.73,
/// so every family keeps its own lean and the league's mix is real's: 40.2%
/// two-high, Cover 2 and Tampa 2 18.4%, Cover 3 25.8%. Sized again on
/// 2026-12-27, when the call table was measured on receivers who run at a
/// real pace: against them zones give up less, so staffs left man coverage
/// (Cover 1 17.5% of dropbacks, real 29.8%; Cover 6 13.1%, real 5.8%). Each
/// coverage by real's share over the game's: Cover 1 and robber × 1.7,
/// Cover 3 and its match × 0.82, Cover 4 × 0.76, Cover 6 × 0.45, Cover 2 and
/// Tampa 2 × 1.16, 2-man × 1.13. And on 2026-12-29 with the completions
/// lane's table, which reads 250 casts in place of one picture and rates man
/// coverage better: Cover 1 and robber × 0.865, Cover 0 × 0.57, Cover 2 and
/// Tampa 2 × 1.35, Cover 3 and its match × 1.18, Cover 4 × 0.94, Cover 6 ×
/// 1.32, 2-man × 0.78. And on 2026-12-31 with men at real speeds in the open
/// field and screens that play out like real ones, when staffs called Cover 1
/// on 35% of dropbacks and two-high on 38%: Cover 1 and robber × 0.84, Cover
/// 0 × 1.10, Cover 2 and Tampa 2 × 1.04, Cover 3 and its match × 1.08, Cover
/// 4 × 1.18, Cover 6 × 1.21. And once more the same day, when that met the
/// line that holds and the tackle that takes its time (two-high 47%): Cover
/// 1 and robber × 1.12, Cover 0 × 1.04, Cover 2 and Tampa 2 × 0.96, Cover 3 and
/// its match × 1.08, Cover 4 × 0.76, Cover 6 × 0.80, 2-man × 1.15. Proposed,
/// not confirmed.
pub fn shell_mix(shell: Shell) -> [(Coverage, f64); COVERAGE_COUNT] {
    match shell {
        Shell::Cover3 => [
            (Coverage::Cover3, 43.1),
            (Coverage::Cover3Match, 26.1),
            (Coverage::Cover1, 20.9),
            (Coverage::Cover1Robber, 6.9),
            (Coverage::Cover4, 6.4),
            (Coverage::Cover2, 10.8),
            (Coverage::Cover6, 4.6),
            (Coverage::Cover2Man, 3.1),
            (Coverage::Cover0, 2.6),
            (Coverage::Tampa2, 6.1),
        ],
        Shell::Quarters => [
            (Coverage::Cover3, 15.9),
            (Coverage::Cover3Match, 13.6),
            (Coverage::Cover1, 13.9),
            (Coverage::Cover1Robber, 5.6),
            (Coverage::Cover4, 19.2),
            (Coverage::Cover2, 13.9),
            (Coverage::Cover6, 10.3),
            (Coverage::Cover2Man, 4.0),
            (Coverage::Cover0, 2.0),
            (Coverage::Tampa2, 4.7),
        ],
        Shell::ManPressure => [
            (Coverage::Cover3, 22.7),
            (Coverage::Cover3Match, 13.6),
            (Coverage::Cover1, 36.1),
            (Coverage::Cover1Robber, 16.7),
            (Coverage::Cover4, 5.1),
            (Coverage::Cover2, 6.1),
            (Coverage::Cover6, 2.8),
            (Coverage::Cover2Man, 7.1),
            (Coverage::Cover0, 5.8),
            (Coverage::Tampa2, 3.1),
        ],
        Shell::Cover2 => [
            (Coverage::Cover3, 22.7),
            (Coverage::Cover3Match, 10.2),
            (Coverage::Cover1, 12.4),
            (Coverage::Cover1Robber, 4.1),
            (Coverage::Cover4, 6.4),
            (Coverage::Cover2, 32.7),
            (Coverage::Cover6, 5.7),
            (Coverage::Cover2Man, 4.0),
            (Coverage::Cover0, 1.2),
            (Coverage::Tampa2, 15.6),
        ],
    }
}

/// What the defense sees of the offense's quarterback and receivers before
/// the call (topic 5.4).
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct DefCtx {
    /// The quarterback's running threat, 0-1.
    pub qb_run: f64,
    /// The offense's call read from its call words (update 2, G5): +1 a
    /// pass, -1 a run, 0 nothing read.
    #[serde(default)]
    pub tip: f64,
    /// His safeties' hitter read (S-A, `scrimmage::hitter`), the mean of
    /// the two: a staff with a thumper rotates him down more.
    #[serde(default)]
    pub hitter: f64,
    /// The blitz lean from his linebackers' and corners' weight on the
    /// field (L1, C1), in blitz-rate points.
    #[serde(default)]
    pub heavy: f64,
    /// What each look gives up with the defense's own men (lane SF10,
    /// `roster_fit`): nothing for the typical team.
    #[serde(skip)]
    pub fit: super::roster_fit::DefFit,
    /// How freshly the passer was hit, as the other caller has it
    /// (`OffCtx::shaken`): the short game is a little likelier.
    #[serde(default)]
    pub shaken: f64,
}

/// How far what the look says moves the two-high shells (`guess::Guess::look`,
/// on the log of their weight): the situation already leans them by down and
/// distance. Real first and second and long: -0.18 a log odd of a run by the
/// look, the test league now -0.20 (proposed, not confirmed).
const SHELL_LOOK: f64 = 0.25;

/// The weights of a linebacker blitz and a defensive back blitz among the
/// coordinator's blitz calls (the inside rushers and blitzers lane; the
/// double-A 1, simulated pressure and the fire zone as before). Real NFL
/// linebackers blitz 6.50 times a team game, safeties 3.12 and corners 1.40
/// (Pro Football Reference 2018-24 by PFF's position, `bltz`): two in five of
/// the blitzers who aren't on the line are backs. At 4 and 2 the NFL test
/// league sent linebackers 8.77 times a team game and backs 2.09 (one in
/// five); at 2.5 and 3.5, with the creeper (`scrimmage::SIM_DB`) and the
/// safety's share (`SS_BLITZ`), 6.34 and 4.56, with the five-man and six-man
/// rush shares unchanged. Proposed, not confirmed.
const BLITZ_LB: f64 = 2.5;
const BLITZ_DB: f64 = 3.5;

/// The chance the staff walks the strong safety down into the box on this
/// snap (`answers::safety_down`), for a call you made yourself.
pub fn safety_down(staff: &Staff, mem: &Memory, sit: &Situation, off: &Formation, ctx: &DefCtx) -> f64 {
    let c = &staff.defense;
    let today = answers::Today::read(mem, c, sit.college);
    let guess = Guess::read(mem, sit, off).tipped(ctx.tip);
    answers::safety_down(
        mem,
        sit,
        off.personnel.wide_receivers(),
        ctx,
        &today,
        guess::acts(c) * guess.call(sit.college),
    )
}

/// The defensive call.
pub fn call_defense(
    staff: &Staff,
    mem: &Memory,
    sit: &Situation,
    off: &Formation,
    ctx: &DefCtx,
    rng: &mut Rng,
) -> DefCall {
    call_defense_memo(staff, mem, sit, off, ctx, rng, None)
}

/// The defensive call with a memo of the coverage weights already worked
/// out for this staff, memory and context (`CallMemo`), and this snap's
/// slot in the caller's list of situations.
pub fn call_defense_memo(
    staff: &Staff,
    mem: &Memory,
    sit: &Situation,
    off: &Formation,
    ctx: &DefCtx,
    rng: &mut Rng,
    memo: Option<(&mut CallMemo, usize)>,
) -> DefCall {
    let c: &Caller = &staff.defense;
    let wr = off.personnel.wide_receivers();
    let long = sit.togo >= 8.0 && sit.down >= 2;
    let short = sit.togo <= 2.0;
    let today = answers::Today::read(mem, c, sit.college);
    let answer = answer_slot(off.personnel).map(|k| mem.plan.answers[k]).unwrap_or_default();
    let stand = Standing::on(&mem.plan, off.personnel, sit);
    let personnel = if sit.yardline_100 <= 3.0 && wr <= 2 {
        DefPersonnel::GoalLine
    } else if answer.pkg > 0 && !(long && sit.down == 3) {
        // Your answer to this group this week (G16).
        [DefPersonnel::Base, DefPersonnel::Nickel, DefPersonnel::Dime][(answer.pkg as usize - 1).min(2)]
    } else {
        // The backs on the field by their receivers and the down, as real
        // staffs answer them (realism audit item 3, `PACKAGES`): the
        // typical staff's shares (`package_centers`), leaned on the odds by
        // the coordinator's own nickel habit and, for the sixth back, his
        // dime habit (`PACKAGE_HABIT`), then by the base front the head
        // coach asks for (update 2, G2): a nickel base front (4-2-5, 3-3-5)
        // keeps its fifth back on nearly always, a 4-3 or 3-4 team a little
        // less often.
        let [light, dime] = package_centers()[(wr.max(1) - 1).min(3)][package_down(sit)];
        let habit = (staff.nickel - NICKEL_TYPICAL) / NICKEL_SPREAD;
        let front = match staff.guide.front.pull() {
            Some((b, k)) if b.nickel_base() => PACKAGE_FRONT_NICKEL * k,
            Some((_, k)) => -PACKAGE_FRONT_BASE * k,
            None => 0.0,
        };
        // His own men (lane SF10, item 23): the nickel back against the
        // third linebacker, as each group plays its receivers' runs and
        // throws (real 2023-24 NFL, `PACKAGE_RUNS`), by the coordinator's
        // creativity (`roster_fit`).
        let f = &ctx.fit.dpers;
        let runs = PACKAGE_RUNS[(wr.max(1) - 1).min(3)];
        let given = |k: usize| runs * f[k][0] as f64 + (1.0 - runs) * f[k][1] as f64;
        let fit = trust(c.creativity) * (given(0) - given(1));
        let light = lean_odds(light, PACKAGE_HABIT * habit + front + fit + answers::backs_lean(&today, &mem.plan));
        let dime = lean_odds(dime, PACKAGE_DIME_WITH * habit + PACKAGE_DIME_OWN * staff.dime);
        let u = rng.next();
        if u < dime.min(light) {
            DefPersonnel::Dime
        } else if u < light {
            DefPersonnel::Nickel
        } else {
            DefPersonnel::Base
        }
    };
    let sharp = c.adaptation / 20.0;
    // What the defense believes the offense will do from this look (topic
    // 7.2): a run tell brings the safety down, a pass tell keeps two high.
    let read = (c.reading + c.adaptation) / 40.0;
    let guess = Guess::read(mem, sit, off).tipped(ctx.tip);
    let acts = guess::acts(c);
    let lean_run = acts * guess.belief();
    // Garbage time: the leading defense keeps everything in front of it
    // (two-high, fewer man looks, no Cover 0) instead of hunting stops.
    let ease = sit.def_ease;
    let coming = super::repeat::expect(mem, c, off.look());
    // The coordinator's family of coverages, then the situation. Worked
    // out in one place so a memo can keep it: it draws nothing and reads
    // only the staff, memory, situation, context, the look, their
    // personnel and ours.
    let weights = || -> [(Coverage, f64); COVERAGE_COUNT] {
        let base = shell_mix(staff.shell);
        let opp_pass = (mem.opp_pass + 2.0) / (mem.opp_plays + 4.0);
        // Deep hurt reads this game's plays only: prep snaps carry no deep
        // results (update 3, F33).
        let deep_hurting =
            if mem.opp_game_plays > 6.0 { (mem.opp_deep_epa / mem.opp_game_plays).max(0.0) } else { 0.0 };
        // What each coverage gives up against the passes this coordinator
        // expects (topic 2): a sharp one leans away from the coverages they
        // beat.
        let given = coverage_values(mem, read, ctx.shaken);
        let mean = given.iter().sum::<f64>() / COVERAGE_COUNT as f64;
        let tr = trust(c.reading);
        // And what each coverage gives up with his own men (lane SF10, item
        // 23: `roster_fit`), by his creativity: a room of man corners gives
        // up less in man, a free safety who reads the field less in the
        // looks that lean on him (quarters, and Cover 1 with a blitz), so
        // he calls them more; without them, more zone.
        let cr = trust(c.creativity);
        // And against the pass they keep going back to today, as far as it
        // has hurt him (`repeat`).
        let table = call_values();
        let w = base.map(|(cov, w)| {
            let own = ctx.fit.look[col(cov, false)] as f64;
            let mut w = w * (-tr * (given[cov as usize] - mean) - cr * own).same_exp();
            w *= super::repeat::cover_lean(&coming, |k| tr * table[k][col(cov, false)]).same_exp();
            if cov.high() == 2 {
                w *= if long {
                    1.5
                } else if short {
                    0.55
                } else {
                    1.0
                };
                w *= 1.0 + sharp * (deep_hurting * 3.0 + (opp_pass - 0.55).max(0.0) * 1.5);
                w *= answers::shell_lean(&today, &mem.plan).same_exp();
                w *= (-SHELL_LOOK * acts * guess.look).same_exp();
            }
            // A hitter at safety rotates down into the box more, a rangy
            // pair stays two high more (S-A; proposed, not confirmed).
            // 0.15 a point of his read: about +0.07 men in the box per
            // 10 lb of safety on the field, as real.
            let k = 0.15 * ctx.hitter;
            w *= if cov.high() == 2 { (-k).same_exp() } else { k.same_exp() };
            // The red zone (lane EG6): man and Cover 0 lean in as the goal
            // comes nearer, from nothing at the 20 to `RED_ZONE_MAN` and
            // `RED_ZONE_ZERO` on the log-odds at the goal line.
            let near = clamp((20.0 - sit.yardline_100) / 20.0, 0.0, 1.0);
            if cov == Coverage::Cover0 {
                // Short yardage calls Cover 0 more, long yardage less. At
                // the goal line the red zone's lean already holds it, so
                // the short step fades as the goal nears: real Cover 0 on
                // third and fourth and goal from the 1 or 2 is 50.0% of
                // dropbacks, as on every snap inside the 3 (50.5%; nflverse
                // participation data, 2023-25).
                w *= if short {
                    COVER0_SHORT.same_powf(1.0 - near)
                } else if long {
                    0.3
                } else {
                    1.0
                };
            }
            if cov.is_man() {
                w *= (RED_ZONE_MAN * near).same_exp();
                // Third and fourth down (lane D3): man to the sticks.
                w *= third_lean(sit, &THIRD_MAN).same_exp();
                // And how much of it he planned for this opponent (`week`).
                w *= mem.plan.week.man.same_exp();
            }
            if cov == Coverage::Cover0 {
                w *= (RED_ZONE_ZERO * near).same_exp();
            }
            if sit.hurry() && cov.high() == 2 {
                w *= 1.6;
            }
            // Two deep safeties against a burner (S10d), as teams played
            // Tyreek Hill's Dolphins in 2023, at the real lean's size
            // (`SHELL_FEAR`).
            if cov.high() == 2 {
                w *= 1.0 + SHELL_FEAR * mem.plan.fear;
            }
            if personnel == DefPersonnel::GoalLine && !cov.is_man() {
                w *= 0.3;
            }
            (cov, w)
        });
        // The head coach's man-coverage share (update 2, G2): the coordinator
        // moves his man share toward it by its firmness and keeps the shape
        // the down gives him.
        let mut w = w;
        if let Some((want, k)) = staff.guide.man.pull() {
            super::guide::steer_man(&mut w, k * (want - super::guide::habit_man(staff.shell)));
        }
        // A line in your plan (G20): a safety down against their run.
        if mem.plan.box_up {
            for x in w.iter_mut().filter(|x| x.0.high() == 2) {
                x.1 *= 0.6;
            }
        }
        let mut w = w.map(|(cov, x)| {
            let mut x = x;
            if cov == Coverage::Cover0 {
                x *= 1.0 - ease;
            } else if cov.is_man() {
                x *= 1.0 - 0.5 * ease;
            }
            if cov.high() == 2 {
                x *= 1.0 + ease;
            }
            (cov, x)
        });
        // The head coach's standing calls last (`standing`): his answer to
        // this group and his word on a shell or on man hold whatever leaned
        // the weights above; the shape inside them stays the coordinator's.
        stand.steer(&mut w);
        w
    };
    let coverage = match memo {
        None => weigh(rng, &weights()),
        Some((m, slot)) => {
            // The weights read the formation only for its look (the belief)
            // and its personnel (your answer to it).
            let key = (slot, off.look(), off.personnel, personnel);
            let k = match m.coverages.iter().position(|x| x.0 == key) {
                Some(k) => k,
                None => {
                    m.coverages.push((key, weights()));
                    m.coverages.len() - 1
                }
            };
            weigh(rng, &m.coverages[k].1)
        }
    };
    // Heavier linebackers and corners get sent more (L1, C1: the same real
    // defense blitzes 1.1 pts more per 10 lb of linebacker weight on the
    // field and 2 pts more per 10 lb of corner weight).
    let mut blitz = 0.24 + 0.012 * (c.aggressiveness - 10.0) - 0.2 * ease + ctx.heavy;
    if sit.hurry() {
        blitz -= 0.1;
    }
    // Their quick throws over this game's plays, from a four-play prior at
    // the 30% mark so the first snaps read nothing (update 3, F32). Layered
    // (B3): the ball out quick beats the rush, so a coordinator blitzes a
    // quick-throwing offense less and one that holds the ball more; how far
    // he backs off is his own nature (a Brian Flores barely does), and the
    // snaps he backs off lean to simulated pressure and disguise, so the
    // quarterback still has to read whether it's zone or a blitz.
    let quick = (mem.opp_quick + 0.3 * 4.0) / (mem.opp_game_plays + 4.0);
    let restraint = clamp((19.0 - c.aggressiveness) / 10.0, 0.1, 1.0);
    let back_off = sharp * (quick - 0.3).max(0.0) * 0.5 * restraint;
    blitz += sharp * (0.3 - quick).max(0.0) * 0.5 - back_off;
    // The head coach's pressure rate (update 2, G2).
    if let Some((want, k)) = staff.guide.pressure.pull() {
        blitz += k * (want - super::guide::habit_pressure(c.aggressiveness));
    }
    let zone = !coverage.is_man() && coverage != Coverage::Cover0;
    // His own men (lane SF10, item 23): what a linebacker blitz takes away
    // in this coverage with his blitzers, rushers and cover men against
    // what four rushers do (`roster_fit`), by his creativity.
    // Third and fourth down (lane D3): more pressure on third and medium,
    // most on third and 7 to 9, as real coordinators send it.
    let p_blitz =
        clamp(lean_odds(clamp(blitz, 0.05, 0.7), third_lean(sit, &THIRD_RUSH) + mem.plan.week.rush), 0.05, 0.7);
    let p_blitz = if coverage == Coverage::Cover0 {
        p_blitz
    } else {
        let gain = ctx.fit.look[col(coverage, false)] - ctx.fit.look[col(coverage, true)];
        // And whether the blitz gets home on the pass they keep going back
        // to today, or feeds it (`repeat`).
        let sent = super::repeat::rush_lean(&coming, |k| trust(c.reading) * blitz_value(k, coverage));
        clamp(lean_odds(p_blitz, trust(c.creativity) * gain as f64 + sent), 0.05, 0.7)
    };
    let shown = if c.skill > 9.0 { 2.0 } else { 0.5 };
    let five = [
        (Pressure::LbBlitz, BLITZ_LB),
        (Pressure::DbBlitz, BLITZ_DB),
        (Pressure::DoubleA, 1.0),
        // A fire zone plays three-deep, three-under behind it.
        (Pressure::FireZone, if zone && coverage.high() == 1 { 1.0 + 0.1 * c.skill } else { 0.0 }),
    ];
    let pressure = if let Some(r) = stand.rush {
        // The head coach's answer to this group this week (G16): five or
        // more on that share, a little more on the passing downs and a
        // little less on the others. The coordinator's simulated pressures
        // send four, so they come on the rest.
        let told = lean_odds(clamp(r, 0.01, 0.99), third_lean(sit, &THIRD_RUSH) - THIRD_RUSH_MEAN);
        let all: f64 = shown + five.iter().map(|x| x.1).sum::<f64>();
        if coverage == Coverage::Cover0 {
            cover0_told(rng, told)
        } else if rng.chance(told) {
            weigh(rng, &five)
        } else if rng.chance(p_blitz * shown / all) {
            Pressure::Simulated
        } else {
            Pressure::Four
        }
    } else if coverage == Coverage::Cover0 {
        cover0_rush(rng)
    } else if rng.chance(p_blitz) {
        weigh(rng, &[five[0], five[1], five[2], (Pressure::Simulated, shown), five[3]])
    } else if back_off > 0.0 && zone && rng.chance(back_off * if c.skill > 9.0 { 1.5 } else { 0.6 }) {
        // A backed-off blitz still shows pressure: four rush from where the
        // quarterback doesn't expect them, zone behind (B3).
        Pressure::Simulated
    } else {
        Pressure::Four
    };
    let pressure =
        if personnel == DefPersonnel::Dime && pressure == Pressure::DoubleA { Pressure::DbBlitz } else { pressure };
    let disguise = rng.chance(clamp(0.05 + 0.025 * c.skill + 1.5 * back_off, 0.05, 0.7) * (1.0 - ease));
    let front = pick_front(staff, mem, sit, off, lean_run, rng);
    // Stunts (topic 1): on four-man rushes, more on passing downs; real
    // NFL lines run one on roughly a fifth of dropbacks (proposed, not
    // confirmed).
    let stunt = if pressure == Pressure::Four || pressure == Pressure::Simulated {
        let p = clamp(
            0.12 + 0.008 * (c.aggressiveness - 10.0) + if long { 0.08 } else { 0.0 } - lean_run * 0.2,
            0.03,
            0.35,
        );
        if rng.chance(p) {
            weigh(rng, &[(Stunt::TackleEnd, 2.0), (Stunt::EndTackle, 1.5), (Stunt::Twist, 1.2)])
        } else {
            Stunt::None
        }
    } else {
        Stunt::None
    };
    // A spy on a running quarterback on passing downs (topic 5.4).
    let spy = (mem.plan.spy || ctx.qb_run > 0.75)
        && (long || sit.down >= 3)
        && !coverage.is_man()
        && rng.chance(0.25 + 0.02 * c.reading);
    // Another man in the box (`answers`): the strong safety walks down.
    let down = rng.chance(answers::safety_down(mem, sit, wr, ctx, &today, acts * guess.call(sit.college)));
    // A safety at linebacker depth can't show two deep.
    let disguise = disguise && !(down && coverage.high() < 2);
    DefCall { personnel, coverage, pressure, disguise, front, stunt, spy, down }
}

/// Third and fourth down as a passing down for the coordinator (realism
/// audit item 11, lane D3): the lean on the odds of a blitz call and of man
/// coverage by yards to go (1-3, 4-6, 7-9, 10 or more) that real NFL
/// coordinators show past what the shells' long and short terms give. Real
/// 2023-25 dropbacks outside the red zone at 10-90% to win (nflverse with
/// FTN's rushers and Next Gen Stats' man or zone): five or more rushers on
/// first down 26.0%, on third 28.9%, 28.0%, 42.9% and 22.7%; man coverage
/// on first down 33.3%, on third 58.6%, 57.7%, 52.2% and 30.4%. Sized on
/// the NFL test league's calls (`match_check nfl 2976 1`): it sent five on
/// third down 30.8%, 26.4%, 27.5% and 19.1% of the time with a flat 0.1 on
/// third and 4 to 9 (taken out for this), and played man 42.1%, 36.1%,
/// 33.3% and 31.2%. Proposed, not confirmed.
const THIRD_RUSH: [f64; 4] = [-0.25, 0.4, 1.35, 0.27];
const THIRD_MAN: [f64; 4] = [0.65, 0.85, 0.8, 0.0];

/// `THIRD_RUSH` over a game's normal snaps, so a rush share the head coach
/// set is the game's share. Proposed, not confirmed.
const THIRD_RUSH_MEAN: f64 = 0.12;

fn third_lean(sit: &Situation, lean: &[f64; 4]) -> f64 {
    if sit.down < 3 {
        return 0.0;
    }
    lean[[3.0, 6.0, 9.0].iter().filter(|&&x| sit.togo > x).count()]
}

/// The short field (engine gaps lane EG6, item 8): how much less real NFL
/// offenses throw inside the 20 than the pass table's down, distance, score
/// and clock say, on the log-odds, by yards to the goal (1-5, 6-10, 11-15,
/// 16-20) and down (first, second, and third and fourth; tries keep their
/// own mix, `TRY_PASS`): nflverse play-by-play, regular seasons 2021-25,
/// outside the last two minutes of a half and close late games, each down
/// and distance read against the same down, distance and score outside the
/// 20. First and goal from the 8 is thrown 30% of the time, first and 10
/// from the 15 36%, both against 46% at midfield. The NFL's and high school's
/// (proposed, not confirmed).
const RED_ZONE_PASS: [[f64; 3]; 4] =
    [[-0.708, 0.276, -0.020], [-0.512, 0.093, -0.330], [-0.378, -0.216, 0.068], [-0.230, 0.044, -0.150]];

/// The same for college (the red zone lane, 2026-12-30), whose staffs run
/// more on second and third down there, where the NFL's throw: cfbfastR
/// 2022-24, read the same way (`data/real-world/red_zone.json`,
/// `throws_more`). They used the NFL's. Proposed, not confirmed.
const COLLEGE_RED_ZONE_PASS: [[f64; 3]; 4] =
    [[-0.60, -0.37, 0.14], [-0.71, -0.24, -0.26], [-0.47, -0.25, -0.33], [-0.21, -0.19, -0.25]];

/// The defense's red zone calls (engine gaps lane EG6, item 8): man coverage
/// and Cover 0 more often as the goal comes nearer, on the log-odds, from
/// nothing at the 20 to these at the goal line. Real NFL dropbacks
/// (nflverse participation data, 2023-25) see man 75% of the time inside
/// the 5, 55% from 6 to 10, 47% and 44% from 11 to 20 and 38% outside it;
/// Cover 0 40%, 14%, 7%, 4% and 2%. On main 46%, 35%, 32%, 31% and 32%
/// man, Cover 0 11%, 8%, 4%, 3% and 3%, from one step (Cover 0 two and a
/// half times as often inside the 10). Proposed, not confirmed.
const RED_ZONE_MAN: f64 = 1.15;
const RED_ZONE_ZERO: f64 = 3.0;

/// Cover 0 on 2 yards or less to go, as a weight: two and a half times as
/// often at midfield, fading to nothing at the goal line, where the red
/// zone's lean already holds it (lane EG6). Proposed, not confirmed.
const COVER0_SHORT: f64 = 2.5;

/// How often a try from scrimmage is a dropback: real NFL two-point tries
/// 71.6% (nflverse play-by-play 2021-25, 663 tries; 44.0% of the dropbacks
/// made and 56.4% of the runs). A try is no down, so it doesn't call from
/// the pass table's first and goal from the 2 (engine gaps lane EG6). The
/// same at every level; proposed, not confirmed.
const TRY_PASS: f64 = 0.716;

/// Cover 0's rush (engine gaps lane EG6): man on every receiver with no deep
/// safety, and as real Cover 0 brings it, six or more on 45% of dropbacks
/// (the double-A pair), five on 30% (one linebacker or, a time in three, a
/// defensive back) and four on the rest, a man left over robbing the middle
/// (nflverse participation data, 2023-25: inside the 5 44%, 28% and 28%,
/// 5.26 rushers; 5.2 to 5.6 at every distance). It always sent seven: the
/// double-A pair, the Mike again and the free safety. Proposed, not
/// confirmed.
const COVER0_SIX: f64 = 0.45;
const COVER0_FIVE: f64 = 0.30;

/// Cover 0's rush for one snap (`COVER0_SIX`, `COVER0_FIVE`).
pub(crate) fn cover0_rush(rng: &mut Rng) -> Pressure {
    cover0_pressure(rng.next())
}

/// Cover 0's rush when the head coach set the rush himself
/// (`standing::Standing::rush`): five or more with that chance, on its own
/// mix, else four.
fn cover0_told(rng: &mut Rng, five: f64) -> Pressure {
    if rng.chance(five) { cover0_pressure(rng.next() * (COVER0_SIX + COVER0_FIVE)) } else { Pressure::Four }
}

/// Cover 0's rush at a point `u` in [0, 1) of its mix: the double-A pair,
/// a linebacker, a defensive back, then four. The game draws `u`; the call
/// table and the roster table (`call_values` in afm-tools) measure Cover 0
/// on the same mix, so what a coach knows of it is what he calls.
pub fn cover0_pressure(u: f64) -> Pressure {
    if u < COVER0_SIX {
        Pressure::DoubleA
    } else if u < COVER0_SIX + COVER0_FIVE * 2.0 / 3.0 {
        Pressure::LbBlitz
    } else if u < COVER0_SIX + COVER0_FIVE {
        Pressure::DbBlitz
    } else {
        Pressure::Four
    }
}

/// A chance moved on its odds by `x` (the lean the weights use: a choice
/// worth `x` more weighs e^x as much).
pub(super) fn lean_odds(p: f64, x: f64) -> f64 {
    if x == 0.0 || p <= 0.0 || p >= 1.0 {
        return p;
    }
    let o = p / (1.0 - p) * x.same_exp();
    o / (1.0 + o)
}

/// Real 2024 NFL: 11 personnel runs 35% of its snaps (the scheme-fit
/// audit's table, `afm/scheme-fit/full-pass.md`).
const RUN_SHARE_11: f64 = 0.35;

/// The share of designed runs by the offense's receivers (one or none, two,
/// three, four or more) for the roster's lean on the nickel: three keeps the
/// scheme-fit audit's 11 personnel share, the others real NFL 2023-24 snaps
/// (nflverse participation: 0.68, 0.52 and 0.21).
const PACKAGE_RUNS: [f64; 4] = [0.68, 0.52, RUN_SHARE_11, 0.21];

/// The backs a defense puts on the field (realism audit item 3, who makes
/// the tackle): the real NFL's shares of four, five and six (or more)
/// defensive backs on scrimmage snaps over all its defenses, 2023-24
/// (nflverse participation,
/// `data/real-world/defenders.json`, `pbp.packages`), by the offense's
/// wide receivers (one or none, two, three, four or more) and the down:
/// first and second, then third and fourth with 1-2, 3-6 and 7 or more to
/// go. Snaps inside the 3 against two receivers or fewer are the goal-line
/// package's. It used to be a base defense against two receivers (real: a
/// nickel on 44% of early downs, more on third down), a dime against four
/// always (real 10% on early downs) and against three on third and long
/// half the time (real 45%).
const PACKAGES: [[[f64; 3]; 4]; 4] = [
    [[0.839, 0.154, 0.007], [0.897, 0.098, 0.005], [0.628, 0.327, 0.044], [0.725, 0.188, 0.087]],
    [[0.544, 0.436, 0.019], [0.541, 0.423, 0.036], [0.161, 0.663, 0.176], [0.074, 0.537, 0.389]],
    [[0.039, 0.882, 0.079], [0.058, 0.847, 0.095], [0.012, 0.707, 0.281], [0.007, 0.546, 0.448]],
    [[0.016, 0.880, 0.103], [0.059, 0.824, 0.118], [0.0, 0.770, 0.230], [0.0, 0.476, 0.524]],
];

/// The column of `PACKAGES` for this down and distance.
pub(super) fn package_down(sit: &Situation) -> usize {
    match (sit.down, sit.togo) {
        (0..=2, _) => 0,
        (_, t) if t <= 2.0 => 1,
        (_, t) if t <= 6.0 => 2,
        _ => 3,
    }
}

/// How far a coordinator's own habits move the odds of `PACKAGES` (realism
/// audit item 3): his nickel habit (`Staff::nickel`) the odds of five or
/// more backs, by 1.2 for each standard deviation he sits from the typical
/// coordinator, and the odds of a sixth by 0.6 with his own dime habit
/// (`Staff::dime`) worth 1.2 a standard deviation beside it. Sized on how
/// far real NFL defenses differ (nflverse participation, 64 team seasons
/// 2023-24, `data/real-world/defenders.json`, `pbp.packages.teams`): the
/// share of five or more backs against two receivers on early downs runs
/// from 0.18 (the 10th percentile) to 0.78 (the 90th), a spread of 1.1 to
/// 1.3 on the log odds in each cell and 0.64 over all snaps, which one habit
/// gives at 1.4; a club's own share is only 0.45 alike from one season to
/// the next, so the habit takes 1.2. The dime differs more (1.3 on the log
/// odds over all snaps; on third and long against three receivers from
/// 0.04 to 0.91), goes with the nickel habit only 0.37, and a club's own is
/// 0.19 alike a season later: the part that goes with the nickel habit is
/// 0.6, and his own takes 1.2 of the 1.6 that would give the whole spread.
/// Proposed, not confirmed.
const PACKAGE_HABIT: f64 = 1.2;
const PACKAGE_DIME_WITH: f64 = 0.6;
const PACKAGE_DIME_OWN: f64 = 1.2;

/// The typical staff's chance of five or more backs and of six in each cell
/// of `PACKAGES`: not the table's shares themselves, because staffs spread
/// about the typical one on the odds and a rare choice gains more from the
/// staffs who like it than it loses from the ones who don't (real: against
/// three receivers on early downs the league stays in base on 3.9% of
/// snaps, its median defense on 2.6%). Each is the chance that, leaned by
/// every staff's habits (`PACKAGE_HABIT`; the nickel habit a normal's cut
/// at `NICKEL_RANGE`, the two dime leans together one normal's), averages
/// the table's share.
fn package_centers() -> &'static [[[f64; 2]; 4]; 4] {
    static C: std::sync::OnceLock<[[[f64; 2]; 4]; 4]> = std::sync::OnceLock::new();
    C.get_or_init(|| {
        let cut =
            ((NICKEL_RANGE.0 - NICKEL_TYPICAL) / NICKEL_SPREAD, (NICKEL_RANGE.1 - NICKEL_TYPICAL) / NICKEL_SPREAD);
        let dime = PACKAGE_DIME_WITH.same_hypot(PACKAGE_DIME_OWN);
        let mut c = [[[0.0; 2]; 4]; 4];
        for (w, rows) in PACKAGES.iter().enumerate() {
            for (d, row) in rows.iter().enumerate() {
                c[w][d] = [
                    lean_center(row[1] + row[2], PACKAGE_HABIT, cut),
                    lean_center(row[2], dime, (f64::NEG_INFINITY, f64::INFINITY)),
                ];
            }
        }
        c
    })
}

/// The chance that averages `mean` over staffs who each lean it on the odds
/// by `size` times a standard normal habit kept inside `cut`.
fn lean_center(mean: f64, size: f64, cut: (f64, f64)) -> f64 {
    if mean <= 0.0 || mean >= 1.0 || size == 0.0 {
        return mean;
    }
    // The normal on a grid of tenths out to four and a half deviations.
    let average = |l: f64| {
        let (mut sum, mut all) = (0.0, 0.0);
        for k in -45..=45 {
            let z = k as f64 / 10.0;
            let w = (-z * z / 2.0).same_exp();
            sum += w / (1.0 + (-(l + size * clamp(z, cut.0, cut.1))).same_exp());
            all += w;
        }
        sum / all
    };
    let (mut lo, mut hi) = (logit(mean) - 8.0, logit(mean) + 8.0);
    for _ in 0..50 {
        let mid = 0.5 * (lo + hi);
        if average(mid) < mean {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let l = 0.5 * (lo + hi);
    1.0 / (1.0 + (-l).same_exp())
}

/// How far the base front the head coach asks for (update 2, G2) moves the
/// odds of five or more backs at full pull. It is the pull the old rule had
/// (a 0.88 chance became 0.98 for a nickel base front and 0.77 for a 4-3 or
/// 3-4 one), now on every cell of the table: against two receivers on early
/// downs the typical staff's 0.45 becomes 0.85 and 0.28, against three its
/// 0.98 nearly always and 0.96 (proposed, not confirmed).
const PACKAGE_FRONT_NICKEL: f64 = 1.9;
const PACKAGE_FRONT_BASE: f64 = 0.76;

/// The log odds of a chance.
fn logit(p: f64) -> f64 {
    let p = clamp(p, 1e-6, 1.0 - 1e-6);
    (p / (1.0 - p)).same_ln()
}

/// The front (topic 1): a 4-3 staff plays over, under and wide-nine looks,
/// a 3-4 staff odd and tite fronts; both bear up against heavy personnel
/// and short yardage. A sharp coordinator fits the front to the runs that
/// hurt him (proposed, not confirmed shares).
fn pick_front(
    staff: &Staff,
    mem: &Memory,
    sit: &Situation,
    off: &Formation,
    lean_run: f64,
    rng: &mut Rng,
) -> FrontLook {
    let heavy = matches!(off.personnel, Personnel::P12 | Personnel::P21 | Personnel::P22 | Personnel::P13);
    let short = sit.togo <= 2.0;
    let pass_down = sit.down >= 2 && sit.togo >= 7.0;
    let mut w: [(FrontLook, f64); 4] = match staff.front {
        Front::FourThree => [
            (FrontLook::Over, 4.0),
            (FrontLook::Under, 3.0),
            (FrontLook::Wide, if pass_down { 3.0 } else { 1.0 }),
            (FrontLook::Bear, if heavy || short { 1.5 } else { 0.3 }),
        ],
        Front::ThreeFour => [
            (FrontLook::Odd, 4.0),
            (FrontLook::Tite, 3.0),
            (FrontLook::Under, 1.0),
            (FrontLook::Bear, if heavy || short { 1.5 } else { 0.3 }),
        ],
    };
    {
        for x in w.iter_mut() {
            if matches!(x.0, FrontLook::Bear | FrontLook::Tite) {
                x.1 *= (1.0 + 3.0 * lean_run).max(0.2);
            }
        }
    }
    // The runs that hurt today: tite and bear against inside runs, wide
    // and over against the perimeter.
    let c = &staff.defense;
    let ad = c.adaptation / 20.0;
    let inside: f64 = [RunConcept::InsideZone, RunConcept::Duo, RunConcept::Power, RunConcept::Trap, RunConcept::Iso]
        .iter()
        .map(|r| mem.opp_run_res[*r as usize])
        .filter(|v| v[1] >= 3.0)
        .map(|v| v[0] / v[1])
        .fold(0.0, f64::max);
    let outside: f64 = [RunConcept::OutsideZone, RunConcept::Toss, RunConcept::JetSweep, RunConcept::BuckSweep]
        .iter()
        .map(|r| mem.opp_run_res[*r as usize])
        .filter(|v| v[1] >= 3.0)
        .map(|v| v[0] / v[1])
        .fold(0.0, f64::max);
    for x in w.iter_mut() {
        match x.0 {
            FrontLook::Tite | FrontLook::Bear => x.1 *= 1.0 + 4.0 * ad * inside.max(0.0),
            FrontLook::Wide | FrontLook::Over => x.1 *= 1.0 + 4.0 * ad * outside.max(0.0),
            _ => {}
        }
    }
    weigh(rng, &w)
}

/// How much better than our tackles (rating points, as the staff sees
/// it) a rusher must be before the plan slides to him (A8, Claude's pick).
const HELP_GAP: f64 = 3.0;

/// How far a defense leans to two deep safeties against the receiver its
/// corners can't run with: two-high shells × (1 + `SHELL_FEAR` × fear)
/// (`Plan::fear`, `make_plan`). Real defenses barely move: FTN's charting,
/// 2023-25, gives two-high on 39.9% of dropbacks and 0.7 percentage
/// points more for each 0.1 s the fastest receiver on the field is faster,
/// with both teams' seasons held (95% -0.15 to +1.5;
/// `data/real-world/cb_speed.json`, `shell_by_fastest_receiver`). Measured
/// on twin NFL games (seed 161, the typical team's X receiver 0.2 s apart,
/// 3,000 pairs): 0.3 gives 0.70 percentage points a 0.1 s, the guess
/// of 0.8 it replaces 2.0; the typical team's first corner 0.2 s apart
/// (6,000 pairs), 0.62 (0.8: 1.73). Fitted on the NFL, the one level with
/// charted shells.
pub const SHELL_FEAR: f64 = 0.3;

/// A staff's read of how much their offense runs through one man, for the
/// second man on him: rating points for each share of the first looks he gets
/// past an offense's usual first man (29 of 100 in the real NFL).
const FED_READ: f64 = 20.0;
const FED_USUAL: f64 = 0.29;

/// How often two men go with their best receiver on an ordinary down:
/// `BRACKET_EVEN` when our best corner is as good, `BRACKET_POINT` more for
/// each point he isn't, at most `BRACKET_MAX`, so it is a choice snap by snap
/// and not a coverage for the whole game. The most doubled NFL receivers see
/// a second man on 25 to 36 of 100 snaps against man; most see one rarely.
/// (Proposed, not confirmed.)
pub const BRACKET_EVEN: f64 = 0.04;
const BRACKET_POINT: f64 = 0.008;
pub const BRACKET_MAX: f64 = 0.25;

/// That rate on this down, by how often NFL defenses play 2-man there
/// against their average (130,546 dropbacks, 2018-24): most on third and
/// long, seldom on early downs, in short yardage and inside the 10.
pub fn bracket_down(down: u8, togo: f64, to_goal: f64) -> f64 {
    match down {
        _ if to_goal <= 10.0 => 0.45,
        1 => 0.7,
        2 if togo < 8.0 => 0.73,
        2 => 1.0,
        _ if togo < 4.0 => 0.6,
        _ if togo < 8.0 => 1.6,
        _ => 1.9,
    }
}

/// A staff's matchup plan (topic 5.4), made at the start of the game from
/// what its scouts see of the other team's starters: rating estimates with
/// an error that shrinks with film study.
#[allow(clippy::too_many_arguments)]
pub fn make_plan(
    own: &Staff,
    their_cbs: &[(usize, f64)],
    their_wrs: &[(usize, f64)],
    our_cbs: &[f64],
    their_qb_run: f64,
    their_rushers: &[(usize, f64)],
    our_blockers: &[f64],
    speeds: (&[(usize, f64)], &[f64]),
    fed: &[(usize, f64)],
    rng: &mut Rng,
) -> Plan {
    let err = 0.8 * (20.0 - own.film_study).max(1.0);
    let seen = |v: f64, rng: &mut Rng| v + rng.normal(0.0, err);
    // How fast their receivers play deep and how fast our corners do
    // (S10a-S10d). Speed shows on film plainer than the rest: half the
    // error, read before the rest of the plan.
    let (their_deep, our_deep) = speeds;
    let deep_seen: Vec<(usize, f64)> = their_deep.iter().map(|&(i, v)| (i, v + rng.normal(0.0, 0.5 * err))).collect();
    let our_deep = if our_deep.is_empty() { 0.0 } else { our_deep.iter().sum::<f64>() / our_deep.len() as f64 };
    let edge = |i: usize| deep_seen.iter().find(|x| x.0 == i).map_or(0.0, |x| (x.1 - our_deep).max(0.0));
    // The man our corners can't run with: from 2 points faster than their
    // average, all-out fear at 10 (proposed, not confirmed).
    let (burner, fear) = deep_seen
        .iter()
        .max_by(|a, b| a.1.same_cmp(&b.1))
        .map(|&(i, v)| (i, clamp((v - our_deep - 2.0) / 8.0, 0.0, 1.0)))
        .filter(|x| x.1 > 0.0)
        .map_or((None, 0.0), |(i, f)| (Some(i), f));
    // Attack the weakest corner when he is clearly the weak one.
    let target_cb = {
        let mut cbs: Vec<(usize, f64)> = their_cbs.iter().map(|&(i, v)| (i, seen(v, rng))).collect();
        cbs.sort_by(|a, b| a.1.same_cmp(&b.1));
        if cbs.len() >= 2 && cbs[1].1 - cbs[0].1 > 4.0 { Some(cbs[0].0) } else { None }
    };
    // Bracket their best receiver when no corner of ours can match him,
    // read partly by deep speed (S10c): a Jameson Williams can draw it
    // over an Amon-Ra St. Brown.
    // Whom their passer looks at first on film is one more reason beside how
    // good he is (lane D06).
    let share = |i: usize| fed.iter().find(|x| x.0 == i).map_or(0.0, |x| x.1);
    let (bracket, bracket_rate) = {
        let best = their_wrs
            .iter()
            .map(|&(i, v)| (i, seen(v, rng) + 0.6 * edge(i) + FED_READ * (share(i) - FED_USUAL).max(0.0)))
            .max_by(|a, b| a.1.same_cmp(&b.1));
        let our = our_cbs.iter().copied().fold(0.0, f64::max);
        let rate = |over: f64| clamp(BRACKET_EVEN + BRACKET_POINT * over, 0.0, BRACKET_MAX);
        best.map(|b| (b.0, rate(b.1 - our))).filter(|b| b.1 > 0.0).map_or((None, 0.0), |b| (Some(b.0), b.1))
    };
    let spy = their_qb_run > 0.6 && rng.chance(0.4 + 0.03 * own.defense.reading);
    // Help against their best rusher (A8): every staff slides to a rusher
    // its tackles can't handle alone, the more clearly he is better than
    // the men who'd block him. Read from film like the rest of the plan.
    let help_on = {
        let best = their_rushers.iter().map(|&(i, v)| (i, seen(v, rng))).max_by(|a, b| a.1.same_cmp(&b.1));
        let ours =
            if our_blockers.is_empty() { 0.0 } else { our_blockers.iter().sum::<f64>() / our_blockers.len() as f64 };
        best.filter(|b| b.1 - ours > HELP_GAP).map(|b| b.0)
    };
    Plan {
        target_cb,
        cb_yours: false,
        bracket,
        bracket_rate,
        bracket_long: false,
        spy,
        help_on,
        vs: VsHabits::default(),
        answers: Default::default(),
        box_up: false,
        run_more: 0.0,
        burner,
        fear,
        man_floor: 0.0,
        shell_floor: [0.0; 3],
        load: 0.0,
        light: 0.0,
        high: 0.0,
        week: Default::default(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FourthDown {
    Go,
    Punt,
    FieldGoal,
}

/// Fourth down: what real coaches do here, then this coach and these teams.
/// The real go rate reads the exact yards to go, the spot, the score, the
/// quarter and its clock (`tables::real_fourth_go`), so what a team needs
/// late is in it, minute by minute, and the first quarter plays like one. On
/// its log odds the call moves by
///
/// - what these teams change: how much more room the chance to convert has
///   over what going needs than it has for the typical sides behind the
///   real rates (their line and receivers against this defense, their own
///   kicker, punter and level: `FourthWorth::room`, `GO_ROOM`);
/// - the head coach's boldness, whoever calls the plays, and his nerve when
///   behind (`GO_BOLD`; topic 6.5);
///
/// and his game management moves him toward the better call, or away from it
/// below his level's norm (`GO_SHARP`). When neither kick leaves a chance to
/// win and going does, he goes. Otherwise the better kick is by its worth on
/// this score and clock. Overtime asks first what the possession has to do
/// (`overtime_fourth`).
pub fn fourth_down(staff: &Staff, sit: &Situation, level: Level, worth: &FourthWorth, rng: &mut Rng) -> FourthDown {
    let gm = staff.game_management;
    let bold = staff.bold();
    let agg = bold.aggressiveness + 4.0 * bold.nerve * sit.pressure();
    // Overtime's own needs first.
    if let Some(ot) = &sit.fourth.ot
        && let Some(c) = overtime_fourth(ot, sit, level, gm, agg, rng)
    {
        return c;
    }
    // A long miss costs a coach more than its worth: past 50 yards he wants
    // the kick to beat the punt by more the longer it is, a bold coach less
    // (`LONG_KICK_CAUTION`; engine gaps item 11).
    let kick_yards = sit.yardline_100 + super::flow::kick_add();
    let caution = LONG_KICK_CAUTION
        * (kick_yards - 50.0).max(0.0)
        * clamp(1.5 - agg / 20.0, 0.5, 1.5)
        * (worth.kept - worth.lost).max(0.0);
    let kick = match worth.kick {
        Some(k) if k + POINT_TAKEN * worth.points > worth.punt + caution => FourthDown::FieldGoal,
        _ => FourthDown::Punt,
    };
    let go = worth.go();
    if sit.score_diff < 0 && !sit.concede && go > LAST_CHANCE && worth.best() < 0.1 * go {
        return FourthDown::Go;
    }
    let real = tables::real_fourth_go(
        sit.togo,
        sit.yardline_100,
        sit.score_diff,
        sit.quarter,
        sit.half_left,
        sit.timeouts as f64,
        sit.college,
    );
    let room = worth.room();
    let odds = GO_POOLED * real
        + clamp(GO_ROOM * (room - worth.typical), -GO_ROOM_MOST, GO_ROOM_MOST)
        + GO_BOLD * (agg - 10.0)
        + if staff.off_scheme == OffScheme::Option { GO_OPTION * clamp((5.0 - sit.togo) / 2.0, 0.0, 1.0) } else { 0.0 };
    let p = 1.0 / (1.0 + (-odds).same_exp());
    let says = if room > 0.0 { 1.0 } else { 0.0 };
    let follow = clamp(GO_SHARP * (gm - super::rules::coach_norm(level)), -0.15, 0.15);
    if rng.chance(clamp(p + follow * (says - p), 0.0, 1.0)) { FourthDown::Go } else { kick }
}

/// The go call's log odds for the whole of the room (`FourthWorth::room`).
/// Real coaches' log odds of going move 2.5 to 4.0 for a point an offensive
/// play of their own offense's season where the log odds of converting move
/// 1.5, about two for one, and a point of conversion's log odds is worth a
/// quarter in chance (nflverse and cfbfastR 2021-25; proposed, not
/// confirmed).
const GO_ROOM: f64 = 8.0;
/// The most the teams move it either way (proposed, not confirmed).
const GO_ROOM_MOST: f64 = 3.0;
/// The go call's log odds a point of the head coach's boldness about the
/// typical 10. Real head coaches spread 0.41 (NFL) and 0.43 (FBS) about the
/// typical call on the same fourth downs over a career and 0.46 and 0.60
/// over a season (`fourth_go_calls.csv`'s sources); boldness spreads about
/// 3.5 points (proposed, not confirmed; it moved the rate by a hundredth a
/// point, so the boldest and the most careful coach called alike).
const GO_BOLD: f64 = 0.12;
/// The option's staff plans its series on four downs, so short yardage is
/// one more snap of its own to it. Army, Navy and Air Force went on 63% of
/// their fourth and 1 to 3 over 2014-25, all of FBS on 47%; the sums above
/// alone take an academy-like team from 48% to 53% (option offense OP1;
/// proposed, not confirmed). In log odds, gone by five yards to go.
const GO_OPTION: f64 = 0.9;
/// The real rate pools coaches of every nerve and teams of every strength,
/// which draws its log odds toward even; one typical coach's stand this much
/// farther out (the usual correction, the root of 1 + 0.35 of the spread's
/// square, for a spread of 0.5 in log odds). Without it the coaches together
/// went a tenth more often than the real rate they were built on.
const GO_POOLED: f64 = 1.045;
/// How far a point of game management over the level's norm moves him toward
/// the better call (proposed, not confirmed).
const GO_SHARP: f64 = 0.012;
/// What a point is worth to a coach when it no longer moves the win chance:
/// real sides far ahead or far behind still take the field goal over a punt
/// in range (proposed, not confirmed; a point is worth about 0.03 of win
/// chance early in an even game).
const POINT_TAKEN: f64 = 0.002;
/// A side behind with a win chance below this whatever it does plays it as
/// real beaten teams do (proposed, not confirmed).
const LAST_CHANCE: f64 = 0.005;

/// The shortest odds a coach sends his kicker out on when only this kick or
/// the first down keeps the game going (the old overtime rule's own line).
const OVERTIME_KICK: f64 = 0.35;

/// Fourth down in overtime, where this possession has to do something. None
/// leaves the usual call: level in a timed overtime from past the kicker's
/// range, where a punt is still a play. A side behind on its last possession
/// kicks only when three points at least tie, and otherwise goes for it;
/// where series start from a spot nobody punts. In range the choice between
/// the kick and the play is the real coaches' (`tables::overtime_go_habit`),
/// moved toward the better win chance the way a sharp, bold coach moves off
/// the habit on any fourth down; a kick worse than a coin flip follows the
/// numbers at least half the time (proposed, not confirmed), as the real
/// kickers were better than that.
fn overtime_fourth(
    ot: &Overtime4th,
    sit: &Situation,
    level: Level,
    gm: f64,
    agg: f64,
    rng: &mut Rng,
) -> Option<FourthDown> {
    let enough = ot.ball != OvertimeBall::MustScore || sit.score_diff >= -3;
    if !enough {
        return Some(FourthDown::Go);
    }
    if ot.make < OVERTIME_KICK {
        let punt = ot.ball == OvertimeBall::AnyScoreWins && !ot.untimed;
        return if punt { None } else { Some(FourthDown::Go) };
    }
    let says = if ot.win[0] > ot.win[2] { 1.0 } else { 0.0 };
    let mut habit = tables::overtime_go_habit(ot.ball, sit.togo, level);
    if ot.make < 0.5 && says > 0.5 {
        habit = habit.max(0.5);
    }
    let follow = follow_share(gm, agg) - follow_share(super::rules::coach_norm(level), 10.0);
    let go = rng.chance(clamp(habit + follow * (says - habit), 0.0, 1.0));
    Some(if go { FourthDown::Go } else { FourthDown::FieldGoal })
}

/// How much more than the punt a long field goal must be worth to a coach
/// of average boldness, a yard past 50, as a share of what the first down
/// is worth over the turnover: real NFL coaches kick from
/// their 39-41 a quarter of the time and punt a third (nflverse 2024-25,
/// outside a half's last two minutes), where the expected points say kick;
/// the coach's own aggressiveness scales it from half to one and a half
/// (proposed, not confirmed).
pub const LONG_KICK_CAUTION: f64 = 0.009;

/// Where a punt from `y` yards out leaves the other team, as its distance
/// to the goal: a 41-yard net from deep in his end; from their side of
/// midfield the punter pins them, so they start about 88 yards out (nflverse
/// 2024-25: 88 from the 40-44, 87 from the 45-54, 84 from the 55-59). It
/// was a touchback from inside their 41 and their 8 from the 41-49, so a
/// coach valued a punt from their 40 at a touchback and tried the 57-yard
/// field goal (engine gaps item 11).
pub fn punt_start(y: f64) -> f64 {
    punt_start_net(y, 41.0)
}

/// `punt_start` for a punter whose own net is `net` yards (engine gaps
/// item 20: `FourthRead::punt`, his level's gross punt less the cost,
/// moved by his leg), pinned at their 12 at every level (proposed, not
/// confirmed).
pub fn punt_start_net(y: f64, net: f64) -> f64 {
    100.0 - (y - net).max(12.0)
}

/// The numbers behind a fourth down from the spot alone (yards to the goal,
/// yards to go): the chance to convert and the expected points of going,
/// punting and kicking. The morning-after bots read your calls with it
/// (lane 8). Below the NFL it reads the college table.
pub fn fourth_ev(y: f64, togo: f64, fg_make: f64, college: bool) -> (f64, f64, f64, f64) {
    let w = fourth_ev_worth(y, togo, fg_make, college, FourthRead::default());
    (w.conv, w.go(), w.punt, w.kick.unwrap_or(0.0))
}

/// A fourth down's worth in expected points, with the two teams and the
/// level read in (engine gaps item 20): the chance to convert moved by the
/// matchup, the punter's own net punt and the level's spot for a miss. For
/// where there is no clock to read a win chance from (an overtime of
/// series).
pub fn fourth_ev_worth(y: f64, togo: f64, fg_make: f64, college: bool, read: FourthRead) -> FourthWorth {
    let ep = |d: u8, t: f64, y: f64| tables::expected_points_in(college, d, t, y);
    let after_score = 0.95;
    let worth = |make: f64, read: FourthRead| {
        // Where the opponent starts after the punt, as its distance to the
        // goal: the punter's own net, pinned at their 12
        // (`punt_start_net`). A miss gives them the ball back from the
        // level's spot (or the 20).
        let opp_punt = punt_start_net(y, read.punt);
        let opp_miss = (100.0 - y - read.miss_back).min(80.0);
        FourthWorth {
            conv: fourth_conv(togo, read.conv, college),
            kept: if togo >= y { 6.95 - after_score } else { ep(1, 10.0_f64.min(y - togo), y - togo) },
            lost: -ep(1, 10.0, 100.0 - y),
            punt: -ep(1, 10.0, opp_punt.min(99.0)),
            kick: Some(make * (3.0 - after_score) + (1.0 - make) * -ep(1, 10.0, opp_miss.max(1.0))),
            points: 0.0,
            typical: 0.0,
        }
    };
    let usual = worth(typical_make(y, college), FourthRead { miss_back: read.miss_back, ..FourthRead::default() });
    FourthWorth { typical: usual.room(), ..worth(fg_make, read) }
}

/// A fourth down's worth in win chances, from the score, the clock and the
/// timeouts (`win_chance::fourth_ends`): the teams' read, and the field
/// goal's chance (None when nobody would try it).
pub fn fourth_wins(p: &Params, s: &State, read: FourthRead, make: Option<f64>) -> FourthWorth {
    let college = p.level != Level::NFL;
    let miss = (100.0 - s.yl - read.miss_back).min(80.0);
    let [kept, lost, punt, good, bad] = fourth_ends(p, s, punt_start_net(s.yl, read.punt), miss);
    let kick = |make: f64| make * good + (1.0 - make) * bad;
    let theirs = typical_make(s.yl, college);
    let usual = FourthWorth {
        conv: fourth_conv(s.togo, 0.0, college),
        kept,
        lost,
        punt,
        kick: (theirs > 0.3).then(|| kick(theirs)),
        points: 0.0,
        typical: 0.0,
    };
    let points = make.map_or(0.0, |m| {
        let w = fourth_ev_worth(s.yl, s.togo, m, college, read);
        w.kick.unwrap_or(w.punt) - w.punt
    });
    FourthWorth {
        conv: fourth_conv(s.togo, read.conv, college),
        kick: make.map(kick),
        points,
        typical: usual.room(),
        ..usual
    }
}

/// The typical kicker's chance from here at the level the real go rates
/// come from (the NFL's or FBS's).
fn typical_make(y: f64, college: bool) -> f64 {
    Params::for_level(if college { Level::FBS } else { Level::NFL }).fg_make(y)
}

/// Go for two after a touchdown (the chart, plus the coach's lean and how
/// much he trusts his kicker).
/// The three-point try, where a book has one (the XFL of 2020 and 2023 and
/// the UFL's, from the 10 or the 8): late, when the score needs three
/// (down three or ten, or up four or five to go up by a touchdown and
/// more); early, now and then from an aggressive staff (about one try in
/// ten in the XFL of 2020).
pub fn go_for_three(staff: &Staff, diff_after_td: i32, quarter: u8, game_left: f64, rng: &mut Rng) -> bool {
    let late = quarter >= 4 && game_left < 900.0;
    let chart = late && matches!(diff_after_td, -3 | -10 | -11 | 4 | 5 | -17);
    let lean = 0.05 + 0.01 * (staff.bold().aggressiveness - 10.0);
    chart && rng.chance(0.7) || !late && rng.chance(lean.max(0.0))
}

pub fn go_for_two(
    staff: &Staff,
    diff_after_td: i32,
    quarter: u8,
    game_left: f64,
    xp_make: f64,
    level: Level,
    rng: &mut Rng,
) -> bool {
    // The real habit by the score and the time (engine gaps item 19: real
    // NFL teams go for two on 9.8% of tries, the old chart 5.0%). A kicker
    // under 0.75 on extra points still sends most teams for two.
    let mut habit = tables::real_two_point_habit(level, diff_after_td, quarter, game_left);
    if xp_make < 0.75 {
        habit = habit.max(0.55);
    }
    // What the numbers say: late, the chart of what each score needs;
    // before that, two points at the real rate (47.5% in the NFL) against
    // the kick. Overtime is always late: where it has no clock the time
    // left says nothing.
    let late = quarter >= 5 || quarter >= 4 && game_left < 900.0;
    let chart = matches!(diff_after_td, -2 | -5 | -10 | -13 | 1 | 4 | 5 | 12 | -16 | 8 | -9);
    let says = if late { chart } else { 2.0 * two_point_make(level) > xp_make + 0.02 };
    // The coach moves off the habit toward the numbers the way he does on
    // fourth downs (`fourth_down`): the level's typical coach keeps it.
    let follow = follow_share(staff.game_management, staff.bold().aggressiveness)
        - follow_share(super::rules::coach_norm(level), 10.0);
    let says = if says { 1.0 } else { 0.0 };
    rng.chance(clamp(habit + follow * (says - habit), 0.0, 1.0))
}

/// Where a scoring team takes a foul that came on its touchdown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TdFoul {
    /// On the next kickoff (in an overtime played in series, on the other
    /// team's series), the try played as it would have been.
    Later,
    /// On the try, half the distance closer, going for two.
    Two,
    /// On the try, half the distance closer, kicking.
    Kick,
}

/// Win chance at which one choice is so clearly better than the habit's
/// that every coach takes it (`td_foul`; proposed, not confirmed).
const TD_FOUL_CLEAR: f64 = 0.05;

/// The share of the best choice's win chance under which a choice isn't
/// weighed at all (`foul_pick`; proposed, not confirmed).
const FOUL_NO_CHOICE: f64 = 0.25;

/// The coach's pick for a foul on his touchdown. The real habit
/// (`data/real-world/td_fouls.json`): of 82 personal fouls on NFL
/// touchdowns with the choice, coaches took 36 of 56 on the kickoff through
/// 2023 and 18 on a try for two, and since the 2024 kickoff left little to
/// gain there 1 of 26, 14 going for two and 11 kicking from closer; FBS
/// coaches take about nine in ten on the kickoff (75 kicks from the 50 after
/// one, 2021-25). All 6 of 2026 so far took the try too, though a kick from
/// the 50 now gains ten yards. High school is read as college (no count). A coach
/// already going for two takes the shorter try. `worth` is each choice's
/// win chance (None: not there to take), in `TdFoul`'s order: he moves off
/// the habit toward the best of them as he does on the two-point try
/// (`go_for_two`), and all the way when it is plainly better. `u` is a
/// uniform draw. The split by the coach's own call is proposed, not
/// confirmed.
pub fn td_foul(
    staff: &Staff,
    level: Level,
    nfl_kickoff: bool,
    two: bool,
    worth: [Option<f64>; 3],
    u: f64,
) -> Option<TdFoul> {
    const PICKS: [TdFoul; 3] = [TdFoul::Later, TdFoul::Two, TdFoul::Kick];
    let habit = match (two, level) {
        (true, _) => [0.10, 0.90, 0.0],
        (_, Level::NFL) if nfl_kickoff => [0.04, 0.50, 0.46],
        (_, Level::NFL) => [0.71, 0.25, 0.04],
        _ => [0.88, 0.10, 0.02],
    };
    foul_pick(staff, level, habit, worth, u).map(|k| PICKS[k])
}

/// A coach's pick of three after a foul: the real habit (`habit`), moved
/// toward the best win chance (`worth`, None: not there to take) by how he
/// follows the numbers, and all the way when it is plainly better
/// (`TD_FOUL_CLEAR`). `u` is a uniform draw.
fn foul_pick(staff: &Staff, level: Level, habit: [f64; 3], worth: [Option<f64>; 3], u: f64) -> Option<usize> {
    let at = |k: usize| worth[k].unwrap_or(0.0);
    let best = (0..3).filter(|&k| worth[k].is_some()).max_by(|&a, &b| at(a).same_cmp(&at(b)))?;
    // One worth next to nothing beside the best is no choice at all: nobody
    // kicks for one down two with no time to score again.
    let real = |k: usize| worth[k].is_some() && at(k) >= FOUL_NO_CHOICE * at(best);
    let mut w: [f64; 3] = std::array::from_fn(|k| if real(k) { habit[k] } else { 0.0 });
    let sum: f64 = w.iter().sum();
    if sum <= 0.0 {
        return Some(best);
    }
    w.iter_mut().for_each(|x| *x /= sum);
    let usual: f64 = (0..3).map(|k| w[k] * at(k)).sum();
    let clear = (at(best) - usual) / TD_FOUL_CLEAR;
    let follow = follow_share(staff.game_management, staff.bold().aggressiveness)
        - follow_share(super::rules::coach_norm(level), 10.0);
    let follow = clamp(follow.max(clear * clear), -1.0, 1.0);
    for (k, x) in w.iter_mut().enumerate() {
        let says = if k == best { 1.0 } else { 0.0 };
        *x = (*x + follow * (says - *x)).max(0.0);
    }
    let mut left = u * w.iter().sum::<f64>();
    for (k, x) in w.iter().enumerate() {
        left -= x;
        if left < 0.0 {
            return Some(k);
        }
    }
    Some(best)
}

/// What a coach does after a foul on his try.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TryNext {
    /// The point he made stands (their foul on a good kick).
    Keep,
    /// Goes for two from the new spot.
    Two,
    /// Kicks from the new spot.
    Kick,
}

/// The foul on a try, for the habit after it (`try_next`).
#[derive(Clone, Copy, Debug)]
pub struct TryFoul {
    /// The try was for two.
    pub two: bool,
    /// The defense's foul.
    pub theirs: bool,
    /// The kick was good (the defense's foul on it).
    pub good: bool,
    pub yards: f64,
}

/// The coach's next try after a foul on the last one, where the book lets
/// him pick again. The real habit (every flagged NFL try of 2015-2026,
/// `data/real-world/try_fouls.json`): after the defense's foul on a try for
/// two he goes again from the 1 (61 of 63); after his own side's before the
/// snap he goes again from the 7 in 19 of 35 or kicks, and after one that
/// took a good try off, from the 12, in 11 of 24. The defense's foul on a
/// kick that missed or never went sends him for two 32 times in 57, his own
/// side's never (122 kicked again). A kick that was good he keeps: 84 of 87
/// with a 15-yard foul through 2023, 16 of 20 since the 2024 kickoff left
/// less to gain there, and with a smaller one 94 of 109, then 12 of 17.
/// College and high school are read as the NFL through 2023 (no count).
/// `worth` is each choice's win chance in `TryNext`'s order; he moves off
/// the habit as in `td_foul`. Proposed, not confirmed.
pub fn try_next(
    staff: &Staff,
    level: Level,
    nfl_kickoff: bool,
    foul: TryFoul,
    worth: [Option<f64>; 3],
    u: f64,
) -> Option<TryNext> {
    const PICKS: [TryNext; 3] = [TryNext::Keep, TryNext::Two, TryNext::Kick];
    let big = foul.yards >= 10.5;
    let two = match foul {
        TryFoul { good: true, .. } => {
            let two = match (nfl_kickoff && level == Level::NFL, big) {
                (true, true) => 0.20,
                (true, false) => 0.29,
                (false, true) => 0.03,
                (false, false) => 0.14,
            };
            return foul_pick(staff, level, [1.0 - two, two, 0.0], worth, u).map(|k| PICKS[k]);
        }
        TryFoul { two: true, theirs: true, .. } => 0.97,
        TryFoul { two: true, .. } if foul.yards > 5.5 => 0.46,
        TryFoul { two: true, .. } => 0.54,
        TryFoul { theirs: true, .. } => 0.56,
        _ => 0.0,
    };
    foul_pick(staff, level, [0.0, two, 1.0 - two], worth, u).map(|k| PICKS[k])
}

/// The real two-point success rate the coaches weigh against the kick:
/// the NFL's (2021-2025, 47.5%), and in college FBS's (2021-2025, 44.2%,
/// `college_plays.json`; realism audit item 19).
pub(crate) fn two_point_make(level: Level) -> f64 {
    if level.is_college() { 0.442 } else { 0.475 }
}

/// The same from any spot: the real NFL's touchdowns on third and fourth
/// and goal by yard line (2015-2025, 0.483 from the 2; `try_fouls.json`,
/// smoothed), scaled to the level's own try from its book's spot. Real
/// tries from the 1 are good 57.1% of the time (147), from the 7 36.8%
/// (19), from the 12 none of 7.
pub(crate) fn two_point_from(level: Level, from: f64) -> f64 {
    const BY_YARD: [(f64, f64); 9] = [
        (0.5, 0.61),
        (1.0, 0.564),
        (2.0, 0.483),
        (3.0, 0.410),
        (5.0, 0.350),
        (7.0, 0.300),
        (10.0, 0.220),
        (15.0, 0.155),
        (25.0, 0.060),
    ];
    let at = |x: f64| {
        let k = BY_YARD.iter().position(|p| x <= p.0).unwrap_or(BY_YARD.len() - 1).max(1);
        let ((x0, y0), (x1, y1)) = (BY_YARD[k - 1], BY_YARD[k]);
        y0 + (y1 - y0) * clamp((x - x0) / (x1 - x0), 0.0, 1.0)
    };
    let book = if level == Level::NFL { 2.0 } else { 3.0 };
    clamp(two_point_make(level) * at(from) / at(book), 0.0, 0.95)
}

/// How far a coach trusts the numbers over the real habit, by his game
/// management and boldness (fourth downs and tries).
fn follow_share(gm: f64, agg: f64) -> f64 {
    clamp(0.05 + 0.012 * gm + 0.01 * (agg - 10.0), 0.03, 0.45)
}
