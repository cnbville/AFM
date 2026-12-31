//! Section 7 for your seat and the build 9 leftovers (`docs/design/scouting.md`;
//! the final build's lane 7): the scouting file every staff keeps, read
//! attribute by attribute from the looks it took; the public evaluators
//! (recruiting services and draft analysts) with their rankings, big
//! boards and mock drafts; your own department (assignments, evaluation
//! days, camps, calls, visits, interviews, look-backs); the draft board and
//! the live draft room; prospects' own pre-draft choices, smokescreens and
//! the supplemental draft; pro scouting and minicamp tryouts; the high
//! school coach's side; social media with NIL from followers.
//!
//! Memory (the build's gate): AI clubs keep only their looks (the built
//! `pro::Club::files`, a few bytes a look, cleared after each draft); your
//! own seat keeps its extra looks the same way, and every read is rebuilt
//! from them when a screen asks. Everything here is kept by player id,
//! never by place in the people list, which the year-end book compacts.
//!
//! The real rules and rhythms are researched; the sizes and weights are
//! Claude's, proposed, not confirmed (logged in `docs/world-model.md`).

pub mod board;
pub mod camp;
pub mod combines;
pub mod dept;
pub mod file;
pub mod film;
pub mod footage;
pub mod grades;
pub mod handover;
pub mod hs;
pub mod jobs;
pub mod lasts;
pub mod letters;
pub mod lines;
pub mod live;
pub mod lookback;
pub mod med_news;
pub mod nature;
pub mod outside;
pub mod own;
pub mod physical;
pub mod pitch;
pub mod pools;
pub mod portal_tape;
pub mod predraft;
pub mod pro;
pub mod public;
pub mod reach;
pub mod readers;
pub mod satellite;
pub mod schools;
pub mod services;
pub mod signs;
pub mod social;
pub mod stake;
pub mod supp;
pub mod sweep;
pub(crate) mod usual;
pub mod workouts;
pub mod yours;

use std::collections::HashMap;

use crate::calendar::Date;

/// Every kind of look a staff can take (topic 4), at every level. The NFL
/// club files use the built `LookKind`; your college and high school files
/// use these, and the file reader maps both onto them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[repr(u8)]
pub enum Kind {
    /// An NFL area scout's fall school call: film, practice and the people
    /// around him (the strength coach, the trainer, the equipment man).
    School,
    /// Film from the office.
    Film,
    CrossCheck,
    Director,
    Gm,
    /// The head coach or a coordinator: spring film, pro day drills.
    Coach,
    AllStar,
    Combine,
    Interview,
    ProDay,
    /// A top-30 visit: interviews, a physical and written tests, no drills.
    Visit,
    /// A private workout at his school: one club, a coach's full look.
    Workout,
    /// The combine's medical exam or the April recheck.
    Medical,
    /// Club security and NFL Security: the people around him, his record,
    /// his social media.
    Background,
    /// A local day: a player from the club's area, testing allowed.
    LocalDay,
    /// A college coach watching him practice in an evaluation period.
    Practice,
    /// A college coach at his game.
    Game,
    /// Your one-day camp: laser times, a day of coaching him.
    Camp,
    /// A man of yours at an open combine (where the rule book lets one in,
    /// `world::combines::rule`), or a national showcase or all-star game.
    Showcase,
    JuniorDay,
    Official,
    Unofficial,
    /// The head coach in the living room (contact period).
    HomeVisit,
    /// Calls to his high school coach, teachers and counselor.
    Call,
    /// The transcript through the Eligibility Center, read by your
    /// academic staff.
    Transcript,
    /// His social media and what the local police and reporters know.
    Social,
    /// His high school's game film (Hudl from about 2008).
    HsFilm,
    /// A junior college player's college film and stat book, and any
    /// college player's from your film room or an ask.
    CollegeFilm,
    /// A call to the staff he left (it runs cold).
    OldStaff,
    /// A workout of a street free agent (Tuesdays in season).
    Tryout,
    /// Pro game film (pro scouting).
    ProFilm,
    /// The analytics staff's read of his numbers (update 2, SK6): his
    /// production against his level, his age, his testing.
    Numbers,
    /// Seen on another man's tape (minor bug 379): he popped off the film
    /// you were watching of someone else. A film look, three quarters as
    /// far in from the wide guess (`file::SIDE_SHARE`).
    SideFilm,
    /// Your staff's portal tape (lane J11): a cut-up of a transfer portal
    /// entrant's college snaps, graded as it is watched, because a man can
    /// commit days after his name goes in. It shows what college film
    /// shows, and its read is in his file that day (`file::Reader::lag`).
    PortalFilm,
    /// An open combine's or the national finals' posted results, read off
    /// the sheet (national recruiting NR11): his size and his drills, and
    /// nothing a man standing there would have seen (`Showcase` is that).
    Sheet,
}

