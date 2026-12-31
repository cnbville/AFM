//! College programs: prestige (topic 7), EA-style program grades (1.6, topic 7),
//! NIL collectives (topic 8), recruiting footprints and pipelines (topic 4).

use crate::same::Same;
use std::collections::HashMap;

use super::data::{self, AcademicTier, CollegeRow, Division};
use super::geo;
use crate::rng::{Rng, clamp};

/// The program grade categories (1.6). NIL and brand exposure are graded
/// separately because one swings fast and the other moves steadily (topic 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum GradeCat {
    Academics,
    ProPipeline,
    PlayingTime,
    Tradition,
    TitleChances,
    CoachPrestige,
    Facilities,
    Nil,
    BrandExposure,
    ConferenceStrength,
    StadiumAtmosphere,
    CampusLife,
}

pub const GRADE_COUNT: usize = 12;

impl GradeCat {
    pub const ALL: [GradeCat; GRADE_COUNT] = [
        GradeCat::Academics,
        GradeCat::ProPipeline,
        GradeCat::PlayingTime,
        GradeCat::Tradition,
        GradeCat::TitleChances,
        GradeCat::CoachPrestige,
        GradeCat::Facilities,
        GradeCat::Nil,
        GradeCat::BrandExposure,
        GradeCat::ConferenceStrength,
        GradeCat::StadiumAtmosphere,
        GradeCat::CampusLife,
    ];

    pub fn name(self) -> &'static str {
        [
            "academics",
            "pro pipeline",
            "playing time",
            "tradition",
            "title chances",
            "coach prestige",
            "facilities",
            "NIL",
            "brand exposure",
            "conference strength",
            "stadium atmosphere",
            "campus life",
        ][self as usize]
    }

    /// How a grade moves each year (topic 7, confirmed split).
    pub fn speed(self) -> GradeSpeed {
        match self {
            GradeCat::TitleChances
            | GradeCat::PlayingTime
            | GradeCat::CoachPrestige
            | GradeCat::Nil
            | GradeCat::ProPipeline => GradeSpeed::Fast,
            GradeCat::ConferenceStrength => GradeSpeed::Realignment,
            _ => GradeSpeed::Steady,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum GradeSpeed {
    /// A little each year.
    Steady,
    /// Follows what just happened: two straight conference titles take title
    /// chances from C- to B+ or higher; a coach leaving drops coach prestige overnight.
    Fast,
    /// Only on realignment, or when several member schools rise or fall.
    Realignment,
}

/// A grade's score 0-100 as an EA-style letter.
pub fn letter(score: f64) -> &'static str {
    const STEPS: [(f64, &str); 12] = [
        (97.0, "A+"),
        (93.0, "A"),
        (90.0, "A-"),
        (87.0, "B+"),
        (83.0, "B"),
        (80.0, "B-"),
        (77.0, "C+"),
        (73.0, "C"),
        (70.0, "C-"),
        (67.0, "D+"),
        (63.0, "D"),
        (60.0, "D-"),
    ];
    STEPS.iter().find(|(min, _)| score >= *min).map_or("F", |s| s.1)
}

/// Moves a grade toward its target for the year.
pub fn move_grade(current: f64, target: f64, speed: GradeSpeed, realigned: bool) -> f64 {
    let share = match speed {
        GradeSpeed::Steady => 0.15,
        GradeSpeed::Fast => 0.8,
        GradeSpeed::Realignment => {
            if realigned {
                1.0
            } else {
                0.05
            }
        }
    };
    current + share * (target - current)
}

/// Why a collective's money is moving, for warnings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum NilTrend {
    Growing,
    Steady,
    /// Donations are falling after losing seasons.
    Falling,
    /// A big booster walked away.
    BoosterLeft,
}

/// A school's booster base and NIL collective (topic 8). Budgets are modeled
/// estimates: no public source gives NIL dollars per school. The boosters
/// give in every era (facilities, the program's standing); their money
/// reaches players as NIL only from July 2021 (dynasty item 11.5).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Collective {
    /// NIL money the program can pay players this offseason, in dollars:
    /// zero before July 2021 (`ncaa::nil_budget`).
    pub budget: f64,
    /// The school's own revenue share inside `budget` (House settlement,
    /// from July 2025; B18): the pot the school pays itself, apart from the
    /// collective's booster money (`ncaa::school_pot`).
    #[serde(default)]
    pub school: f64,
    /// Steady money from the wider booster base.
    pub base: f64,
    /// One big booster's yearly money, if the school has one.
    pub big_booster: Option<f64>,
    pub trend: NilTrend,
    /// How many years in a row it has been drying up (drives warning strength).
    pub drying_years: u32,
    /// Third-party money NIL Go denied that moved into football's revenue
    /// share this money year (the new NIL scheme, item 11), against the
    /// room under the cap (`ncaa::share_room`). Cleared on July 1.
    #[serde(default)]
    pub moved: f64,
    /// Buyouts paid in this money year by the schools that took its
    /// players under a multi-year deal (the new NIL scheme, item 12): next
    /// July's money. Cleared on July 1.
    #[serde(default)]
    pub buyouts: f64,
    /// The part of `school` only players who finished a season here may be
    /// paid from: the college sports law's retention fund
    /// (`sports_act::settle`). Zero without the law.
    #[serde(default)]
    pub retention: f64,
}

impl Collective {
    /// What the booster base gives a year. No national ceiling (the new NIL
    /// scheme, item 1: the old $20M one is gone); its growth slows near the
    /// program's own target instead (`update_collective`).
    pub fn boosters(&self) -> f64 {
        self.base + self.big_booster.unwrap_or(0.0)
    }
}

/// The athletic director (trial 4 topic 4): a person who reads the coach
/// against the roster he was given. Judgement sharpens the read, patience
/// sets how long a bad stretch is tolerated, both 1-20.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct AthleticDirector {
    pub name: String,
    pub judgement: f64,
    pub patience: f64,
    pub since: i32,
    /// A woman (`staff::new_ad`); a man in a file from before the draw.
    #[serde(default)]
    pub she: bool,
}

/// Season record for history.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ProgramSeason {
    pub year: i32,
    pub wins: u32,
    pub losses: u32,
    pub conference_title: bool,
    pub national_title: bool,
    pub coach: Option<usize>,
    pub strength: f64,
    /// Team totals from the match engine; zero games when the stand-in played.
    pub totals: SeasonTotals,
    /// The conference it won that season (lane L20, item 24: conferences
    /// change); none in an older file.
    #[serde(default)]
    pub conference_won: Option<String>,
    /// The conference and division it played that season (programs move);
    /// none in an older file, where today's are the best guess.
    #[serde(default)]
    pub conference: Option<String>,
    #[serde(default)]
    pub division: Option<Division>,
    /// Points scored and allowed in every game, the stand-in's too; none
    /// in an older file (then `totals` has the engine's).
    #[serde(default)]
    pub points: [u32; 2],
    /// Its record read against who it played (`schedule_share`): the share
    /// of its division's programs its results say it would beat on a
    /// neutral field, set at February's book. None in an older file and
    /// before the book; its plain win share stands in.
    #[serde(default)]
    pub share: Option<f64>,
    /// Wins the NCAA vacated from the season (infractions lane IF5): the
    /// games stay played, the wins come off the record.
    #[serde(default)]
    pub vacated: u32,
    /// What its postseason reached (the program's bar, lane PB1): none in
    /// a file from before it, where only the log kept the games.
    #[serde(default)]
    pub post: Post,
    /// Its offense's and defense's reads against what their men should
    /// produce (lane PB5, `staff::side_read`): 0 at their men's level, -1 a
    /// spread under. None before the regular season's book, for a program
    /// with no fit that season, and in an older file.
    #[serde(default)]
    pub sides: Option<[f32; 2]>,
    /// Each position room's growth this year against the men its age at
    /// its level, in the division's spread among the same rooms (lane PB5,
    /// `staff::side_read::rooms`), by `Group`: 0 a room that grew as its
    /// men's age group did, -1 a spread under. None before the regular
    /// season's book and in an older file; a room too small to read is NaN.
    #[serde(default)]
    pub rooms: Option<[f32; super::coach::GROUP_COUNT]>,
}

/// What a college season's postseason reached (the program's bar, lane
/// PB1): a bowl or any game past its conference's own (a playoff game
/// counts), its conference's title game, and the deepest playoff round it
/// played in, counted in rounds from the title game (0 the title game, 1
/// the semifinals, 2 the quarterfinals). A bye's round counts once the team
/// plays the next one. The national title is the season's own flag.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Post {
    pub bowl: bool,
    pub title_game: bool,
    pub playoff: Option<u8>,
    /// A ruling closed its postseason that season (`CollegeSeason::banned`):
    /// no title game, bowl or playoff to reach. False in an older file.
    #[serde(default)]
    pub closed: bool,
}

