//! Debug and trial access to what the game hides: true potential and
//! ceilings. Only compiled with the `debug` feature, which the game itself
//! must never enable.

use crate::attributes::Attributes;
use crate::career::CareerRecord;
use crate::development::SeasonReport;
use crate::player::{Player, SeasonRecord};
use crate::same::Same;

/// True potential: the overall the player would have if every attribute reached its ceiling.
pub fn potential(p: &Player) -> f64 {
    p.potential()
}

/// Hidden ceiling per attribute.
pub fn ceilings(p: &Player) -> &Attributes {
    &p.ceilings
}

/// Mutable hidden ceilings, for trial setups.
pub fn ceilings_mut(p: &mut Player) -> &mut Attributes {
    &mut p.ceilings
}

/// Prints the time each step of the days so far took, with `AFM_PROFILE`
/// set: a run that stops before the year turns asks for it here.
pub fn clock_profile(w: &crate::world::World) {
    crate::world::clock::print_profile(w.year)
}

/// Potential when the player was generated.
pub fn original_potential(p: &Player) -> f64 {
    p.original_potential
}

/// How good he is taken to be in his prime at his own position, before
/// anybody misreads it: his ceilings in a standard career, the forecast in
/// an open one (`outlook`).
pub fn expected(p: &Player) -> f64 {
    p.outlook()
}

/// True potential at the end of a season.
pub fn season_potential(s: &SeasonRecord) -> f64 {
    s.potential
}

/// True potential at 14.
pub fn initial_potential(r: &CareerRecord) -> f64 {
    r.initial_potential
}

/// True potential when he left college (or high school).
pub fn potential_at_exit(r: &CareerRecord) -> f64 {
    r.potential_at_exit
}

/// True potential before and after a development step.
pub fn report_potential(r: &SeasonReport) -> (f64, f64) {
    (r.potential_before, r.potential_after)
}

/// True potential of a player who left the world for the pros.
pub fn alumnus_potential(a: &crate::world::Alumnus) -> f64 {
    a.potential
}

/// A world player's true potential.
pub fn person_potential(p: &crate::world::Person) -> f64 {
    p.player.potential()
}

/// How visible a departed player was to recruiters as a senior (hidden in game).
pub fn alumnus_visibility(a: &crate::world::Alumnus) -> f64 {
    a.visibility
}

/// A coach's hidden ratings, on the scale of every coach in the game.
pub fn coach_ratings(c: &crate::world::coach::Coach) -> crate::world::coach::Ratings {
    c.measured()
}

/// Your own ten attributes; none for any other coach.
pub fn coach_ten(c: &crate::world::coach::Coach) -> Option<crate::world::coach::Ability> {
    c.ten().copied()
}

/// How well he teaches a position group, 1-20.
pub fn coach_teaching(c: &crate::world::coach::Coach, g: crate::world::coach::Group) -> f64 {
    c.teaching(g)
}

/// The people he knows around the game, 1-20.
pub fn coach_contacts(c: &crate::world::coach::Coach) -> f64 {
    c.contacts
}

/// Changes your ten attributes (trial tooling: one attribute an arm). Does
/// nothing to another coach, who has none.
pub fn set_ten(w: &mut World, c: usize, f: impl FnOnce(&mut crate::world::coach::Ability)) {
    if let Some(t) = w.coaches[c].ten_mut() {
        f(t);
    }
}

/// The level a job is at.
pub fn job_tier(w: &World, j: &crate::world::coach::Job) -> crate::world::coach::CoachTier {
    crate::world::staff::employer_tier(w, j.employer)
}

/// What a level's head coaches usually are in one of the ten
/// (`ten::usual`).
pub fn usual_head(t: crate::world::coach::CoachTier, a: crate::world::ten::Attr) -> f64 {
    crate::world::ten::usual::head(t, a)
}

/// A coach's hidden sportsmanship (dynasty item 3), 1-20.
pub fn coach_sportsmanship(c: &crate::world::coach::Coach) -> f64 {
    c.sportsmanship
}

/// A world player's hidden background and family.
pub fn person_background(
    p: &crate::world::Person,
) -> (&crate::world::background::Background, &crate::world::background::Family) {
    (&p.bg, &p.family)
}

/// Engine teams captured as each season kicks off, for the years listed in
/// `AFM_CAPTURE` (comma-separated): (season, every program's engine team,
/// every program's lineup strength as the world rates it).
pub type Captured = (i32, Vec<Option<crate::game::GameTeam>>, Vec<f64>);

static CAPTURED: std::sync::Mutex<Vec<Captured>> = std::sync::Mutex::new(Vec::new());

pub(crate) fn capture_teams(year: i32, teams: &[Option<crate::game::GameTeam>], strength: &[f64]) {
    let wanted = std::env::var("AFM_CAPTURE").is_ok_and(|v| v.split(',').any(|y| y.trim() == year.to_string()));
    if wanted && !teams.is_empty() {
        CAPTURED.lock().unwrap().push((year, teams.to_vec(), strength.to_vec()));
    }
}

/// Takes the captured seasons.
pub fn captured() -> Vec<Captured> {
    std::mem::take(&mut CAPTURED.lock().unwrap())
}

/// The services' last star rating of each class (a measure's read, off
/// unless a tool turns it on with [`keep_star_ratings`]): every kid down to
/// the 20,000th of the score's order and every kid owed a speed floor, with
/// the score, its offer sheet part, the floor, the stars he was given and
/// the stars the score alone gives (no floors). Only reads: the stars given
/// are the world's.
#[derive(Clone, Debug)]
pub struct StarRow {
    pub id: u32,
    pub rank: u32,
    pub score: f64,
    pub sheet: f64,
    pub film: f64,
    pub projection: f64,
    pub visibility: f64,
    pub floor: u8,
    pub stars: u8,
    pub plain: u8,
}

/// One class's last rating: (class, day, quotas, rows).
pub type StarRating = (i32, i32, Vec<(u8, usize)>, Vec<StarRow>);

static STARS_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static STARS: std::sync::Mutex<Vec<StarRating>> = std::sync::Mutex::new(Vec::new());

/// Keep each class's last star rating from now on.
pub fn keep_star_ratings(on: bool) {
    STARS_ON.store(on, std::sync::atomic::Ordering::Relaxed);
}

pub(crate) fn stars_wanted() -> bool {
    STARS_ON.load(std::sync::atomic::Ordering::Relaxed)
}

pub(crate) fn capture_stars(class: i32, day: i32, quotas: &[(u8, usize)], rows: Vec<StarRow>) {
    let mut s = STARS.lock().unwrap();
    s.retain(|x| x.0 != class);
    s.push((class, day, quotas.to_vec(), rows));
}

/// The class's last kept rating.
pub fn star_rating(class: i32) -> Option<StarRating> {
    STARS.lock().unwrap().iter().find(|x| x.0 == class).cloned()
}

/// One signing with two offers or more, read on the offers as they stood that
/// morning (`family_split`): how far he and his family were apart. Only
/// reads; off unless a tool turns it on with [`keep_family_reads`].
#[derive(Clone, Copy, Debug)]
pub struct FamilyRead {
    pub year: i32,
    pub person: u32,
    pub decider: crate::world::background::Decider,
    /// How much his family's word counts.
    pub word: f32,
    pub offers: usize,
    /// He and his family put different schools first.
    pub apart: bool,
    /// And each would mind the other's by more than a signing's own line.
    pub split: bool,
    /// He signed where his family would and he wouldn't.
    pub steered: bool,
    /// He signed in his home state.
    pub in_state: bool,
}

static FAMILY_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
static FAMILY: std::sync::Mutex<Vec<FamilyRead>> = std::sync::Mutex::new(Vec::new());

/// Keep every signing's family read from now on.
pub fn keep_family_reads(on: bool) {
    FAMILY_ON.store(on, std::sync::atomic::Ordering::Relaxed);
}

pub(crate) fn family_wanted() -> bool {
    FAMILY_ON.load(std::sync::atomic::Ordering::Relaxed)
}

pub(crate) fn capture_family(rows: Vec<FamilyRead>) {
    FAMILY.lock().unwrap().extend(rows);
}

/// The reads kept so far.
pub fn family_reads() -> Vec<FamilyRead> {
    FAMILY.lock().unwrap().clone()
}

/// A world player's hidden reads (the world reader, lane R2): how visible
/// he is to recruiters, his grades' trend, and the role he left when he
/// transferred.
pub fn person_hidden(p: &crate::world::Person) -> (f64, f64, Option<crate::player::PlayingTime>) {
    (p.visibility, p.gpa_trend, p.transfer_from)
}

/// A coach's hidden learning ceiling, home state and the age his decline
/// starts from.
pub fn coach_hidden(c: &crate::world::coach::Coach) -> (f64, Option<usize>, f64) {
    (c.learning_ceiling, c.home_state, c.decline_from)
}

/// The world's inner stores that `world_store` reads.
pub const WORLD_STORES: &[&str] = &[
    "college",
    "college_prev",
    "hs_season",
    "nfl_season",
    "nfl_prev",
    "prev_polls",
    "searches",
    "deals",
    "realign",
    "lower",
    "portal_pending",
    "portal_market",
    "announcements",
    "moved_cycle",
    "kept_schedules",
    "college_spread",
    "draft_bars",
    "system_norms",
    "novelty",
    "prev_dates",
    "coach_window",
    "recording",
];

