//! The AFM game (section 8): your career on the engine's world, as one
//! command interface. The desktop app (Tauri) and the browser test server
//! both call `Game::call` with a command name and JSON arguments and get
//! JSON back, so every screen works the same in both.
//!
//! Nothing here shows a hidden number: attributes come as your staff's
//! ranges, potential as words, coaches as reputation (scouting topic 1,
//! Q46). The engine's `debug` feature is never on in this crate.

pub mod autosave;
pub mod big;
pub mod cards;
pub mod career_save;
pub mod colors;
pub mod counts;
pub mod dated;
pub mod depth_plan;
pub mod files;
pub mod forecast;
#[cfg(unix)]
pub mod host;
pub mod jobs;
pub mod joining;
pub mod lane_boards;
pub mod lane_calendar;
pub mod lane_campaign;
pub mod lane_capital;
pub mod lane_capital_campus;
pub mod lane_capital_drive;
pub mod lane_capital_pecking;
pub mod lane_capital_project;
pub mod lane_capital_seat;
pub mod lane_cfl;
pub mod lane_coach;
pub mod lane_coaching;
pub mod lane_compliance;
pub mod lane_core;
pub mod lane_data;
pub mod lane_draftroom;
pub mod lane_editor;
pub mod lane_evaluate;
pub mod lane_faces;
pub mod lane_favors;
pub mod lane_film;
pub mod lane_find;
pub mod lane_frontoffice;
pub mod lane_gameday;
pub mod lane_gameplan;
pub mod lane_ground;
pub mod lane_ground_people;
pub mod lane_ground_winter;
pub mod lane_groundstaff;
pub mod lane_groundweek;
pub mod lane_groundzero;
pub mod lane_handbook;
pub mod lane_help;
pub mod lane_hiring;
pub mod lane_hunt;
pub mod lane_leads;
pub mod lane_legacy;
pub mod lane_logos;
pub mod lane_money;
pub mod lane_paths;
pub mod lane_people;
pub mod lane_planned;
pub mod lane_pools;
pub mod lane_portalday;
pub mod lane_portraits;
pub mod lane_race;
pub mod lane_ratings;
mod lane_roster_count;
pub mod lane_schedule;
pub mod lane_schools;
pub mod lane_scouting;
pub mod lane_signing;
pub mod lane_squadboards;
pub mod lane_stories;
pub mod lane_storylines;
pub mod lane_training;
pub mod lane_views;
mod learn;
pub mod live_talk;
mod looks;
pub mod memory;
pub mod notebook;
mod off_duty;
#[cfg(test)]
mod open_development_tests;
pub mod papers;
pub mod quick_filter;
pub mod reads;
pub mod road;
pub mod setup;
pub mod studio;
pub mod tallies;
pub mod truth;
pub mod versions;
pub mod views;
pub mod world_log;

use std::path::PathBuf;

use afm_engine::world::{World, WorldOptions};
use serde_json::{Value, json};

/// A running game: the world (once loaded) and where its files live.
pub struct Game {
    pub world: Option<World>,
    /// Where worlds, saves and bug packs are kept.
    pub home: PathBuf,
    /// The save file this career was last saved to or loaded from.
    pub save_path: Option<PathBuf>,
    /// The save Save may write over without asking, as this career read or
    /// wrote it (`career_save.rs`).
    pub ours: Option<files::Seen>,
    /// Which save your notebook and depth chart plan are beside (`papers.rs`).
    pub papers: papers::Papers,
    /// Files read or written whole since the game started, and files that
    /// wouldn't read (`files::Known`).
    pub known: files::Known,
    /// A world being built or downloaded beside the game.
    pub job: jobs::Shared,
    /// Live talks: the API key (in memory only), the client, this month's
    /// spend and the calls in flight (`live_talk`).
    pub ai: live_talk::Ai,
    /// The hourly autosave (`autosave.rs`).
    pub autosave: autosave::Autosave,
    /// A save by hand being written beside the game (`career_save::save`).
    saving: Option<career_save::Saving>,
    /// The big actions' watch (`big`): on in debug builds and tests, it
    /// stops any command that changes a roster, a staff, a contract or an
    /// offer without asking first.
    pub watch: bool,
    /// The latest change to your own lists, for its toast's undo
    /// (`big::undo`), and the count that names each one.
    pub undo: Option<(u64, big::undo::Stash)>,
    pub undo_token: u64,
    /// Your men's five-season forecasts, worked out beside the game while
    /// the truth switch is on (`forecast.rs`).
    pub forecast: forecast::Shared,
    /// A press of Next for you the screen is watching
    /// (`lane_core::for_you`).
    pub gear: Option<lane_core::for_you::Going>,
    /// A holiday the screen is watching, between two slices.
    pub away: Option<lane_core::holiday::Away>,
}

pub type Reply = Result<Value, String>;

/// The commands after which the people's scan table is built at once
/// (`Game::call`): a world opened or a career started, while its people
/// are still in memory. After days play it is brought up to date too.
const TABLE_FRESH: &[&str] = &[
    "open_world",
    "load",
    "import_world",
    "download_world",
    "build_world",
    "build_world_file",
    "start_career",
    "start_career_seat",
    "sandbox_jump",
    "play_on",
];

impl Game {
    pub fn new(home: PathBuf) -> Game {
        for d in ["worlds", "saves", "bugs"] {
            let _ = std::fs::create_dir_all(home.join(d));
        }
        let ai = live_talk::Ai::new(&home);
        Game {
            world: None,
            home,
            save_path: None,
            ours: None,
            papers: Default::default(),
            known: Default::default(),
            job: Default::default(),
            ai,
            autosave: Default::default(),
            saving: None,
            watch: big::watching(),
            undo: None,
            undo_token: 0,
            forecast: Default::default(),
            gear: None,
            away: None,
        }
    }

    /// Before a file is opened over the career you have open: two full worlds
    /// don't fit in memory, so the career goes before the new file is read
    /// (`load`). If it holds days no save has, the file is read through first,
    /// and one that won't open leaves the career as it is.
    pub(crate) fn keep_unless_readable(&mut self, cmd: &str, args: &Value) -> Result<(), String> {
        let Some(path) = args.get("path").and_then(Value::as_str).map(PathBuf::from) else { return Ok(()) };
        let career = self.world.as_ref().is_some_and(|w| w.career.is_some());
        if !matches!(cmd, "open_world" | "load" | "play_on")
            || !career
            || !self.autosave.owed()
            || jobs::handoff_path().is_some_and(|p| p == path)
        {
            return Ok(());
        }
        self.known.opens(&path).map_err(|e| {
            format!("Could not open {}: {}. Your career is still open.", path.display(), e.trim_end_matches('.'))
        })
    }

    fn w(&self) -> Result<&World, String> {
        self.world.as_ref().ok_or_else(|| "No world is loaded.".to_string())
    }

    fn wm(&mut self) -> Result<&mut World, String> {
        self.world.as_mut().ok_or_else(|| "No world is loaded.".to_string())
    }