impl Post {
    /// A postseason game of `kind` played, `from_end` rounds from the title
    /// game for a playoff or title game.
    pub fn played(&mut self, kind: super::schedule::GameKind, from_end: Option<u8>) {
        use super::schedule::GameKind as K;
        match kind {
            K::Regular => {}
            K::ConferenceTitle => self.title_game = true,
            K::Bowl(_) | K::Celebration => self.bowl = true,
            K::Playoff(_) | K::Title => {
                self.bowl = true;
                let r = from_end.unwrap_or(0);
                self.playoff = Some(self.playoff.map_or(r, |x| x.min(r)));
            }
        }
    }
}

/// A team's season totals from its engine games.
#[derive(Clone, Copy, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct SeasonTotals {
    pub games: u32,
    pub points_for: i32,
    pub points_against: i32,
    pub plays: u32,
    pub yards: f64,
    pub pass_yards: f64,
    pub rush_yards: f64,
    pub yards_allowed: f64,
    pub att: u32,
    pub cmp: u32,
    pub carries: u32,
    pub turnovers: u32,
    pub takeaways: u32,
    pub sacks: u32,
    pub sacks_allowed: u32,
    /// Expected points added on offense and allowed on defense, and the
    /// opponents' plays (coach buzz, world item 5).
    pub epa: f64,
    pub epa_allowed: f64,
    pub plays_allowed: u32,
}

impl SeasonTotals {
    pub fn add(&mut self, own: &crate::game::stats::TeamStats, opp: &crate::game::stats::TeamStats) {
        self.games += 1;
        self.points_for += own.points;
        self.points_against += opp.points;
        self.plays += own.plays;
        self.yards += own.yards;
        self.pass_yards += own.pass_yards;
        self.rush_yards += own.rush_yards;
        self.yards_allowed += opp.yards;
        self.att += own.att;
        self.cmp += own.cmp;
        self.carries += own.carries;
        self.turnovers += own.turnovers;
        self.takeaways += opp.turnovers;
        // A team's own line counts the sacks it gave up.
        self.sacks += opp.sacks;
        self.sacks_allowed += own.sacks;
        self.epa += own.epa;
        self.epa_allowed += opp.epa;
        self.plays_allowed += opp.plays;
    }
}

/// The interim named after an in-season firing (`Program::fired_interim`):
/// the man, the season, and the team's wins, losses and expected wins the
/// day he took the games.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FiredInterim {
    pub coach: usize,
    pub season: i32,
    pub wins: u32,
    pub losses: u32,
    pub expected: f64,
}

/// The roster a program under the House limit handed in for a season, the
/// evening before its first game (`under_limit::deadline_day`).
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Submitted {
    /// The season it is for: 0 before the first one.
    pub season: i32,
    /// The men (ids) named as out for the season: they take no place under
    /// the limit and can't play again until the next one.
    pub exempt: Vec<u32>,
    /// The men whose careers an injury ended after it was handed in
    /// (`career_end`): their places open the next season.
    #[serde(default)]
    pub held: Vec<u32>,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Program {
    pub id: usize,
    pub real_name: String,
    pub fictional_name: String,
    pub division: Division,
    pub conference: String,
    pub city: String,
    pub state: usize,
    pub enrollment: u32,
    pub academic_tier: AcademicTier,
    pub stadium: u32,
    /// Prestige parts, each 0-1. Tradition is the name a recruit reads:
    /// half `legacy`, half the results of the last 20 seasons (program
    /// fortunes item 1, [`lived`]).
    pub tradition: f64,
    /// The slow all-time part of the name: the titles and history it held
    /// when the world began, moved by titles and a little by form. 0 in a
    /// file written before program fortunes item 1: it starts from
    /// `tradition` at the next year-end book.
    #[serde(default)]
    pub legacy: f64,
    pub recent: f64,
    pub facilities: f64,
    /// Its rooms and campus (Capital lane C2): the facilities number above
    /// is worked out from them once they live.
    #[serde(default)]
    pub campus: super::capital::rooms::Campus,
    /// Why the program moved: facility projects, boosters, hires (note 15C).
    pub story: Vec<(i32, String)>,
    pub fans: f64,
    /// Overall prestige 0-1, rebuilt yearly from its parts.
    pub prestige: f64,
    /// Prestige when recorded history began.
    pub prestige_start: f64,
    /// Prestige against the best program in its division, 0-1: how big a name
    /// it is at its own level (NDSU in FCS, Alabama in FBS).
    pub prestige_rel: f64,
    /// Seasons with no team (not started yet, dropped or suspended), from
    /// the real history (`college_history.csv`).
    pub dark: Vec<(i32, i32)>,
    /// The world's first season, which every roster starts empty
    /// (`ncaa::roster_limits`); 0 in a file from before 2026-12-27.
    #[serde(default)]
    pub opens: i32,
    /// A new program's build year (SK68): it fields a team that practices
    /// and plays no games.
    #[serde(default)]
    pub build_year: Option<i32>,
    /// The seasons its level keeps it out of the postseason after a move
    /// between levels, the first and the last (`lower::levels::wait`).
    #[serde(default)]
    pub waiting: Option<(i32, i32)>,
    /// Its real past where it differs from today (1984-2025, college
    /// history): first and last season, division (None: no team) and conference.
    pub history: Vec<(i32, i32, Option<Division>, String)>,
    /// Its 2026 division and conference; None for a program that has since
    /// dropped football.
    pub base: Option<(Division, String)>,
    pub grades: [f64; GRADE_COUNT],
    /// What the commitments it holds add to its brand exposure grade now,
    /// in grade points (GR44, `following::day`): already in `grades`.
    #[serde(default)]
    pub brand_lift: f64,
    /// Last year's grades, for the trend arrows.
    pub last_grades: [f64; GRADE_COUNT],
    /// Grades at the end of each recorded year.
    pub grade_history: Vec<(i32, [f64; GRADE_COUNT])>,
    /// Prestige at the end of each recorded year.
    pub prestige_history: Vec<(i32, f64)>,
    pub collective: Collective,
    /// How well the staff knows each state, 0-1 (topic 4).
    #[serde(with = "serde_big_array::BigArray")]
    pub footprint: [f64; 51],
    /// Pipelines per state, 0-1: grown only by impact, fading slowly.
    #[serde(with = "serde_big_array::BigArray")]
    pub pipeline: [f64; 51],
    /// Last year a signee from each state made an impact.
    #[serde(with = "serde_big_array::BigArray")]
    pub pipeline_last_impact: [i32; 51],
    /// Pipelines to single high schools and to recruiting areas (a Detroit
    /// high school, the Tampa area), 0-1, with the last impact year (note 4).
    pub hs_pipeline: HashMap<usize, (f64, i32)>,
    pub area_pipeline: HashMap<usize, (f64, i32)>,
    pub head_coach: Option<usize>,
    /// The athletic director, who judges and fires the head coach (trial 4 topic 4).
    pub ad: Option<AthleticDirector>,
    /// Who coaches the team's remaining games when that is not the head
    /// coach: an interim after a firing or departure, or a retiring coach
    /// who stays through his team's last game (part B 38, 45).
    pub sideline: Option<usize>,
    /// A summer exit's interim head coach, named before the season, whom the
    /// athletic director decides on when the head search comes due, as he
    /// does on yours (`staff::interim::ai_review`). None once he has decided,
    /// once a head coach is hired, or for any other interim.
    #[serde(default)]
    pub summer_interim: Option<usize>,
    /// An in-season firing's interim head coach, with the record the team
    /// had the day he took over, so the athletic director reads his own
    /// games when the head search comes due (`staff::interim::ai_review`).
    /// None once he has decided, once a head coach is hired, or for any
    /// other interim.
    #[serde(default)]
    pub fired_interim: Option<FiredInterim>,
    /// The season the head coach last changed (fired, retired or left).
    pub hc_changed: i32,
    /// Recruiting class scores by signing year, on the services' points
    /// (`class_rank::score`: a top class about 330, a typical FBS one 190).
    pub class_scores: Vec<(i32, f64)>,
    pub oc: Option<usize>,
    pub dc: Option<usize>,
    /// Position coaches by group (note 5).
    pub position_coaches: [Option<usize>; super::coach::GROUP_COUNT],
    pub roster: Vec<usize>,
    /// The roster it handed in under its limit (`Submitted`).
    #[serde(default)]
    pub submitted: Submitted,
    pub seasons: Vec<ProgramSeason>,
    /// National titles at any level: the real ones from before the world
    /// began, then the world's own.
    pub titles: u32,
    /// The real national titles won before the world began, by the level
    /// they were won at (`Division as usize`; minor bug 295). Older files: none.
    #[serde(default)]
    pub titles_before: [u32; data::DIVISION_COUNT],
    pub conference_titles: u32,
    /// Draft picks by year (round of each pick).
    pub draft_picks: Vec<(i32, u32)>,
    /// The school's own admissions bar, a core GPA, on top of the NCAA floor (note 6).
    pub admissions_bar: f64,
    /// Exceptions a strict school can make per class for a player it believes
    /// will grow out of his grades (note 6).
    pub special_admits: u32,
    /// Era rules and the NCAA: a rogue booster, penalties, the yearly record
    /// (dynasty items 11.4-11.6).
    pub era: super::ncaa::ProgramEra,
    /// School single-season records (A40): passing, rushing and receiving
    /// yards and sacks, with the holder's name and year, from the games played
    /// on the engine.
    pub season_records: [Option<SeasonRecord>; 4],
    /// The systems it runs and how well its players know them (S3, S5).
    pub installed: super::systems::Installed,
    /// What its games have shown (plays and tactics topics 5.1 and 7.7):
    /// this season's tape, and last season's at less weight.
    pub film: crate::game::Film,
    /// Section 6: the support staff's heads, the room's mood (-1 to 1) and
    /// its captains: last year's who are back until it names this year's.
    pub support: super::people::Support,
    pub team_mood: f32,
    pub captains: Vec<usize>,
    /// The last season it named captains for (`folk::captain::vote_day`).
    #[serde(default)]
    pub captains_for: i32,
    /// What the open stories about it say to a recruit this week (update 2,
    /// S4): rivals' material from a scandal or a hot seat, the lift of a
    /// rising program's story. Small, read by every recruit's appeal.
    #[serde(default)]
    pub story_push: f32,
    /// What its last pro days drew (SK20): head coaches and GMs at your pro
    /// day sell the path to the league. Appeal points, up to 0.03.
    #[serde(default)]
    pub pro_day: f32,
    /// Its developer record by position group (developer's loop lane DL9,
    /// `world/developer.rs`): its picks from at or under its level's star
    /// line in ten drafts, read against its division's typical program (0
    /// typical), in `coach::Group` order. Recruits read it in the
    /// development part of its appeal.
    #[serde(default)]
    pub developer: [f32; super::coach::GROUP_COUNT],
    /// The room a recruit joins by position group (recruit weights lane
    /// RW1, `world/room_read.rs`): its position coach there and its
    /// coordinator on that side, each on his own record against the
    /// typical man in that job at its level, -1 to 1 (0 typical), in
    /// `coach::Group` order. Recruits and transfers read it in the
    /// development part of its appeal.
    #[serde(default)]
    pub room: [f32; super::coach::GROUP_COUNT],
    /// Its pro pipeline and its head coach as a recruit reads them, each a
    /// gap against the level's typical program from -1 to 1 (recruit
    /// weights lane RW2, `dev_gap`), read after each season, the day after
    /// each draft and when its head coach comes or goes.
    #[serde(default)]
    pub dev_gap: [f32; 2],
}

/// A school single-season record (A40).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct SeasonRecord {
    pub value: f64,
    pub holder: String,
    pub year: i32,
}