/// One of the world's inner stores (`WORLD_STORES`) as JSON, for the world
/// reader: the season states, polls, searches and the rest the screens
/// never show whole. Map keys that are not text become their JSON text.
pub fn world_store(w: &crate::world::World, name: &str) -> Option<serde_json::Value> {
    fn json<T: serde::Serialize + ?Sized>(v: &T) -> Option<serde_json::Value> {
        let bytes = rmp_serde::to_vec_named(v).ok()?;
        rmp_serde::from_slice::<crate::world::wlog::read::Any>(&bytes).ok().map(|a| a.0)
    }
    match name {
        "college" => json(&w.college),
        "college_prev" => json(&w.college_prev),
        "hs_season" => json(&w.hs_season),
        "nfl_season" => json(&w.nfl_season),
        "nfl_prev" => json(&w.nfl_prev),
        "prev_polls" => json(&w.prev_polls),
        "searches" => json(&w.searches),
        "deals" => json(&w.deals),
        "realign" => json(&w.realign),
        "lower" => json(&w.lower),
        "portal_pending" => json(&w.portal_pending),
        "portal_market" => json(&w.portal_market),
        "announcements" => json(&w.announcements),
        "moved_cycle" => json(&w.moved_cycle),
        "kept_schedules" => json(&w.kept_schedules),
        "college_spread" => json(&w.college_spread),
        "draft_bars" => json(&w.draft_bars),
        "system_norms" => json(&w.system_norms),
        "novelty" => json(&w.novelty),
        "prev_dates" => json(&w.prev_dates),
        "coach_window" => json(&w.coach_window),
        "recording" => json(&w.recording),
        _ => None,
    }
}

// --- NIL pull (`nil_pull`): what money moves in a recruit's and a transfer's choice ---------

use crate::world::World;
use crate::world::recruiting as rec;

/// What program `j` means to recruit `i` today with `nil` on the table
/// (None: the money it offers him today), in the units his race is read in
/// (`recruiting::appeal`).
pub fn recruit_appeal(w: &World, i: usize, j: usize, nil: Option<f64>) -> f64 {
    rec::appeal(w, i, j, nil)
}

/// What each of `schools` means to recruit `i` today, his list's money
/// read once; `with` sets one school's money, on his list or coming onto
/// it, and every school is weighed against it.
pub fn recruit_appeals(w: &World, i: usize, schools: &[usize], with: Option<(usize, f64)>) -> Vec<f64> {
    rec::appeals(w, i, schools, with)
}

/// The money recruit `i` weighs from program `j` today.
pub fn recruit_money(w: &World, j: usize, i: usize) -> f64 {
    rec::offer_money(w, j, i)
}

/// Every college program's depth chart as its staff would set it today:
/// (player index, role). July 1's payday reads it for each man's market
/// (`recruiting::market_read`); fall camp sets the season's roles from it.
pub fn college_chart(w: &World) -> Vec<(usize, crate::player::PlayingTime)> {
    crate::world::season::college_roles(w)
}

/// The top of NIL Go's range for a collective's deal with recruit `i` at
/// program `j` (the new NIL scheme: it reads the school's level).
pub fn recruit_nil_go_top(w: &World, j: usize, i: usize) -> f64 {
    rec::go_top_recruit(w, j, &w.people[i])
}

/// A portal entrant's race as his decision reads it today, as (program,
/// what it means to him, its money, the role he'd have there), best first.
/// `swap`: one program's money replaced by another figure.
pub fn portal_race_with(
    w: &World,
    i: usize,
    swap: Option<(usize, f64)>,
) -> Vec<(usize, f64, f64, crate::player::PlayingTime)> {
    rec::portal_race_with(w, i, swap)
}

/// A man in the portal as everyone and as each staff that watched him has
/// him, beside what he is.
pub struct PortalMan {
    /// His place in `World::people`.
    pub person: usize,
    /// His season as everyone reads it, how far off that may be, and what he
    /// is on the same scale (his rating, moved by how a season at his level
    /// reads against one).
    pub play: f64,
    pub off: f64,
    pub truth: f64,
    /// Each staff that watched him: the program, its grade, how far off that
    /// may be, and its looks.
    pub reads: Vec<(usize, f64, f64, u8)>,
}

/// The men in the portal today and what each program's staff makes of them
/// (`recruiting::portal_files`).
pub fn portal_men(w: &World) -> Vec<PortalMan> {
    rec::portal_files::men(w)
}

/// Each program's list for the portal's tape today: the men worth one, and
/// those nobody there has watched.
pub fn portal_lists(w: &World) -> Vec<(usize, usize)> {
    rec::portal_files::lists(w)
}

/// A transfer's own weights on the six reasons (close to home, playing
/// time, money, development, winning and the name, academics).
pub fn transfer_weights(w: &World, i: usize) -> [f64; 6] {
    rec::transfer_weights(w, i)
}