    /// Runs one command. Unknown commands and bad arguments come back as
    /// errors in plain words.
    pub fn call(&mut self, cmd: &str, args: &Value) -> Reply {
        career_save::settle(self);
        if career_save::needs_it_whole(cmd) {
            career_save::finish(self)?;
            if cmd == "save_finish" {
                return career_save::ended(self);
            }
        }
        if let Some(w) = self.world.as_ref() {
            lane_ground_winter::guard(w, cmd)?;
            off_duty::guard(w, cmd, args)?;
        }
        // A big action asks first (lane A1): without your yes it comes
        // back with its consequence, and nothing has happened.
        if let Some(no) = big::gate(self.world.as_ref(), cmd, args) {
            return Err(no);
        }
        if cmd == "undo" {
            return big::undo::apply(self, args);
        }
        let watched = if self.watch { big::before(self.world.as_ref(), cmd, args) } else { None };
        let stash = self.world.as_ref().and_then(|w| big::undo::stash(w, cmd, args));
        if stash.is_some() || big::TIME.contains(&cmd) {
            self.undo = None;
        }
        self.autosave.touch(cmd);
        // A save still sharing the people makes way before days play
        // (autosave.rs, module notes). Continue does in its own arm, once no
        // meeting stops it.
        if autosave::plays_days(cmd) && cmd != "continue" {
            self.autosave.make_way();
        }
        // A talk you lead that takes typed lines holds his first words for
        // his first answer (talk direction lane TD1, `scene::hold_first`):
        // the world knows whether yours do as each command runs.
        let typed = self.ai.persona_talks && self.ai.usable();
        if let Some(w) = self.world.as_mut() {
            w.typed_talks = typed;
        }
        // A player thinking something over: his call read back before the
        // days play on (talk understanding, lane MT2).
        if autosave::plays_days(cmd) {
            live_talk::mind::player::wakes(self);
        }
        // Screens and your own moves read the people through the scan table
        // (`world/scan.rs`; Cain's long loading screens, 2026-12-21): a
        // walk that asks one field of everyone reads the small rows and only
        // the men they let through. Commands that play time or build a world
        // walk as the world does, so their own changes never rebuild the
        // table between two walks. A speed switch: every walk finds the same
        // men either way.
        let table = (!big::TIME.contains(&cmd)).then(afm_engine::world::scan::Use::on);
        // Anything else that moves the clock or opens a world ends a press
        // of Next for you still under way.
        if cmd != "continue" && (autosave::plays_days(cmd) || TABLE_FRESH.contains(&cmd)) {
            self.gear = None;
        }
        // The same for a holiday under way.
        if cmd != "holiday" && (autosave::plays_days(cmd) || TABLE_FRESH.contains(&cmd)) {
            self.away = None;
        }
        let mut r = self.run(cmd, args);
        // A slice of a watched Next for you or holiday: the days play on, so
        // what follows a stop you stand at waits for that stop.
        if r.as_ref().is_ok_and(|v| v["going"] == json!(true)) {
            return r;
        }
        // After the days play or a world opens, the table is brought up to
        // date while the people are still in memory, so the next screen
        // reads only the rows. What follows the command (the guided week,
        // the talks' boxes, the forecasts) reads the table too.
        if (autosave::plays_days(cmd) || TABLE_FRESH.contains(&cmd))
            && let Some(w) = self.world.as_ref()
        {
            w.people.scan();
        }
        let _scan = table.unwrap_or_else(afm_engine::world::scan::Use::on);
        // The lines a screen showed you are heard: the same moment keeps
        // its words all day, and the next game day reaches for new ones
        // (minor bug 314).
        if let Some(w) = self.world.as_mut() {
            afm_engine::world::folk::voice::remember_shown(w);
        }
        // The guided week's tasks tick when their change is made (H12).
        if r.is_ok() {
            lane_handbook::after_call(self, cmd);
            learn::after_call(self, cmd, args);
            // Live talks: a box on a reply (the core fills this in).
            live_talk::after(self, cmd, args, &mut r);
        }
        if let Some(was) = watched {
            big::after(self.world.as_ref(), cmd, was);
        }
        if let (Some(s), Ok(v)) = (stash, r.as_mut()) {
            big::undo::keep(self, s, v);
        }
        // The forecasts (truth switch on): the day's run, and the pages' read.
        forecast::after(self, cmd, &mut r);
        r
    }

    /// A slice of a watched press of Next for you, or its end (`stop`): where
    /// it is while it plays on, the stop's own answer once it stands.
    fn play_gear(&mut self, mut g: lane_core::for_you::Going, stop: bool) -> Reply {
        self.autosave.make_way();
        let w = self.wm()?;
        let from = g.from();
        let filed = std::mem::take(&mut g.filed);
        let stood = if stop {
            g.stop(w)
        } else if let Some(s) = g.play(w) {
            s
        } else {
            let at = g.at(w);
            g.filed = filed;
            self.gear = Some(g);
            return Ok(at);
        };
        let mut r = views::stopped(w, from, &filed);
        lane_core::for_you::card(w, &mut r, &stood, true, from);
        Ok(r)
    }

    /// A slice of a watched holiday: where it is while it plays on, and once
    /// you are back (or end it, `stop`) the return's own answer.
    fn play_away(&mut self, mut a: lane_core::holiday::Away, stop: bool) -> Reply {
        let w = self.wm()?;
        let back = if stop { Some(a.stop(w)) } else { a.play(w, Some(lane_core::for_you::SLICE)) };
        // The week's freed rosters and lists go back, as after a Continue.
        memory::hand_back();
        let w = self.wm()?;
        match back {
            Some(b) => Ok(a.back(w, b)),
            None => {
                let at = a.at(w);
                self.away = Some(a);
                Ok(at)
            }
        }
    }