/// The stats a school keeps single-season records for (A40), and the least a
/// mark must be to count as a record worth chasing (proposed, not confirmed).
pub const RECORD_STATS: [(&str, f64); 4] =
    [("passing yards", 2500.0), ("rushing yards", 1000.0), ("receiving yards", 900.0), ("sacks", 8.0)];

/// Admissions bars of academically strict Division I programs (proposed, not confirmed:
/// schools don't publish football admission floors; these follow their
/// reputations). Every other one sits at the NCAA floor.
const STRICT_ADMISSIONS: [(&str, f64); 33] = [
    ("Stanford", 3.6),
    ("Northwestern", 3.5),
    ("Duke", 3.4),
    ("Vanderbilt", 3.4),
    ("Rice", 3.4),
    ("Notre Dame", 3.4),
    ("California", 3.2),
    ("UCLA", 3.2),
    ("Tulane", 3.2),
    ("Virginia", 3.1),
    ("Wake Forest", 3.1),
    ("Michigan", 3.0),
    ("Georgia Tech", 3.0),
    ("Boston College", 3.0),
    ("USC", 3.0),
    ("North Carolina", 2.9),
    ("SMU", 2.9),
    ("Air Force", 3.0),
    ("Army", 3.0),
    ("Navy", 3.0),
    ("William & Mary", 3.2),
    ("Richmond", 3.0),
    ("Colgate", 3.2),
    ("Lehigh", 3.2),
    ("Bucknell", 3.3),
    ("Georgetown", 3.3),
    // Without a team today (`college_candidates.csv`): what they would ask
    // of one.
    ("UC San Diego", 3.2),
    ("UC Santa Barbara", 3.2),
    ("UC Irvine", 3.2),
    ("Binghamton", 3.1),
    ("UC Riverside", 3.0),
    ("Santa Clara", 3.0),
    ("George Washington", 3.0),
];

/// Division III's own bars above `D3_BAR`, by the schools' standing: the
/// NCAA sets no academic line there, so each school's admissions office
/// does, and the most selective ones hold athletes close to it (proposed,
/// not confirmed, like the list above).
const D3_ADMISSIONS: [(&str, f64); 77] = [
    ("MIT", 3.7),
    ("Chicago", 3.6),
    ("Johns Hopkins", 3.6),
    ("WashU", 3.6),
    ("Carnegie Mellon", 3.6),
    ("Pomona-Pitzer", 3.6),
    ("Claremont-Mudd-Scripps", 3.5),
    ("Amherst", 3.4),
    ("Bates", 3.4),
    ("Bowdoin", 3.4),
    ("Colby", 3.4),
    ("Hamilton", 3.4),
    ("Middlebury", 3.4),
    ("Trinity (CT)", 3.4),
    ("Tufts", 3.4),
    ("Wesleyan (CT)", 3.4),
    ("Williams", 3.4),
    ("Case Western Reserve", 3.4),
    ("Rochester", 3.4),
    ("Rose-Hulman", 3.4),
    ("Washington and Lee", 3.4),
    ("RPI", 3.3),
    ("WPI", 3.3),
    ("Macalester", 3.3),
    ("Grinnell", 3.3),
    ("Carleton", 3.2),
    ("Oberlin", 3.2),
    ("Kenyon", 3.2),
    ("Denison", 3.2),
    ("Trinity (TX)", 3.2),
    ("Chapman", 3.2),
    ("Coast Guard", 3.2),
    ("St. Olaf", 3.1),
    ("Rhodes", 3.1),
    ("Centre", 3.1),
    ("Sewanee", 3.1),
    ("Wheaton (IL)", 3.1),
    ("TCNJ", 3.1),
    ("Merchant Marine", 3.1),
    ("Franklin & Marshall", 3.0),
    ("Dickinson", 3.0),
    ("Gettysburg", 3.0),
    ("Muhlenberg", 3.0),
    ("Union (NY)", 3.0),
    ("Hobart", 3.0),
    ("DePauw", 3.0),
    ("Wabash", 3.0),
    ("Southwestern (TX)", 3.0),
    ("Lawrence", 3.0),
    ("Kalamazoo", 3.0),
    ("Illinois Wesleyan", 3.0),
    ("Wooster", 3.0),
    ("St. Lawrence", 3.0),
    ("Grove City", 3.0),
    ("Puget Sound", 2.9),
    ("Willamette", 2.9),
    ("Gustavus Adolphus", 2.9),
    ("Ithaca", 2.9),
    ("Catholic", 2.9),
    ("Saint John's (MN)", 2.8),
    ("Hampden-Sydney", 2.8),
    ("Randolph-Macon", 2.8),
    ("Christopher Newport", 2.8),
    ("Wisconsin-La Crosse", 2.8),
    // Without a team today, as above.
    ("Caltech", 3.8),
    ("NYU", 3.6),
    ("Emory", 3.6),
    ("Brandeis", 3.4),
    ("Vassar", 3.4),
    ("Colorado College", 3.4),
    ("Babson", 3.3),
    ("Stevens", 3.3),
    ("Skidmore", 3.2),
    ("Whitman", 3.1),
    ("UC Santa Cruz", 3.1),
    ("Emerson", 3.0),
    ("SUNY Geneseo", 3.0),
];

/// What an ordinary Division III school asks: these colleges take most who
/// apply, and few below a C+ average. Proposed, not confirmed.
const D3_BAR: f64 = 2.5;