/// The game as it was before the clear top offer and the transfer's
/// heavier money (playtest item F3), for a before and after on one build.
pub fn before_f3(on: bool) {
    rec::BEFORE_F3.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// The game without what waits for a starter elsewhere (`world::elsewhere`),
/// for a before and after on one build.
pub fn no_elsewhere(on: bool) {
    crate::world::elsewhere::OFF.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// The class plans as they were before a staff expected to lose starters
/// (`world::who_leaves`), for a before and after on one build.
pub fn starters_stay(on: bool) {
    crate::world::who_leaves::OFF.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// The class plans as they were before a head coach's habit held January
/// places for transfers (`world::transfer_habit`), for a before and after on
/// one build.
pub fn no_transfer_habit(on: bool) {
    crate::world::transfer_habit::OFF.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// Each program's plan for the next class today: (places, those kept for the
/// winter window's transfers, the mean level asked of a recruit there).
pub fn planned_places(w: &World) -> Vec<(usize, usize, Option<f64>)> {
    rec::planned_places(w)
}

/// Each college man's chance to enter the winter window ahead as his staff's
/// class plan counts it today: (his index, the chance).
pub fn portal_reads(w: &World) -> Vec<(usize, f64)> {
    rec::portal_reads(w)
}

/// Each college man's chance to enter the winter window ahead, as the
/// portal would draw him today, which no staff holds: (his index, the
/// chance). Before fall camp, only the FBS starters'.
pub fn portal_truth(w: &World) -> Vec<(usize, f64)> {
    crate::world::stay_read::chances(w, w.year).into_iter().filter_map(|(i, x)| Some((i, x?))).collect()
}

/// The places under program `j`'s limit in `season` its men still looking
/// for a school in the portal take on today's books.
pub fn places_looking(w: &World, j: usize, season: i32) -> usize {
    let prog = &w.programs[j];
    let whole = crate::world::ncaa::whole_roster_limit(prog, season);
    let men = prog.roster.iter().map(|&i| &w.people[i]);
    men.filter(|p| p.cal.portal.is_some() && crate::world::counts::takes_a_place(p, whole, season)).count()
}

/// His lean times the window's flow, as it stands: what the window drew on
/// once it has opened.
pub fn portal_drew(w: &World, i: usize) -> f64 {
    (w.people[i].cal.lean * rec::era_factor(w.year, w.changes.rules(w.year).transfer)).min(1.0)
}

/// What waits elsewhere for one FBS starter on the winter window's day.
pub struct Elsewhere {
    /// His index in `World::people`.
    pub person: usize,
    /// The program that draws him most.
    pub school: usize,
    /// The money's part and the place's, as he weighs them, and what holds
    /// him, in appeal points.
    pub money: f64,
    pub place: f64,
    /// The call of a coach of his who left, and what still holds him here.
    pub call: f64,
    pub hold: f64,
    /// What his coaches' exit took off what held him.
    pub gone: f64,
    /// His yearly chance to go for it, and what his days here make of it.
    pub chance: f64,
    pub felt: f64,
}

/// Every FBS starter's best place elsewhere as the winter window would read
/// it today, once his school's keep-him offers are out. For a trial's own
/// copy of the world: the offers stay made.
pub fn elsewhere(w: &mut World) -> Vec<Elsewhere> {
    let label = w.year;
    let calls = crate::world::folk::roster_call::window_calls(w);
    crate::world::nil_bid::keep_offers(w, label, &calls);
    crate::world::stay_read::elsewhere_rows(w, label)
}

/// Every FBS staff's call on each of its men today: (his index in
/// `World::people`, whether he is judged for a starter's job, the call,
/// how far his projection sits over the coach's bar).
pub fn staff_calls(w: &World) -> Vec<(usize, bool, crate::world::folk::roster_call::Move, f64)> {
    use crate::world::folk::roster_call::{Job, fbs_calls};
    fbs_calls(w).into_iter().map(|c| (c.i, c.job == Job::Starter, c.mv, c.last - c.bar)).collect()
}

/// Multiplies the money of `programs` by `factor` for a trial: a school
/// that offers double, measured through signing day and the portal.
pub fn rich(programs: Vec<usize>, factor: f64) {
    let on = !programs.is_empty();
    *rec::RICH.write().expect("the trial's list") = (programs, factor);
    rec::RICH_ON.store(on, std::sync::atomic::Ordering::Relaxed);
}

/// What a transfer weighs money by over the recruit he was (None outside a
/// portal window).
pub fn transfer_money(w: &World, i: usize) -> Option<f64> {
    rec::transfer_money_of(w, i)
}

/// The support staff market on its own for `years` years (realism audit
/// item 10's measure): each year a share `change` of the programs and
/// clubs trade head coaches among themselves (a stand-in carousel), the
/// morning step sees the new men, and the year's market runs.
pub fn support_market_years(w: &mut crate::world::World, years: u32, change: f64) {
    let mut rng = crate::rng::Rng::new(w.options.seed ^ 0xDEB0_5077);
    for _ in 0..years {
        let progs: Vec<usize> = (0..w.programs.len())
            .filter(|&p| w.programs[p].plays(w.year) && w.programs[p].head_coach.is_some() && rng.chance(change))
            .collect();
        let coaches: Vec<Option<usize>> = progs.iter().map(|&p| w.programs[p].head_coach).collect();
        for (k, &p) in progs.iter().enumerate() {
            w.programs[p].head_coach = coaches[(k + 1) % coaches.len()];
        }
        crate::world::people::support_bosses(w);
        w.year += 1;
        crate::world::people::staff_support(w);
    }
}

/// The clubs' draft boards as draft morning builds them (`role_board_check`;
/// trial tooling only). Call it on draft morning before the day runs: it
/// builds the draft's opening state the way the day does and keeps only
/// the boards.
pub fn draft_boards(w: &mut crate::world::World) -> Vec<crate::world::pro::scouts::Board> {
    crate::world::recruiting::draft_begin(w).boards
}

/// One pick of a draft made by `draft_ab`.
#[derive(Clone, Debug)]
pub struct ArmPick {
    pub pick: u32,
    pub round: u32,
    pub club: usize,
    /// The man's place in the people list, and his position.
    pub i: usize,
    pub pos: crate::positions::Position,
    /// His place on the public order (0 the first), if he was on it.
    pub public: Option<usize>,
    /// The club's coaches' call still open at his position when he was
    /// taken: 2 a starter's job, 1 a place in the two-deep, 0 none.
    pub open: u8,
    pub why: String,
}

/// The public's December board read again from today's players, a spread of
/// production worth `points` on it (`production_check`; trial tooling only):
/// each man it reads (his place in the people list), his position, what his
/// grade is made of and his rank from 1. A new seed is a new set of scouts' errors, and the
/// world is left as it is.
pub fn december_board(
    w: &crate::world::World,
    points: f64,
    seed: u32,
) -> Vec<(usize, crate::positions::Position, crate::world::DraftParts, usize)> {
    crate::world::recruiting::board_again(w, points, seed)
}

/// Every college award with its season and its winner's id, the season
/// still being played with them (`production_check`; trial tooling only).
pub fn college_awards(w: &crate::world::World) -> Vec<(i32, &'static str, u32)> {
    let filed = w.stats.honors.iter().flat_map(|(&id, h)| h.awards.iter().map(move |&(y, a)| (y, a, id)));
    let mut out: Vec<(i32, &'static str, u32)> = filed.collect();
    if let Some(cs) = &w.college {
        let filed = out.iter().any(|x| x.0 == cs.year);
        out.extend(cs.awards.iter().filter(|_| !filed).map(|&(a, id, _)| (cs.year, a, id)));
    }
    out
}

/// A season's totals in one number, by player, in id order: the season being
/// played, else the stat book's (`production_check`; trial tooling only).
pub fn season_line(
    w: &crate::world::World,
    year: i32,
    division: crate::world::data::Division,
    stat: crate::world::records::Stat,
) -> Vec<(u32, f64)> {
    let open = w.college.as_ref().filter(|c| c.year == year && c.started && !c.book.is_empty());
    let mut out: Vec<(u32, f64)> = match open {
        Some(cs) => cs
            .book
            .iter()
            .filter(|(_, l)| w.programs[l.program].division == division)
            .map(|(id, l)| (id, f64::from(crate::world::records::from_line(&l.line)[stat as usize])))
            .collect(),
        None => w.stats.year(year).iter().filter(|r| r.division == division).map(|r| (r.id, r.get(stat))).collect(),
    };
    out.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1.same_cmp(&b.1)));
    out
}

/// How far each college man's last season stands off his rating over that
/// year, for whoever reads how he played (`Person::last_performance`): his
/// id, his division, his position, his role and the points, in roster order
/// (`production_check`; trial tooling only).
pub fn season_form(
    w: &crate::world::World,
) -> Vec<(u32, crate::world::data::Division, crate::positions::Position, crate::player::PlayingTime, f64)> {
    let mut out = Vec::new();
    for prog in &w.programs {
        for p in prog.roster.iter().map(|&i| &w.people[i]).filter(|p| p.stage == crate::world::Stage::College) {
            let year = crate::world::production::through(&p.player);
            if let (Some(play), Some(year), Some(role)) = (p.last_performance.get(), year, p.last_role) {
                out.push((p.player.id, prog.division, p.player.position, role, play - year));
            }
        }
    }
    out
}

/// Reads this season again from everybody's own games, as the end of the
/// season does (`production::settle`), and how many small college men would
/// then be good enough for a level up (`production_check`; trial tooling
/// only).
pub fn settle_season(w: &mut crate::world::World) -> bool {
    crate::world::production::settle(w, None).is_some()
}

/// How many small college men play well enough for a level up today
/// (`recruiting::moves_up_all`; trial tooling only).
pub fn good_enough_for_more(w: &crate::world::World) -> usize {
    crate::world::recruiting::moves_up_all(w, w.year).len()
}

/// This morning's draft made twice (`draft_ab`).
pub struct DraftAb {
    /// The jobs the clubs' coaches wanted filled on draft morning.
    pub calls: Vec<crate::world::pro::Called>,
    /// The draft with the calls heard, and with none.
    pub on: Vec<ArmPick>,
    pub off: Vec<ArmPick>,
}

/// Logic lane L4's measure (`draft_need_check`; trial tooling only): this
/// morning's draft made twice on the same boards from the same morning,
/// once with every club hearing its coaches' calls and once with none
/// (what the clubs did before), each on its own copy of the league's
/// depth charts (the only part of the world a pick changes before the
/// night's picks go on the books). The world is left with the draft set up,
/// the calls heard, for its own clock to make as it would have.
pub fn draft_ab(w: &mut crate::world::World) -> DraftAb {
    let run = crate::world::recruiting::draft_begin(w);
    let calls = run.called.clone();
    let mut unheard = run.clone();
    unheard.called.clear();
    let off = draft_arm(w, unheard, &calls);
    let on = draft_arm(w, run.clone(), &calls);
    w.draft_run = Some(run);
    DraftAb { calls, on, off }
}

/// This morning's draft made twice (`draft_need_check demand`; trial tooling
/// only): on boards that line each position up on its own entrants and read
/// every club's need on one line, as they did before 2026-12-22, and on
/// today's (`league::demand`, `league::starter_lines`). The world is left
/// with today's draft set up.
pub fn draft_scales(w: &mut crate::world::World) -> [Vec<ArmPick>; 2] {
    let before = crate::world::recruiting::draft_begin_on(w, None);
    let run = crate::world::recruiting::draft_begin(w);
    let calls = run.called.clone();
    let out = [draft_arm(w, before, &calls), draft_arm(w, run.clone(), &calls)];
    w.draft_run = Some(run);
    out
}

/// A trade in a draft made for `draft_nights`.
#[derive(Clone, Debug)]
pub struct NightTrade {
    pub pick: u32,
    pub round: u32,
    /// What the buyer gave, in the draft's own words: "pick 19 and pick 43
    /// and a 2027 round 1 pick".
    pub gave: String,
    /// Who he took with the pick, if he still held it.
    pub took: Option<(usize, crate::positions::Position)>,
    /// Both GMs' charts: the classic one, or the surplus chart.
    pub classic: [bool; 2],
}

/// This morning's draft made whole once for each seed, for what the trades
/// on the clock cost and how many there are (`draft_trade_check`; trial
/// tooling only): the boards and the needs stay, who calls whom is drawn
/// again. The world is left as it was, with its draft set up.
pub fn draft_nights(w: &mut crate::world::World, seeds: &[u32]) -> Vec<Vec<NightTrade>> {
    let own = w.options.seed;
    let run = crate::world::recruiting::draft_begin(w);
    let mut out = Vec::new();
    for &s in seeds {
        w.options.seed = s;
        let depth: Vec<_> = w.nfl.iter().map(|t| t.depth.clone()).collect();
        let mut r = run.clone();
        while crate::world::recruiting::draft_step(w, &mut r, None, None) {}
        for (t, d) in w.nfl.iter_mut().zip(depth) {
            t.depth = d;
        }
        out.push(
            r.swaps
                .iter()
                .map(|x| NightTrade {
                    pick: x.2,
                    round: r.board[x.2 as usize - 1].1,
                    gave: x.3.clone(),
                    took: r
                        .picked
                        .iter()
                        .find(|p| p.1 == x.2 && p.2 == x.0)
                        .map(|p| (p.0, w.people[p.0].player.position)),
                    classic: [x.0, x.1].map(|t| w.clubs[t].office.gm.classic_chart),
                })
                .collect(),
        );
    }
    w.options.seed = own;
    w.draft_run = Some(run);
    out
}

/// This morning's draft made whole once for each seed, every pick kept
/// (`draft_rules_check`; trial tooling only): the boards and the needs stay,
/// who calls whom is drawn again. The world is left as it was, with its
/// draft set up.
/// Club `t`'s read of free agent `i` on today's market: (its view of him,
/// its walk-away price, his ideal's money, its cap space, whether it makes
/// an offer today).
pub fn offer_probe(w: &crate::world::World, t: usize, i: usize) -> (f64, f64, f64, f64, bool) {
    use crate::world::pro::market;
    let (view, walk) = market::worth(w, t, i);
    let ideal = w.people[i].pro.as_ref().and_then(|c| c.ideal).unwrap_or_else(|| market::ideal(w, i, w.today));
    let space = crate::world::pro::space(w, t, w.year);
    let offer = market::make_offer(w, t, i, &ideal, 30, 0.0, w.year).is_some();
    (view, walk, ideal.apy, space, offer)
}

pub fn draft_replays(w: &mut crate::world::World, seeds: &[u32]) -> (usize, Vec<Vec<ArmPick>>) {
    let own = w.options.seed;
    let run = crate::world::recruiting::draft_begin(w);
    let calls = run.called.clone();
    let mut out = Vec::new();
    for &s in seeds {
        w.options.seed = s;
        out.push(draft_arm(w, run.clone(), &calls));
    }
    w.options.seed = own;
    let slots = run.board.len();
    w.draft_run = Some(run);
    (slots, out)
}

/// A whole draft made from `r` on its own copy of the league's depth charts,
/// the only part of the world a pick changes before the night's picks go on
/// the books.
fn draft_arm(
    w: &mut crate::world::World,
    mut r: crate::world::recruiting::DraftRun,
    calls: &[crate::world::pro::Called],
) -> Vec<ArmPick> {
    let depth: Vec<_> = w.nfl.iter().map(|t| t.depth.clone()).collect();
    let mut out = Vec::new();
    loop {
        let before = r.picked.len();
        let go = crate::world::recruiting::draft_step(w, &mut r, None, None);
        if let Some((i, pick, club, why)) = r.picked.get(before).cloned() {
            let pos = w.people[i].player.position;
            let made =
                r.picked[..before].iter().filter(|x| x.2 == club && w.people[x.0].player.position == pos).count();
            let open = match calls.iter().filter(|c| c.club == club && c.pos == pos).nth(made) {
                Some(c) if c.starter => 2,
                Some(_) => 1,
                None => 0,
            };
            let round = r.board.get(pick as usize - 1).map_or(7, |s| s.1);
            let public = r.public_rank.get(&i).copied();
            out.push(ArmPick { pick, round, club, i, pos, public, open, why });
        }
        if !go {
            break;
        }
    }
    for (t, d) in w.nfl.iter_mut().zip(depth) {
        t.depth = d;
    }
    out
}

/// A world saved with its draft set up but no pick made yet sets it up
/// again on today's code (`role_board_check`; trial tooling only), so the
/// boards are today's. True if it did.
pub fn redo_draft_setup(w: &mut crate::world::World) -> bool {
    if !w.draft_run.as_ref().is_some_and(|r| r.next == 1 && r.picked.is_empty()) {
        return false;
    }
    let run = crate::world::recruiting::draft_begin(w);
    w.draft_run = Some(run);
    true
}

/// HS3 tooling (`transfer_check`): one year's life events with the family
/// moves they bring (as February runs them, `season` the fall just played),
/// then the summer's high school transfers (as June 15 runs them). Returns
/// how many changed school for a family move.
pub fn hs_transfer_year(w: &mut crate::world::World, season: i32) -> usize {
    let movers = w.life_events();
    let n = crate::world::hs_transfer::family_moves(w, &movers, season);
    crate::world::recruiting::high_school_transfers(w);
    n
}

/// The 24-team playoff's measure (2026-12-10): every finished FBS season the
/// world holds (this one and last), as plain text by year: the
/// conferences' champions and title games, the teams that turned a Group
/// of 6 title game down, the committee's last ranking against the field,
/// the bracket with its sites and dates, the Army-Navy date and the Power
/// 4 schedules against the 10-game standard. `cfp_check` prints it.
pub fn cfp_seasons(w: &World) -> Vec<(i32, String)> {
    [w.college_prev.as_ref(), w.college.as_ref()]
        .into_iter()
        .flatten()
        .filter(|cs| cs.finished || cs.champions[0].is_some())
        .map(|cs| (cs.year, cfp_season(w, cs)))
        .collect()
}

fn cfp_season(w: &World, cs: &crate::world::college::CollegeSeason) -> String {
    use crate::calendar::rules::power_four;
    use crate::world::data::Division;
    use crate::world::schedule::GameKind;
    use std::fmt::Write;
    let mut s = String::new();
    let name = |t: usize| w.programs[t].real_name.as_str();
    let conf = |t: usize| w.programs[t].conference.as_str();
    let rec = |t: usize| {
        let r = &cs.results[t];
        format!("{}-{} ({}-{})", r.wins, r.losses, r.conf_wins, r.conf_losses)
    };
    let fbs = |t: usize| w.programs[t].division == Division::FBS;
    let rules = w.changes.rules(cs.year);
    let _ = writeln!(s, "==== {} season: {:?}, {} teams ====", cs.year, rules.cfb_postseason, rules.cfp_teams);
    // The committee's last ranking before the field.
    let cfp = cs.polls.iter().rfind(|p| matches!(p.kind, crate::world::college::PollKind::Cfp));
    let rank = |t: usize| cfp.and_then(|p| p.top.iter().position(|&x| x == t)).map(|k| k + 1);
    if let Some(p) = cfp {
        let _ = writeln!(s, "last committee ranking: {:?}", p.date);
    }
    // Conferences.
    let mut confs: Vec<&str> = (0..w.programs.len()).filter(|&t| fbs(t)).map(conf).collect();
    confs.sort();
    confs.dedup();
    let _ = writeln!(s, "\n-- conference champions (* = the bid) --");
    for c in confs {
        if c.is_empty() || c == "FBS Independents" || c == "Independent" {
            continue;
        }
        let ccg = cs
            .games
            .iter()
            .find(|g| g.kind == GameKind::ConferenceTitle && g.division == Division::FBS && conf(g.home) == c);
        let titled: Vec<usize> =
            (0..w.programs.len()).filter(|&t| fbs(t) && conf(t) == c && cs.results[t].conference_title).collect();
        let mut line = format!("{c:<14} {} ", if power_four(c) { "P4" } else { "G6" });
        match ccg {
            Some(g) => {
                let sc = g.played.map(|p| format!("{}-{}", p.score[0], p.score[1])).unwrap_or("unplayed".into());
                let _ = write!(line, "title game {:?}: {} v {} {sc}; ", g.date, name(g.home), name(g.away));
            }
            None => line.push_str("no title game; "),
        }
        for t in titled {
            let _ = write!(
                line,
                "{}{} {} rank {:?}; ",
                if cs.results[t].auto_bid { "*" } else { "" },
                name(t),
                rec(t),
                rank(t)
            );
        }
        let _ = writeln!(s, "{line}");
    }
    let _ = writeln!(s, "\n-- turned a title game down --");
    if cs.declined.is_empty() {
        let _ = writeln!(s, "none");
    }
    for &t in &cs.declined {
        let _ = writeln!(
            s,
            "{} ({}) {} rank {:?} seed {:?}",
            name(t),
            conf(t),
            rec(t),
            rank(t),
            crate::world::college::cfp_seed(cs, t)
        );
    }
    // The bracket.
    if let Some(b) = cs.brackets.iter().find(|b| b.division == Division::FBS) {
        let mut seeds: Vec<(usize, usize)> = b.seed.iter().map(|(&t, &k)| (k, t)).collect();
        seeds.sort();
        let _ = writeln!(s, "\n-- the field ({} teams; round dates {:?}) --", seeds.len(), b.dates);
        for (k, t) in &seeds {
            let _ = writeln!(
                s,
                "{k:>2} {:<28} {:<14} {:<14} rank {:?}{}",
                name(*t),
                conf(*t),
                rec(*t),
                rank(*t),
                if cs.results[*t].auto_bid { " bid" } else { "" }
            );
        }
        if let Some(p) = cfp {
            let out: Vec<String> = p
                .top
                .iter()
                .enumerate()
                .take(30)
                .filter(|(_, t)| !b.seed.contains_key(t))
                .map(|(k, &t)| format!("{} {} ({})", k + 1, name(t), conf(t)))
                .collect();
            let _ = writeln!(s, "ranked top 30, left out: {}", out.join("; "));
        }
        let _ = writeln!(s, "\n-- the games --");
        let mut games: Vec<_> = cs
            .games
            .iter()
            .filter(|g| g.division == Division::FBS && matches!(g.kind, GameKind::Playoff(_) | GameKind::Title))
            .collect();
        games.sort_by_key(|g| g.date);
        for g in games {
            let sk = |t: usize| b.seed.get(&t).copied().unwrap_or(0);
            let site = match &g.site {
                Some(x) => format!("neutral ({})", x.town),
                None => format!("at {}", name(g.home)),
            };
            let sc = g.played.map(|p| format!("{}-{}", p.score[0], p.score[1])).unwrap_or("unplayed".into());
            let _ = writeln!(
                s,
                "{:?} {:?} {:?}: ({}) {} v ({}) {} {site} {sc}",
                g.kind,
                g.date,
                g.name.unwrap_or(""),
                sk(g.home),
                name(g.home),
                sk(g.away),
                name(g.away)
            );
        }
        let _ = writeln!(s, "champion: {:?}", b.champion.map(name));
    }
    // Army-Navy and the schedules.
    for g in &cs.games {
        let (h, a) = (name(g.home), name(g.away));
        if (h == "Army" && a == "Navy") || (h == "Navy" && a == "Army") {
            let _ = writeln!(s, "\nArmy-Navy: {:?} ({:?})", g.date, g.date.weekday());
        }
    }
    let mut short = Vec::new();
    let mut p4 = 0;
    let mut games_n = std::collections::BTreeMap::new();
    for t in (0..w.programs.len()).filter(|&t| fbs(t)) {
        let reg: Vec<_> = cs
            .games
            .iter()
            .filter(|g| {
                g.kind == GameKind::Regular && (g.home == t || g.away == t) && g.played.is_some_and(|p| !p.cancelled)
            })
            .collect();
        *games_n.entry(reg.len()).or_insert(0) += 1;
        if !power_four(conf(t)) {
            continue;
        }
        p4 += 1;
        let q = reg
            .iter()
            .filter(|g| {
                let o = if g.home == t { g.away } else { g.home };
                fbs(o) && (power_four(conf(o)) || name(o) == "Notre Dame")
            })
            .count();
        if q < crate::calendar::rules::QUALIFYING_GAMES as usize {
            short.push(format!("{} {}", name(t), q));
        }
    }
    let _ = writeln!(s, "FBS regular-season games per team: {games_n:?}");
    let _ = writeln!(s, "Power 4 under the 10-game standard: {} of {p4}: {}", short.len(), short.join(", "));
    s
}

/// Whether a boy has applied to the service academies
/// (`recruiting::academy_applicant`), for trial tools.
pub fn academy_applicant(p: &crate::world::Person) -> bool {
    crate::world::recruiting::academy_applicant(p)
}

/// One player as `life_check` reads him: what weighs on him at home and how
/// far home is.
pub struct LifeRow {
    pub id: u32,
    pub stage: crate::world::Stage,
    /// His college and its division.
    pub college: Option<(usize, crate::world::data::Division)>,
    pub class_of: i32,
    pub news: crate::world::background::HomeNews,
    pub news_on: crate::calendar::Date,
    /// Miles from home to his college (or his boarding school).
    pub miles: Option<f64>,
    /// Why he is in the portal, from the day he enters.
    pub portal: Option<&'static str>,
}

/// Every high school, prep and college player.
pub fn life_rows(w: &World) -> Vec<LifeRow> {
    use crate::world::Stage;
    w.people
        .iter()
        .filter(|p| matches!(p.stage, Stage::HighSchool | Stage::PrepSchool | Stage::College))
        .map(|p| LifeRow {
            id: p.player.id,
            stage: p.stage,
            college: p.college.filter(|_| p.stage == Stage::College).map(|c| (c, w.programs[c].division)),
            class_of: p.class_of,
            news: p.bg.news,
            news_on: p.bg.news_on,
            miles: crate::world::folk::life::miles_from_home(w, p),
            portal: p.cal.portal.filter(|e| e.entered <= w.today).map(|e| e.why),
        })
        .collect()
}

/// The weekly life pass alone, every Thursday of a year from today
/// (`life_check cost`): what it costs a full-size world.
pub fn life_year(w: &mut World) {
    use crate::calendar::Weekday;
    for _ in 0..365 {
        w.today = w.today.add(1);
        if w.today.weekday() == Weekday::Thu {
            crate::world::folk::life::players_week(w, w.today);
        }
    }
}

/// Where a club would put a man at the cut: the 53, the practice squad, let
/// go.
pub type Cut = (Vec<usize>, Vec<usize>, Vec<usize>);

/// Every club's cut to 53 read twice on the same morning (`character_check
/// stays`): with what his club makes of how each man works, and without it.
/// The men with their scores, what his work counts for and the club's read,
/// then both cuts.
#[allow(clippy::type_complexity)]
pub fn cuts_by_work(w: &World) -> Vec<(usize, Vec<(usize, f64, f64, f64)>, Cut, Cut)> {
    use crate::world::{character, pro};
    let marks = crate::world::folk::roster_call::LevelMarks::nfl(w);
    let league = pro::CutMarks::read(w);
    crate::world::franchise::active_teams_in(w, w.year)
        .into_iter()
        .map(|t| {
            let keep = pro::cut_scores_at(w, t, Some(&marks));
            let men: Vec<_> =
                keep.iter().map(|&(i, s)| (i, s, character::stays(w, t, i), pro::grade(w, t, i))).collect();
            let mut bare: Vec<(usize, f64)> = men.iter().map(|x| (x.0, x.1 - x.2)).collect();
            bare.sort_by(|a, b| b.1.same_cmp(&a.1));
            (t, men, pro::cut_split_at(w, t, &keep, &league), pro::cut_split_at(w, t, &bare, &league))
        })
        .collect()
}

/// Every AI college staff's calls on its men today, as the winter window
/// reads them.
pub fn window_calls(w: &World) -> Vec<(usize, Vec<crate::world::folk::roster_call::Call>)> {
    crate::world::folk::roster_call::window_calls(w)
}

/// A club's cut ranking as its staff sees it (`pro::cut_scores`), best
/// first: (person, score, the club's read of him), for trial tools.
pub fn cut_scores(w: &World, t: usize) -> Vec<(usize, f64, f64)> {
    crate::world::pro::cut_scores(w, t).into_iter().map(|(i, s)| (i, s, crate::world::pro::grade(w, t, i))).collect()
}

/// A club in the last week of a made-up season (`rest_run`): what it still
/// played for, and how its regulars' snaps and its margin moved between
/// the same game with the men held back and with everyone playing.
#[derive(Clone, Debug)]
pub struct RestRow {
    pub year: i32,
    pub club: usize,
    pub race: crate::world::rest::Race,
    /// The share of its regulars it held back.
    pub share: f32,
    /// Each regular: position, his snaps with the rest and without.
    pub men: Vec<(crate::positions::Position, u32, u32)>,
    /// Its margin with the rest less its margin without.
    pub margin: i32,
}

/// A club-week out of the race behind a veteran with a young quarterback on
/// the roster: his draft round (8 undrafted) and whether he got the job.
pub type TrialRow = (usize, usize, u32, bool);

/// The late season read, one made-up season on a world whose NFL season has
/// begun (rest starters): every game to the last weeks is drawn from the
/// clubs' strengths, the last nine weeks' mornings run as the game runs
/// them, and the last week's games play twice on the engine. The world's
/// season is put back afterwards.
pub fn rest_run(w: &mut crate::world::World, seed: u32) -> (Vec<RestRow>, Vec<TrialRow>) {
    use crate::world::{nfl_year, pro, rest};
    let kept = (w.nfl_season.clone(), w.options.seed, w.today, w.calendar.clone());
    let depth: Vec<_> = w.clubs.iter().map(|c| c.depth.clone()).collect();
    w.options.seed = seed;
    let n = w.nfl.len();
    if let Some(s) = w.nfl_season.as_mut() {
        s.started = true;
        s.booked = false;
        s.stretch = Default::default();
        s.results.clear();
        for v in [&mut s.wins, &mut s.losses, &mut s.ties, &mut s.div_wins] {
            v.iter_mut().for_each(|x| *x = 0);
        }
        s.slots.iter_mut().flatten().for_each(|x| x.played = false);
    }
    // Before the season has kicked off, its strengths as they stand today.
    if w.nfl_season.as_ref().is_some_and(|s| s.z.len() != n || s.z.iter().all(|z| *z == 0.0)) {
        nfl_year::read_strengths(w);
    }
    let weeks = w.nfl_season.as_ref().map_or(0, |s| s.weeks.len());
    let (mut rows, mut trials) = (Vec::new(), Vec::new());
    for k in 0..weeks {
        let mut days: Vec<_> = w.nfl_season.as_ref().unwrap().slots[k].iter().map(|x| x.at.date).collect();
        days.sort_unstable();
        days.dedup();
        let Some(&first) = days.first() else { continue };
        if k + 9 >= weeks {
            let mut wed = first;
            while wed.weekday() != crate::calendar::Weekday::Wed {
                wed = wed.add(-1);
            }
            if wed != first {
                w.today = wed;
                rest::day(w, wed);
            }
        }
        for &d in &days {
            w.today = d;
            if k + 9 >= weeks {
                let open: Vec<(usize, u32)> = (0..n)
                    .filter(|&t| rest::race(w, t).is_some_and(|r| r.done()) && rest::trial(w, t).is_none())
                    .filter(|&t| {
                        let s = w.nfl_season.as_ref().unwrap();
                        s.weeks[k].iter().zip(&s.slots[k]).any(|(g, x)| x.at.date == d && (g.0 == t || g.1 == t))
                    })
                    .filter_map(|t| {
                        let y = rest::young_qb(w, t)?.1;
                        Some((t, w.people[y].pro.as_ref().and_then(|c| c.draft).map_or(8, |x| x.1)))
                    })
                    .collect();
                rest::day(w, d);
                trials.extend(open.into_iter().map(|(t, r)| (k, t, r, rest::trial(w, t).is_some())));
            }
            let s = w.nfl_season.as_ref().unwrap();
            let today: Vec<usize> = (0..s.weeks[k].len()).filter(|&g| s.slots[k][g].at.date == d).collect();
            if k + 1 == weeks {
                rows.extend(rest_games(w, k, &today));
            }
            let s = w.nfl_season.as_mut().unwrap();
            for g in today {
                let (h, a) = s.weeks[k][g];
                let p = nfl_year::win_prob_on(s, h, a, nfl_year::HOME, d);
                let home = crate::world::season::key_uniform(seed as u64 ^ (k as u64) << 32 ^ 0x4E57, g as u64) < p;
                let (win, lose) = if home { (h, a) } else { (a, h) };
                s.wins[win] += 1;
                s.losses[lose] += 1;
                s.div_wins[win] += u32::from(s.div[h] == s.div[a]);
                s.results.push((h as u8, a as u8, if home { 1 } else { -1 }));
                s.slots[k][g].played = true;
            }
        }
    }
    (w.nfl_season, w.options.seed, w.today, w.calendar) = kept;
    for (c, d) in w.clubs.iter_mut().zip(depth) {
        c.depth = d;
    }
    pro::mirror(w);
    (rows, trials)
}

/// A day's last-week games, each played with the men held back and without.
fn rest_games(w: &mut crate::world::World, k: usize, games: &[usize]) -> Vec<RestRow> {
    use crate::world::{pro, rest};
    let s = w.nfl_season.as_ref().unwrap();
    let list: Vec<pro::games::Fixture> = games
        .iter()
        .map(|&g| pro::games::Fixture {
            home: s.weeks[k][g].0,
            away: s.weeks[k][g].1,
            at: s.slots[k][g].at,
            neutral: false,
            loud: 0.0,
            seed: w.options.seed as u64 ^ (g as u64) << 40,
            playoff: false,
        })
        .collect();
    let with = pro::games::play(w, &list);
    let regulars: Vec<Vec<usize>> = (0..w.clubs.len()).map(|t| rest::regulars(w, t).0).collect();
    let stretch = std::mem::take(&mut w.nfl_season.as_mut().unwrap().stretch.rest);
    let without = pro::games::play(w, &list);
    w.nfl_season.as_mut().unwrap().stretch.rest = stretch;
    let mut out = Vec::new();
    for (f, (a, b)) in list.iter().zip(with.iter().zip(&without)) {
        let (Some((a, _)), Some((b, _))) = (a, b) else { continue };
        for (side, t) in [f.home, f.away].into_iter().enumerate() {
            let snaps = |r: &crate::game::GameResult, id: u32| {
                r.stats.players[side].get(&id).map_or(0, |l| l.snaps_off + l.snaps_def)
            };
            let margin = |r: &crate::game::GameResult| r.stats.score[side] - r.stats.score[1 - side];
            out.push(RestRow {
                year: w.year,
                club: t,
                race: rest::race(w, t).unwrap_or_default(),
                share: w
                    .nfl_season
                    .as_ref()
                    .unwrap()
                    .stretch
                    .rest
                    .get(t)
                    .filter(|r| r.day == Some(w.today))
                    .map_or(0.0, |r| r.share),
                men: regulars[t]
                    .iter()
                    .map(|&i| {
                        let p = &w.people[i].player;
                        (p.position, snaps(a, p.id), snaps(b, p.id))
                    })
                    .collect(),
                margin: margin(a) - margin(b),
            });
        }
    }
    out
}

/// The rest of this season's high school games on the stand-in, for a
/// measure that reads no high school game (`hs_engine_years` holds back the
/// seasons after it).
pub fn hs_stand_in(w: &mut crate::world::World) {
    if let Some(hs) = &mut w.hs_season {
        hs.on_engine = false;
    }
}

/// What a college below the FBS makes of its own league and of the best
/// other one that would have it (`league_reads`; trial tooling only).
pub struct LeagueRead {
    pub program: usize,
    pub now: f64,
    /// Mean miles to its league mates.
    pub miles: f64,
    pub best: Option<(String, f64)>,
}

/// Every college's read of its league this summer, below the FBS.
pub fn league_reads(w: &World) -> Vec<LeagueRead> {
    use crate::world::lower::{self, leagues};
    let read = lower::Read::new(w);
    let next = w.year + 1;
    (0..w.programs.len())
        .filter(|&p| w.programs[p].division != crate::world::data::Division::FBS && w.programs[p].fields_games(next))
        .map(|p| {
            let (now, own) = leagues::worth(w, &read, p, next);
            let best = leagues::place(w, &read, p, w.programs[p].division, next, 0.0, &[]);
            LeagueRead { program: p, now, miles: own.map_or(0.0, |f| f.miles), best: best.map(|b| (b.0, b.1.school())) }
        })
        .collect()
}

/// A college below the FBS whose board could end its football this season:
/// the yearly chance that it closes and that it only drops the team, with
/// its reasons (trial tooling only).
pub struct StopRead {
    pub program: usize,
    pub closes: f64,
    pub cuts: f64,
    pub why: Vec<String>,
}

/// How each program below the FBS stands with its own board.
pub fn stop_reads(w: &World) -> Vec<StopRead> {
    use crate::world::lower::{self, stops};
    let read = lower::Read::new(w);
    let lv = stops::Levels::new(w, w.year);
    (0..w.programs.len())
        .filter_map(|p| {
            let r = stops::risk(w, &read, &lv, p, w.year)?;
            Some(StopRead { program: p, closes: r.closes, cuts: r.cuts, why: r.reasons() })
        })
        .collect()
}

/// The colleges' years without their games (`realign_check`'s quick mode;
/// trial tooling only): each summer's moves on the money year's day,
/// made-up results that hold from year to year as real ones do, the boards
/// that end football in December, and the new football year's switches and
/// starts. Nothing else of the world moves, so only who changes league or
/// level, starts and stops can be read from it.
pub fn lower_years(w: &mut World, years: u32) {
    use crate::calendar::Date;
    use crate::world::finance::{college, draw_normal};
    use crate::world::lower;
    use crate::world::program::{ProgramSeason, SeasonTotals};
    crate::world::finance::ensure(w);
    // A world as built stands on the football year's first day, its work
    // still to do.
    let start = |w: &mut World| {
        w.today = Date::ymd(w.year, 2, 15);
        college::switch(w);
        crate::world::program::apply_history(w);
        crate::world::new_teams::year_start(w);
    };
    if w.today <= w.dates.start {
        start(w);
    }
    for _ in 0..years {
        let year = w.year;
        w.today = Date::ymd(year, 7, 1);
        college::money_year(w);
        for p in 0..w.programs.len() {
            if !w.programs[p].fields_games(year) || w.programs[p].seasons.last().is_some_and(|s| s.year >= year) {
                continue;
            }
            let new = !w.programs[p].seasons.iter().any(|s| s.year == year - 1);
            let form = lower::form(&w.programs[p]).clamp(0.03, 0.97);
            // One level up a team meets better ones for a year.
            let moved = w.lower.moved.iter().rev().find(|m| m.program == p && m.season == year);
            let step = moved.map_or(0.0, |m| if m.to < m.from { -0.6 } else { 0.6 });
            let z = 0.8 * (form / (1.0 - form)).same_ln() / 1.7 + 0.6 * draw_normal(w, 0x7E57, p as u64, year) + step
                - if new { 0.7 } else { 0.0 };
            let share = 1.0 / (1.0 + (-1.7 * z).same_exp());
            let wins = (share * 11.0).round() as u32;
            let prog = &mut w.programs[p];
            prog.seasons.push(ProgramSeason {
                year,
                wins,
                losses: 11 - wins,
                conference_title: false,
                national_title: false,
                coach: prog.head_coach,
                strength: 0.0,
                totals: SeasonTotals::default(),
                conference_won: None,
                conference: Some(prog.conference.clone()),
                division: Some(prog.division),
                points: [0; 2],
                share: Some(share),
                vacated: 0,
                post: Default::default(),
                sides: None,
                rooms: None,
            });
        }
        w.today = Date::ymd(year, 12, 5);
        lower::stops::decide(w, year);
        lower::stops::farewell(w);
        w.year += 1;
        start(w);
    }
}

/// The AI clubs' calls from today to the eve of the new league year, played
/// without the rest of the world: the trades they agree
/// (`pro::handshake`), dropped again after, and how many of them died.
pub fn winter_calls(w: &mut crate::world::World) -> (Vec<crate::world::pro::handshake::Handshake>, usize) {
    use crate::world::pro::handshake;
    let (today, before) = (w.today, std::mem::take(&mut w.market.handshakes));
    let mut all = Vec::new();
    let Some(day) = handshake::official(w) else { return (all, 0) };
    for k in 0..today.days_to(day) {
        let d = today.add(k);
        w.today = d;
        handshake::day(w, d);
        handshake::window(w, d);
        let new: Vec<_> = w.market.handshakes.iter().filter(|h| h.date == d).cloned().collect();
        all.extend(new);
    }
    w.today = today;
    let left = std::mem::replace(&mut w.market.handshakes, before).len();
    let fell = all.len() - left;
    (all, fell)
}

/// One AI trade window opened today, as deadline week's, a Tuesday's in the
/// season or one of the offseason's, cutdown week's depth trades with it in
/// its week (`trade_check`; trial tooling only).
pub fn trade_window(w: &mut crate::world::World, kind: &str) {
    use crate::world::pro::trades::{self, Window};
    let d = w.today;
    let window = match kind {
        "offseason" => Window::Offseason,
        "season" => Window::Season,
        _ => Window::Deadline,
    };
    trades::trade_window(w, d, window);
}

/// A free agent as the market sees him, for the free agency check
/// (`market_check`): his place on the market's grade scale by the league's
/// read, what that costs a year as a share of the cap, and why each club
/// isn't in on him today, counted: no place for him (a club that would
/// offer otherwise), a price too far under his ask, no use at a crowded
/// spot, no room; the last counts the clubs that would offer.
pub fn market_read(w: &crate::world::World, i: usize) -> (f64, f64, [u32; 5]) {
    let (grade, price, clubs) = market_clubs(w, i);
    let mut why = [0; 5];
    for (_, k) in clubs {
        why[k] += 1;
    }
    (grade, price, why)
}

/// `market_read` club by club: each club with its reason's place in the
/// count.
pub fn market_clubs(w: &crate::world::World, i: usize) -> (f64, f64, Vec<(usize, usize)>) {
    use crate::world::pro::{self, market, money};
    let p = &w.people[i];
    let c = p.pro.as_ref().expect("a pro");
    let grade = market::market_grade(w, p.player.position, market::consensus(w, i));
    let price = market::market_price(w, p.player.position, grade, c.credited, p.player.age) / money::price_cap(w.year);
    let ideal = c.ideal.unwrap_or_else(|| market::ideal(w, i, w.today));
    let limit = pro::roster_limit(w, w.today);
    let cuts = pro::late::full_clubs(w, limit);
    let mut why = Vec::new();
    for t in crate::world::franchise::active_teams_in(w, w.year) {
        let k = if market::bid(w, t, i, &ideal, w.year).1 < ideal.apy * 0.72 {
            1
        } else if market::make_offer(w, t, i, &ideal, 60, 0.0, w.year).is_some() {
            if pro::late::place_for(w, t, i, 0, limit, &cuts[t]) { 4 } else { 0 }
        } else if market::make_offer(w, t, i, &ideal, 60, -1e12, w.year).is_some() {
            3
        } else {
            2
        };
        why.push((t, k));
    }
    (grade, price, why)
}

// --- The combined draft grade (`grade_check`; trial tooling only) ---------------------------

/// One man of the coming draft as the combined grade has him.
#[derive(Clone, Debug)]
pub struct GradeRow {
    pub i: usize,
    pub id: u32,
    pub pos: crate::positions::Position,
    /// The public's read of him, and his rank on the public order from 1.
    pub read: crate::world::DraftRead,
    pub rank: usize,
    /// His record's grade with its parts, before anybody's misread, and the
    /// miss everybody shares.
    pub grade: crate::world::grade::Grade,
    pub shared: f64,
    /// What he would have to beat the pick by: the board number of his record.
    pub number: f64,
    /// Each club's read of him, by club, as a board number, and his place on
    /// its board on draft morning.
    pub clubs: Vec<Option<f64>>,
    pub boards: Vec<Option<f64>>,
    /// The clubs that have taken him off their boards.
    pub off: Vec<usize>,
    /// The game's own rating of him today. It only scores a grade here.
    pub overall: f64,
}

/// An Open development career in a world without one: the first high
/// school's head coach, a middling man, with his staff running things. What
/// a new career does to the world's drafts, without a game around it.
pub fn open_career(w: &mut crate::world::World) {
    let you = serde_json::json!({
        "name": "Test Coach", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 40.0,
        "came_up": "QB",
        "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 }
    });
    let you = serde_json::from_value(you).expect("a coach");
    w.start_career(&you, crate::world::seat::Job::HighSchool(0), 99);
    w.start_open_development();
}

/// The man he should be at 24, by the game's own hidden numbers: what the
/// checks score a class with, never a read.
pub fn at_24(p: &Player) -> f64 {
    crate::world::pro::scouts::at_24(p)
}

/// One man for learning what a record says of a man's skills
/// (`grade::skills`).
pub struct SkillRow {
    pub set: &'static str,
    pub pos: crate::positions::Position,
    /// In the public's class for the coming draft.
    pub class: bool,
    pub facts: Vec<Option<f64>>,
    /// Every rating in `Attr::ALL`'s order, then his overall today and in his
    /// prime.
    pub truth: Vec<f64>,
}

/// Every college man on a scout's list this morning, for
/// `grade_check skills`.
pub fn skill_rows(w: &mut crate::world::World) -> Vec<SkillRow> {
    use crate::world::Stage;
    let run = crate::world::recruiting::draft_begin(w);
    let class: std::collections::HashSet<usize> = run.pool.iter().map(|x| x.0).collect();
    let people: Vec<usize> = (0..w.people.len())
        .filter(|&i| {
            let p = &w.people[i];
            class.contains(&i) || p.stage == Stage::College && p.cal.draft_read.is_some()
        })
        .collect();
    crate::world::grade::skills::rows(w, &people)
        .into_iter()
        .map(|(i, set, pos, facts)| {
            let p = &w.people[i].player;
            let mut truth: Vec<f64> = crate::attributes::Attr::ALL.iter().map(|&a| p.attributes.get(a)).collect();
            truth.extend([p.overall(), p.outlook().max(p.overall())]);
            SkillRow { set, pos, class: class.contains(&i), facts, truth }
        })
        .collect()
}

/// Reads the filmed seasons' team strengths again
/// (`world::grade::season::relevel`).
pub fn relevel(w: &mut crate::world::World) {
    crate::world::grade::season::relevel(w);
}

/// The facts' names in `SkillRow::facts`' order.
pub fn skill_facts() -> Vec<&'static str> {
    crate::world::grade::formula::fact_names()
}

/// The coming draft's class as the combined grade has it this morning. The
/// draft is set up on the way.
pub fn grade_rows(w: &mut crate::world::World) -> Vec<GradeRow> {
    use crate::world::grade::board::Class;
    let run = crate::world::recruiting::draft_begin(w);
    let people: Vec<usize> = run.pool.iter().map(|x| x.0).collect();
    let class = Class::of(w, &people, crate::world::pro::scouts::coming_draft(w));
    let reads = crate::world::pro::scouts::reads(w, &people);
    let rows = people
        .iter()
        .map(|&i| {
            let p = &w.people[i];
            let shown = class.get(i);
            GradeRow {
                i,
                id: p.player.id,
                pos: p.player.position,
                read: p.cal.draft_read.expect("a read on everyone in the draft"),
                rank: run.public_rank.get(&i).copied().unwrap_or(usize::MAX - 1) + 1,
                grade: shown.grade,
                shared: shown.shared,
                number: class.number(w, i),
                clubs: reads.iter().map(|r| r.get(&i).map(|x| x.grade)).collect(),
                boards: run.boards.iter().map(|b| b.grade.get(&i).copied()).collect(),
                off: (0..run.boards.len()).filter(|&t| run.boards[t].dnd.contains(&i)).collect(),
                overall: p.player.overall(),
            }
        })
        .collect();
    w.draft_run = Some(run);
    rows
}

/// The hidden numbers of every college man and draft entrant dealt out again
/// among them: ratings, ceilings, potential, growth, health, makeup, habits,
/// flaws, learning and high school stars. What anyone can see of a man (his
/// games, his size, his test marks, his injuries, his record) stays his. How
/// many changed hands. The world is no good for anything but reading a draft
/// afterwards.
pub fn deal_hidden(w: &mut crate::world::World, seed: u32) -> usize {
    use crate::world::Stage;
    let men: Vec<usize> =
        (0..w.people.len()).filter(|&i| matches!(w.people[i].stage, Stage::College | Stage::Declared)).collect();
    let mut rng = crate::rng::Rng::new(seed);
    let mut to = men.clone();
    for k in (1..to.len()).rev() {
        to.swap(k, (rng.next() * (k + 1) as f64) as usize);
    }
    let taken: Vec<_> = men
        .iter()
        .map(|&i| {
            let p = &w.people[i];
            (p.player.clone(), p.stars, p.camp_stars, p.last_performance, p.mood, p.trust)
        })
        .collect();
    for ((from, stars, camp, last, mood, trust), &i) in taken.into_iter().zip(&to) {
        let p = &mut w.people[i];
        let him = &mut p.player;
        him.attributes = from.attributes;
        him.ceilings = from.ceilings;
        him.original_potential = from.original_potential;
        him.bloom = from.bloom;
        him.longevity = from.longevity;
        him.injury_proneness = from.injury_proneness;
        him.wear = from.wear;
        him.personality = from.personality;
        him.game = from.game;
        him.tend = from.tend;
        him.train = from.train;
        him.craft = from.craft;
        him.prog = from.prog;
        him.learning = from.learning;
        him.slump = from.slump;
        (p.stars, p.camp_stars, p.last_performance, p.mood, p.trust) = (stars, camp, last, mood, trust);
    }
    men.iter().zip(&to).filter(|(a, b)| a != b).count()
}

/// Writes a man's last college season over (`grade_check receiver`): the
/// receiver whose touchdowns alone change (150 targets, 100 catches, 2,100
/// yards on 510 routes, 75 first downs, 4 drops), as open as the average
/// starter, with the season's best receiver award or the Heisman if he is
/// given one. His earlier seasons and awards go. The world is no good for
/// anything but reading a draft afterwards.
pub fn give_receiver(w: &mut crate::world::World, i: usize, touchdowns: u32, award: Option<&'static str>) {
    use crate::positions::Position;
    use crate::world::records::Stat;
    let id = w.people[i].player.id;
    let Some(year) = w.stats.year_index.last().map(|x| x.0) else { return };
    // The FBS's starters at receiver: seven in ten of the routes the 180th
    // busiest man ran, or more.
    let mut routes: Vec<(f64, u32, f64)> = w
        .stats
        .year(year)
        .iter()
        .filter(|r| r.pos == Position::WR && r.division == crate::world::data::Division::FBS)
        .map(|r| (r.get(Stat::Routes), r.id, r.get(Stat::SepSum) / r.get(Stat::Targets).max(1.0)))
        .collect();
    routes.sort_by(|a, b| b.0.same_cmp(&a.0).then(a.1.cmp(&b.1)));
    let full = routes.get(179).or(routes.last()).map_or(0.0, |r| r.0);
    routes.retain(|r| r.0 >= 0.7 * full);
    let starters: Vec<u32> = routes.iter().map(|r| r.1).collect();
    let apart = routes.iter().map(|r| r.2).sum::<f64>() / routes.len().max(1) as f64;
    let rows = w.stats.by_player.get(&id).cloned().unwrap_or_default();
    for k in rows {
        let r = &mut w.stats.seasons[k as usize];
        let mut s = r.s.to_array();
        let last = i32::from(r.year) == year;
        let line = [
            (Stat::Targets, 150.0),
            (Stat::Rec, 100.0),
            (Stat::RecYds, 2100.0),
            (Stat::Routes, 510.0),
            (Stat::RecTd, touchdowns as f32),
            (Stat::SepSum, (150.0 * apart) as f32),
        ];
        for (stat, x) in line {
            s[stat as usize] = if last { x } else { 0.0 };
        }
        if !last {
            s = [0.0; crate::world::records::STAT_COUNT];
        }
        r.s = s.into();
    }
    // On film he gets open and wins the contested balls like the average
    // starter, and his line is worth what such lines came to in the trial
    // worlds, in expected points a route over the typical receiver's.
    use crate::world::grade::formula::M;
    let like = |m: M| w.draft_film.over_typical(&starters, year, Position::WR, m);
    let worth = 0.171 + 2.13 * f64::from(touchdowns) / 510.0;
    let film =
        [(M::ManOpen, like(M::ManOpen), 150.0), (M::Contested, like(M::Contested), 30.0), (M::EpaRoute, worth, 510.0)];
    w.draft_film.make_up(id, year, Position::WR, &film);
    let h = w.stats.honors.entry(id).or_default();
    h.awards.clear();
    h.awards.extend(award.map(|a| (year, a)));
}

pub use crate::world::grade::prices::{Graded, Shipped, Typical};

/// Prices from a folder that holds the four files of `data/draft_grade`
/// (`places.json`, `typical.json` and the two first drafts').
pub fn prices_from(folder: &std::path::Path) -> Shipped {
    crate::world::grade::prices::shipped_from(|name| std::fs::read_to_string(folder.join(name)).expect("a price file"))
}

/// The prices the combined grade ships, or the ones a check is trying.
pub fn draft_prices() -> Shipped {
    (*crate::world::grade::prices::shipped()).clone()
}

/// Try other prices than the shipped ones from here on (None: back to them).
pub fn try_prices(s: Option<Shipped>) {
    *crate::world::grade::prices::TRY.write().expect("one check at a time") = s.map(std::sync::Arc::new);
}

/// The coming draft's class as the prices see it.
pub fn draft_class(w: &crate::world::World) -> Option<Graded> {
    w.draft_film.market.now.clone()
}

/// The combined grade's store as the save writes it, for a check that a
/// reload brings back the same.
pub fn draft_store(w: &crate::world::World) -> &crate::world::grade::Store {
    &w.draft_film
}

/// How much of the season's FBS and FCS dropbacks so far is on the combined
/// grade's film; none without film. Under three quarters the season is read
/// from the stat book.
pub fn draft_film_share(w: &crate::world::World) -> Option<f64> {
    crate::world::grade::season::running_share(w)
}

/// Writes trouble on a man's public record as the game would have
/// (`flag_check`; trial tooling only): what happened (`folk::offfield`'s
/// words, "a DUI"), the games his team gave him or that he was sent off, in
/// the season `ago` seasons back. A man whose December read is a scout's
/// carries it there too. True if he has a season that far back.
pub fn plant_trouble(w: &mut crate::world::World, i: usize, what: &str, games: u8, sent_off: bool, ago: usize) -> bool {
    use crate::player::DevelopmentEvent::{Dismissed, Suspended};
    let on = crate::world::grade::on(w);
    let p = &mut w.people[i];
    let n = p.player.history.len();
    if ago >= n || !p.player.history[n - 1 - ago].level.is_college() {
        return false;
    }
    let was = crate::world::red_flags::points(p);
    let age = p.player.history[n - 1 - ago].age;
    p.note(format!("Off-field trouble at {age}: {what}."));
    if games > 0 {
        let games = crate::world::news::count(games as u32, "game");
        p.note(format!("Suspended {games} by his team at {age} for {what}."));
        p.player.history[n - 1 - ago].events.add(Suspended);
    }
    if sent_off {
        p.note(format!("Dismissed from the team at {age} for {what}."));
        p.player.history[n - 1 - ago].events.add(Dismissed);
    }
    let more = crate::world::red_flags::points(p) - was;
    if !on && let Some(r) = &mut p.cal.draft_read {
        r.grade -= more;
    }
    true
}

/// The film room's yardsticks (`film_check`): a rating of a man in the
/// tape's five bands as it was read before 31 December 2026, on the level's
/// one mark for every position, and as it is read now.
pub fn film_bands(w: &World, i: usize, a: crate::attributes::Attr) -> (usize, usize) {
    use crate::world::scouting::{film::words, usual};
    let p = &w.people[i];
    let r = crate::world::grade::skills::yours(w, i, a);
    let now = words::band_at(usual::stands(w, p, a, r));
    let old = if usual::is_like(a) { now } else { words::band_at((r - words::level_mark(p.stage)) / words::BAND) };
    (old, now)
}

/// Each question his tape can answer for a staff at a level: its name and
/// how far he clears it, on one bar for every position (`bar`) and on the
/// level's own starters'.
pub fn film_questions(
    w: &World,
    i: usize,
    y: crate::world::scouting::usual::Yard,
    bar: f64,
) -> Vec<(&'static str, f64, f64)> {
    use crate::world::scouting::{film::words, usual};
    let p = &w.people[i];
    let (now, r) = (p.player.overall(), |a| p.player.attributes.get(a));
    let mean = |ask: &words::Ask, over: &dyn Fn(crate::attributes::Attr) -> f64| {
        ask.attrs.iter().map(|&a| over(a)).sum::<f64>() / ask.attrs.len().max(1) as f64
    };
    let new = |a| usual::clears(w, y, p, now, a, r(a));
    let old = |a| if usual::is_like(a) { new(a) } else { r(a) - bar };
    words::asks(p.player.position).iter().map(|q| (q.key, mean(q, &old), mean(q, &new))).collect()
}

/// The starters at a position on a level (`norms`), as the yardsticks read
/// them.
pub fn film_starters(w: &World, pool: crate::world::norms::Pool, pos: crate::positions::Position) -> Vec<usize> {
    crate::world::norms::starters_in(w, pool, pos)
}

/// A man's best and worst of what matters at his position, against his own
/// overall (the old way) and beside the men there as good as he is.
pub fn film_best_worst(w: &World, i: usize) -> [(crate::attributes::Attr, crate::attributes::Attr); 2] {
    use crate::attributes::Attr;
    let p = &w.people[i];
    let (pos, now) = (p.player.position, p.player.overall());
    let pick = |over: &dyn Fn(Attr, f64) -> f64| {
        let mut v: Vec<(f64, Attr)> = Attr::ALL
            .iter()
            .map(|&a| (crate::positions::weight(pos, a), a))
            .filter(|x| x.0 > 0.0)
            .map(|(wt, a)| (wt * over(a, p.player.attributes.get(a)), a))
            .collect();
        v.sort_by(|a, b| b.0.same_cmp(&a.0));
        (v[0].1, v[v.len() - 1].1)
    };
    [pick(&|_, r| r - now), pick(&|a, r| crate::world::scouting::usual::beside(w, p, now, a, r))]
}

/// Whether a college man would turn an NFL coach's head at practice, seen
/// as he is: over one mark, and over the FBS's starters at his position.
pub fn film_turns_heads(w: &World, i: usize) -> (bool, bool) {
    use crate::world::scouting::{film::words, usual};
    let p = &w.people[i];
    let r = |a| p.player.attributes.get(a);
    let any = |over: &dyn Fn(crate::attributes::Attr) -> f64| {
        words::asks(p.player.position).iter().flat_map(|q| q.attrs).any(|&a| over(a) >= 1.2)
    };
    let new = |a| usual::stands(w, p, a, r(a));
    let old = |a| if usual::is_like(a) { new(a) } else { (r(a) - words::level_mark(p.stage)) / words::BAND };
    (any(&old), any(&new))
}

/// What a talk is worth (`talk_check`; trial tooling only): one college
/// man, the coach over his room, and both of the coach's readings.
pub struct TalkShare {
    pub coach: Option<usize>,
    pub relationships: f64,
    /// How close the man and the coach are (0-1).
    pub close: f32,
    /// The coach's talk beside an ordinary one of yours (`talk_worth`).
    pub share: f32,
    /// What your own next talk with him weighs.
    pub yours: f32,
    pub looked_after: bool,
}

pub fn talk_share(w: &World, i: usize) -> TalkShare {
    use crate::world::folk::{bonds, talk_worth as tw};
    // Yours by your own staff; any other school's by the man in the seat.
    let p = &w.people[i];
    let coach = tw::coach_of(w, i).or_else(|| {
        let j = p.college?;
        w.programs[j].position_coaches[crate::world::coach::Group::of(p.player.position) as usize]
    });
    let share = tw::share(w, i, coach);
    TalkShare {
        coach,
        relationships: coach.map_or(0.0, |c| w.coaches[c].measured().relationships),
        close: bonds::close(w, w.people[i].player.id, coach),
        share,
        yours: tw::yours(w, w.people[i].player.id),
        looked_after: share > 0.0,
    }
}

/// Makes your next talks with a man ordinary ones, as every talk was before
/// rarity counted (`talk_worth::yours` at 1).
pub fn talk_ordinary(w: &mut World, i: usize) {
    let id = w.people[i].player.id;
    w.folk.bonds.talked.insert(id, w.today);
    w.folk.bonds.sat.remove(&id);
}

/// How his staff reads a move of a one-on-one, as they would tell you.
pub fn talk_move(w: &World, s: &crate::world::folk::scene::Scene, code: u32) -> Option<f32> {
    crate::world::folk::talks::expect_parts(w, s, code).map(|e| e.seen)
}

/// A man's lean to leave as his own day reads it (`stay_read::lean_if`),
/// with his trust and mood moved by a what-if.
pub struct StayLean(crate::world::stay_read::Ctx);

impl StayLean {
    pub fn new(w: &World) -> Self {
        Self(crate::world::stay_read::Ctx::new(w, crate::world::staff::cycle_year(w)))
    }

    pub fn lean(&self, w: &World, i: usize, trust: f32, mood: f32) -> f64 {
        let what = crate::world::stay_read::What { trust, mood, ..Default::default() };
        crate::world::stay_read::lean_if(w, &self.0, i, &what)
    }
}

/// Your men who mean to enter the portal: the man, the lean he goes above
/// on his day, and the meeting he asked for.
pub fn portal_asks(w: &World) -> Vec<(usize, f64, Option<u32>)> {
    w.portal_intents
        .iter()
        .filter_map(|t| {
            let (id, bar) = t.who_bar();
            let i = crate::world::folk::person(w, id)?;
            let s = w
                .folk
                .scenes
                .iter()
                .find(|s| !s.done && s.kind == crate::world::folk::scene::Kind::OneOnOne && s.a == id as u64);
            Some((i, bar, s.map(|s| s.id)))
        })
        .collect()
}