    fn run(&mut self, cmd: &str, args: &Value) -> Reply {
        let num = |k: &str| args.get(k).and_then(Value::as_u64);
        let id = || num("id").map(|v| v as u32).ok_or_else(|| "Missing id.".to_string());
        match cmd {
            "hello" => {
                Ok(json!({ "game": "AFM", "version": env!("CARGO_PKG_VERSION"), "loaded": self.world.is_some() }))
            }
            "library" => Ok(setup::library(self)),
            "build_world" => {
                let seed = num("seed").unwrap_or(2026) as u32;
                let years = num("history_years").unwrap_or(30) as u32;
                let scale = args.get("scale").and_then(Value::as_f64).unwrap_or(1.0);
                let engine_from = num("engine_from").map(|y| y as i32);
                // Fictional names (lane 10): colleges, conferences and NFL nicknames; towns stay real.
                let fictional = args.get("names").and_then(Value::as_str) == Some("fictional");
                let d = WorldOptions::default();
                // How many history seasons play high school on the engine
                // (quick checks pass 0; live seasons always do).
                let hs_engine_years = num("hs_engine_years").map_or(d.hs_engine_years, |n| Some(n as u32));
                lane_core::links::forget_names();
                let _ = jobs::take_handoff(std::path::Path::new(""));
                self.world = Some(World::new(WorldOptions {
                    seed,
                    history_years: years,
                    scale,
                    engine_from,
                    names: if fictional {
                        afm_engine::world::names::NameMode::Fictional
                    } else {
                        afm_engine::world::names::NameMode::Real
                    },
                    fictional_league: fictional,
                    hs_engine_years,
                    ..d
                }));
                self.save_path = None;
                self.ours = None;
                self.autosave.reset();
                if let Some(w) = self.world.as_mut() {
                    world_log::on_open(&self.home, w, None);
                    tallies::on_open(&self.home, w, None);
                }
                lane_faces::on_open(self);
                papers::on_open(self);
                Ok(json!({ "built": true }))
            }
            // A full world built on this machine, into the library (hours).
            "build_world_file" => {
                let seed = num("seed").unwrap_or(2026) as u32;
                let years = num("history_years").unwrap_or(30).clamp(1, 60) as u32;
                let scale = args.get("scale").and_then(Value::as_f64).unwrap_or(1.0);
                let fictional = args.get("names").and_then(Value::as_str) == Some("fictional");
                // Where the world stops (the Jan 1 start): Jan 1 unless asked for the morning after the Super Bowl.
                let jan1 = args.get("stop").and_then(Value::as_str) != Some("feb9");
                let worlds = self.home.join("worlds");
                // A played-on world still kept in memory goes first.
                let _ = jobs::take_handoff(std::path::Path::new(""));
                Ok(json!({ "name": jobs::build_named(&self.job, &worlds, seed, years, scale, fictional, jan1)? }))
            }
            // The Jan 1 start: a library world plays on to Jan 1 once and
            // stays in the library as its own world (minutes, beside the game).
            "play_on" => {
                let path = PathBuf::from(args.get("path").and_then(Value::as_str).ok_or("Missing path.")?);
                self.keep_unless_readable(cmd, args)?;
                // A played-on world still kept in memory goes first.
                let _ = jobs::take_handoff(std::path::Path::new(""));
                let name = jobs::play_on(&self.job, &self.home.join("worlds"), &path)?;
                // Only one full world in memory: the open one goes once the
                // play-on has started (the screens closed its career first).
                self.autosave.reset();
                self.world = None;
                self.save_path = None;
                self.ours = None;
                Ok(json!({ "name": name }))
            }
            "online_worlds" => jobs::online(&self.home.join("worlds")),
            "download_world" => {
                let tag = args.get("tag").and_then(Value::as_str).ok_or("Missing tag.")?;
                jobs::download(&self.job, &self.home.join("worlds"), tag)?;
                Ok(json!({ "started": true }))
            }
            "job" => Ok(jobs::status(&self.job)),
            "job_stop" => Ok(jobs::stop(&self.job)),
            "import_world" => {
                // Copies a world file into the library, where it stays for every new career.
                let path = PathBuf::from(args.get("path").and_then(Value::as_str).ok_or("Missing path.")?);
                let to = files::import_world(&path, &self.home.join("worlds"))?;
                Ok(serde_json::json!({ "path": to.to_string_lossy() }))
            }
            "open_world" | "load" => {
                let path = args.get("path").and_then(Value::as_str).ok_or("Missing path.")?;
                self.keep_unless_readable(cmd, args)?;
                // A world the play-on just wrote is still in memory.
                let handed = jobs::take_handoff(std::path::Path::new(path));
                // The last world goes first, with its log's writer (and any
                // autosave still writing it), before the new one is read: a
                // 30-year world holds about 6 GB, and reading a save while
                // the career or world you had open was still in memory held
                // two, 12 GB, which an 8 GB Mac can't give (the save "won't
                // load"). The screens ask you to close the open career first
                // (`leaveCareer`). Days not saved are kept by reading the
                // new file through first (above); past that, a file that
                // can't be read leaves no world open, which the screens show
                // as the start page.
                self.autosave.reset();
                self.world = None;
                self.save_path = None;
                self.ours = None;
                lane_core::links::forget_names();
                memory::hand_back();
                let w = match handed {
                    Some(w) => w,
                    None => setup::read(path)?,
                };
                self.world = Some(w);
                self.known.read(std::path::Path::new(path));
                self.save_path = (cmd == "load").then(|| PathBuf::from(path));
                if cmd == "load" {
                    career_save::on_load(self, std::path::Path::new(path));
                } else {
                    papers::on_open(self);
                }
                if let Some(w) = self.world.as_mut() {
                    world_log::on_open(&self.home, w, Some(std::path::Path::new(path)));
                    tallies::on_open(&self.home, w, Some(std::path::Path::new(path)));
                }
                // "Previously" shows each time a save opens, even one saved
                // the day it was last shown.
                self.wm()?.storylines.previously_seen = None;
                lane_core::after_days(self.wm()?);
                memory::hand_back();
                lane_faces::on_open(self);
                Ok(views::status(self.w()?))
            }
            "save" => career_save::save(self, args),
            "career_saves" => career_save::saves(self, args),
            "rename_save" => setup::rename_save(self, args),
            "delete_save" => setup::delete_save(self, args),
            "delete_world" => setup::delete_world(self, args),
            "reveal" => setup::reveal(self, args),
            // Going back to an older version (Settings): what it can't open, a
            // copy of your saves, and the pause on updates.
            "versions_check" => versions::check(self, args),
            "versions_backup" => versions::backup(self, args),
            "update_pin_get" => Ok(versions::pin_get(self)),
            "update_pin_set" => versions::pin_set(self, args),
            "update_pin_clear" => versions::pin_clear(self),
            "setup" => Ok(setup::options(self.w()?)),
            "similar" => Ok(setup::similar(self.w()?, args)),
            "towns" => Ok(setup::towns(self.w()?, args.get("state").and_then(Value::as_str).unwrap_or("TX"))),
            "jobs" => Ok(setup::jobs(self.w()?, args.get("level").and_then(Value::as_str).unwrap_or("college"))),
            "start_career" => {
                let w = self.wm()?;
                setup::start(w, args)?;
                lane_frontoffice::college::start_clean(w, args);
                lane_handbook::on_start(w, args);
                lane_core::after_days(w);
                let r = Ok(views::status(w));
                self.autosave.reset();
                r
            }
            "status" => Ok(views::status(self.w()?)),
            "card" => Ok(cards::card(self.w()?)),
            // A press of Next for you the screen is watching plays on
            // ("on") or ends where it stands ("stop").
            "continue" if matches!(args.get("run").and_then(Value::as_str), Some("on" | "stop")) => {
                let stop = args.get("run").and_then(Value::as_str) == Some("stop");
                let gear = self.gear.take();
                let w = self.wm()?;
                match gear.filter(|g| g.holds(w)) {
                    Some(g) => self.play_gear(g, stop),
                    // Something else moved the clock: nothing to play on.
                    None => Ok(json!({ "ended": true, "status": views::status(w) })),
                }
            }
            "continue" => {
                self.gear = None;
                let w = self.wm()?;
                // A coach you sent waits for your Yes or No: nobody gives it
                // for you. Before any meeting, so the screen's "hand them all to
                // your staff" never answers it; `staff: true` with a text
                // waiting is the tools and tests, and brings him home.
                if !afm_engine::world::front_office::errands::waiting(w).is_empty() {
                    if args.get("staff").and_then(Value::as_bool) != Some(true) {
                        return Ok(json!({ "status": views::status(w), "blocked": { "message": true } }));
                    }
                    afm_engine::world::front_office::errands::all_home(w);
                }
                // A meeting that waits for you holds the clock until you hold
                // it or hand it to your staff (the open-decisions list's
                // `holds`). `staff: true` hands every one on, as the day's
                // end always did: the tools and tests, and the screen's
                // "hand them all to your staff" when several wait.
                // `staff: "routine"` hands today's routine meetings on, the
                // ones still ahead today too, and the rest still hold it
                // (the seed 402 sanity check, item 26: "Hand today's
                // routine meetings to my staff").
                if args.get("staff").and_then(Value::as_str) == Some("routine") {
                    let ids: Vec<u32> = afm_engine::world::folk::scene::routine_today(w).iter().map(|s| s.id).collect();
                    for id in ids {
                        afm_engine::world::folk::scene::hand(w, id)?;
                    }
                }
                let waiting = afm_engine::world::decisions::holding(w);
                if !waiting.is_empty() {
                    if args.get("staff").and_then(Value::as_bool) == Some(true) {
                        for id in waiting {
                            afm_engine::world::folk::scene::hand(w, id)?;
                        }
                    } else {
                        let first = waiting[0];
                        let text = w
                            .folk
                            .scenes
                            .iter()
                            .find(|s| s.id == first)
                            .map(|s| lane_people::plain(&s.title))
                            .unwrap_or_default();
                        let more = waiting.len() - 1;
                        // Every meeting that waits, each with who takes it
                        // if you hand it on, so several can go at once.
                        let list = lane_core::needs::holding_rows(w);
                        // Today's routine meetings, the ones still ahead
                        // today too, each with what its man will do: one
                        // button hands them all on.
                        let routine = lane_core::needs::routine_rows(w);
                        return Ok(json!({
                            "status": views::status(w),
                            "blocked": { "meeting": first, "text": text, "more": more, "list": list, "routine": routine },
                        }));
                    }
                }
                // Only once the days will play: a meeting's answer above
                // leaves the save alone.
                self.autosave.make_way();
                let w = self.wm()?;
                let (from, filed) = (w.now(), views::desk_ids(w));
                // `until: "yours"`: Continue's second gear, Next for you
                // (lane T2), plays the stops through to the first one where
                // something is yours. Either way the card says what of yours
                // stands at the stop.
                let gear = args.get("until").and_then(Value::as_str) == Some("yours");
                if gear && args.get("run").and_then(Value::as_str) == Some("start") {
                    let g = lane_core::for_you::Going::new(w, filed);
                    return self.play_gear(g, false);
                }
                let stop = lane_core::for_you::press(w, gear);
                let mut r = views::stopped(w, from, &filed);
                lane_core::for_you::card(w, &mut r, &stop, gear, from);
                Ok(r)
            }
            "day" | "finish_day" => {
                // A whole day: the rest of today, then to your next stop.
                // `day` is the debug tools' and never asks; `finish_day` is
                // the live game's "Finish the day", which names what the day
                // skips first (`big::TIME_ASKS`, lane T5).
                // After your game it stops the next morning at 8 AM, on the
                // morning after's page (sanity check J22).
                let w = self.wm()?;
                let (from, filed) = (w.now(), views::desk_ids(w));
                // A game played live is kept by the day's own steps at its
                // final whistle, so it is read once the night has played.
                let day = w.today;
                w.next_day();
                let after = cmd == "finish_day" && w.seat_games().last().is_some_and(|g| g.date == day);
                if after {
                    w.on_to_morning_after();
                }
                lane_core::after_days(w);
                let mut r = views::stopped(w, from, &filed);
                if after && let Some(a) = lane_gameday::after::open(w) {
                    r["after"] = a;
                }
                Ok(r)
            }
            // A holiday the screen is watching plays on ("on") or ends where
            // it stands ("stop"); "start" begins one. Without `run` it plays
            // in one call, as the tools and tests ask.
            "holiday" => {
                let run = args.get("run").and_then(Value::as_str);
                let away = self.away.take();
                let w = self.wm()?;
                if matches!(run, Some("on" | "stop")) {
                    return match away.filter(|a| a.holds(w)) {
                        Some(a) => self.play_away(a, run == Some("stop")),
                        // Something else moved the clock: nothing to play on.
                        None => Ok(json!({ "ended": true, "status": views::status(w) })),
                    };
                }
                let mut a = lane_core::holiday::Away::new(w, args);
                if run == Some("start") {
                    return self.play_away(a, false);
                }
                let back = a.play(w, None).expect("a holiday without a slice plays to its end");
                memory::hand_back();
                Ok(a.back(w, back))
            }
            "home" => Ok(views::home(self.w()?)),
            "inbox" => Ok(views::inbox(self.w()?, num("days").unwrap_or(60) as i32)),
            "news" => Ok(views::news(self.w()?, args)),
            "calendar" => Ok(views::calendar(self.w()?)),
            "team" => Ok(views::team(self.w()?, views::TeamRef::from_args(self.w()?, args)?)),
            "roster" => Ok(views::roster(self.w()?, views::TeamRef::from_args(self.w()?, args)?)),
            "standings" => Ok(views::standings(self.w()?, args)),
            "staff" => Ok(views::staff(self.w()?, views::TeamRef::from_args(self.w()?, args)?)),
            "depth" => Ok(views::depth(self.w()?)),
            "set_depth" => views::set_depth(self.wm()?, args),
            "training" => Ok(views::training(self.w()?)),
            "recruiting" => Ok(views::recruiting(self.w()?)),
            "contracts" => Ok(views::contracts(self.w()?)),
            "set_focus" => views::set_focus(self.wm()?, args),
            "player" => views::player(self.w()?, id()?),
            "coach" => views::coach(self.w()?, num("id").ok_or("Missing id.")? as usize),
            "games" => Ok(views::my_games(self.w()?)),
            "game" => views::game(self.w()?, num("index").ok_or("Missing index.")? as usize),
            "search" => Ok(views::search(self.w()?, args.get("q").and_then(Value::as_str).unwrap_or(""))),
            "you" => Ok(views::you(self.w()?)),
            "note_add" => {
                let text = args.get("text").and_then(Value::as_str).ok_or("Missing text.")?.to_string();
                let pid = id()?;
                let w = self.wm()?;
                w.add_note(pid, text);
                views::player(w, pid)
            }
            "note_delete" => {
                let pid = id()?;
                let k = num("note").ok_or("Missing note.")? as usize;
                let w = self.wm()?;
                w.delete_note(pid, k);
                views::player(w, pid)
            }
            "bug" => {
                self.autosave.cancel();
                setup::bug_pack(self, args)
            }
            "autosave_tick" => autosave::tick(self),
            "autosave_status" => Ok(self.autosave.status()),
            "forecast_status" => forecast::status(self),
            _ => {
                // The final build's lanes each answer their own commands.
                type Lane = fn(&mut Game, &str, &Value) -> Option<Reply>;
                const LANES: &[Lane] = &[
                    lane_core::call,
                    lane_coach::call,
                    lane_gameday::call,
                    lane_money::call,
                    lane_people::call,
                    lane_planned::call,
                    lane_pools::call,
                    lane_roster_count::call,
                    lane_schools::call,
                    lane_scouting::call,
                    lane_stories::call,
                    lane_storylines::call,
                    lane_legacy::call,
                    lane_frontoffice::call,
                    lane_training::call,
                    lane_faces::call,
                    lane_views::call,
                    lane_ratings::call,
                    lane_boards::call,
                    lane_find::call,
                    lane_gameplan::call,
                    lane_schedule::call,
                    lane_squadboards::call,
                    lane_draftroom::call,
                    lane_cfl::call,
                    lane_evaluate::call,
                    lane_calendar::call,
                    lane_coaching::call,
                    lane_hiring::call,
                    lane_logos::call,
                    lane_editor::call,
                    lane_help::call,
                    lane_paths::call,
                    lane_film::call,
                    lane_signing::call,
                    lane_portalday::call,
                    lane_portraits::call,
                    lane_handbook::call,
                    lane_groundzero::call,
                    lane_ground_people::call,
                    lane_favors::call,
                    lane_ground_winter::call,
                    lane_ground::call,
                    lane_groundweek::call,
                    lane_groundstaff::call,
                    lane_race::call,
                    lane_hunt::call,
                    lane_leads::call,
                    lane_campaign::call,
                    lane_capital::call,
                    lane_capital_drive::call,
                    lane_capital_project::call,
                    lane_capital_pecking::call,
                    lane_capital_seat::call,
                    lane_compliance::call,
                    lane_capital_campus::call,
                    lane_data::call,
                    notebook::call,
                    live_talk::call,
                ];
                for lane in LANES {
                    if let Some(r) = lane(self, cmd, args) {
                        return r;
                    }
                }
                Err(format!("Unknown command: {cmd}"))
            }
        }
    }
}