/// What an NAIA school asks, its association's own floor. Proposed, not
/// confirmed.
const NAIA_BAR: f64 = 2.0;

/// The core GPA no school with a bar of its own bends below, a C average:
/// under it a boy needs a prep year or a junior college first.
const LEAST_ADMITTED: f64 = 2.0;

/// A school's own admissions bar, a core GPA, and the exceptions a class.
/// Division II and the rest of Division I sit at the NCAA's line, and the
/// junior colleges take anyone.
pub(crate) fn admissions(division: Division, conference: &str, name: &str) -> (f64, u32) {
    let of = |list: &[(&str, f64)]| list.iter().find(|(n, _)| *n == name).map(|x| x.1);
    match division {
        Division::D3 => (of(&D3_ADMISSIONS).unwrap_or(D3_BAR), 3),
        Division::NAIA => (NAIA_BAR, 0),
        _ if conference == "Ivy" => (3.5, 2),
        _ => of(&STRICT_ADMISSIONS).map_or((0.0, 0), |bar| (bar, 3)),
    }
}

/// How a school's admissions office answers a transcript.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Admit {
    /// He clears the bar.
    Clean,
    /// Under it, one of the class's exceptions (`Program::special_admits`).
    Special,
    /// Under it, and no exception reaches him.
    No,
}

/// A file from before Division III and the NAIA had admissions bars gets
/// them, and the strict ones their national reach. A selective college that
/// has never had a team reads today's bar too (`new_teams::college` asks).
pub(crate) fn admissions_after_load(w: &mut super::World) {
    let (overflow, year) = (w.overflow, w.year);
    for p in w.programs.iter_mut() {
        let bars = admissions(p.division, &p.conference, &p.real_name);
        let none = p.admissions_bar <= 0.0 && matches!(p.division, Division::D3 | Division::NAIA);
        let no_team = p.seasons.is_empty() && !p.plays(year) && p.admissions_bar < bars.0;
        if none || no_team {
            (p.admissions_bar, p.special_admits) = bars;
            rebuild_footprint(p, &overflow, year);
        }
    }
}

/// The colleges that dropped football before 2026 each had 8,000 students in
/// a file from before their real numbers were read.
pub(crate) fn students_after_load(w: &mut super::World) {
    for c in data::DROPPED_COLLEGES.iter() {
        if let Some(p) = w.programs.iter_mut().find(|p| p.real_name == c.name && p.enrollment == 8_000) {
            p.enrollment = c.enrollment;
        }
    }
}

/// A school at a new level (`lower::levels::settle`): its admissions bar is
/// the level's, and it recruits as the level does.
pub(crate) fn new_level(p: &mut Program, overflow: &[f64; 51], year: i32) {
    (p.admissions_bar, p.special_admits) = admissions(p.division, &p.conference, &p.real_name);
    rebuild_footprint(p, overflow, year);
}

impl Program {
    /// Whether the school itself takes a boy with this core GPA, on top of
    /// the NCAA's own line (`recruiting::ncaa_tier`).
    pub fn admits(&self, gpa: f64) -> Admit {
        if gpa >= self.admissions_bar {
            Admit::Clean
        } else if self.special_admits > 0 && gpa >= LEAST_ADMITTED {
            Admit::Special
        } else {
            Admit::No
        }
    }

    /// Whether the program fields a team in `year`: a program that had not
    /// started football yet, or had dropped or suspended it, does not.
    pub fn plays(&self, year: i32) -> bool {
        !self.dark.iter().any(|&(a, b)| (a..=b).contains(&year))
    }

    /// Whether it plays this season in the years after a move between
    /// levels, which its new level plays without a postseason.
    pub fn in_transition(&self, season: i32) -> bool {
        self.waiting.is_some_and(|(a, b)| (a..=b).contains(&season))
    }

    /// Whether the postseason is closed to it: a ruling, or the years after
    /// a move between levels.
    pub fn shut_out(&self, season: i32) -> bool {
        self.era.banned(season) || self.in_transition(season)
    }

    /// Whether it plays games this season: it fields a team and isn't in
    /// its build year (SK68).
    pub fn fields_games(&self, year: i32) -> bool {
        self.plays(year) && self.build_year != Some(year)
    }

    /// The seats its crowds are read from: the stadium, capped by the level
    /// it plays at now (a Division II school in a 17,000-seat city stadium
    /// draws like a Division II school).
    pub fn crowd_seats(&self) -> u32 {
        self.stadium.min(match self.division {
            Division::FBS => 110_000,
            Division::FCS => 25_000,
            _ => 10_000,
        })
    }

    /// Its real division and conference in a season (college history):
    /// None when it fielded no team. Seasons before the history starts read
    /// as its first year; from 2026 on its own row stands, and the world's
    /// own changes take over after that.
    pub fn real_status(&self, season: i32) -> Option<(Division, String)> {
        let s = season.max(data::HISTORY_FIRST);
        match self.history.iter().find(|h| (h.0..=h.1).contains(&s)) {
            Some(h) => h.2.map(|d| (d, h.3.clone())),
            None => self.base.clone(),
        }
    }

    /// Fills its real past from the college history and the seasons it
    /// fielded no team.
    pub fn set_history(&mut self, dropped: bool) {
        self.history = data::COLLEGE_HISTORY
            .iter()
            .filter(|h| h.name == self.real_name)
            .map(|h| (h.first, h.last, h.division, h.conference.clone()))
            .collect();
        if dropped {
            self.base = None;
        }
        self.dark.clear();
        let mut open: Option<i32> = None;
        for y in data::HISTORY_FIRST..=data::HISTORY_LAST + 1 {
            let dark = self.real_status(y).is_none();
            match (dark, open) {
                (true, None) => open = Some(if y == data::HISTORY_FIRST { i32::MIN } else { y }),
                (false, Some(a)) => {
                    self.dark.push((a, y - 1));
                    open = None;
                }
                _ => {}
            }
        }
        if let Some(a) = open {
            self.dark.push((a, i32::MAX));
        }
    }

    pub fn name(&self, mode: super::names::NameMode) -> &str {
        match mode {
            super::names::NameMode::Real => &self.real_name,
            super::names::NameMode::Fictional => &self.fictional_name,
        }
    }

    /// Power 4 or not: decides TV money and NIL scale.
    pub fn power_four(&self) -> bool {
        matches!(self.conference.as_str(), "SEC" | "Big Ten" | "Big 12" | "ACC") || self.real_name == "Notre Dame"
    }

    /// In a power conference that season, by its era (the Pac-12 until
    /// 2023, the Big East until 2013), or Notre Dame: the top of FBS as
    /// recruits and voters read it.
    pub fn power_conference(&self, year: i32) -> bool {
        self.real_name == "Notre Dame"
            || super::voters::power_conf(&self.conference, year)
            || (year < 1993
                && self.conference == "Independent"
                && MAJOR_INDEPENDENTS.contains(&self.real_name.as_str()))
    }
}

/// The major independents of the 1980s (minor bug 311): the FBS
/// independents that went straight into a power conference when the Big
/// East formed in 1991 and the ACC, SEC and Big Ten grew in 1992-93 (Miami
/// won the 1983, 1987 and 1989 titles, Penn State 1982 and 1986, as
/// independents). Until they joined they recruit, raise money and read as a
/// power program (proposed, not confirmed: the ones that joined by 1993).
const MAJOR_INDEPENDENTS: [&str; 11] = [
    "Boston College",
    "Florida State",
    "Miami (FL)",
    "Penn State",
    "Pittsburgh",
    "Rutgers",
    "South Carolina",
    "Syracuse",
    "Temple",
    "Virginia Tech",
    "West Virginia",
];

/// A start with no real record known: an even record.
const NO_START_RECORD: f64 = 0.5;

pub(crate) fn division_scale(d: Division) -> f64 {
    match d {
        Division::FBS => 1.0,
        Division::FCS => 0.45,
        Division::D2 => 0.25,
        Division::NAIA => 0.2,
        Division::D3 => 0.15,
        Division::JUCO => 0.15,
    }
}

/// The crowd a program's name, its last seasons and its stadium draw, 0 to
/// 1. Its fans move toward it each year (`staff::update_programs`).
pub(crate) fn crowd_drawn(p: &Program) -> f64 {
    clamp(0.4 * p.tradition + 0.4 * p.recent + 0.2 * (p.crowd_seats() as f64 / 110_000.0).sqrt(), 0.0, 1.0)
}