/// The looks log's two families of looks at him playing or on tape
/// (`Kind::family`, `Kind::watched`).
pub const FAMILY_LIVE: &str = "Live and school";
pub const FAMILY_FILM: &str = "Film and charting";

impl Kind {
    pub const ALL: [Kind; 35] = [
        Kind::School,
        Kind::Film,
        Kind::CrossCheck,
        Kind::Director,
        Kind::Gm,
        Kind::Coach,
        Kind::AllStar,
        Kind::Combine,
        Kind::Interview,
        Kind::ProDay,
        Kind::Visit,
        Kind::Workout,
        Kind::Medical,
        Kind::Background,
        Kind::LocalDay,
        Kind::Practice,
        Kind::Game,
        Kind::Camp,
        Kind::Showcase,
        Kind::JuniorDay,
        Kind::Official,
        Kind::Unofficial,
        Kind::HomeVisit,
        Kind::Call,
        Kind::Transcript,
        Kind::Social,
        Kind::HsFilm,
        Kind::CollegeFilm,
        Kind::OldStaff,
        Kind::Tryout,
        Kind::ProFilm,
        Kind::Numbers,
        Kind::SideFilm,
        Kind::PortalFilm,
        Kind::Sheet,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Kind::School => "School call",
            Kind::Film => "Film study",
            Kind::CrossCheck => "Cross-check",
            Kind::Director => "Director's look",
            Kind::Gm => "GM's look",
            Kind::Coach => "Coach's film and drills",
            Kind::AllStar => "All-star week",
            Kind::Combine => "Combine",
            Kind::Interview => "Interview",
            Kind::ProDay => "Pro day",
            Kind::Visit => "Top-30 visit",
            Kind::Workout => "Private workout",
            Kind::Medical => "Medical exam",
            Kind::Background => "Background check",
            Kind::LocalDay => "Local day",
            Kind::Practice => "Practice evaluation",
            Kind::Game => "Game evaluation",
            Kind::Camp => "Your camp",
            Kind::Showcase => "At a combine",
            Kind::JuniorDay => "Junior day",
            Kind::Official => "Official visit",
            Kind::Unofficial => "Unofficial visit",
            Kind::HomeVisit => "Home visit",
            Kind::Call => "Calls",
            Kind::Transcript => "Transcript",
            Kind::Social => "Social media and record",
            Kind::HsFilm => "Game film",
            Kind::CollegeFilm => "College film",
            Kind::OldStaff => "His old staff",
            Kind::Tryout => "Tryout",
            Kind::ProFilm => "Pro film",
            Kind::Numbers => "His numbers",
            Kind::SideFilm => "On another man's tape",
            Kind::PortalFilm => "Portal film",
            Kind::Sheet => "Combine results",
        }
    }

    /// The evidence chip on a range (the mock-up's F, L, C, I): film, live,
    /// camp or measured, interview.
    pub fn chip(self) -> u8 {
        match self {
            Kind::Film
            | Kind::CrossCheck
            | Kind::Director
            | Kind::Gm
            | Kind::HsFilm
            | Kind::CollegeFilm
            | Kind::PortalFilm
            | Kind::ProFilm
            | Kind::Numbers
            | Kind::SideFilm => CHIP_FILM,
            Kind::School | Kind::Practice | Kind::Game | Kind::AllStar | Kind::Coach => CHIP_LIVE,
            Kind::Combine
            | Kind::ProDay
            | Kind::Camp
            | Kind::Showcase
            | Kind::Sheet
            | Kind::Workout
            | Kind::LocalDay
            | Kind::Tryout => CHIP_CAMP,
            Kind::Interview
            | Kind::Visit
            | Kind::JuniorDay
            | Kind::Official
            | Kind::Unofficial
            | Kind::HomeVisit
            | Kind::Call
            | Kind::OldStaff
            | Kind::Background
            | Kind::Social
            | Kind::Transcript
            | Kind::Medical => CHIP_TALK,
        }
    }

    /// The looks log's filters (the mock-up): live and school, film and
    /// charting, camp and campus, calls and records, heard and online.
    pub fn family(self) -> &'static str {
        match self {
            Kind::School | Kind::Practice | Kind::Game | Kind::AllStar | Kind::Coach | Kind::Workout | Kind::Tryout => {
                FAMILY_LIVE
            }
            Kind::Film
            | Kind::CrossCheck
            | Kind::Director
            | Kind::Gm
            | Kind::HsFilm
            | Kind::CollegeFilm
            | Kind::PortalFilm
            | Kind::ProFilm
            | Kind::Numbers
            | Kind::SideFilm => FAMILY_FILM,
            Kind::Combine
            | Kind::ProDay
            | Kind::Camp
            | Kind::Showcase
            | Kind::Sheet
            | Kind::Visit
            | Kind::LocalDay
            | Kind::JuniorDay
            | Kind::Official
            | Kind::Unofficial
            | Kind::Medical => "Camp and campus",
            Kind::Interview | Kind::HomeVisit | Kind::Call | Kind::Transcript | Kind::OldStaff => "Calls and records",
            Kind::Background | Kind::Social => "Heard and online",
        }
    }

    /// Whether the look was of him playing or of his tape: the looks log's
    /// live and film families. A habit shows over games, not in a call, a
    /// medical or a camp, so these are the looks a scouted habit read counts
    /// and narrows with (minor bug 382: the count tested the family against
    /// the words "Film" and "Live", which no family is called, so it was
    /// always 0). Every caller asks here, never the family's name.
    pub fn watched(self) -> bool {
        matches!(self.family(), FAMILY_LIVE | FAMILY_FILM)
    }

    /// Tape (SK1, SK3): film and the looks that read his games, where what
    /// he played sets what a look can show.
    pub fn tape(self) -> bool {
        matches!(
            self,
            Kind::Film
                | Kind::CrossCheck
                | Kind::Director
                | Kind::Gm
                | Kind::Coach
                | Kind::School
                | Kind::HsFilm
                | Kind::CollegeFilm
                | Kind::PortalFilm
                | Kind::Game
                | Kind::SideFilm
        )
    }

    /// Measurements everyone shares the moment they're taken (no report to
    /// write).
    pub fn instant(self) -> bool {
        matches!(self, Kind::Combine | Kind::ProDay | Kind::Showcase | Kind::Sheet)
    }

    pub fn from_nfl(k: crate::world::pro::scouts::LookKind) -> Kind {
        use crate::world::pro::scouts::LookKind as L;
        match k {
            L::School => Kind::School,
            L::Film => Kind::Film,
            L::CrossCheck => Kind::CrossCheck,
            L::Director => Kind::Director,
            L::Gm => Kind::Gm,
            L::Coach => Kind::Coach,
            L::AllStar => Kind::AllStar,
            L::Combine => Kind::Combine,
            L::Interview => Kind::Interview,
            L::ProDay => Kind::ProDay,
            L::Visit => Kind::Visit,
        }
    }
}