/// Where the game keeps its files: `AFM_HOME`, else the Mac's Application
/// Support folder, else `~/.afm`.
pub fn default_home() -> PathBuf {
    if let Ok(h) = std::env::var("AFM_HOME") {
        return PathBuf::from(h);
    }
    let home = std::env::var("HOME").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("."));
    if cfg!(target_os = "macos") { home.join("Library/Application Support/AFM") } else { home.join(".afm") }
}

/// The screens share one page: a top-level name declared in two scripts
/// lets the later one silently replace the earlier (bug 251, and the film
/// stills' drawer that broke Find's board button, 2026-11-04).
#[cfg(test)]
mod screen_names {
    #[test]
    fn no_two_screens_declare_the_same_name() {
        let ui = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../app/ui");
        let index = std::fs::read_to_string(ui.join("index.html")).unwrap();
        let mut seen: std::collections::HashMap<String, String> = std::collections::HashMap::new();
        let mut clashes = Vec::new();
        for src in index.split("<script src=\"").skip(1).filter_map(|s| s.split('"').next()) {
            let Ok(text) = std::fs::read_to_string(ui.join(src)) else { continue };
            for line in text.lines() {
                let rest = ["async function ", "function ", "const ", "let ", "var ", "class "]
                    .iter()
                    .find_map(|k| line.strip_prefix(k));
                let Some(rest) = rest else { continue };
                let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '$').collect();
                if name.is_empty() {
                    continue;
                }
                if let Some(first) = seen.insert(name.clone(), src.to_string())
                    && first != src
                {
                    clashes.push(format!("{name}: {first} and {src}"));
                }
            }
        }
        assert!(clashes.is_empty(), "names declared in two screens: {clashes:?}");
    }
}