/// A season's mark on a program's name, 0 to about 1.45: its level's scale
/// times 0.2 + 0.8 × its share, + 0.15 a conference title, + 0.3 a
/// national title. The share is its record read against who it played
/// (`schedule_share`, Cain 2026-12-09): an 11-1 in a weak conference marks
/// the name less than an 11-1 in a strong one. The same score moves
/// `recent` and the lived half of `tradition`.
pub(crate) fn season_score(d: Division, share: f64, conference_title: bool, national_title: bool) -> f64 {
    division_scale(d)
        * (0.2 + 0.8 * share + if conference_title { 0.15 } else { 0.0 } + if national_title { 0.3 } else { 0.0 })
}

/// A recorded season's share: its record read against who it played, or
/// its plain win share in an older file.
pub fn season_share(s: &ProgramSeason) -> f64 {
    s.share.unwrap_or(s.wins as f64 / (s.wins + s.losses).max(1) as f64)
}

/// Seasons the lived half of the name reads (program fortunes item 1).
pub const LIVED_SEASONS: i32 = 20;
/// A season's weight in the lived half halves in this many seasons.
pub const LIVED_HALF_LIFE: f64 = 7.0;
/// The lived half's share of the name.
pub const LIVED_SHARE: f64 = 0.5;

/// The lived half of a program's name in `year` (program fortunes item 1,
/// Cain 2026-11-24): the season scores of its last 20 seasons, `year`'s
/// first, each weighing half as much seven seasons on, each season's share
/// read against who it played (`season_share`). `now` is `year`'s own
/// score when its book isn't closed yet. A season with no record (the
/// spin-up years, a season with no team) reads the program's all-time
/// part, so the name doesn't jump when recorded history begins.
pub fn lived(p: &Program, year: i32, now: Option<f64>) -> f64 {
    let (mut sum, mut weights) = (0.0, 0.0);
    for k in 0..LIVED_SEASONS {
        let y = year - k;
        let weight = 0.5f64.same_powf(k as f64 / LIVED_HALF_LIFE);
        let score = match now.filter(|_| k == 0) {
            Some(s) => s,
            None => {
                p.seasons.iter().rev().find(|s| s.year == y).filter(|s| s.wins + s.losses > 0).map_or(p.legacy, |s| {
                    season_score(
                        s.division.unwrap_or(p.division),
                        season_share(s),
                        s.conference_title,
                        s.national_title,
                    )
                })
            }
        };
        sum += weight * score;
        weights += weight;
    }
    sum / weights
}

/// Builds a program from its real row as it stood in `season`. Prestige
/// parts are seeded from real history: the titles won before that season
/// at every level, its record in the five seasons before, its seats that
/// season, conference and academics.
pub fn program_from_row(id: usize, row: &CollegeRow, season: i32, seed: u32, rng: &mut Rng) -> Program {
    let state = geo::state_index(&row.state).unwrap_or(0);
    // A shared or oversized stadium (Winston-Salem State plays in a 17,000-seat
    // city stadium) says little about a small program's crowds: cap by level.
    // The real seats are kept (a school that moves up plays in them: UCF's
    // Citrus Bowl seats were there in its Division II years, A4); what its crowds
    // can be read from is capped by the level it plays at (`crowd_seats`).
    // Its real seats in the season it starts (minor bug 296): James
    // Madison's 12,500 in 1984, not today's 24,877.
    let seats = data::real_seats(&row.name, season).or(row.stadium_capacity).unwrap_or(match row.division {
        Division::FBS => 30000,
        Division::FCS => 12000,
        _ => 4000,
    });
    let stadium = seats.min(match row.division {
        Division::FBS => 110_000,
        Division::FCS => 25_000,
        _ => 10_000,
    });
    let scale = division_scale(row.division);
    // A power program in the season it starts (minor bug 311): the Pac-10,
    // Big Eight and Southwest Conference of 1984 and its major independents
    // too, not only today's four.
    let p4 = row.name == "Notre Dame"
        || super::voters::power_conf(&row.conference, season)
        || (season < 1993 && row.conference == "Independent" && MAJOR_INDEPENDENTS.contains(&row.name.as_str()));
    // Tradition counts the real titles won before it starts, at every level
    // (minor bug 295): a title won below its level counts by that level's
    // weight, one above it as one of its own (proposed, not confirmed).
    let before = data::titles_before(&row.name, season);
    let titles: f64 =
        Division::ALL.iter().map(|&d| before[d as usize] as f64 * (division_scale(d) / scale).min(1.0)).sum();
    let tradition =
        clamp(scale * (0.25 + 0.12 * titles.sqrt() + if p4 { 0.25 } else { 0.0 }) + rng.normal(0.0, 0.05), 0.02, 1.0);
    // Recent form is its real record over the five seasons before it starts
    // (minor bug 294: 1979-83 for a 1984 start). A world that takes over in
    // 2026 reads the 2021-25 record; with no record known, an even 0.5 (the
    // known 1979-83 records average 0.50-0.52 at every level).
    let win = data::start_record(&row.name, season).unwrap_or(if season > data::HISTORY_LAST {
        row.last_5yr_win_pct.unwrap_or(0.45)
    } else {
        NO_START_RECORD
    });
    // The same scale the yearly update uses, so nobody drifts just from the start.
    let recent = clamp(scale * (0.2 + 0.8 * win), 0.02, 1.0);
    let stadium_share = clamp((stadium as f64 / 110_000.0).sqrt(), 0.05, 1.0);
    let facilities =
        clamp(scale * (0.3 + 0.5 * stadium_share + if p4 { 0.2 } else { 0.0 }) + rng.normal(0.0, 0.05), 0.02, 1.0);
    let fans = clamp(0.2 * scale + 0.8 * stadium_share * scale.sqrt(), 0.02, 1.0);
    // Modeled NIL: P4 budgets run to tens of millions, Group of 5 to a few
    // million, FCS and D2 far less. A minority of schools have one big booster.
    let base = nil_target(row.division, p4, fans, recent) * rng.log_normal(0.25);
    let big_booster = if rng.chance(if p4 { 0.3 } else { 0.08 }) { Some(base * rng.range(0.2, 0.8)) } else { None };
    let mut p = Program {
        id,
        real_name: row.name.clone(),
        fictional_name: super::names::fictional_program_name(&row.city, id, seed),
        division: row.division,
        conference: row.conference.clone(),
        city: row.city.clone(),
        state,
        enrollment: row.enrollment,
        academic_tier: row.academic_tier,
        stadium: seats,
        tradition,
        legacy: tradition,
        recent,
        facilities,
        campus: Default::default(),
        story: Vec::new(),
        fans,
        prestige: 0.0,
        prestige_start: 0.0,
        prestige_rel: 0.5,
        dark: Vec::new(),
        opens: 0,
        waiting: None,
        build_year: None,
        history: Vec::new(),
        base: Some((row.division, row.conference.clone())),
        season_records: [None, None, None, None],
        grades: [70.0; GRADE_COUNT],
        brand_lift: 0.0,
        last_grades: [70.0; GRADE_COUNT],
        grade_history: Vec::new(),
        prestige_history: Vec::new(),
        collective: Collective {
            // Set each year from the era (`ncaa::nil_budget`); the world starts before NIL.
            budget: 0.0,
            school: 0.0,
            base,
            big_booster,
            trend: NilTrend::Steady,
            drying_years: 0,
            moved: 0.0,
            buyouts: 0.0,
            retention: 0.0,
        },
        footprint: [0.0; 51],
        pipeline: [0.0; 51],
        pipeline_last_impact: [i32::MIN / 2; 51],
        hs_pipeline: HashMap::new(),
        area_pipeline: HashMap::new(),
        head_coach: None,
        ad: None,
        sideline: None,
        summer_interim: None,
        fired_interim: None,
        hc_changed: i32::MIN,
        class_scores: Vec::new(),
        oc: None,
        dc: None,
        position_coaches: [None; super::coach::GROUP_COUNT],
        roster: Vec::new(),
        submitted: Default::default(),
        seasons: Vec::new(),
        titles: before.iter().sum(),
        titles_before: before,
        conference_titles: 0,
        draft_picks: Vec::new(),
        admissions_bar: admissions(row.division, &row.conference, &row.name).0,
        special_admits: admissions(row.division, &row.conference, &row.name).1,
        era: Default::default(),
        installed: Default::default(),
        film: Default::default(),
        support: Default::default(),
        team_mood: 0.0,
        captains: Vec::new(),
        captains_for: 0,
        story_push: 0.0,
        pro_day: 0.0,
        developer: [0.0; super::coach::GROUP_COUNT],
        room: [0.0; super::coach::GROUP_COUNT],
        dev_gap: [0.0; 2],
    };
    p.prestige = prestige_of(&p, 10.0, 0.5);
    p
}