pub const CHIP_FILM: u8 = 1;
pub const CHIP_LIVE: u8 = 2;
pub const CHIP_CAMP: u8 = 4;
pub const CHIP_TALK: u8 = 8;

/// One look your seat took beyond what the built club files hold: who (a
/// reader code from `readers`), what kind, when. Twelve bytes.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SeatLook {
    pub who: u32,
    pub kind: Kind,
    pub date: Date,
}

/// Everything section 7 keeps beside the built clubs' files (stored on the
/// world as `World::scouting`; every field fills in empty on an older file).
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Scouting {
    /// The public evaluators: recruiting services and draft analysts.
    #[serde(default)]
    pub desks: Vec<public::Desk>,
    /// This draft season's big boards and mock drafts (the latest of each
    /// desk, and the weekly consensus) and last year's scored.
    #[serde(default)]
    pub public: public::Season,
    /// Your department: assignments, instructions, evaluation days, and the
    /// looks your seat took (player id to looks).
    #[serde(default)]
    pub dept: dept::Dept,
    /// Your draft board as you set it.
    #[serde(default)]
    pub board: board::SeatBoard,
    /// Your own scouting pools: they come with you to another club.
    #[serde(default)]
    pub pools: pools::Pools,
    /// What you said about your club's open jobs: it stays with the club.
    #[serde(default)]
    pub jobs: jobs::Jobs,
    /// Your days at the colleges as an NFL head coach (NFL Ground NF3).
    #[serde(default)]
    pub schools: schools::Schools,
    /// The draft while it is live in your war room.
    #[serde(default)]
    pub live: Option<live::LiveDraft>,
    /// Your war room's last draft, for its page and the look-back.
    #[serde(default)]
    pub last_draft: Option<live::DraftRecord>,
    /// Prospects' own choices this pre-draft season and the interest that
    /// leaked, true or planted.
    #[serde(default)]
    pub predraft: predraft::PreDraft,
    /// The clubs' scouting year: what is planned, day by day, from the
    /// spring meetings to the top-30 deadline.
    #[serde(default)]
    pub nfl_year: crate::world::pro::scout_year::ScoutYear,
    /// Supplemental drafts held (through 2019).
    #[serde(default)]
    pub supplemental: Vec<supp::SuppPick>,
    /// Pro scouting: your pro department, the emergency list, tryouts.
    #[serde(default)]
    pub pro: pro::ProSide,
    /// The grades kept for look-backs.
    #[serde(default)]
    pub records: lookback::Records,
    /// Your side as a high school coach (topic 17).
    #[serde(default)]
    pub hs: hs::HsSide,
    /// Scouts out of work, kept for any club to sign (SK7).
    #[serde(default)]
    pub market: Vec<crate::world::pro::scouts::Scout>,
    /// Your own side of the fresh look (SK7-SK22): the May review, trips,
    /// your eye, interviews, meetings, minimums, the service, your word.
    #[serde(default)]
    pub own: own::Own,
    /// Each program's pro day this spring (SK20): clubs and scouts there.
    #[serde(default)]
    pub pro_days: Vec<own::ProDayCount>,
    /// The recruiting services' printed rankings by class, the insiders'
    /// picks and the announced top schools (update 2, lane 7).
    #[serde(default)]
    pub rankings: services::Rankings,
    /// The players you staked your name on (SK40).
    #[serde(default)]
    pub stakes: stake::Stakes,
    /// Kids you went after for your high school (SK42).
    #[serde(default)]
    pub pitches: pitch::Pitches,
    /// Athletes from outside football you signed (SK65), by key.
    #[serde(default)]
    pub outside: Vec<u64>,
    /// The film room and the days you were there (update 3, lane 9).
    #[serde(default)]
    pub film: film::FilmRoom,
    /// The desks' draft grades and the look-backs at draft and recruiting
    /// classes (lane DL10).
    #[serde(default)]
    pub grades: grades::Grades,
    /// The team whose department, board and lists this holds (`handover`):
    /// None out of work, and in a file from before it kept one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub of: Option<crate::world::folk::Team>,
}