/// A level rating is his place on his group's 1-99 scale, not his rating,
/// so it never shows without the words that say where it stands, "89 among
/// seniors" (sanity check seed 402, O3). Before it the player page cut the
/// number off "Senior level 89" with a pattern and showed it alone in large
/// type beside his rating's range, and each screen labelled it its own way.
/// Every screen line that reads the game's `level_rating` draws it with
/// `standing()` (`app.js`).
#[cfg(test)]
mod level_standing {
    #[test]
    fn every_level_rating_on_screen_says_where_it_stands() {
        let ui = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../app/ui");
        let index = std::fs::read_to_string(ui.join("index.html")).unwrap();
        let (mut bare, mut drawn) = (Vec::new(), 0);
        for src in index.split("<script src=\"").skip(1).filter_map(|s| s.split('"').next()) {
            let Ok(text) = std::fs::read_to_string(ui.join(src)) else { continue };
            for (n, line) in text.lines().enumerate() {
                let code = line.trim_start();
                if !line.contains("level_rating") || code.starts_with("//") || code.starts_with('*') {
                    continue;
                }
                if line.contains("standing(") {
                    drawn += 1;
                } else {
                    bare.push(format!("{src}:{}", n + 1));
                }
            }
        }
        assert!(bare.is_empty(), "a level rating drawn without standing(): {bare:?}");
        assert!(drawn >= 5, "the peek, the read card, the hero, compare and the squad boards draw it: {drawn}");
    }
}

/// The player page's tabs live in one table, `PLAYER_TAB_GROUPS` in
/// `screens/core.js`: the groups on the top row, each with its own tabs.
/// Before it each lane slid its tab in after another one while its script
/// loaded, so the row grew to 18 and its order rested on the load order
/// (sanity check seed 402, N2). A tab drawn but not in the table never
/// shows, a tab in it that nothing draws is a hole, and a tab drawn twice
/// loses the first drawing.
#[cfg(test)]
mod player_tabs {
    /// The strings in double quotes on a line, in order.
    fn quoted(line: &str) -> Vec<String> {
        line.split('"').skip(1).step_by(2).map(str::to_string).collect()
    }

    #[test]
    fn every_player_tab_is_in_the_one_table() {
        let ui = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../app/ui");
        let index = std::fs::read_to_string(ui.join("index.html")).unwrap();
        let core = std::fs::read_to_string(ui.join("screens/core.js")).unwrap();
        // The lines inside a top-level `[` or `{` up to its own closing line.
        let block = |open: &str| {
            let at = core.find(open).unwrap_or_else(|| panic!("`{open}` in screens/core.js"));
            let close = if open.ends_with('[') { "\n];" } else { "\n};" };
            let end = core[at..].find(close).unwrap_or_else(|| panic!("the end of `{open}`"));
            core[at..at + end].lines().skip(1).map(str::to_string).collect::<Vec<_>>()
        };

        // The table: one ["Group", ["Tab", ...]] row a line.
        let mut groups: Vec<(String, Vec<String>)> = Vec::new();
        for line in block("const PLAYER_TAB_GROUPS = [") {
            let mut q = quoted(&line);
            if !q.is_empty() {
                let group = q.remove(0);
                groups.push((group, q));
            }
        }
        assert!(groups.len() >= 4, "the table's rows: {groups:?}");
        let listed: Vec<&String> = groups.iter().flat_map(|(_, tabs)| tabs).collect();
        let mut twice: Vec<&String> =
            listed.iter().filter(|t| listed.iter().filter(|u| u == t).count() > 1).copied().collect();
        twice.dedup();
        assert!(twice.is_empty(), "tabs in two places in the table: {twice:?}");
        // A group's name opens that group: it must not name a tab elsewhere.
        for (group, tabs) in &groups {
            let elsewhere = groups.iter().any(|(g, t)| g != group && t.contains(group));
            assert!(!elsewhere, "the group {group} is named like a tab in another group");
            assert!(!tabs.is_empty(), "the group {group} has no tabs");
        }

        // Who draws each tab: the base tabs (`const PT = {` keys, two
        // spaces in), then every lane's playerTab("Name", ...).
        let mut drawn: Vec<(String, String)> = Vec::new();
        for line in block("const PT = {") {
            let Some(rest) = line.strip_prefix("  ") else { continue };
            let name = match rest.chars().next() {
                Some('"') => rest[1..].split('"').next().map(str::to_string),
                Some(c) if c.is_ascii_uppercase() => {
                    rest.split(':').next().filter(|n| !n.contains(' ') && !n.contains('(')).map(str::to_string)
                }
                _ => None,
            };
            if let Some(name) = name {
                drawn.push((name, "screens/core.js (PT)".to_string()));
            }
        }
        for src in index.split("<script src=\"").skip(1).filter_map(|s| s.split('"').next()) {
            let Ok(text) = std::fs::read_to_string(ui.join(src)) else { continue };
            assert!(
                !text.contains("PLAYER_TABS"),
                "{src} uses PLAYER_TABS, gone since sanity check N2: put the tab's name in PLAYER_TAB_GROUPS and draw it with playerTab(name, {{ show, draw }})"
            );
            for part in text.split("playerTab(\"").skip(1) {
                drawn.push((part.split('"').next().unwrap_or_default().to_string(), src.to_string()));
            }
        }

        let unlisted: Vec<&(String, String)> = drawn.iter().filter(|(n, _)| !listed.contains(&n)).collect();
        assert!(unlisted.is_empty(), "tabs drawn but not in PLAYER_TAB_GROUPS, so they never show: {unlisted:?}");
        let undrawn: Vec<&&String> = listed.iter().filter(|t| !drawn.iter().any(|(n, _)| n == **t)).collect();
        assert!(undrawn.is_empty(), "tabs in PLAYER_TAB_GROUPS that nothing draws: {undrawn:?}");
        let doubled: Vec<&(String, String)> =
            drawn.iter().filter(|(n, _)| drawn.iter().filter(|(m, _)| m == n).count() > 1).collect();
        assert!(doubled.is_empty(), "tabs drawn twice, the later drawing wins: {doubled:?}");
    }
}