/// What a booster base can raise a year (modeled; no public per-school figures).
/// Power 4 budgets run to tens of millions, Group of 5 to a few million, FCS
/// and D2 far less.
pub fn nil_target(d: Division, p4: bool, fans: f64, recent: f64) -> f64 {
    match d {
        Division::FBS if p4 => 4.0e6 + 14.0e6 * fans * recent.max(0.3),
        Division::FBS => 0.6e6 + 2.5e6 * fans,
        Division::FCS => 0.08e6 + 0.5e6 * fans,
        _ => 0.02e6 + 0.1e6 * fans,
    }
}

/// The third-party pot's 2026 refit (the new NIL scheme, item 1, Cain
/// 2026-11-15): from 2026 a Power 4 program's NIL pot is its boosters plus
/// the school's marketing partners, the deals its brand brings in. Its
/// size in 2026 dollars follows the fan base on a curve that saturates at
/// the top: [`POT_TOP`] × σ((fans − [`POT_MID`]) / [`POT_SPREAD`]), a
/// little more after winning (0.75 + 0.35 × recent form). Real 2026
/// (The Athletic's roster estimates less football's $16.2M revenue
/// share): SEC $17-22M on average, the Big Ten $11-15M, the ACC $5-9M,
/// the Big 12 $2-6M, the richest $30-38M. Each program keeps its own
/// place against its donor base's target (a rich base), so the lift is the
/// refit target over the old one, and it lifts the wider base only: one
/// big booster's money is his own (`third_party`). Sizes proposed, not
/// confirmed, fitted on seed 41.
///
/// The Group of 5's pot from 2026 is [`G5_POT`] of its booster base (the
/// 2b fit, a proxy decision for Cain 2026-11-18: realism over item 1's
/// sizes): outside the Power 4 third-party deals are small change, the
/// College Sports Commission's non-Power 4 medians about $1,500 a player
/// against $16-31K of revenue share. A big booster's money stays his own.
/// 1 before 2026 and below FBS.
pub fn nil_lift(p: &Program, year: i32) -> f64 {
    if year < 2026 || p.division != Division::FBS {
        return 1.0;
    }
    if !p.power_four() {
        return G5_POT;
    }
    let refit = POT_TOP / (1.0 + (-(p.fans - POT_MID) / POT_SPREAD).same_exp()) * (0.75 + 0.35 * p.recent);
    refit / nil_target(p.division, true, p.fans, p.recent).max(1.0)
}

/// The refit pot's top, middle and spread in fans (`nil_lift`). On seed 41
/// in 2026 (`nil_scheme pots`): SEC $16.4M on average, the Big Ten $11.7M,
/// the ACC $8.9M, the Big 12 $2.9M, the richest $38.2M (Georgia); whole
/// budgets SEC $32.5M, Big Ten $27.9M, ACC $25.1M, Big 12 $19.1M, Georgia
/// $54.4M (agreed targets in the new NIL scheme, item 1: SEC $17-22M, Big
/// Ten $11-15M, ACC $5-9M, Big 12 $2-6M, the richest $30-38M). At $32M the
/// richest budgets ran past The Athletic's top seven ($40-54M).
pub const POT_TOP: f64 = 30.0e6;
/// The Group of 5's booster base kept from 2026 (`nil_lift`): on the seed 1
/// world its pots went from a median $1.6M to about $110K.
pub const G5_POT: f64 = 0.07;
pub const POT_MID: f64 = 0.83;
pub const POT_SPREAD: f64 = 0.12;

/// A program's third-party NIL money for a year before the market's scale
/// (`ncaa::nil_market`): its booster base, lifted from 2026 by the
/// marketing partners (`nil_lift`), and a big booster's own money.
pub fn third_party(p: &Program, year: i32) -> f64 {
    p.collective.base * nil_lift(p, year) + p.collective.big_booster.unwrap_or(0.0)
}

/// Overall prestige from its parts (topic 7). Recent results count most.
pub fn prestige_of(p: &Program, coach_rep: f64, conference: f64) -> f64 {
    // Booster money counts in every era: before NIL it built facilities and
    // paid the staff; revenue sharing, about equal across a level, doesn't.
    let nil_share = clamp((p.collective.boosters() / 25.0e6).sqrt(), 0.0, 1.0);
    clamp(
        0.15 * p.tradition
            + 0.3 * p.recent
            + 0.12 * clamp(coach_rep / 20.0, 0.0, 1.0) * division_scale(p.division).sqrt()
            + 0.12 * p.facilities
            + 0.11 * nil_share
            + 0.12 * p.fans
            + 0.08 * conference,
        0.0,
        1.0,
    )
}

/// Rebuilds the footprint: the home region plus wider reach for bigger
/// brands, plus pipelines, plus overflow regions: every FBS and FCS staff
/// recruits talent-rich states where the big schools can't take everyone
/// (the MAC in Florida and Georgia, note 4; the Big Ten in Florida, Georgia
/// and Texas).
pub fn rebuild_footprint(p: &mut Program, overflow: &[f64; 51], year: i32) {
    let national_reach = national_reach(p);
    // An academic name or an academy reads the whole country alike for the
    // students it can admit (minor bug 256): the pool is national, not the
    // talent-rich states' spare players.
    let academic = ACADEMIC_NATIONAL * academic_reach(p);
    let overflow_reach = match p.division {
        Division::FBS if p.power_conference(year) => SPILL_POWER,
        Division::FBS => SPILL_FBS,
        Division::FCS => SPILL_FCS,
        _ => 0.0,
    };
    let miles = campus_miles(p);
    let local = region(p);
    for s in 0..51 {
        let national = (0.35 * national_reach * (NATIONAL_FLOOR + (1.0 - NATIONAL_FLOOR) * overflow[s])).max(academic);
        let spill = overflow_reach * overflow[s] * (1.0 - miles[s] / SPILL_MILES).max(0.0);
        p.footprint[s] = clamp(local[s].max(national).max(spill) + 0.6 * p.pipeline[s], 0.0, 1.0);
    }
}

/// How far past its region a level recruits, 0-1 (minor bug 246): the
/// country for FBS's national names, a little at FCS, junior colleges as
/// before, almost nothing below.
pub fn national_reach(p: &Program) -> f64 {
    let rel = p.prestige_rel;
    match p.division {
        Division::FBS => clamp((rel - NATIONAL_FROM) / (1.0 - NATIONAL_FROM), 0.0, 1.0).same_powi(2),
        Division::FCS => 0.3 * clamp((rel - NATIONAL_FROM) / (1.0 - NATIONAL_FROM), 0.0, 1.0).same_powi(2),
        Division::JUCO => 0.36 * rel.same_powi(3),
        Division::D2 | Division::NAIA => 0.01 * rel.same_powi(3),
        Division::D3 => 0.005 * rel.same_powi(3),
    }
}

/// The service academies: every recruit is nominated from his own
/// congressional district, so they draw from the whole country.
pub const SERVICE_ACADEMIES: [&str; 3] = ["Army", "Navy", "Air Force"];

/// The federal academies that play in Division III. The country pays for
/// them as it does for Army and sets their size by law.
pub const SMALL_ACADEMIES: [&str; 2] = ["Coast Guard", "Merchant Marine"];

/// How far a school reads the country for recruits who clear its own
/// admissions bar, 0-1 (minor bug 256): the service academies all of it,
/// a strict academic school by its bar, from nothing at
/// `ACADEMIC_REACH_FROM` to all of it at Stanford's 3.6 (Northwestern and
/// the Ivies 0.88, Duke, Vanderbilt, Rice and Notre Dame 0.75, California,
/// UCLA and Tulane 0.5, Michigan and Boston College 0.25). Their staffs
/// work a national list of players they can admit, since few near them
/// qualify. Before, the footprint read only prestige, the region and the
/// overflow states, so real players from 500 miles or more against the
/// world's (seed 64) ran Army 77% against 24, Navy 58 against 15, Stanford
/// 65 against 32, Boston College 59 against 34 and Duke 39 against 19
/// (2025 rosters). Proposed, not confirmed.
pub fn academic_reach(p: &Program) -> f64 {
    if SERVICE_ACADEMIES.contains(&p.real_name.as_str()) {
        return 1.0;
    }
    if p.admissions_bar <= 0.0 {
        return 0.0;
    }
    clamp((p.admissions_bar - ACADEMIC_REACH_FROM) / (3.6 - ACADEMIC_REACH_FROM), 0.0, 1.0)
}

/// The admissions bar a national academic reach starts from (minor bug
/// 256). Proposed, not confirmed.
pub const ACADEMIC_REACH_FROM: f64 = 2.8;
/// The footprint a full academic reach gives in every state (minor bug
/// 256), the size of the biggest brand's national reach in the talent-rich
/// states. Proposed, not confirmed.
pub const ACADEMIC_NATIONAL: f64 = 0.35;