/// The daily scouting work (called from the clock each day, after the
/// day's other systems).
pub(crate) fn day(w: &mut crate::world::World, d: Date) {
    if w.scouting.desks.is_empty() {
        public::staff_desks(w);
    }
    public::day(w, d);
    services::day(w, d);
    predraft::day(w, d);
    med_news::day(w, d);
    supp::day(w, d);
    if d.parts().1 == 8 && d.parts().2 == 1 {
        own::ai_athletes(w);
    }
    if w.seat.is_some() {
        crate::world::ground::week::day(w, d);
        dept::day(w, d);
    }
    // Every other college staff's night at the portal's tape, as yours has
    // just had its own.
    crate::world::recruiting::portal_files::night(w, d);
    // Every NFL club's scouting year (`docs/design/nfl-ground.md`, NF1),
    // after your own assignments: a day on them is a day off his route.
    crate::world::pro::scout_year::day(w, d);
    if w.seat.is_some() {
        crate::world::ground::day(w, d);
        crate::world::ground::scenes::after_road(w, d);
        crate::world::ground::leads::day(w, d);
        pro::day(w, d);
        hs::day(w, d);
        lookback::day(w, d);
        own::day(w, d);
        schools::day(w, d);
        stake::day(w, d);
        letters::day(w, d);
        crate::world::folk::persona::draft::day(w, d);
        pitch::day(w, d);
        film::day(w, d);
    }
}