/// The sidebar is one table (`app/ui/nav.js`; sanity check seed 402, lane
/// N1). Each lane used to add its own lines while its script loaded (63
/// `navAdd` calls in 37 files), so nothing owned the order and a new screen
/// could land anywhere or nowhere. Every screen the page registers has its
/// row in the table, every row names a screen that exists, each line sits in
/// a section the table has, each tab is drawn by a host, and no other script
/// adds to the sidebar.
#[cfg(test)]
mod nav_table {
    use std::collections::BTreeMap;

    /// The keys a script registers: `screens.key = ...` or
    /// `screens["key"] = ...` (also `??=` and `||=`), never `==`.
    fn registered(text: &str) -> Vec<String> {
        let mut out = Vec::new();
        let b = text.as_bytes();
        let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$';
        let mut from = 0;
        while let Some(at) = text[from..].find("screens") {
            let i = from + at;
            from = i + 7;
            if i > 0 && (word(b[i - 1]) || b[i - 1] == b'.') {
                continue;
            }
            let rest = &text[i + 7..];
            let (key, after) = if let Some(r) = rest.strip_prefix('.') {
                let n = r.bytes().take_while(|c| word(*c)).count();
                (&r[..n], &r[n..])
            } else if let Some(r) = rest.strip_prefix("[\"") {
                let Some(n) = r.find("\"]") else { continue };
                (&r[..n], &r[n + 2..])
            } else {
                continue;
            };
            let after = after.trim_start();
            let assigns = after.starts_with("??=")
                || after.starts_with("||=")
                || (after.starts_with('=') && !after[1..].starts_with(['=', '>']));
            if !key.is_empty() && assigns {
                out.push(key.to_string());
            }
        }
        out
    }