/// A national brand recruits everywhere; a small school knows its own area.
/// Reach follows how big a name it is at its own level.
fn level_reach(d: Division) -> f64 {
    match d {
        Division::FBS => 1.0,
        Division::FCS => 0.55,
        Division::D2 => 0.3,
        Division::NAIA => 0.3,
        Division::D3 => 0.25,
        Division::JUCO => 0.6,
    }
}

/// Miles from a program's campus to each state (minor bug 246): its own
/// state's 60, any other state's center from the campus itself. From the
/// home state's center before, North Dakota State in Fargo, on the
/// Minnesota line, read Minnesota as 300 miles off (it is 125 to its
/// center), and the Twin Cities sat outside its region.
fn campus_miles(p: &Program) -> [f64; 51] {
    let here = geo::campus(p.state, &p.city);
    std::array::from_fn(|s| {
        if s == p.state {
            geo::miles(s, s)
        } else {
            let (_, lat, lon) = geo::STATE_CENTERS[s];
            geo::miles_between(here, (lat, lon))
        }
    })
}

/// A program's own region in each state, 0-1: 1 − miles / its reach, where
/// the reach is 150 miles plus `HOME_REACH_MILES` × the level's reach ×
/// prestige² plus `FAN_REACH_MILES` × fans. The footprint's local part,
/// before the national and overflow reach and the pipelines.
pub fn region(p: &Program) -> [f64; 51] {
    let rel = p.prestige_rel;
    let reach = 150.0 + HOME_REACH_MILES * level_reach(p.division) * rel * rel + FAN_REACH_MILES * p.fans;
    let miles = campus_miles(p);
    std::array::from_fn(|s| (1.0 - miles[s] / reach).max(0.0))
}

/// How far a staff's home region runs, in miles past the first 150, for the
/// biggest name at its level (`HOME_REACH_MILES`, times the level's reach and
/// its prestige squared) and for the biggest fan base (`FAN_REACH_MILES`).
/// Minor bug 246: at 1,100 and 250 a strong program's home region ran about
/// 1,100 miles, so Iowa's reached Georgia, Alabama and Texas, and 42% of its
/// roster came from 500-1,000 miles (real 9%; the whole FBS 20%). Real staffs
/// work a region of a few hundred miles and go farther only to the
/// talent-rich states (the overflow spill and the national reach below).
/// Proposed, not confirmed.
pub const HOME_REACH_MILES: f64 = 700.0;
pub const FAN_REACH_MILES: f64 = 150.0;
/// A national reach outside the region follows the talent (minor bug 246):
/// its full size where a state has the most talent its own big schools
/// can't sign (Texas, Florida, Georgia, California), and this share of it in
/// a state with none to spare (Iowa, Kansas, Kentucky). Before, it was the
/// same in every state, so the big names drew as much from Iowa as from
/// Florida. Proposed, not confirmed.
pub const NATIONAL_FLOOR: f64 = 0.25;
/// Where a national reach starts (minor bug 246): a name at or below this
/// share of its level's leader recruits its region and the overflow states
/// only, and the reach grows with the square of how far it sits above it
/// (Georgia at 0.98 of the leader 0.91, Iowa at 0.84 0.42, Utah at 0.64
/// 0.04). Before, it grew with the cube of the share, so Iowa's reach was
/// 0.59 of Georgia's, its board held hundreds of Texans and Floridians, and
/// 19% of its roster came from 1,000 miles or more (real 11%). Division II,
/// the NAIA and Division III keep a trace of one (a hundredth, half that):
/// with the level's reach squared, a Division III staff still read about 2%
/// of every far state's recruits, and 17% of its signees came from 1,000
/// miles or more against 9% from 500-1,000. Proposed, not confirmed.
pub const NATIONAL_FROM: f64 = 0.55;
/// The overflow spill: how much of the talent-rich states' extra players a
/// staff reads, fading to nothing at `SPILL_MILES` (minor bug 246). The Group
/// of 5 lives on it (the MAC in Florida and Georgia). A power program gets
/// some (Minnesota and Nebraska in Florida and Texas) but recruits its region
/// first; at the Group of 5's size Iowa read Texas at 0.31 and Georgia at
/// 0.24, against 0.2-0.6 for Ohio, Missouri and Illinois. FCS staffs spill
/// less: at 0.3 over 2,200 miles North Dakota State signed 44% of its roster
/// from 1,000 miles or more (real 14%) and Montana State 45% (real 19%).
/// Proposed, not confirmed.
pub const SPILL_FBS: f64 = 0.45;
pub const SPILL_POWER: f64 = 0.2;
pub const SPILL_FCS: f64 = 0.2;
pub const SPILL_MILES: f64 = 1800.0;

/// A signee made an impact: all-conference or better, or drafted, or signed
/// by a pro team (note 4). Only impact grows a pipeline: to his state, his
/// high school and his area.
pub fn record_impact(p: &mut Program, state: usize, hs: usize, area: usize, weight: f64, year: i32) {
    p.pipeline[state] = clamp(p.pipeline[state] + 0.12 * weight * (1.0 - p.pipeline[state]), 0.0, 1.0);
    p.pipeline_last_impact[state] = year;
    for (map, key, k) in [(&mut p.hs_pipeline, hs, 0.25), (&mut p.area_pipeline, area, 0.12)] {
        let e = map.entry(key).or_insert((0.0, year));
        e.0 = clamp(e.0 + k * weight * (1.0 - e.0), 0.0, 1.0);
        e.1 = year;
    }
}

/// The pipelines a program already has when the history starts (fix list
/// 2.6): to the high schools and areas of its own state, sized by its
/// tradition and its level, strongest to the state's best programs. Proposed,
/// not confirmed: an FBS flagship with top tradition starts at 0.5 to the
/// best schools and areas, an FCS program at about a third of that, lower
/// levels at a fifth. They fade like any pipeline unless signees renew them.
pub(crate) fn seed_pipelines(w: &mut super::World) {
    let year = w.year;
    let mut best_hs = [0.0f64; 51];
    for h in &w.high_schools {
        best_hs[h.state] = best_hs[h.state].max(h.prestige);
    }
    for p in w.programs.iter_mut() {
        if !p.plays(year) {
            continue;
        }
        let level = match p.division {
            Division::FBS => 1.0,
            Division::FCS => 0.35,
            _ => 0.2,
        };
        let size = 0.5 * level * clamp(p.grades[GradeCat::Tradition as usize] / 100.0, 0.0, 1.0);
        if size <= 0.0 {
            continue;
        }
        p.pipeline[p.state] = p.pipeline[p.state].max(0.5 * size);
        p.pipeline_last_impact[p.state] = year;
        for h in w.high_schools.iter().filter(|h| h.state == p.state) {
            let v = size * (0.25 + 0.75 * h.prestige / best_hs[h.state].max(1e-9));
            let e = p.hs_pipeline.entry(h.id).or_insert((0.0, year));
            e.0 = e.0.max(v);
            e.1 = year;
            let a = p.area_pipeline.entry(h.area).or_insert((0.0, year));
            a.0 = a.0.max(v);
            a.1 = year;
        }
    }
}

/// Pipelines fade slowly after several years with no impact.
pub fn fade_pipelines(p: &mut Program, year: i32) {
    for s in 0..51 {
        if year - p.pipeline_last_impact[s] > 3 {
            p.pipeline[s] = (p.pipeline[s] - 0.03).max(0.0);
        }
    }
    for map in [&mut p.hs_pipeline, &mut p.area_pipeline] {
        map.retain(|_, (v, last)| {
            if year - *last > 3 {
                *v -= 0.03;
            }
            *v > 0.005
        });
    }
}

/// One year of a collective's money. Losing seasons shrink donations; a big
/// booster can walk away. `next` is the offseason the new NIL budget pays
/// for. Returns the warning level (0 = none).
/// `earned` is what the school's department earns, today's dollars, off its
/// books (the revenue share reads it).
/// `heat` is what the season left the head coach in (`bar::judged`, on the
/// firing read's 0-1 bend, `hot_seat::bent`): the big booster of a program
/// that fell short of its own bar is the one who walks away.
/// `walk` adds to the big booster's chance of leaving (his patience with
/// your own program, `folk::boss::booster_push`).
/// What the fever adds to the collective's yearly growth (Capital lane C3,
/// CP9: the same moments lift NIL money a little; proposed, not confirmed).
pub const COLLECTIVE_FEVER: f64 = 0.05;

/// What a season of full heat adds to the big booster's chance of walking
/// away (lane PB3): it takes the place of 0.04 for any season under .400,
/// at a size that keeps about as many leaving a year (proposed, not
/// confirmed).
pub const BOOSTER_HEAT: f64 = 0.06;