/// After a file loads: what an older world didn't keep starts empty and
/// fills itself on its first day; a live draft saved mid-draft carries on.
pub(crate) fn after_load(w: &mut crate::world::World) {
    if w.scouting.desks.is_empty() {
        public::staff_desks(w);
    }
    services::catch_up(w);
    // A save past a job change from before the handover: what it still held
    // of the job you left.
    handover::after_load(w);
    // A save from before minor bug 248 takes over its program's file.
    dept::inherit(w);
    // A save from before screen gap 10 takes over its club's pro work.
    pro::take_over(w);
    // A save from before lane J11 draws its staff's portal board.
    portal_tape::after_load(w);
    // A save from before 2026-12-24 kept your draft board's order frozen.
    board::thaw(w);
    // A save from before minor bug 333: each class's size for its look-back.
    lookback::fill_sizes(&mut w.scouting.records);
}

/// After the draft and the rush: the public's mocks scored, your class kept
/// for the look-back, the season's pre-draft store cleared.
pub(crate) fn after_draft(w: &mut crate::world::World, board: &[(usize, u32)], tried: &HashMap<usize, Vec<usize>>) {
    public::score_mocks(w, board);
    // The desks' grades of every club's class, and the classes from three
    // drafts and four signing days ago looked at again (lane DL10).
    grades::after_draft(w);
    // Each program's record with the kids the world rated low, and the
    // press on the one that keeps finding them (lane DL9).
    crate::world::developer::after_draft(w);
    // Each program's room by position, on its coaches' records (lane RW1).
    crate::world::room_read::after_draft(w);
    // What a first college season showed over the film before it (lane RR1).
    crate::world::spot_room::refresh(w);
    // The draft side's settling (lane N5e): what each club's word came to,
    // and the men who thought you'd take them.
    crate::world::folk::persona::draft::after_draft(w);
    lookback::after_draft(w);
    pro::after_draft(w, tried);
    own::after_draft(w);
    w.scouting.predraft = Default::default();
}

/// One player's place by id (`World::person_at`).
pub fn place(w: &crate::world::World, id: u32) -> Option<usize> {
    w.person_at(id)
}

/// The people list's place for each player id.
pub fn places(w: &crate::world::World) -> HashMap<u32, usize> {
    w.people.iter().enumerate().map(|(i, p)| (p.player.id, i)).collect()
}