    /// The lines of a `const NAME = [` ... `];` block in nav.js.
    fn block<'a>(nav: &'a str, name: &str) -> Vec<&'a str> {
        let start = nav.find(&format!("const {name} = [")).unwrap_or_else(|| panic!("nav.js has no {name}"));
        nav[start..].lines().skip(1).take_while(|l| !l.starts_with("];")).collect()
    }
    /// The text of `field: "value"` on a row line.
    fn field<'a>(line: &'a str, name: &str) -> Option<&'a str> {
        let at = line.find(&format!("{name}: \""))? + name.len() + 3;
        line[at..].split('"').next()
    }

    /// An assistant's first week never sends him to a desk that is his head
    /// coach's (`when: "head"`).
    #[test]
    fn an_assistants_week_opens_only_his_own_screens() {
        let ui = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../app/ui");
        let nav = std::fs::read_to_string(ui.join("nav.js")).unwrap();
        let rows = block(&nav, "NAV_SCREENS");
        let head: Vec<&str> =
            rows.iter().filter(|l| field(l, "when") == Some("head")).filter_map(|l| field(l, "go")).collect();
        assert!(head.contains(&"nil_desk"), "nav.js marks the head coach's desks");
        for go in crate::lane_handbook::assistant_screens() {
            assert!(!head.contains(&go), "{go} is the head coach's desk");
        }
    }

    #[test]
    fn every_screen_is_in_the_sidebar_table() {
        let ui = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../app/ui");
        let index = std::fs::read_to_string(ui.join("index.html")).unwrap();
        let scripts: Vec<&str> = index.split("<script src=\"").skip(1).filter_map(|s| s.split('"').next()).collect();
        assert!(scripts.contains(&"nav.js"), "index.html must load nav.js, the sidebar's table");
        let nav = std::fs::read_to_string(ui.join("nav.js")).unwrap();

        // Every screen the page registers, and where.
        let mut screens: BTreeMap<String, String> = BTreeMap::new();
        let mut strays = Vec::new();
        for src in &scripts {
            let text = std::fs::read_to_string(ui.join(src)).unwrap_or_else(|e| panic!("{src}: {e}"));
            for key in registered(&text) {
                screens.entry(key).or_insert_with(|| src.to_string());
            }
            if *src != "nav.js" {
                for word in ["navAdd", "NAV_SECS", "NAV_SCREENS", "NAV_SECTIONS"] {
                    if text.contains(word) {
                        strays.push(format!("{src} uses {word}"));
                    }
                }
            }
        }
        assert!(
            strays.is_empty(),
            "only nav.js changes the sidebar (read it with navVisible and navLabel): {strays:?}"
        );

        let sections: Vec<&str> = block(&nav, "NAV_SECTIONS").iter().filter_map(|l| field(l, "key")).collect();
        let hosts = std::fs::read_to_string(ui.join("screens/hosts.js")).unwrap();
        let mut rows: BTreeMap<String, usize> = BTreeMap::new();
        let mut bad = Vec::new();
        for line in block(&nav, "NAV_SCREENS").iter().map(|l| l.trim()) {
            if !line.starts_with("{ go: \"") {
                continue;
            }
            let key = field(line, "go").unwrap().to_string();
            *rows.entry(key.clone()).or_default() += 1;
            // A line's section, or one a seat (`sec: { nfl: "nflground", _: "scout" }`).
            let secs: Vec<&str> = match field(line, "sec") {
                Some(sec) => vec![sec],
                None => line
                    .find("sec: {")
                    .map(|at| {
                        line[at + 6..].split('}').next().unwrap_or_default().split('"').skip(1).step_by(2).collect()
                    })
                    .unwrap_or_default(),
            };
            let tab = line.contains("tab: true");
            let page = line.contains("page: true");
            if [!secs.is_empty(), tab, page].iter().filter(|x| **x).count() != 1 {
                bad.push(format!("{key}: a row is one of a line (sec), a tab (tab: true) or a page (page: true)"));
            }
            for sec in secs.iter().filter(|sec| !sections.contains(sec)) {
                bad.push(format!("{key}: no section \"{sec}\" in NAV_SECTIONS"));
            }
            if tab && !hosts.contains(&format!("go: \"{key}\"")) {
                bad.push(format!("{key}: a tab no host draws (hosts.js, hostTabs)"));
            }
            if !screens.contains_key(&key) {
                bad.push(format!("{key}: no screen registers this key"));
            }
        }
        for (key, n) in &rows {
            if *n > 1 {
                bad.push(format!("{key}: {n} rows"));
            }
        }
        for (key, src) in &screens {
            if !rows.contains_key(key) {
                bad.push(format!("{key} ({src}): not in the sidebar's table; add its row to NAV_SCREENS in nav.js (a line, a tab or a page)"));
            }
        }
        assert!(bad.is_empty(), "the sidebar's table (app/ui/nav.js) and the screens disagree:\n{}", bad.join("\n"));
        assert!(rows.len() > 100, "nav.js lists every screen: {} rows", rows.len());
    }

    /// The page ids a row's `help` names: one, or one a seat. None for
    /// `help: false`; `Err` when the row has no `help`.
    fn help_ids(line: &str) -> Result<Vec<&str>, ()> {
        let rest = &line[line.find(" help: ").ok_or(())? + 7..];
        let value = match rest.as_bytes().first() {
            Some(b'{') => rest.split('}').next().unwrap_or_default(),
            Some(b'"') => rest.get(..rest[1..].find('"').ok_or(())? + 2).ok_or(())?,
            _ if rest.starts_with("false") => "",
            _ => return Err(()),
        };
        Ok(value.split('"').skip(1).step_by(2).collect())
    }

    /// Every screen's "?" opens the Handbook page its row names. The map
    /// used to live apart from the table, and a screen it didn't name
    /// opened the calendar page without a word (about 37 of them).
    #[test]
    fn every_screen_opens_a_handbook_page() {
        let ui = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../app/ui");
        let index = std::fs::read_to_string(ui.join("index.html")).unwrap();
        let nav = std::fs::read_to_string(ui.join("nav.js")).unwrap();
        let mut pages = Vec::new();
        let mut marked = Vec::new();
        let mut related = Vec::new();
        let mut bad = Vec::new();
        for src in index.split("<script src=\"").skip(1).filter_map(|s| s.split('"').next()) {
            let text = std::fs::read_to_string(ui.join(src)).unwrap_or_else(|e| panic!("{src}: {e}"));
            // A second page or list under one name writes over the first.
            for part in text.split("hbAdd({").skip(1) {
                let Some(id) = part.split("id: \"").nth(1).and_then(|s| s.split('"').next()) else { continue };
                if pages.contains(&id.to_string()) {
                    bad.push(format!("{src}: a second Handbook page \"{id}\""));
                }
                pages.push(id.to_string());
                if let Some(rel) = part.split("rel: [").nth(1).and_then(|s| s.split(']').next()) {
                    related.extend(rel.split('"').skip(1).step_by(2).map(|r| (id.to_string(), r.to_string())));
                }
            }
            for part in text.split("hbScreen(\"").skip(1) {
                let screen = part.split('"').next().unwrap_or_default().to_string();
                if marked.contains(&screen) {
                    bad.push(format!("{src}: a second hbScreen(\"{screen}\")"));
                }
                marked.push(screen);
            }
        }
        for (from, to) in &related {
            if !pages.contains(to) {
                bad.push(format!("page {from}: related page \"{to}\" doesn't exist"));
            }
        }
        let mut rows = 0;
        for line in block(&nav, "NAV_SCREENS").iter().map(|l| l.trim()) {
            if !line.starts_with("{ go: \"") {
                continue;
            }
            rows += 1;
            let key = field(line, "go").unwrap();
            let Ok(ids) = help_ids(line) else {
                bad.push(format!("{key}: no `help` on its row: name the Handbook page its \"?\" opens"));
                continue;
            };
            if ids.is_empty() && !line.contains("page: true") && key != "handbook" {
                bad.push(format!("{key}: a line or a tab always has a Handbook page"));
            }
            for id in ids {
                if !pages.iter().any(|p| p == id) {
                    bad.push(format!("{key}: no Handbook page \"{id}\" (hbAdd)"));
                }
            }
        }
        assert!(bad.is_empty(), "the Handbook and the screens disagree:\n{}", bad.join("\n"));
        assert!(rows > 100 && pages.len() > 25, "{rows} rows, {} pages", pages.len());
    }

    /// Out of work is a seat of its own (sanity check seed 402, lane N5):
    /// a coach with no team sees only the rows marked `out: true`, never a
    /// page about a team he doesn't have, and no seat test lets a missing
    /// seat pass as every seat (the cause of 28 dead lines after a firing).
    #[test]
    fn out_of_work_is_a_seat_of_its_own() {
        let ui = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../app/ui");
        let nav = std::fs::read_to_string(ui.join("nav.js")).unwrap();
        let mut bad = Vec::new();
        let mut out = Vec::new();
        let mut daily = 0;
        for line in block(&nav, "NAV_SCREENS").iter().map(|l| l.trim()) {
            if !line.starts_with("{ go: \"") || !line.contains(", out: true") {
                continue;
            }
            let key = field(line, "go").unwrap().to_string();
            // A section by seat (`sec: { nfl: "nflground", _: "data" }`):
            // out of work reads its own, else the rest's.
            let by_seat = line.split_once("sec: {").and_then(|(_, r)| r.split_once('}')).map(|(m, _)| m);
            let sec = match by_seat {
                Some(m) => {
                    let of = |k: &str| {
                        m.split_once(&format!("{k}: \"")).and_then(|(_, r)| r.split_once('"')).map(|(v, _)| v)
                    };
                    of("out").or_else(|| of("_"))
                }
                None => field(line, "sec"),
            };
            // A tab takes its seats from its host (hosts.js); a page opened
            // only from a link is in no list.
            if sec.is_none() && !line.contains("find: true") {
                bad.push(format!("{key}: only a line or a page the search finds can be out of work's"));
            }
            // Out of work has no team: nothing in the sections about one.
            if let Some(s) = sec
                && ["team", "office", "ground", "scout", "capital"].contains(&s)
            {
                bad.push(format!("{key}: out of work has no team, so nothing in \"{s}\""));
            }
            // Every condition is about a job; out of work's lines hold for
            // every coach between jobs.
            if field(line, "when").is_some() {
                bad.push(format!("{key}: an out-of-work line asks nothing of a job"));
            }
            daily += usize::from(sec == Some("daily"));
            out.push(key);
        }
        // The agreed short list: the job market (out of work, Home), the
        // inbox, the calendar and your career; save and load are the
        // sidebar's foot.
        for key in ["home", "inbox", "calendar", "you"] {
            if !out.iter().any(|k| k == key) {
                bad.push(format!("{key}: out of work keeps it"));
            }
        }
        if daily > 6 {
            bad.push(format!("out of work's list on top is short: {daily} lines"));
        }
        // A test against a list of seats never lets a missing seat through
        // as every seat (`!seat || ... .includes(seat)`).
        let index = std::fs::read_to_string(ui.join("index.html")).unwrap();
        for src in index.split("<script src=\"").skip(1).filter_map(|s| s.split('"').next()) {
            let text = std::fs::read_to_string(ui.join(src)).unwrap_or_default();
            for (n, line) in text.lines().enumerate() {
                if line.contains("!seat ||") && line.contains(".includes(seat)") {
                    bad.push(format!(
                        "{src}:{}: `!seat ||` lets out of work pass every seat's list; out of work is the seat \"out\"",
                        n + 1
                    ));
                }
            }
        }
        assert!(bad.is_empty(), "out of work's sidebar (app/ui/nav.js, `out: true`):\n{}", bad.join("\n"));
    }
}