/// The booster base's year: `walk` is what the season adds to the big
/// booster's chance of walking away (his ties to the coach and the heat,
/// `BOOSTER_HEAT`) and `fever` is the program's fever on the day
/// (Capital lane C3; 0 before the drives live).
#[allow(clippy::too_many_arguments)]
pub fn update_collective(
    p: &mut Program,
    win_pct: f64,
    next: i32,
    walk: f64,
    fever: f64,
    earned: f64,
    rules: &crate::calendar::ChangeState,
    rng: &mut Rng,
) -> u32 {
    let before = p.collective.boosters();
    let mood = (win_pct - 0.5) * 0.18 + (p.prestige - 0.5) * 0.04 + COLLECTIVE_FEVER * fever;
    // Donations follow results, and drift back toward what the brand can raise.
    // The era of the season its conference is from: the one just played
    // (a move to a new conference lands with that season's realignment).
    let target = nil_target(p.division, p.power_conference(next - 1), p.fans, p.recent);
    let c = &mut p.collective;
    // New money gets harder to find as the boosters pass what the brand
    // can raise: full growth up to the program's own target, none at twice
    // it (the new NIL scheme, item 1: it was a national $20M ceiling).
    // Losses aren't slowed.
    let room = (2.0 - c.boosters() / target.max(1.0)).clamp(0.0, 1.0);
    let grow = |g: f64| if g > 0.0 { g * room } else { g };
    c.base = (c.base * (1.0 + grow(mood + rng.normal(0.0, 0.04)))).max(5_000.0);
    c.base += 0.08 * (target - c.base);
    let mut booster_left = false;
    if let Some(b) = c.big_booster {
        let leave = (0.025 + walk).max(0.0);
        if rng.chance(leave) {
            c.big_booster = None;
            booster_left = true;
        } else {
            c.big_booster = Some(b * (1.0 + grow(rng.normal(0.02, 0.08))));
        }
    } else if rng.chance(0.015 + 0.02 * p.prestige) {
        // A new big booster arrives: one rich booster can change a program.
        c.big_booster = Some(c.base * rng.range(0.2, 0.8));
    }
    let change = c.boosters() / before.max(1.0) - 1.0;
    c.trend = if booster_left {
        NilTrend::BoosterLeft
    } else if change < -0.12 {
        NilTrend::Falling
    } else if change > 0.08 {
        NilTrend::Growing
    } else {
        NilTrend::Steady
    };
    if matches!(c.trend, NilTrend::BoosterLeft | NilTrend::Falling) {
        c.drying_years += 1;
    } else {
        c.drying_years = 0;
    }
    let level = c.drying_years;
    p.collective.budget = super::ncaa::nil_budget(p, next, earned, rules);
    p.collective.school = super::ncaa::revenue_share(p, next, earned, rules);
    // A new money year's room under the cap (item 11).
    p.collective.moved = 0.0;
    // Set again under the law, where it reaches (`sports_act::settle`).
    p.collective.retention = 0.0;
    level
}

/// A level's name in a season's own words: Division I-A and I-AA until the
/// 2006 renaming to FBS and FCS.
pub fn division_era_name(d: Division, season: i32) -> &'static str {
    match d {
        Division::FBS if season < 2006 => "Division I-A",
        Division::FCS if season < 2006 => "Division I-AA",
        Division::FBS => "FBS",
        Division::FCS => "FCS",
        Division::D2 => "Division II",
        Division::NAIA => "the NAIA",
        Division::D3 => "Division III",
        Division::JUCO => "junior college football",
    }
}

/// Which way a move between levels goes, in a word. The NAIA and Division
/// III are neither above nor below each other: one gives scholarships, the
/// other has more schools and bigger ones.
pub(crate) fn level_word(from: Division, to: Division) -> &'static str {
    match (from, to) {
        (Division::NAIA, Division::D3) | (Division::D3, Division::NAIA) => "moves",
        _ if (to as usize) < from as usize => "moves up",
        _ => "moves down",
    }
}

pub(crate) fn conference_phrase(c: &str) -> String {
    if c.contains("Independent") { "as an independent".to_string() } else { format!("in the {c}") }
}

/// The season's real moves, at the start of the football year (college
/// history, through 2026): a program moving between levels or conferences,
/// starting football or coming back to it, and the staff of a program that
/// dropped it let go. Each is news; after 2026 the world's own realignment
/// takes over.
pub(crate) fn apply_history(w: &mut super::World) {
    use crate::calendar::{Event, Kind, Level, Loudness};
    let season = w.year;
    // Dropped or paused after last season, in the real past or the world's
    // own (`lower::stops`): the staff goes.
    for i in 0..w.programs.len() {
        let p = &w.programs[i];
        if p.plays(season - 1) && !p.plays(season) {
            let staff: Vec<usize> =
                [p.head_coach, p.oc, p.dc].into_iter().chain(p.position_coaches.iter().copied()).flatten().collect();
            for c in staff {
                super::staff::leave(w, c, "his school dropped football");
            }
            // Its graduate assistants, its analysts and its support staff too.
            for c in super::staff::juniors_of(w, super::coach::Employer::College(i)) {
                super::staff::end_junior(w, c);
            }
            super::people::program_ends(w, i);
        }
    }
    if season > data::HISTORY_LAST + 1 {
        return;
    }
    // Real seats each season through 2025, then today's in 2026 (minor bug
    // 296): an expansion, a cut or a move to a new stadium lands in the
    // season it opened.
    for p in w.programs.iter_mut() {
        if let Some(seats) = data::real_seats(&p.real_name, season) {
            p.stadium = seats;
        }
    }
    let today = w.today;
    for i in 0..w.programs.len() {
        let p = &w.programs[i];
        let (was, now) = (p.plays(season - 1), p.plays(season));
        if !now {
            continue;
        }
        // The years its new level keeps it out of the postseason.
        if let Some(wait) = super::lower::levels::real_wait(p, season) {
            w.programs[i].waiting = Some(wait);
        }
        let p = &w.programs[i];
        let Some((d, c)) = p.real_status(season) else { continue };
        let name = p.real_name.clone();
        let (old_d, old_c) = (p.division, p.conference.clone());
        let text = if !was {
            let before = (data::HISTORY_FIRST..season).any(|y| p.plays(y) && y >= w.first_year());
            if before {
                format!("{name} brings football back, in {} {}.", division_era_name(d, season), conference_phrase(&c))
            } else {
                format!(
                    "{name} plays its first season of football, in {} {}.",
                    division_era_name(d, season),
                    conference_phrase(&c)
                )
            }
        } else if d != old_d {
            let dir = level_word(old_d, d);
            format!(
                "{name} {dir} from {} to {} and plays {}.",
                division_era_name(old_d, season),
                division_era_name(d, season),
                conference_phrase(&c)
            )
        } else if c != old_c {
            if c.contains("Independent") {
                format!("{name} leaves the {old_c} to play as an independent.")
            } else if old_c.contains("Independent") {
                format!("{name} ends its years as an independent and joins the {c}.")
            } else {
                format!("{name} leaves the {old_c} for the {c}.")
            }
        } else {
            continue;
        };
        let start = w.options.start_year;
        let p = &mut w.programs[i];
        let real = super::buildings::has_buildings(&p.real_name);
        if was && (d as usize) < old_d as usize {
            // A school moves up after building for it: facilities and crowds
            // take a step toward the new level (proposed, not confirmed).
            let step = (division_scale(d) / division_scale(old_d)).sqrt();
            if !real {
                p.facilities = clamp(p.facilities * step, 0.0, 1.0);
            }
            p.fans = clamp(p.fans * step, 0.0, 1.0);
        }
        p.division = d;
        p.conference = c;
        // A school with its real buildings reads them at its new level: the
        // buildings standing this season in the past, last season's in the
        // season the world hands over (this season's openings are still to
        // come in July, `finance::college`, `open_projects`).
        if real && let Some(f) = super::buildings::number(p, if season < start { season } else { season - 1 }) {
            p.facilities = f;
        }
        p.story.push((season, text.clone()));
        let loud = match d.min(old_d) {
            Division::FBS => Loudness::Big,
            Division::FCS => Loudness::Medium,
            _ => Loudness::Small,
        };
        if was {
            // A move takes effect on 1 July, and is news that day (conference moves 1a).
            let day = super::finance::college::officially(&text).unwrap_or(text);
            super::finance::college::post_move(w, i, season, day, d.min(old_d));
        } else {
            w.calendar.post(Event::new(today, Level::College, Kind::RuleChange, loud, text).program(i));
        }
    }
}