/// One row of tabs per page (`app/ui/screens/hosts.js`; sanity check seed
/// 402, lane N3). A host draws several pages under one sidebar line as tabs.
/// The pages were wrapped whole, so each kept its own row of tabs under the
/// host's: two rows, "Profile" over "Profile" on Your career. A page a host
/// draws marks its own row with `pageTabs` (core.js) and the host lifts it
/// into its bar as the second row. This reads every page a host draws and
/// fails on a tab row its screen draws in place. Every tab row is
/// Showtime's `stTabs`, by itself or through core.js's `tabs` and `tabRow`
/// (lane K2; `.github/scripts/tabs_switches.py` fails on one by hand).
#[cfg(test)]
mod one_tab_row {
    /// The keys of every page a host draws: each `hostTabs("key", [...])`
    /// and the `go: "..."` of its parts.
    fn hosted(hosts: &str) -> Vec<String> {
        let mut out = Vec::new();
        for call in hosts.split("hostTabs(\"").skip(1) {
            let Some(end) = call.find("]);") else { continue };
            let call = &call[..end];
            out.push(call.split('"').next().unwrap_or_default().to_string());
            for part in call.split("go: \"").skip(1) {
                out.push(part.split('"').next().unwrap_or_default().to_string());
            }
        }
        out.sort();
        out.dedup();
        out
    }

    /// The text of each `screens.key = ...` a script writes at its top
    /// level: to the line `};` for a function body, else its one line.
    fn bodies<'a>(text: &'a str, key: &str) -> Vec<&'a str> {
        let head = format!("screens.{key} = ");
        let mut out = Vec::new();
        let mut from = 0;
        while let Some(at) = text[from..].find(&head) {
            let i = from + at;
            from = i + head.len();
            if i > 0 && text.as_bytes()[i - 1] != b'\n' {
                continue;
            }
            let line_end = text[i..].find('\n').map_or(text.len(), |n| i + n);
            let end = if text[i..line_end].trim_end().ends_with('{') {
                text[i..].find("\n};").map_or(text.len(), |n| i + n)
            } else {
                line_end
            };
            out.push(&text[i..end]);
        }
        out
    }

    /// Whether the text at `at` sits inside a `pageTabs(...)` call.
    fn marked(body: &str, at: usize) -> bool {
        let Some(open) = body[..at].rfind("pageTabs(") else { return false };
        let mut depth = 0i32;
        for c in body[open + "pageTabs".len()..at].chars() {
            match c {
                '(' => depth += 1,
                ')' => depth -= 1,
                _ => {}
            }
        }
        depth > 0
    }

    #[test]
    fn a_page_a_host_draws_hands_its_tab_row_up() {
        let ui = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../app/ui");
        let index = std::fs::read_to_string(ui.join("index.html")).unwrap();
        let scripts: Vec<&str> = index.split("<script src=\"").skip(1).filter_map(|s| s.split('"').next()).collect();
        let pages = hosted(&std::fs::read_to_string(ui.join("screens/hosts.js")).unwrap());
        assert!(pages.len() > 15, "hosts.js draws {} pages", pages.len());
        let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'.';
        let mut bad = Vec::new();
        let mut seen = 0;
        for src in &scripts {
            let text = std::fs::read_to_string(ui.join(src)).unwrap_or_else(|e| panic!("{src}: {e}"));
            for key in &pages {
                for body in bodies(&text, key) {
                    seen += 1;
                    let b = body.as_bytes();
                    for needle in ["tabs(", "tabRow(", "stTabs("] {
                        let mut from = 0;
                        while let Some(at) = body[from..].find(needle) {
                            let i = from + at;
                            from = i + needle.len();
                            let call = needle.ends_with('(');
                            if call && i > 0 && word(b[i - 1]) {
                                continue;
                            }
                            if !marked(body, i) {
                                bad.push(format!("{src}, screens.{key}: a tab row drawn in place ({needle}...); mark it with pageTabs(...) so its host lifts it into its bar"));
                            }
                        }
                    }
                }
            }
        }
        assert!(seen >= pages.len(), "found {seen} page functions for {} hosted pages", pages.len());
        assert!(bad.is_empty(), "a page a host draws shows a second row of tabs:\n{}", bad.join("\n"));
    }

    /// A host takes each page as it stands when hosts.js runs. A script
    /// loaded after it that wraps one of those pages wraps the host instead,
    /// and draws its own views outside it: History's Conference champions,
    /// State champions and awards by award lost the host's row, so Team
    /// history couldn't be reached from them, and the Team history tab
    /// opened History again while one of them was picked (data.js).
    #[test]
    fn hosts_load_after_every_screen() {
        let ui = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../app/ui");
        let index = std::fs::read_to_string(ui.join("index.html")).unwrap();
        let scripts: Vec<&str> = index.split("<script src=\"").skip(1).filter_map(|s| s.split('"').next()).collect();
        let at = scripts.iter().position(|s| *s == "screens/hosts.js").expect("index.html loads screens/hosts.js");
        let after = &scripts[at + 1..];
        assert!(
            after.is_empty(),
            "screens/hosts.js must load last in index.html, after every screen it wraps; load these before it: {}",
            after.join(", ")
        );
    }
}

/// Opening a world or a save closes the one you had open before it reads
/// the file, so two 30-year worlds (about 6 GB each) are never in memory at
/// once (Cain's seed 181 saves that "won't load" on an 8 GB Mac,
/// 2026-11-17).
#[cfg(test)]
mod open_order {
    use super::Game;
    use afm_engine::world::{World, WorldOptions};
    use serde_json::json;

    #[test]
    fn the_open_world_goes_before_the_next_is_read() {
        let home = std::env::temp_dir().join(format!("afm-open-order-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        let mut g = Game::new(home.clone());
        let w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
        let good = home.join("saves").join("small.afmsave");
        crate::setup::write(&w, &good).unwrap();
        let bad = home.join("saves").join("broken.afmsave");
        std::fs::write(&bad, b"AFMWORLD not a world").unwrap();

        g.world = Some(w);
        // A file that can't be read: the open world went first, so none is left.
        assert!(g.call("load", &json!({ "path": bad.display().to_string() })).is_err());
        assert!(g.world.is_none(), "the open world is dropped before the next file is read");
        assert_eq!(g.call("hello", &json!({})).unwrap()["loaded"], false);
        // A good file opens as before.
        g.call("load", &json!({ "path": good.display().to_string() })).unwrap();
        assert_eq!(g.call("hello", &json!({})).unwrap()["loaded"], true);
        let _ = std::fs::remove_dir_all(&home);
    }
}
