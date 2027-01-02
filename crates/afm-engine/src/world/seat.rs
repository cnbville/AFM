//! Your seat in the world (section 8): what the game keeps for your own
//! team beyond what every AI team has. Your games' full box scores and play
//! logs, your depth chart, and plain reads of the season state the screens
//! need. Nothing here changes an AI team; a world without a seat plays
//! exactly as before.

use crate::calendar::date_text;
use crate::calendar::{Date, Moment};
use crate::game::GameStats;
use crate::positions::Position;
use crate::same::Same;

use super::front_office as fo;
use super::{World, pro};

/// One of your team's games, kept whole for its game page: the box score,
/// every play with the caller's reasons, and each side's name that day.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct SeatGame {
    pub date: Date,
    pub level: crate::calendar::Level,
    /// High school, college program or NFL club index of each side (home, away).
    pub teams: [usize; 2],
    pub names: [String; 2],
    pub stats: GameStats,
    /// Everything that decided the game, packed (`ReplaySetup::pack`, about
    /// 50 KB), so the film can be played again from its seed. Empty for a
    /// game kept before the views were built.
    #[serde(default)]
    pub replay: Vec<u8>,
    /// Your drawings on the film (film-room tool 1), saved with the clip.
    #[serde(default)]
    pub marks: Vec<FilmMark>,
    /// The players in it who have since left football, and so the world:
    /// their names for its pages (`seat_names::keep`).
    #[serde(default)]
    pub gone: Vec<super::seat_names::Gone>,
    /// What the home side was expected to win by before the game: the
    /// closing line where the books hung one, 0 at a neutral site without
    /// one. None for a home game with no line (and games kept before).
    #[serde(default)]
    pub spread: Option<f32>,
    /// Neither side was at home. Read it with `World::game_neutral`, which
    /// covers a game kept before this was.
    #[serde(default)]
    pub neutral: bool,
    /// The game's talks (dialogue D4-D6).
    #[serde(default)]
    pub talks: crate::game::talk::Record,
    /// The final whistle's moment, Eastern (the six-part day). None for
    /// games kept before.
    #[serde(default)]
    pub whistle: Option<Moment>,
    /// The side you coached (0 home, 1 away). None for games kept before:
    /// either side that is your team now.
    #[serde(default)]
    pub mine: Option<u8>,
    /// Your pro club's men out hurt at kickoff or hurt in it and done for
    /// the game (`pro::games::seat_hurt`): a pro's injuries are not on your
    /// trainers' list. Empty at a school, whose list has them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hurt: Vec<u32>,
    /// The men you held back because nothing rode on the game (`rest`): it
    /// says nothing about their place.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rested: Vec<u32>,
}

/// A drawing on a paused frame of the film: a line, an arrow, a circle or
/// a free hand, on the turf in field yards (x from the left end line of
/// the field as the view shows it, 0-120; y across, 0-53.3), so it sits
/// in the same spot in the 2D and 3D views and under every camera.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct FilmMark {
    /// The play's number in the game's play log and the moment, seconds
    /// into the snap.
    pub play: u32,
    pub t: f32,
    /// 0 line, 1 arrow, 2 circle, 3 free hand.
    pub kind: u8,
    /// 0 yellow, 1 red, 2 white, 3 blue.
    pub color: u8,
    pub pts: Vec<(f32, f32)>,
}

/// Drawings kept per game at most (a heavy film session).
pub const MARKS_PER_GAME: usize = 400;

/// How many of your games are kept whole (about two seasons and a
/// postseason); older ones keep their score in the season records.
const KEEP_GAMES: usize = 40;

impl World {
    /// Whether a game between these teams at this level is your team's.
    pub(crate) fn seat_plays(&self, level: crate::calendar::Level, teams: [usize; 2]) -> bool {
        let Some(seat) = self.seat else { return false };
        let mine = match level {
            crate::calendar::Level::Nfl => seat.nfl_team.is_some_and(|t| teams.contains(&t)),
            crate::calendar::Level::Other => seat.other.is_some_and(|t| teams.contains(&t)),
            _ => seat.program.is_some_and(|p| teams.contains(&p)),
        };
        mine && seat.level == level
    }

    /// Keeps a game whole when it is your team's, with its setup packed for
    /// watching it back.
    pub(crate) fn keep_seat_game(
        &mut self,
        level: crate::calendar::Level,
        teams: [usize; 2],
        stats: &GameStats,
        replay: Option<&crate::game::ReplaySetup>,
        talks: &crate::game::talk::Record,
    ) {
        if !self.seat_plays(level, teams) {
            return;
        }
        // The day booked your game: a live game of it is over.
        self.live_booked(level, teams);
        // The tape's tags for your players (individual practice topic 4.4).
        super::craft_work::book_plays(self, &stats.plays, false);
        // Your words land on your players' trust, and your talks go in the
        // log (dialogue D4-D6).
        let mine = self.seat_team().map_or(0, |(_, t)| if teams[0] == t { 0 } else { 1 });
        super::folk::gametalk::after_game(self, talks, mine);
        let names = match level {
            crate::calendar::Level::Nfl => teams.map(|t| self.nfl_team_name(t)),
            crate::calendar::Level::HighSchool => teams.map(|h| self.school_name(h).to_string()),
            crate::calendar::Level::Other => teams.map(|f| super::pro::other::name(f, self.year).to_string()),
            _ => teams.map(|p| self.program_name(p).to_string()),
        };
        let replay = replay.map(|r| r.pack()).unwrap_or_default();
        self.seat_games.push(SeatGame {
            date: self.today,
            level,
            teams,
            names,
            stats: stats.clone(),
            replay,
            marks: Vec::new(),
            gone: Vec::new(),
            spread: None,
            neutral: false,
            talks: talks.clone(),
            whistle: self.calendar.now.map(|(_, m)| m),
            mine: Some(mine as u8),
            hurt: Vec::new(),
            rested: match level {
                crate::calendar::Level::Nfl => super::rest::men(self, teams[mine]).into_iter().map(|r| r.0).collect(),
                _ => Vec::new(),
            },
        });
        if self.seat_games.len() > KEEP_GAMES {
            let cut = self.seat_games.len() - KEEP_GAMES;
            self.seat_games.drain(..cut);
        }
        // What you changed in the week's plan, kept with the game (lane J21).
        super::plan_back::keep(self);
        // What your head coach says of your side's plan (coordinator's desk).
        super::side_plan::after_game(self);
    }

    /// The pregame line of the game just kept, when it is yours: `line` is
    /// the home side's spread (negative when favoured), and a neutral site
    /// without a line is even.
    pub(crate) fn seat_line(
        &mut self,
        level: crate::calendar::Level,
        teams: [usize; 2],
        line: Option<[f32; 2]>,
        neutral: bool,
    ) {
        let today = self.today;
        if let Some(g) = self.seat_games.last_mut()
            && g.level == level
            && g.teams == teams
            && g.date == today
        {
            g.neutral = neutral;
            if g.spread.is_none() {
                g.spread = line.map(|l| -l[0]).or(neutral.then_some(0.0));
            }
        }
    }

    /// An NFL club's name in this season (its franchise by era).
    pub fn nfl_team_name(&self, t: usize) -> String {
        self.nfl.get(t).map_or_else(|| format!("Team {t}"), |team| team.name.to_string())
    }

    /// A conference's name as this world shows it (fictional in a world
    /// built with the fictional league option).
    pub fn conference_name(&self, real: &str) -> String {
        if self.options.fictional_league { super::names::fictional_conference(real) } else { real.to_string() }
    }

    /// Your team as the engine would dress it today, with its level.
    pub fn seat_game_team(&self) -> Option<(crate::game::GameTeam, crate::player::Level)> {
        use crate::calendar::Level as Cal;
        let seat = self.seat?;
        Some(match seat.level {
            Cal::HighSchool => (super::hs_year::seat_team(self, seat.program?)?, crate::player::Level::HS),
            Cal::Nfl => (super::pro::games::game_side(self, seat.nfl_team?)?.team, crate::player::Level::NFL),
            Cal::Other => (super::pro::other::seat_side(self, seat.other?)?, crate::player::Level::NFL),
            _ => self.seat_college_team(true)?,
        })
    }

    /// Your college team today: on a game day's terms (`game`: the men the
    /// game sits, from `availability::college_game_bar`, are off it, so the
    /// staff's chart never starts a man the game won't play), else as it
    /// practises (only the hurt are off: a man out for grades or sitting a
    /// transfer year still practises).
    fn seat_college_team(&self, game: bool) -> Option<(crate::game::GameTeam, crate::player::Level)> {
        let prog = self.programs.get(self.seat?.program?)?;
        let mut team = super::season::game_team(self, prog)?;
        if !game {
            crate::training::seat::sit_hurt(self, &mut team);
            return Some((team, super::division_level(prog.division)));
        }
        // The game's own bars once the season's list is drawn, and in any
        // season the same flags it is drawn from (`availability::out`).
        let d = self.today;
        let barred: std::collections::HashSet<u32> = prog
            .roster
            .iter()
            .filter(|&&i| !super::availability::can_play(self, i))
            .map(|&i| self.people[i].player.id)
            .collect();
        let cs = self.college.as_ref().filter(|c| c.started);
        team.players.retain(|p| {
            !barred.contains(&p.id)
                && !self.training.hurt_out(p.id, d)
                && cs.is_none_or(|cs| !super::availability::college_game_bar(self, cs, p.id, d))
        });
        Some((team, super::division_level(prog.division)))
    }

    /// Your team as it practises: at an NFL club its whole healthy roster
    /// with its practice squad (minor bug 361, as the world's clubs), else
    /// your game team.
    pub fn seat_practice_team(&self) -> Option<(crate::game::GameTeam, crate::player::Level)> {
        let seat = self.seat?;
        match seat.level {
            crate::calendar::Level::Nfl => {
                Some((super::pro::games::practice_side(self, seat.nfl_team?)?.team, crate::player::Level::NFL))
            }
            crate::calendar::Level::HighSchool | crate::calendar::Level::Other => self.seat_game_team(),
            _ => self.seat_college_team(false),
        }
    }

    /// Your depth chart order at a position (player ids, best first).
    pub fn set_seat_depth(&mut self, pos: Position, ids: Vec<u32>) {
        let had = self.seat_depth.iter().find(|(p, _)| *p == pos).map(|(_, v)| v.first().copied());
        let first = ids.first().copied();
        self.seat_depth.retain(|(p, _)| *p != pos);
        if !ids.is_empty() {
            self.seat_depth.push((pos, ids));
        }
        // The change log the depth chart's "Changes this week" reads.
        if had != Some(first) && !(had.is_none() && first.is_none()) {
            self.seat_depth_log.push((self.today, pos, first.unwrap_or(0)));
            let n = self.seat_depth_log.len();
            if n > 40 {
                self.seat_depth_log.drain(..n - 40);
            }
        }
    }

    /// A backup takes a starter's place in your depth order (a staff
    /// proposal you agreed to). At a position whose slots the order names
    /// (`spots::board_jobs`: the line, linebackers, corners, safeties) he
    /// takes that man's spot and nobody else moves (`spots::start_at`): it
    /// used to put him first and push every man one spot over. Anywhere
    /// else he goes to the top, as before.
    pub fn seat_start(&mut self, y: u32, s0: u32, pos: Position) {
        let slots = crate::spots::board_jobs(pos).len();
        let mine = self.seat_depth.iter().find(|x| x.0 == pos).map(|x| x.1.clone());
        let (order, last) = match mine {
            // Your own order: he takes the spot in it.
            Some(v) => (v, None),
            None if slots == 0 => (vec![s0], None),
            None => {
                // The men the game seats at the named spots first, then
                // the rest of the staff's order; the last starter on the
                // staff's order is the one who sat before.
                let staff = self
                    .seat_game_depth()
                    .and_then(|o| o.into_iter().find(|(p, _)| *p == pos))
                    .map(|x| x.1)
                    .unwrap_or_default();
                let seats = self
                    .seat_game_team()
                    .map(|(t, level)| crate::game::flow::seating(&t, level).by_slot(pos))
                    .unwrap_or_default();
                let first: Vec<u32> = seats.iter().flatten().copied().filter(|id| staff.contains(id)).collect();
                let last = staff.get(slots - 1).copied();
                if first.len() == slots {
                    (
                        first.iter().copied().chain(staff.iter().copied().filter(|id| !first.contains(id))).collect(),
                        last,
                    )
                } else {
                    (staff, last)
                }
            }
        };
        let order = crate::spots::start_at(order, slots, y, s0, last);
        match self.seat_depth.iter_mut().find(|x| x.0 == pos) {
            Some(x) => x.1 = order,
            None => self.seat_depth.push((pos, order)),
        }
    }

    /// The depth chart your team would take into a game today, built the
    /// way the engine builds it on game day: per position, player ids in
    /// order, with players from another spot where the staff would use
    /// them (a two-way high schooler, a corner at receiver) and your own
    /// order first where you set one. None while your team can't dress a
    /// game team.
    pub fn seat_game_depth(&self) -> Option<Vec<(Position, Vec<u32>)>> {
        let (team, level) = self.seat_game_team()?;
        let margin = crate::game::GameSetup::new(&team, &team, level, 0).two_way_margin[0];
        let d = crate::game::roster::depth_chart(&team, margin);
        Some(
            Position::ALL.iter().map(|&pos| (pos, d.list(pos).iter().map(|&i| team.players[i].id).collect())).collect(),
        )
    }

    /// Whether your NFL club's duty `d` is yours and one of its contracts
    /// passes `test` (lane 10: a morning stop only when it holds a choice).
    fn fo_holds(&self, d: fo::Duty, test: impl Fn(&pro::money::Contract, usize) -> bool) -> bool {
        let Some(t) = self.seat.and_then(|s| s.nfl_team) else { return false };
        fo::yours(self, t, d)
            && self.clubs[t].roster.iter().any(|&i| {
                self.people[i].pro.as_ref().and_then(|c| c.contract.as_ref()).is_some_and(|k| k.team == t && test(k, i))
            })
    }

    /// What waits for you on the morning of `d`, before the day plays: a
    /// meeting, your team's game, or a dated day at your level when you
    /// decide things (`your_days_on`: the combine, the tag window, free
    /// agency, the draft, cutdown, signing day, a new training block).
    /// Continue stops that morning, and the next Continue plays the day.
    pub fn morning_stop(&self, d: Date) -> Option<String> {
        use crate::calendar::Level;
        let s = self.seat?;
        let game = match s.level {
            Level::College => s.program.and_then(|p| {
                let f = self
                    .college_fixtures(Some(p))
                    .into_iter()
                    .find(|f| f.date == d && f.score.is_none() && !f.cancelled)?;
                let opp = if f.home == p { f.away } else { f.home };
                let name = f.name.as_ref().map_or(String::new(), |n| format!(", {n}"));
                Some(format!("Game day: {} {}{name}", f.versus(p), self.program_name(opp)))
            }),
            Level::Nfl => s.nfl_team.and_then(|t| {
                let f = self.nfl_fixtures(Some(t)).into_iter().find(|f| f.when == Some(d) && !f.played)?;
                let opp = if f.home == t { f.away } else { f.home };
                Some(format!("Game day: {} the {}", f.versus(t), self.nfl_team_name(opp)))
            }),
            Level::HighSchool => s.program.and_then(|h| {
                let f = self.hs_fixtures(h).into_iter().find(|f| f.date == d)?;
                let opp = if f.home == h { f.away } else { f.home };
                Some(format!("Game day: {} {}", if f.home == h { "vs" } else { "at" }, self.school_name(opp)))
            }),
            Level::Other => s.other.and_then(|fr| {
                let (_, h, a) = super::pro::other::seat_fixtures(self).into_iter().find(|f| f.0 == d)?;
                let opp = if h == fr { a } else { h };
                let name = super::pro::other::name(opp, d.year());
                let vs = if h == fr || self.neutral_game(Level::Other, [h, a], d) { "vs" } else { "at" };
                Some(format!("Game day: {vs} the {name}"))
            }),
            _ => None,
        };
        // Every reason the morning holds, your game first: a meeting no
        // longer hides the day's dates (the tag window behind February's
        // takeover meetings).
        let mut lines: Vec<String> = game.into_iter().collect();
        // A dated meeting waiting for you (people, takeover item 1).
        lines.extend(super::folk::scene::due(self, d));
        let frame = self.stop_frame();
        lines.extend(self.your_days_on(d, frame.as_ref()).into_iter().map(|x| x.1));
        // Fragments of one line: some of the days' texts are whole
        // sentences, and the reader of this line ends it.
        for l in &mut lines {
            l.truncate(l.trim_end_matches('.').len());
        }
        (!lines.is_empty()).then(|| lines.join(" · "))
    }

    /// Your team's training frame as Continue's stops read it: winter
    /// conditioning opens on the Monday after your last game, never while
    /// your team still plays for a title (`postseason::last_day`).
    fn stop_frame(&self) -> Option<crate::training::rules::Frame> {
        let mut f = crate::training::seat::seat_frame(self, &self.dates)?;
        if let Some((crate::calendar::Level::College, p)) = self.seat_team()
            && let Some(last) = super::postseason::last_day(self, p, self.dates.season)
            && last >= f.winter
        {
            f.winter = last.add(1).on_or_after(crate::calendar::Weekday::Mon);
        }
        Some(f)
    }

    /// The days at your level you act on from `from` to `to`, by date, with
    /// a short name each (the Continue bar's "next").
    pub fn your_days(&self, from: Date, to: Date) -> Vec<(Date, String)> {
        let frame = self.stop_frame();
        let mut v = Vec::new();
        let mut d = from;
        while d <= to {
            v.extend(self.your_days_on(d, frame.as_ref()).into_iter().map(|x| (d, x.0)));
            d = d.add(1);
        }
        v
    }

    /// A dated day at your level when you decide things, as its short name
    /// and its morning line: every real date that opens or closes something
    /// you can do at your seat. A condition is read only on its own day.
    fn your_days_on(&self, d: Date, frame: Option<&crate::training::rules::Frame>) -> Vec<(String, String)> {
        use crate::calendar::Level;
        // Out of work there is no team to decide for.
        let Some(s) = self.seat.filter(|_| self.seat_team().is_some()) else { return Vec::new() };
        let y = &self.dates;
        let mut v: Vec<(String, String)> = Vec::new();
        let mut add = |on: bool, name: &str, line: String| {
            if on {
                v.push((name.to_string(), line));
            }
        };
        // A new training block for your team opens: its weeks' work is
        // yours to set. The season stops on your games instead, and the
        // weeks the players are on their own hold nothing.
        if let Some(f) = frame {
            use crate::training::rules::{Block, Tier};
            let b = f.block(d);
            let staff_runs = match f.tier {
                Tier::Pro => matches!(b, Block::Phase1 | Block::Phase2 | Block::Otas | Block::Camp),
                _ => matches!(b, Block::Winter | Block::Spring | Block::Summer | Block::Camp),
            };
            if staff_runs && b != f.block(d.add(-1)) {
                let label = b.label(f.tier);
                // "Summer workouts" and "OTAs and minicamp" are many.
                let (open, its) =
                    if label.ends_with('s') || label.contains(" and ") { ("open", "their") } else { ("opens", "its") };
                add(true, label, format!("{label} {open} today: set {its} weeks' work on Training."));
            }
        }
        match s.level {
            Level::Nfl => {
                // All-star week: the rosters are named and your scouting
                // trips to see the seniors practise run to the end of
                // January (`scouting::own::trip_day`).
                let all_star = super::clock::all_star_roster_day(y);
                add(
                    d == all_star && d.month() == 1,
                    "All-star week",
                    "The all-star games name their rosters: a trip to see the seniors practise is open to the end of January.".into(),
                );
                add(
                    self.year >= 1993 && d == y.tag_window_open,
                    "The tag window opens",
                    "The tag window opens today: re-sign, tag or tender your expiring players.".into(),
                );
                // Your combine interviews are open only these days
                // (`scouting::own::rooms`).
                add(
                    d == y.combine_start,
                    "The combine opens",
                    format!(
                        "The combine opens in Indianapolis today: interview the prospects on your list by {}.",
                        date_text(y.combine_end)
                    ),
                );
                add(d == y.tag_deadline.date, "The tag deadline", "The franchise tag deadline is today.".into());
                if let Some(m) = y.tampering_open {
                    add(
                        d == m.date,
                        "The negotiating window opens",
                        "The negotiating window opens at noon: agree terms with other clubs' free agents.".into(),
                    );
                }
                add(
                    d == y.league_year.date,
                    "Free agency opens",
                    "The new league year opens today, and free agency with it.".into(),
                );
                // The last day to sign another club's tendered restricted
                // free agent to an offer sheet (`front_office::nfl`, offer
                // sheets), when one is still out there.
                add(
                    d == y.rfa_deadline && self.offer_sheet_open(),
                    "The offer sheet deadline",
                    "The offer sheet deadline is today: the last day to sign another club's restricted free agent."
                        .into(),
                );
                // Prospects on your visit list who haven't been in.
                if d == y.top30_deadline {
                    let n = self.visits_owed();
                    add(
                        n > 0,
                        "Top-30 visits close",
                        format!(
                            "Top-30 visits close today: {n} {} on your visit list {} been in.",
                            super::folk::noun(n, "prospect"),
                            if n == 1 { "hasn't" } else { "haven't" }
                        ),
                    );
                }
                add(d == y.draft[0].date, "The draft", "The draft opens tonight.".into());
                // From June 1 every release spreads its dead money over two
                // years (`front_office::nfl::release`): a day for whoever
                // runs the cap.
                add(
                    d == y.june_1
                        && self.rules.salary_cap.is_some()
                        && s.nfl_team.is_some_and(|t| fo::yours(self, t, fo::Duty::Cap)),
                    "1 June",
                    "1 June: from today a release spreads his dead money over two years.".into(),
                );
                add(d == y.cutdown.date, "Cutdown day", "Cutdown day: rosters go to 53 today.".into());
                add(d == y.trade_deadline.date, "The trade deadline", "The trade deadline is today.".into());
                // Your own front office's days (lane 10), only when they
                // hold a choice for you.
                add(
                    d == y.tag_long_term_deadline.date
                        && self.fo_holds(fo::Duty::Contracts, |k, i| {
                            k.signed == self.year
                                && matches!(k.kind, pro::money::Kind::Franchise | pro::money::Kind::Transition)
                                && self.people[i].pro.as_ref().is_some_and(|c| c.status == pro::Status::Roster)
                        }),
                    "The tagged players' deadline",
                    "The last day for a long-term deal with your tagged player: after 4 PM ET he plays the year on the tag.".into(),
                );
                add(
                    d == y.fifth_year_option
                        && self.year >= 2014
                        && self.fo_holds(fo::Duty::Contracts, |k, i| {
                            k.kind == pro::money::Kind::Rookie
                                && k.option.is_none()
                                && self.people[i]
                                    .pro
                                    .as_ref()
                                    .and_then(|c| c.draft)
                                    .is_some_and(|d| d.1 == 1 && d.0 == self.year - 3)
                        }),
                    "The fifth-year option deadline",
                    "The fifth-year option deadline is today: pick up or decline your first-rounder's option.".into(),
                );
                add(
                    d == y.waiver_claims.date && self.fo_holds(fo::Duty::Waivers, |_, _| true),
                    "Waiver claims",
                    "Waiver claims are due at noon: the players cut yesterday are on the wire.".into(),
                );
                add(
                    d == y.practice_squads && self.fo_holds(fo::Duty::PracticeSquad, |_, _| true),
                    "Practice squads form",
                    "Practice squads form today: sign your squad from the players who cleared waivers.".into(),
                );
            }
            Level::College => {
                if let Some(e) = y.early_signing {
                    add(d == e, "The early signing period", "The early signing period opens today.".into());
                }
                // A signing day after the Super Bowl falls in the next
                // football year (part C 1).
                let late = self.prev_dates.as_ref().is_some_and(|p| p.signing_day == d && d > p.super_bowl);
                add(d == y.signing_day || late, "National signing day", "National signing day.".into());
                add(d == y.portal_open, "The portal opens", "The transfer portal opens today.".into());
                // Juniors' official visits open (2018 on): yours to set.
                add(
                    d == y.official_visits_from
                        && self.rules.junior_officials
                        && s.college().is_some_and(|c| fo::yours_program(self, c, fo::Duty::Visits)),
                    "Junior official visits open",
                    "Juniors may take official visits from today to 30 June: set them on your recruiting desk.".into(),
                );
                // The NFL's advisory committee takes names to December 10
                // (`scouting::own::request_advisory`), and your
                // underclassmen decide by the declaration deadline after
                // your stay-or-go talks.
                let advisory = d == Date::ymd(y.season, 12, 10);
                let read = if advisory || d == y.declare_deadline { self.underclassmen_with_a_read() } else { 0 };
                let men = if read == 1 { "underclassman" } else { "underclassmen" };
                add(
                    advisory && read > 0,
                    "Advisory requests close",
                    format!(
                        "The NFL's advisory committee takes names until tonight: you have {read} {men} with an NFL read."
                    ),
                );
                add(
                    d == y.declare_deadline && read > 0,
                    "The declaration deadline",
                    format!(
                        "The deadline to declare for the draft is today: talk to your {read} {men} with an NFL read before {} {}.",
                        if read == 1 { "he" } else { "they" },
                        if read == 1 { "decides" } else { "decide" }
                    ),
                );
            }
            Level::HighSchool => {
                // Your seniors with offers sign: the last calls to colleges
                // and the ceremony.
                let signing = y.early_signing == Some(d) || d == y.signing_day;
                let n = if signing { self.seniors_to_sign() } else { 0 };
                let names =
                    |what: &str| format!("{what}: {n} {} with offers still to sign.", super::folk::noun(n, "senior"));
                add(
                    y.early_signing == Some(d) && n > 0,
                    "The early signing period",
                    names("The early signing period opens today"),
                );
                add(d == y.signing_day && n > 0, "National signing day", names("National signing day"));
            }
            _ => {}
        }
        v
    }

    /// Whether another club's tendered restricted free agent can still
    /// take your offer sheet, and offer sheets are yours.
    fn offer_sheet_open(&self) -> bool {
        let Some(t) = self.seat.and_then(|s| s.nfl_team) else { return false };
        fo::yours(self, t, fo::Duty::Tags)
            && self.clubs.iter().enumerate().filter(|&(o, _)| o != t).any(|(o, club)| {
                club.roster.iter().any(|&i| {
                    self.people[i].pro.as_ref().is_some_and(|c| {
                        c.team == Some(o)
                            && c.rfa.is_some()
                            && c.contract.as_ref().is_some_and(|k| k.kind == pro::money::Kind::Tender)
                    })
                })
            })
    }

    /// The declared prospects on your top-30 visit list who haven't been in
    /// this spring.
    fn visits_owed(&self) -> usize {
        use super::scouting::predraft;
        let Some(t) = self.seat.and_then(|s| s.nfl_team) else { return 0 };
        let year = self.today.year();
        predraft::seat_list(self, t, predraft::LIST_VISIT)
            .into_iter()
            .filter(|&id| {
                super::scouting::place(self, id).is_some_and(|i| self.people[i].stage == super::Stage::Declared)
                    && !self
                        .scouting
                        .own
                        .interviews
                        .iter()
                        .any(|x| x.id == id && x.room == "Top-30 visit" && x.date.year() == year)
            })
            .count()
    }

    /// Your underclassmen with an NFL read (your college program).
    fn underclassmen_with_a_read(&self) -> usize {
        let Some(c) = self.seat_college() else { return 0 };
        self.programs.get(c).map_or(0, |p| {
            p.roster
                .iter()
                .filter(|&&i| {
                    let q = &self.people[i];
                    q.stage == super::Stage::College && q.college == Some(c) && q.cal.draft_read.is_some()
                })
                .count()
        })
    }

    /// Your high school's seniors who hold an offer and haven't signed.
    fn seniors_to_sign(&self) -> usize {
        self.seniors_signing().len()
    }

    /// Your high school's seniors who hold an offer and haven't signed, in
    /// roster order (people indices): the morning's count and signing day's
    /// board (lane T5) read the same men.
    pub fn seniors_signing(&self) -> Vec<usize> {
        let Some(h) = self.seat_school() else {
            return Vec::new();
        };
        let seniors = super::hs_year::seniors(self, self.high_schools.get(h).map(|s| s.state));
        self.high_schools.get(h).map_or(Vec::new(), |school| {
            school
                .roster
                .iter()
                .copied()
                .filter(|&i| {
                    let p = &self.people[i];
                    p.stage == super::Stage::HighSchool
                        && p.class_of == seniors
                        && !p.cal.offers.is_empty()
                        && p.cal.signed.is_none()
                })
                .collect()
        })
    }

    /// A coach's record in his current job, with this season's games that
    /// aren't in it yet: a head coach's season goes into his record when it
    /// is booked at its end.
    pub fn stint_record(&self, c: usize) -> (u32, u32) {
        use super::coach::{Employer, Role};
        let Some(co) = self.coaches.get(c) else { return (0, 0) };
        // The games of a season under way are the man's who leads them: the
        // head coach's, or an interim's once he left (`led`).
        let live = match co.job {
            Some(j) if !matches!(j.employer, Employer::Other(_)) => {
                if super::led::chair(self, j.employer) == Some(c) {
                    let t = super::led::uncredited(self, j.employer);
                    (t.wins, t.losses)
                } else {
                    (0, 0)
                }
            }
            // The other leagues' seasons are booked when they end.
            Some(super::coach::Job { employer: Employer::Other(f), role: Role::HeadCoach, .. }) => self
                .others
                .live
                .iter()
                .flat_map(|l| l.table.iter())
                .find(|r| r.fr as usize == f)
                .map_or((0, 0), |r| (r.w as u32, r.l as u32)),
            _ => (0, 0),
        };
        (co.wins + live.0, co.losses + live.1)
    }

    /// His whole record as a head coach: every finished job and the one he
    /// holds. An assistant's job has only the games he led for a head coach
    /// suspended or gone (`led`), and they count.
    pub fn career_record(&self, c: usize) -> (u32, u32) {
        let Some(co) = self.coaches.get(c) else { return (0, 0) };
        // The last job's count stays on him until the next; its stint has it.
        let now = if co.job.is_some() { self.stint_record(c) } else { (0, 0) };
        co.history.iter().fold(now, |a, s| (a.0 + s.wins, a.1 + s.losses))
    }

    /// Stored per career, or with the world when its past was played that way
    /// (`open_past`). Every other history and older saves stay unchanged.
    pub fn open_development(&self) -> bool {
        self.options.open_history || self.career.as_ref().is_some_and(|career| career.open_development)
    }

    /// Sets (or with None clears) a player's plan focus: his first point
    /// of emphasis as a plain rating, keeping a second point.
    pub fn set_focus(&mut self, player: u32, focus: Option<crate::attributes::Attr>) {
        let mut pts = self.points_of(player);
        if !pts.is_empty() {
            pts.remove(0);
        }
        if let Some(a) = focus {
            pts.insert(0, crate::craft::Point::Rating(a));
        }
        self.seat_focus.retain(|(id, _)| *id != player);
        self.seat_focus.extend(pts.iter().map(|p| (player, p.code())));
    }

    /// The rating his first point of emphasis grows (a flaw's or tool's
    /// owner).
    pub fn focus_of(&self, player: u32) -> Option<crate::attributes::Attr> {
        self.points_of(player).first().map(|p| p.rating())
    }

    /// The ratings each of your players' points grow, by person index (a
    /// plan stays with your team: a player who leaves drops it).
    pub(crate) fn focus_by_person(
        &self,
    ) -> std::collections::HashMap<usize, (crate::attributes::Attr, Option<crate::attributes::Attr>)> {
        if self.seat.is_none() || self.seat_focus.is_empty() {
            return Default::default();
        }
        self.seat_roster()
            .iter()
            .filter_map(|&i| {
                let pts = self.points_of(self.people[i].player.id);
                let first = pts.first()?.rating();
                Some((i, (first, pts.get(1).map(|p| p.rating()))))
            })
            .collect()
    }

    /// Whether a college program is yours (its game team takes your order).
    pub(crate) fn seat_program(&self, prog: usize) -> bool {
        self.seat_college() == Some(prog)
    }

    /// Your high school, when you coach one.
    pub(crate) fn seat_school(&self) -> Option<usize> {
        self.seat.and_then(|s| s.school())
    }

    /// Your college program, when you coach in college (`Seat::college`).
    pub fn seat_college(&self) -> Option<usize> {
        self.seat.and_then(|s| s.college())
    }

    pub(crate) fn seat_club(&self, t: usize) -> bool {
        self.seat.is_some_and(|s| s.nfl_team == Some(t) && s.level == crate::calendar::Level::Nfl)
    }

    /// Whether a college program is yours to run: the head coach's
    /// decisions. An assistant's program (`seat_program`) is run by its
    /// head coach, on the same rules as every other program.
    pub(crate) fn runs_program(&self, prog: usize) -> bool {
        self.seat_program(prog) && self.your_role().is_none()
    }
}

/// A college team's season so far, for the screens.
#[derive(Clone, Copy, Debug, Default)]
pub struct Record {
    pub wins: u32,
    pub losses: u32,
    pub conf_wins: u32,
    pub conf_losses: u32,
    /// Won the conference: its title game, or first where there is none.
    pub conf_title: bool,
}

/// A college game on this season's schedule, for the screens (and an NFL
/// neutral-site game's name and place, `World::fixture_of`).
#[derive(Clone, Debug)]
pub struct Fixture {
    pub date: Date,
    pub kickoff: (u16, u16),
    pub home: usize,
    pub away: usize,
    /// A title, bowl or playoff game's name (`postseason::billing`):
    /// "SEC Championship Game", "Sugar Bowl (CFP semifinal)".
    pub name: Option<String>,
    pub stage: super::postseason::Stage,
    pub conference: bool,
    pub neutral: bool,
    /// Where a neutral game is played.
    pub place: Option<super::postseason::Place>,
    pub why: Vec<&'static str>,
    /// Home and away points, once played.
    pub score: Option<[u32; 2]>,
    /// Called off: a hurricane, or a team too short to dress.
    pub cancelled: bool,
    /// The betting line (C8): the home side's spread and the total. The
    /// books post a game's line in its own week; none below FCS.
    pub line: Option<[f32; 2]>,
    /// The crowd, once played (later extras topic 1).
    pub attendance: u32,
}

/// An NFL game on this season's schedule.
#[derive(Clone, Debug)]
pub struct NflFixture {
    pub week: usize,
    pub home: usize,
    pub away: usize,
    /// Played abroad: neither side is at home.
    pub neutral: bool,
    pub when: Option<Date>,
    /// Kickoff, minutes after midnight Eastern.
    pub minute: Option<u16>,
    pub played: bool,
    /// Home and away points, for a game played on the engine.
    pub score: Option<[u32; 2]>,
    /// The betting line (C8), once the week's lines are out.
    pub line: Option<[f32; 2]>,
    /// The crowd, once played (later extras topic 1).
    pub attendance: u32,
}

impl NflFixture {
    /// "vs" or "at", as this club says it: a neutral game is "vs" for both.
    pub fn versus(&self, club: usize) -> &'static str {
        if self.neutral || self.home == club { "vs" } else { "at" }
    }
}

impl World {
    /// This college season's record for a program.
    pub fn college_record(&self, prog: usize) -> Record {
        self.college_record_in(prog, false)
    }

    /// A program's record this season, or last (`prev`).
    pub fn college_record_in(&self, prog: usize, prev: bool) -> Record {
        let cs = if prev { self.college_prev.as_ref() } else { self.college.as_ref() };
        cs.and_then(|cs| cs.results.get(prog)).map_or(Record::default(), |r| Record {
            wins: r.wins,
            losses: r.losses,
            conf_wins: r.conf_wins,
            conf_losses: r.conf_losses,
            conf_title: r.conference_title,
        })
    }

    /// This college season's games for a program (all programs if None).
    pub fn college_fixtures(&self, prog: Option<usize>) -> Vec<Fixture> {
        self.college_fixtures_in(prog, false)
    }

    /// Whether your Group of 6 team may still turn down its title game this
    /// week (2027 on, it is in playoff contention), and your staff's read:
    /// `Some(true)` when the staff would turn it down.
    pub fn title_game_choice(&self, prog: usize) -> Option<bool> {
        super::college::title_game_choice(self, prog)
    }

    /// Turns down your team's place in its Group of 6 title game: the next
    /// team in the standings plays instead. Returns that team.
    pub fn decline_title_game(&mut self, prog: usize) -> Result<usize, String> {
        super::college::decline_title_game(self, prog)
    }

    /// This season's games, or last season's (`prev`).
    pub fn college_fixtures_in(&self, prog: Option<usize>, prev: bool) -> Vec<Fixture> {
        let cs = if prev { self.college_prev.as_ref() } else { self.college.as_ref() };
        let Some(cs) = cs else { return Vec::new() };
        cs.games
            .iter()
            .filter(|g| prog.is_none_or(|p| g.home == p || g.away == p))
            .map(|g| {
                let (name, stage) = super::postseason::billing(self, cs, g);
                Fixture {
                    date: g.date,
                    kickoff: g.kickoff,
                    home: g.home,
                    away: g.away,
                    name,
                    stage,
                    conference: g.conference,
                    neutral: g.site.is_some(),
                    place: super::postseason::place(self, cs, g),
                    why: g.why.clone(),
                    score: g.played.filter(|p| !p.cancelled).map(|p| p.score),
                    cancelled: g.played.is_some_and(|p| p.cancelled),
                    // The week's lines are out from the Sunday before.
                    line: g.line.or_else(|| {
                        (g.played.is_none() && g.date >= self.today && g.date <= self.today.add(6))
                            .then(|| super::finance::lines::college(self, g.home, g.away, g.site.is_some()))
                            .flatten()
                    }),
                    attendance: g.attendance,
                }
            })
            .collect()
    }

    /// The NFL season's year, if one is under way or just finished.
    pub fn nfl_season_year(&self) -> Option<i32> {
        self.nfl_season.as_ref().map(|s| s.year)
    }

    /// The college season's year, if one is under way or just finished.
    pub fn college_year(&self) -> Option<i32> {
        self.college.as_ref().map(|cs| cs.year)
    }

    /// This NFL season's record (wins, losses, ties) for a club.
    /// Clubs in standings order: record, then the NFL's tiebreakers within
    /// a division (minor bug B30).
    pub fn nfl_order(&self, teams: &[usize]) -> Vec<usize> {
        let mut v = teams.to_vec();
        if let Some(s) = self.nfl_season.as_ref() {
            super::nfl_year::standings_order(s, &mut v);
        }
        v
    }

    pub fn nfl_record(&self, t: usize) -> (u32, u32, u32) {
        self.nfl_season.as_ref().map_or((0, 0, 0), |s| {
            (
                s.wins.get(t).copied().unwrap_or(0),
                s.losses.get(t).copied().unwrap_or(0),
                s.ties.get(t).copied().unwrap_or(0),
            )
        })
    }

    /// Conference (0 AFC, 1 NFC) and division (0-7) of each club this season.
    pub fn nfl_alignment(&self) -> Option<(Vec<usize>, Vec<usize>)> {
        self.nfl_season.as_ref().map(|s| (s.conf.clone(), s.div.clone()))
    }

    /// This NFL season's games for a club (all if None).
    pub fn nfl_fixtures(&self, t: Option<usize>) -> Vec<NflFixture> {
        self.nfl_fixtures_in(t, false)
    }

    /// This NFL season's games, or last season's (`prev`).
    pub fn nfl_fixtures_in(&self, t: Option<usize>, prev: bool) -> Vec<NflFixture> {
        let s = if prev { self.nfl_prev.as_ref() } else { self.nfl_season.as_ref() };
        let Some(s) = s else { return Vec::new() };
        let mut out = Vec::new();
        for (k, week) in s.weeks.iter().enumerate() {
            for (g, &(h, a)) in week.iter().enumerate() {
                if t.is_some_and(|t| h != t && a != t) {
                    continue;
                }
                let slot = s.slots.get(k).and_then(|w| w.get(g));
                out.push(NflFixture {
                    week: k + 1,
                    home: h,
                    away: a,
                    neutral: slot.is_some_and(|x| x.site.is_some()),
                    when: slot.map(|x| x.at.date),
                    minute: slot.map(|x| x.at.minute),
                    played: slot.is_some_and(|x| x.played),
                    score: slot.and_then(|x| x.score),
                    line: slot.and_then(|x| x.line),
                    attendance: slot.map_or(0, |x| x.attendance),
                });
            }
        }
        out
    }

    /// Your team's games kept whole, oldest first.
    pub fn seat_games(&self) -> &[SeatGame] {
        &self.seat_games
    }

    /// Your drawings on one of your games' film, replaced whole.
    pub fn set_film_marks(&mut self, game: usize, marks: Vec<FilmMark>) -> bool {
        match self.seat_games.get_mut(game) {
            Some(g) => {
                g.marks = marks;
                g.marks.truncate(MARKS_PER_GAME);
                true
            }
            None => false,
        }
    }
}

/// You, as the setup builds you (section 8, topic 2; people topic 15).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(from = "super::ten::old::YouFile")]
pub struct You {
    pub name: String,
    pub age: u32,
    /// Your date of birth (A1), from the setup page.
    #[serde(default = "crate::calendar::born::unknown")]
    pub born: crate::calendar::Date,
    pub ethnicity: super::ethnicity::Ethnicity,
    pub home_state: usize,
    pub ex_pro: bool,
    pub reputation: f64,
    /// Your ten attributes, 1-20, on the same scale as every coach.
    pub ability: super::coach::Ability,
    /// The circle you know in football, from your road (`Coach::contacts`).
    pub contacts: f64,
    /// Your archetype and what you have done with it (`ten::archetype`).
    #[serde(default)]
    pub path: super::ten::archetype::Path,
    pub style: crate::tendencies::Style,
    /// Your road into coaching, in words ("Scout or personnel man"): what
    /// your coach page says you came up as.
    #[serde(default)]
    pub road: String,
    /// The plays you call yourself.
    #[serde(default)]
    pub yours: super::coach::Yours,
    /// Who you are away from the ratings (people topic 15, first-playable
    /// topic 2): where you're from, your school, family and looks.
    #[serde(default)]
    pub profile: Profile,
    /// Aura (final build F15): a hidden 1-20 presence, read by the world in
    /// interviews, with recruits and in the room. 0 in a file from before it:
    /// read from your road and your people ratings.
    #[serde(default)]
    pub aura: f64,
    /// The position you played or the group you came up coaching (coaching
    /// C5): the group your road's strength went to. None on a road with
    /// neither, and in a file from before it: the group you teach best.
    #[serde(default)]
    pub came_up: Option<super::coach::Group>,
    /// Your name (C10), 1-20: the road's agreed value. `reputation` is
    /// your standing. 0 in a file from before the split.
    #[serde(default)]
    pub renown: f64,
    /// How good a player you were (C11, `former::Played::grade`) on a
    /// playing road; None if you never played in college.
    #[serde(default)]
    pub played: Option<u8>,
    /// She (true) or he (false), from the setup page: what every line in the
    /// world that talks about you says (`world/pronoun.rs`). He in a file
    /// from before the choice.
    #[serde(default)]
    pub she: bool,
}

impl You {
    /// Your Aura, hidden from your own screens like every person's.
    pub fn aura(&self) -> f64 {
        if self.aura > 0.0 {
            return self.aura;
        }
        let seed = self.name.bytes().fold(0x811C_9DC5u32, |h, b| (h ^ b as u32).wrapping_mul(0x0100_0193));
        super::front_office::market::your_aura(&self.road, self.ability.relationships, self.ability.leadership, seed)
    }
}

/// Who you are in a career: the facts about you that no season changes.
///
/// Your ratings, reputation, name and style are **not** here. They live on
/// your coach record (`World::coaches[career.coach]`) and nowhere else, so
/// what you earn and what you lose reaches everything that reads you.
/// Read them with `World::your_ability`, `World::your_extra` and
/// `World::your_coach`.
///
/// On disk this is still the setup form (`You`), so files from before the
/// one store load unchanged.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(from = "You", into = "You")]
pub struct Me {
    pub name: String,
    /// Your date of birth (A1), from the setup page.
    pub born: crate::calendar::Date,
    pub ethnicity: super::ethnicity::Ethnicity,
    pub home_state: usize,
    pub ex_pro: bool,
    /// Your road into coaching, in words.
    pub road: String,
    /// Who you are away from the ratings.
    pub profile: Profile,
    /// Aura (final build F15): hidden, 1-20, never 0 in a career.
    pub aura: f64,
    /// The position you played or the group you came up coaching (C5).
    pub came_up: Option<super::coach::Group>,
    /// How good a player you were (C11).
    pub played: Option<u8>,
    /// She (true) or he (false).
    pub she: bool,
    /// Your archetype and what you have done with it.
    pub path: super::ten::archetype::Path,
    /// The numbers on the setup page, kept as a record.
    setup: Setup,
}

/// The numbers you started with, as the setup page had them: a record of
/// day one and nothing more. Nothing the world works out may read it; today's
/// numbers are on your coach record. In a file from before the one store
/// it also holds the lesson points placed before that file was last saved.
#[derive(Clone, Debug)]
pub struct Setup {
    pub age: u32,
    pub reputation: f64,
    pub renown: f64,
    pub ability: super::coach::Ability,
    pub contacts: f64,
    pub style: crate::tendencies::Style,
    pub yours: super::coach::Yours,
}

impl Me {
    /// Your Aura, hidden from your own screens like every person's.
    pub fn aura(&self) -> f64 {
        self.aura
    }

    /// Your age on a day, from your date of birth (A1).
    pub fn age_on(&self, d: crate::calendar::Date) -> u32 {
        crate::calendar::born::age_or(self.born, d, self.setup.age)
    }

    /// Where you started: the setup page's numbers, for your own page's
    /// "your road" line. Never for anything the world works out today.
    pub fn at_setup(&self) -> &Setup {
        &self.setup
    }
}

impl From<You> for Me {
    fn from(y: You) -> Me {
        // A file from before Aura drew it from the road on every read:
        // draw it once here, from the same numbers.
        let aura = y.aura();
        Me {
            name: y.name,
            born: y.born,
            ethnicity: y.ethnicity,
            home_state: y.home_state,
            ex_pro: y.ex_pro,
            road: y.road,
            profile: y.profile,
            aura,
            came_up: y.came_up,
            played: y.played,
            she: y.she,
            path: y.path,
            setup: Setup {
                age: y.age,
                reputation: y.reputation,
                renown: y.renown,
                ability: y.ability,
                contacts: y.contacts,
                style: y.style,
                yours: y.yours,
            },
        }
    }
}

impl From<Me> for You {
    fn from(m: Me) -> You {
        let s = m.setup;
        You {
            name: m.name,
            age: s.age,
            born: m.born,
            ethnicity: m.ethnicity,
            home_state: m.home_state,
            ex_pro: m.ex_pro,
            reputation: s.reputation,
            ability: s.ability,
            contacts: s.contacts,
            path: m.path,
            style: s.style,
            road: m.road,
            yours: s.yours,
            profile: m.profile,
            aura: m.aura,
            came_up: m.came_up,
            renown: s.renown,
            played: m.played,
            she: m.she,
        }
    }
}

/// Your profile (people topics 13 and 15). Kept and shown on your page; the
/// world reads your home state, and your high school and how you grew up
/// for what you share with a player (coach and player bonds).
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Profile {
    /// Date of birth: year, month, day.
    pub born: Option<(i32, u32, u32)>,
    pub hometown: String,
    pub high_school: String,
    /// Where you went to college, played or not.
    pub alma_mater: String,
    pub college_years: String,
    pub degree: String,
    /// Married, single, divorced or widowed.
    pub status: String,
    pub spouse: String,
    /// Your spouse is a woman (true) or a man; unsaid reads as the other
    /// sex from yours (coach life lane CL2).
    pub spouse_she: Option<bool>,
    pub roots: String,
    /// Each child's name and year of birth.
    pub children: Vec<(String, i32)>,
    /// Each child a daughter (true) or a son, in the same order; unsaid
    /// (or past its end) is read from the name (coach life lane CL2).
    pub children_she: Vec<Option<bool>>,
    pub height: String,
    pub build: String,
    pub hair: String,
    pub facial_hair: String,
    /// Your own photo as a JPEG data URL, small (about 320 by 400).
    pub photo: Option<String>,
    /// Your starting reputation for how you talk (coach voice, Cain's
    /// answer 1): a prototype's key (`persona::manner::Prototype`), or
    /// empty for a blank start. Your real lines take over within a season.
    pub manner: String,
    /// How you grew up (coach and player bonds, section 6): one of
    /// `folk::bonds::RAISED`, ", poor" when money was tight; empty if
    /// unsaid. A coach raised by his grandmother finds something with a kid
    /// raised by his.
    pub raised: String,
}

/// Where you start (section 8, topic 2).
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub enum Job {
    HighSchool(usize),
    College(usize),
    Nfl(usize),
    /// Out of work at the start: you look for a job through the market.
    Unemployed,
    /// A club in another pro league (later extras topic 5), by franchise.
    Other(usize),
}

/// How you start (first-playable topic 2): a head job, an assistant's job
/// under an AI head coach, or no job at all at the level you'd work at.
#[derive(Clone, Copy, Debug)]
pub enum Start {
    Head(Job),
    Assistant(Job, super::coach::Role),
    Free(crate::calendar::Level),
}

impl World {
    /// Starts your career on this world (section 8, topics 1 and 2): you
    /// take the job, the clock stops for your team's moments, and the world
    /// gets fresh randomness from today, so two careers from one library
    /// world share its history and then play out differently. The career's
    /// seed makes it replay exactly. Returns your coach id.
    pub fn start_career(&mut self, you: &You, job: Job, career_seed: u32) -> usize {
        self.start_career_as(you, Start::Head(job), career_seed)
    }

    /// Starts your career in any seat (first-playable topic 2): a head job,
    /// an assistant's job (the coach who held it moves into the market) or
    /// none, with the people from the world's history who know you.
    pub fn start_career_as(&mut self, you: &You, start: Start, career_seed: u32) -> usize {
        self.start_with(you, start, career_seed, Vec::new())
    }

    /// The same, with the people who know you already found (the setup's
    /// preview reads them before the career starts).
    pub fn start_with(
        &mut self,
        you: &You,
        start: Start,
        career_seed: u32,
        known: Vec<super::front_office::market::Known>,
    ) -> usize {
        use super::coach::{Employer, Role};
        use crate::calendar::Level;
        // Why the man you replace leaves, if it is the summer (read on the
        // world's own seed, as the setup page's file read it).
        let exit = match start {
            Start::Head(Job::College(p)) => super::staff::interim::summer_why_for(self, p),
            _ => None,
        };
        // Fresh randomness: the world's own stream, the seed every keyed
        // draw reads, and every person's stream, each mixed with the career.
        self.options.seed ^= career_seed.rotate_left(13) ^ 0x5EA7_0001;
        self.rng = crate::rng::Rng::new(self.options.seed ^ 0xC0FF_EE11);
        let seed = self.options.seed;
        self.people.iter_mut().for_each(|p| p.rng = crate::rng::Rng::new(seed ^ p.player.id.wrapping_mul(0x9E37_79B9)));
        let (job, role) = match start {
            Start::Head(j) => (j, Role::HeadCoach),
            Start::Assistant(j, r) => (j, r),
            Start::Free(_) => (Job::Unemployed, Role::HeadCoach),
        };
        let employer = match job {
            Job::HighSchool(s) => Some(Employer::HighSchool(s)),
            Job::College(p) => Some(Employer::College(p)),
            Job::Nfl(t) => Some(Employer::Nfl(t)),
            Job::Other(f) => Some(Employer::Other(f)),
            Job::Unemployed => None,
        };
        self.storylines.watch.held = true;
        let id = super::staff::take_seat_with(self, you, employer, role, exit);
        self.seat = Some(match job {
            Job::HighSchool(s) => {
                super::Seat { level: Level::HighSchool, nfl_team: None, program: Some(s), other: None }
            }
            Job::College(p) => super::Seat { level: Level::College, nfl_team: None, program: Some(p), other: None },
            Job::Nfl(t) => super::Seat { level: Level::Nfl, nfl_team: Some(t), program: None, other: None },
            Job::Other(f) => super::Seat { level: Level::Other, nfl_team: None, program: None, other: Some(f) },
            Job::Unemployed => {
                let level = if let Start::Free(l) = start { l } else { Level::College };
                super::Seat { level, nfl_team: None, program: None, other: None }
            }
        });
        let today = self.today;
        self.career = Some(Career {
            open_development: false,
            // The game sorts the month by the page's choice (`calm::set`).
            pace: super::folk::calm::Pace::Full,
            open_sessions: Vec::new(),
            last_instruction: None,
            usual_drive: None,
            usual_fire: None,
            rooms: None,
            logs_begun: false,
            you: Me::from(you.clone()),
            coach: id,
            job,
            started: today,
            seed: career_seed,
            notes: Vec::new(),
            hs_staff: Vec::new(),
            hs_subjects_filled: Vec::new(),
            forecast_base: Vec::new(),
            desk: Default::default(),
            role: (role != Role::HeadCoach && employer.is_some()).then_some(role),
            market: Default::default(),
            known,
            past: None,
            family: Default::default(),
            staff_book: Default::default(),
            kept_reads: Vec::new(),
            kept_through: 0,
            help: Default::default(),
            no_fire: false,
            no_fire_since: None,
            spared: Vec::new(),
            sandbox: Default::default(),
            editor: Default::default(),
            kept_attrs: Vec::new(),
            left: Vec::new(),
            life: Default::default(),
            people: Default::default(),
            save_name: String::new(),
            my_stars: Default::default(),
            dismissed: Vec::new(),
            ground_revealed: !matches!(start, Start::Head(Job::College(_))) || today.month() != 7,
            interim: None,
            tag: None,
            deal: Default::default(),
            yours: Default::default(),
        });
        // A college head job taken in the summer is an interim's (summer
        // start, question 2): a deal through the season, and the athletic
        // director's call after it.
        if let (Start::Head(Job::College(_)), Some(e)) = (&start, employer)
            && super::staff::interim::summer_takeover(self, e)
            && super::staff::holder(self, e, Role::HeadCoach) == Some(id)
        {
            super::staff::interim::start(self, id);
        }
        // The news of it, now that your seat is set: he is out, you are in.
        self.storylines.watch.held = false;
        if let Some(e) = employer {
            super::storylines::decided::staff(self, e);
        }
        let home = employer.and_then(|e| super::front_office::market::state_of(self, e));
        if let Some(c) = self.career.as_mut() {
            c.family.state = home.or(Some(c.you.home_state));
            // A job in another state moved the family with it this winter;
            // in your home state they were already settled there.
            let moved = c.family.state != Some(c.you.home_state);
            c.family.since = if moved { self.year } else { self.year - 1 };
            c.family.mood = if moved { 0.5 } else { 0.62 };
            if employer.is_none() {
                c.market.out_since = Some(today);
            }
        }
        // Your people, drawn once from your profile (coach life lane CL2).
        super::folk::your_people::draw(self);
        if let (Job::HighSchool(h), Role::HeadCoach) = (job, role) {
            let staff = self.hire_hs_staff(h);
            if let Some(c) = self.career.as_mut() {
                c.hs_staff = staff;
            }
            super::front_office::school::open(self, h);
        }
        // Your school's money desk is open from your first morning.
        super::finance::hs::open_seat(self);
        self.seat_depth.clear();
        self.seat_games.clear();
        self.seat_focus.clear();
        self.seat_seen.clear();
        self.seat_book.clear();
        self.seat_minutes.clear();
        self.prune_tapes();
        // A career that starts before the season's eligibility day reads
        // next season's classes from its first morning (minor bug 426).
        super::college::settle_for_new_career(self);
        // Your first two weeks: the meetings of a new job (takeover).
        super::folk::takeover::begin(self);
        // Whose scouting it is from here on.
        super::scouting::handover::changed(self);
        // The program's recruiting file stays with it (minor bug 248).
        super::scouting::dept::inherit(self);
        // An NFL job comes with the club's pro department and its film
        // (screen gap 10).
        super::scouting::pro::take_over(self);
        // With the portal open, your staff's portal board is this program's
        // from the first day (lane J11).
        super::scouting::portal_tape::after_load(self);
        // Whose desk it is (sanity check Y1): the job you start in.
        let of = super::desk::DeskOf::of(super::folk::Team::seat(self));
        if let Some(c) = self.career.as_mut() {
            (c.desk.of, c.desk.of_since) = (of, Some(today));
        }
        // A rules case open at your new place is yours to answer.
        super::infractions::arrive::arrive(self, true);
        id
    }
}

/// A job change (sanity check Y1): when a job ends, the desk closes with
/// it. `market::hired` and `market::left` call it last; a move straight to
/// another job calls it once, from the hire, so a promotion at the same
/// team keeps its desk. Each seat store says in its comment whose it is.
/// The program's stay with the program and close here: the old job's mail
/// is filed under its team (read, out of the unread count, cleared on its
/// own day), Ground's program stores and the program's people go, your word
/// on an NFL club's open jobs stays with the club, so do its draft board,
/// its war room's lists and what its staff saw (`scouting::handover`), and
/// the stories whose only tie was the team let you go. Yours come with you: your notes, "my
/// players", your scouting pools, your watches, your finds, your own people
/// and roots, and the stories that cast you by name. Last, the people side
/// changes hands the same way (`folk::job`): the old job's meetings,
/// goals, asks, cases and the rest stay with it, and your time at the job
/// counts from the new one's first day.
pub(crate) fn job_changed(w: &mut World) {
    let now = super::folk::Team::seat(w);
    let today = w.today;
    // Out of work, the scouting lets go here (a hire did it before the new
    // job's file came in); the draft's war room at a club you left, always.
    super::scouting::handover::changed(w);
    super::scouting::handover::leave_draft(w);
    let Some(c) = w.career.as_mut() else { return };
    let desk = &mut c.desk;
    let new = super::desk::DeskOf::of(now);
    if desk.of != new {
        if let super::desk::DeskOf::Job(t) = desk.of {
            let since = desk.of_since;
            desk.file_under(t, |d| since.is_none_or(|s| d >= s));
        }
        desk.of = new;
        desk.of_since = Some(today);
        // The new desk files from today: none of the old job's days are
        // written again for the new one.
        if let Some(t) = desk.through {
            desk.through = Some(t.max(today.add(-1)));
        }
        let seeded = w.ground.seeded.map(|(_, p)| p as usize);
        if seeded.is_some() && seeded != super::ground::ai::seat_college(w) {
            super::ground::close(w);
        }
        super::scouting::jobs::left(w);
        super::scouting::schools::left_club(w);
        super::storylines::seat_changed(w);
        super::folk::you::job_changed(w);
    }
    // The people side keeps its own owner (`Mine.team`), so it changes
    // hands here too when only it still held the old job.
    super::folk::job::changed(w);
    super::front_office::your_deal::job_changed(w);
    // A rules case open at your new place, or at the one you now run, is
    // yours to answer.
    super::infractions::arrive::arrive(w, true);
}

/// Your career (section 8): who you are, your coach in the world, where you
/// started and your own notes on people (screens topic 5: private, they
/// change nothing in the world and follow the person through his career).
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Career {
    /// Chosen at the start of this career. Earlier saves keep legacy growth.
    #[serde(default)]
    pub open_development: bool,
    /// Who the small talks come to in a college head job (`folk::calm`),
    /// changeable any day in Settings.
    #[serde(default)]
    pub pace: super::folk::calm::Pace,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub open_sessions: Vec<crate::training::instruction::Receipt>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_instruction: Option<Date>,
    /// An open career: how hard the usual man of each level works on his own
    /// as of this week (`training::hours::usual`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usual_drive: Option<crate::training::hours::Usual>,
    /// And the usual man's Competitiveness there (`usual_fire`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usual_fire: Option<crate::training::hours::Usual>,
    /// And what the men beside him do to a man's own hours there
    /// (`training::room`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rooms: Option<crate::training::room::Rooms>,
    /// An open career: its players' logs were begun from the books, each man
    /// beside the men at his spot (`training::jobs`). One saved before that
    /// has them begun on its next Monday.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub logs_begun: bool,
    /// Who you are. Your ratings are on your coach record (`coach`).
    pub you: Me,
    pub coach: usize,
    pub job: Job,
    pub started: Date,
    pub seed: u32,
    /// Notes by player id, oldest first.
    pub notes: Vec<(u32, Vec<Note>)>,
    /// Your high school staff, when you coach a high school.
    #[serde(default)]
    pub hs_staff: Vec<HsAssistant>,
    /// The school's teaching openings your hires filled, by football year
    /// (`hs_assistants::subject_openings`).
    #[serde(default)]
    pub hs_subjects_filled: Vec<(i32, String)>,
    /// The growth step's context for each of your men at his last step
    /// with you, by id: his forecast reads it forward (`forecast`).
    #[serde(default)]
    pub forecast_base: Vec<(u32, crate::development::SeasonContext)>,
    /// Your desk: mail, notes on anything, "my players", watches (the
    /// final build's inbox and screens, `desk.rs`).
    #[serde(default)]
    pub desk: super::desk::Desk,
    /// Your role when you are an assistant (None: head coach, or out of work).
    #[serde(default)]
    pub role: Option<super::coach::Role>,
    /// Your side of the coaching market.
    #[serde(default)]
    pub market: super::front_office::market::Market,
    /// The people from the world's history who know you.
    #[serde(default)]
    pub known: Vec<super::front_office::market::Known>,
    /// Where you were in the world's history (your high school, college,
    /// stops): your old teammates and players come from it (C13).
    #[serde(default)]
    pub past: Option<super::front_office::market::Placement>,
    /// Your family's life where you live.
    #[serde(default)]
    pub family: super::front_office::market::FamilyLife,
    /// What each season showed of your staff's work (update 2, Q3).
    #[serde(default)]
    pub staff_book: super::staff_read::Book,
    /// Your staff's read of each player it follows, once a season (update
    /// 2, lane 9A: the career arc). Kept from the day your staff follows
    /// him; never rebuilt for the seasons before.
    #[serde(default)]
    pub kept_reads: Vec<KeptReads>,
    /// The last season whose reads were kept (0: none yet; a save from
    /// before the kept reads starts keeping at the next season's end).
    #[serde(default)]
    pub kept_through: i16,
    /// Your in-game help: the Help setting, the guided week, the calendar
    /// moments explained and the Handbook pages read (update 3, lane 8).
    #[serde(default)]
    pub help: super::help::Help,
    /// The no-fire override (Settings, a test switch): while it is on,
    /// nothing in the world ends your job; each time it would have, the
    /// day and the reason go in `spared` and your inbox.
    #[serde(default)]
    pub no_fire: bool,
    /// The day the override was first turned on: a career that ever used
    /// it stays marked, even after it is turned off.
    #[serde(default)]
    pub no_fire_since: Option<Date>,
    /// Each time the override kept you in a job: the day, where, and the
    /// world's reason ("fired", "not retained when his contract ran out").
    #[serde(default)]
    pub spared: Vec<(Date, String, String)>,
    /// Sandbox mode (Settings, a test switch): each lifted switch takes one
    /// of your own limits away while it is on (`sandbox.rs`). A career from
    /// before it loads with it off.
    #[serde(default)]
    pub sandbox: super::sandbox::Sandbox,
    /// The in-game editor (`editor.rs`): off until you turn it on in
    /// Settings; a career that ever used it stays marked, on its saves too.
    #[serde(default)]
    pub editor: super::editor::Editor,
    /// All 67 skills' middles per followed player per season, from your
    /// staff's read and from your own, kept beside `kept_reads` so the
    /// Attributes page can say what moved since last season (build lane 1).
    /// Last in the struct, defaulted: a save from before loads empty.
    #[serde(default)]
    pub kept_attrs: Vec<KeptAttrsOf>,
    /// What might have kept each man of yours who left by the portal, as
    /// your staff read it the day he decided (sanity check J2), oldest
    /// first. History: it stays when he lands, and when you move on.
    #[serde(default)]
    pub left: Vec<super::stay_seen::Left>,
    /// You as a person (coach life lane CL1): your stress, energy and home,
    /// your nights, your health. A career from before it loads empty and
    /// sets the readings on its first night.
    #[serde(default)]
    pub life: super::folk::you::Life,
    /// Your people (coach life lane CL2): your partner, children, parents
    /// and old friends, drawn once from your profile. The one store for
    /// them: the profile stays the setup page's record of day one.
    #[serde(default)]
    pub people: super::folk::your_people::People,
    /// The career's own save on the Load page, by name (the file's name
    /// without `.afmsave`): Save writes here, and the autosave keeps a file
    /// of its own beside it and never takes this one over (afm-game's
    /// `career_save.rs`). Empty before the first save, and in a save from
    /// before 2026-12-13 until it is loaded from its own file or saved.
    #[serde(default)]
    pub save_name: String,
    /// Your own rating of a player, by player id, in half stars: 1 is half
    /// a star, 20 is ten stars (Cain, 2026-12-13). Your note to yourself:
    /// nothing in the world, the AI or the engine reads it.
    #[serde(default)]
    pub my_stars: std::collections::BTreeMap<u32, u8>,
    /// What-needs-you entries you dismissed (`decisions::dismiss`), each by
    /// its kind, its id and the day it opened, so a new one of the same
    /// kind (a story's next beat, next year's NIL payday) is on the list
    /// again. Last in the struct, defaulted: a save from before loads
    /// empty.
    #[serde(default)]
    pub dismissed: Vec<(u8, u64, Date)>,
    /// Once per career, including saves made on or after the first January 16.
    /// Older July saves can still see the reveal. Other starts bypass it.
    #[serde(default)]
    pub ground_revealed: bool,
    /// The program and season you coach as its interim head coach (summer
    /// start, question 2): a college head job taken between the spring
    /// game and fall camp, until the athletic director decides after the
    /// regular season (`staff::interim`).
    #[serde(default)]
    pub interim: Option<(u32, i32)>,
    /// The athletic director's offer to take the interim tag off, until you
    /// answer it, and how sure he was of you (`folk::boss_moments`).
    #[serde(default)]
    pub tag: Option<(super::coach::Contract, f64)>,
    /// Your own contract beside its pay and years: the table open at your
    /// job, the bonuses, your agent and the deals behind you
    /// (`front_office::your_deal`).
    #[serde(default)]
    pub deal: super::front_office::your_deal::Mine,
    /// Big for you (`world::yours`): the news the game told you, for the
    /// recap, your letters and the stops, and what the watcher saw last.
    #[serde(default)]
    pub yours: super::yours::Yours,
}

/// One player's kept attribute middles, oldest season first.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct KeptAttrsOf {
    pub id: u32,
    pub rows: Vec<KeptAttrs>,
}

/// The middle of each of the 67 skills as one season ended, once for your
/// staff's read and once for your own (`Attr::index` order). Kept in half
/// points, the range's low plus its high (2-198, 0 = not seen), so a
/// middle like 61.5 is kept exactly: read it through `mid`. About 134
/// bytes a player a season. `Vec<u8>` because serde has no array impl
/// past 32.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct KeptAttrs {
    pub season: i16,
    /// His position then (`Position::index`).
    pub pos: u8,
    pub staff: Vec<u8>,
    pub mine: Vec<u8>,
}

impl KeptAttrs {
    /// A skill's kept middle (`Attr::index`), from your own read or your
    /// staff's: None where that read had not seen it.
    pub fn mid(&self, mine: bool, a: usize) -> Option<f64> {
        let v = *(if mine { &self.mine } else { &self.staff }).get(a)?;
        (v > 0).then_some(v as f64 / 2.0)
    }
}

/// One player's kept reads, oldest season first.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct KeptReads {
    pub id: u32,
    pub rows: Vec<KeptRead>,
    /// Your own read of him as each season ended, beside your staff's
    /// (own potential item 4, Cain 2026-11-13): the same shape, from your
    /// own looks only; a season you never looked at him yourself has none.
    /// A save from before this starts keeping at the next season's end.
    #[serde(default)]
    pub mine: Vec<KeptRead>,
}

/// Your staff's read of a player as one season ended: his overall and the
/// four ratings that matter most at his position, each with the rating's
/// `Attr::index`, low and high on 1-99 (0 and 0 when nobody saw it); the
/// middle of each of his position's eight skill families (0: not seen);
/// his weight then in pounds. About 30 bytes a player a season.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct KeptRead {
    pub season: i16,
    /// His position then (`Position::index`).
    pub pos: u8,
    pub ovr: [u8; 2],
    pub keys: [[u8; 3]; 4],
    pub fams: [u8; 8],
    pub wt: u16,
}

impl Career {
    /// The kept reads of one player, oldest first.
    pub fn kept_of(&self, id: u32) -> &[KeptRead] {
        self.kept_reads.iter().find(|k| k.id == id).map_or(&[], |k| k.rows.as_slice())
    }

    /// Your own kept reads of one player, oldest first.
    pub fn kept_mine(&self, id: u32) -> &[KeptRead] {
        self.kept_reads.iter().find(|k| k.id == id).map_or(&[], |k| k.mine.as_slice())
    }

    /// Keeps a season's own read beside the staff's; a second read of the
    /// same season replaces the first.
    pub fn keep_mine(&mut self, id: u32, row: KeptRead) {
        let at = match self.kept_reads.iter().position(|k| k.id == id) {
            Some(i) => i,
            None => {
                self.kept_reads.push(KeptReads { id, rows: Vec::new(), mine: Vec::new() });
                self.kept_reads.len() - 1
            }
        };
        let rows = &mut self.kept_reads[at].mine;
        rows.retain(|r| r.season != row.season);
        rows.push(row);
        rows.sort_by_key(|r| r.season);
    }

    /// Keeps a season's read; a second read of the same season replaces
    /// the first.
    pub fn keep_read(&mut self, id: u32, row: KeptRead) {
        let at = match self.kept_reads.iter().position(|k| k.id == id) {
            Some(i) => i,
            None => {
                self.kept_reads.push(KeptReads { id, rows: Vec::new(), mine: Vec::new() });
                self.kept_reads.len() - 1
            }
        };
        let rows = &mut self.kept_reads[at].rows;
        rows.retain(|r| r.season != row.season);
        rows.push(row);
        rows.sort_by_key(|r| r.season);
    }

    /// The kept attribute middles of one player, oldest first.
    pub fn kept_attrs_of(&self, id: u32) -> &[KeptAttrs] {
        self.kept_attrs.iter().find(|k| k.id == id).map_or(&[], |k| k.rows.as_slice())
    }

    /// Keeps a season's attribute middles; a second keep of the same
    /// season replaces the first.
    pub fn keep_attrs(&mut self, id: u32, row: KeptAttrs) {
        let at = match self.kept_attrs.iter().position(|k| k.id == id) {
            Some(i) => i,
            None => {
                self.kept_attrs.push(KeptAttrsOf { id, rows: Vec::new() });
                self.kept_attrs.len() - 1
            }
        };
        let rows = &mut self.kept_attrs[at].rows;
        rows.retain(|r| r.season != row.season);
        rows.push(row);
        rows.sort_by_key(|r| r.season);
    }
}

/// A high school assistant (people topic 10): most teach at the school and
/// coach for a stipend. Small schools have two to four, big Texas programs
/// fifteen or more across varsity, JV and freshmen.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct HsAssistant {
    pub name: String,
    pub age: u32,
    /// His date of birth (A1): the age the game shows counts from it.
    #[serde(default = "crate::calendar::born::unknown")]
    pub born: crate::calendar::Date,
    /// Offensive or defensive coordinator, or a position group's coach.
    pub coordinator: Option<bool>,
    /// The group he coaches (`coach::Group` as an index).
    pub group: u8,
    /// What he teaches in class, or None for a walk-on coach.
    pub subject: Option<String>,
    /// Coaching stipend a season, in dollars.
    pub stipend: u32,
    /// Hidden teaching ability, 1-20 on every coach's scale.
    pub teaching: f64,
    pub since: i32,
    /// The group his name was drawn from (minor bug 242: a head job he takes
    /// keeps it); None in older saves.
    #[serde(default)]
    pub ethnicity: Option<super::ethnicity::Ethnicity>,
    /// The coach of the world he is (`hs_assistants`): your coordinators are
    /// the school's own coaches; a position coach is a teacher kept only on
    /// your list (None).
    #[serde(default)]
    pub coach: Option<usize>,
    /// His number on your staff, kept from his first day to his last, for
    /// the screens and your scouting department's readers.
    #[serde(default = "super::hs_assistants::no_slot")]
    pub slot: u32,
    /// You hired him, or moved him up; false for a man who came with the
    /// job (the holdover staff in your first meetings).
    #[serde(default)]
    pub hired: bool,
    /// Games he won and lost while you were suspended, a teacher on your
    /// list with no coordinator to stand in (`hs_assistants::led`).
    #[serde(default)]
    pub led: (u32, u32),
}

impl You {
    /// Your age on a day, from your date of birth (A1).
    pub fn age_on(&self, d: crate::calendar::Date) -> u32 {
        crate::calendar::born::age_or(self.born, d, self.age)
    }
}

impl HsAssistant {
    /// Who he is, for the staff book, an act he does and a ruling on him:
    /// kept from his first day to his last.
    pub fn key(&self) -> u64 {
        super::staff_read::hs_key(&self.name, self.since)
    }

    /// His age on a day, from his date of birth (A1).
    pub fn age_on(&self, d: crate::calendar::Date) -> u32 {
        crate::calendar::born::age_or(self.born, d, self.age)
    }
}

/// The key a high school assistant's birthday is drawn from: his name and
/// the year he was hired (keyed, no stream consumed).
pub(crate) fn assistant_born_key(name: &str, year: i32) -> u64 {
    name.bytes().fold(0xA551_57A0_u64 ^ year as u64, |k, b| k.wrapping_mul(0x100_0000_01B3) ^ b as u64)
}

/// Subjects high school coaches teach (proposed, not confirmed: weighted
/// toward physical education and history, as real staffs are).
pub(crate) const SUBJECTS: [&str; 10] = [
    "physical education",
    "physical education",
    "history",
    "history",
    "health",
    "math",
    "science",
    "English",
    "special education",
    "driver's education",
];

impl World {
    /// Your high school staff on your first day, from the school's size,
    /// money and standing (lane HS4, `hs_staff::staff_size`, proposed, not
    /// confirmed): the school's own coordinators held over
    /// (`hs_assistants::held_over`; a seat it has empty is yours to fill),
    /// then teachers in the rooms a staff its size fills, their ability
    /// around what the school's resources buy, the stand-in AI schools use.
    pub(crate) fn hire_hs_staff(&mut self, h: usize) -> Vec<HsAssistant> {
        let mut staff = super::hs_assistants::held_over(self, h);
        let school = &self.high_schools[h];
        let n = super::hs_staff::staff_size(school);
        let mean = 4.0 + 12.0 * school.resources;
        let rich = school.resources;
        let state = school.state;
        let walk_ons = super::hs_assistants::walk_ons(self, h) == super::data::HsWalkOns::Allowed;
        let year = self.year;
        let mut rng = crate::rng::Rng::new(self.options.seed ^ 0x45AF_F000 ^ h as u32);
        // The groups a staff fills in order after its two coordinators
        // (`hs_staff::ROOMS`, the order every school's staff reads).
        let rooms = &super::hs_staff::ROOMS[..n.saturating_sub(2).min(super::hs_staff::ROOMS.len())];
        for &group in rooms {
            // His age first: the state's pool reads his generation (minor bug 242).
            let age = 24 + (rng.next() * 34.0) as u32;
            let pool = super::ethnicity::CoachPool::HighSchool(state);
            let eth = super::ethnicity::coach_ethnicity(pool, year, age, &mut rng);
            let name = super::names::person_name(eth, year - age as i32, &mut rng);
            // Most states allow walk-on coaches who don't teach
            // (`hs_assistants::walk_ons`).
            let subject = (rng.next() > super::hs_assistants::WALK_ONS || !walk_ons)
                .then(|| SUBJECTS[(rng.next() * 10.0) as usize % 10].to_string());
            let slot = staff.len() as u32;
            staff.push(HsAssistant {
                born: crate::calendar::born::birth_date(assistant_born_key(&name, year), age, year),
                name,
                age,
                coordinator: None,
                group,
                subject,
                stipend: (2500.0 + 5500.0 * rich + rng.normal(0.0, 800.0)).max(1000.0) as u32,
                teaching: crate::rng::clamp(mean + rng.normal(0.0, 2.5), 1.0, 20.0),
                since: year - (rng.next() * 8.0) as i32,
                ethnicity: Some(eth),
                coach: None,
                slot,
                hired: false,
                led: (0, 0),
            });
        }
        staff
    }

    /// One of your high school assistants, by his key.
    pub fn hs_assistant(&self, who: u64) -> Option<&HsAssistant> {
        self.career.as_ref()?.hs_staff.iter().find(|a| a.key() == who)
    }

    /// What your high school staff teaches a position group: its best man
    /// for the group, coordinators covering their side (people topic 10;
    /// proposed, not confirmed). A man his association barred from coaching
    /// for a year teaches nobody (infractions lane IF7): the rest of the
    /// staff covers his room.
    pub(crate) fn hs_staff_teaching(&self, h: usize, group: super::coach::Group) -> Option<f64> {
        if self.seat_school() != Some(h) {
            return None;
        }
        let held = &self.infractions.held;
        room_without(&self.career.as_ref()?.hs_staff, group as u8, |a| {
            held.assistant(a.key(), self.today).is_some_and(|x| x.barred())
        })
    }

    /// What a side of the ball misses on your sideline today with its
    /// suspended assistants out, in points of teaching (0 with everyone
    /// there): half what its rooms lose, half what it loses in the man who
    /// runs the side. A good coach is missed, a poor one hardly.
    pub(crate) fn hs_staff_missed(&self, h: usize, offense: bool) -> f64 {
        let held = &self.infractions.held;
        if held.staff.is_empty() || self.seat_school() != Some(h) {
            return 0.0;
        }
        let Some(staff) = self.career.as_ref().map(|c| &c.hs_staff) else { return 0.0 };
        let gone = |a: &HsAssistant| held.assistant(a.key(), self.today).is_some();
        let rooms = if offense { 0..=3u8 } else { 4..=6u8 };
        let n = rooms.clone().count() as f64;
        let lost = |g: u8| match (room_without(staff, g, |_| false), room_without(staff, g, gone)) {
            (Some(all), Some(now)) => all - now,
            _ => 0.0,
        };
        let taught = rooms.clone().map(lost).sum::<f64>() / n;
        let led = staff.iter().find(|a| a.coordinator == Some(offense) && gone(a)).map_or(0.0, |lead| {
            let next = staff.iter().filter(|a| !gone(a) && rooms.contains(&a.group)).map(|a| a.teaching - HS_STRETCH);
            (lead.teaching - next.max_by(f64::same_cmp).unwrap_or(HS_NOBODY)).max(0.0)
        });
        0.5 * taught + 0.5 * led
    }
}

/// What a coach loses teaching a room he doesn't coach every day.
const HS_STRETCH: f64 = 1.5;
/// A room's teaching with nobody left to cover it: the floor of what a
/// school's resources buy (`hire_hs_staff`).
const HS_NOBODY: f64 = 4.0;

/// A high school staff's teaching of a group with some of its men gone: the
/// room's own coach, or its side's coordinator stretched; with both gone,
/// the best man left on the staff, stretched twice, and never more than the
/// room had. None when the room never had anyone.
fn room_without(staff: &[HsAssistant], g: u8, gone: impl Fn(&HsAssistant) -> bool) -> Option<f64> {
    let offense = matches!(g, 0..=3);
    let best = |here: &dyn Fn(&HsAssistant) -> bool| {
        staff
            .iter()
            .filter(|a| here(a) && (a.group == g || a.coordinator == Some(offense) && g != 7))
            .map(|a| if a.group == g { a.teaching } else { a.teaching - HS_STRETCH })
            .max_by(f64::same_cmp)
    };
    let all = best(&|_| true)?;
    let now = best(&|a| !gone(a)).unwrap_or_else(|| {
        let left = staff.iter().filter(|a| !gone(a)).map(|a| a.teaching).max_by(f64::same_cmp);
        left.map_or(HS_NOBODY, |t| (t - 2.0 * HS_STRETCH).max(HS_NOBODY))
    });
    Some(now.min(all))
}

/// The top of your own star rating of a player, in half stars: ten stars.
pub const MY_STARS_MAX: u8 = 20;

/// One of your notes: the game date it was written and its text.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Note {
    pub date: Date,
    pub text: String,
    /// The page it was written on ("Player page · Jalen Carter", "Depth
    /// chart"); empty for notes from before the final build.
    #[serde(default)]
    pub page: String,
}

impl World {
    pub fn add_note(&mut self, player: u32, text: String) {
        self.add_note_from(player, text, String::new());
    }

    /// A note on a player, with the page it was written on.
    pub fn add_note_from(&mut self, player: u32, text: String, page: String) {
        let date = self.today;
        let Some(c) = self.career.as_mut() else { return };
        let note = Note { date, text, page };
        match c.notes.iter_mut().find(|(id, _)| *id == player) {
            Some((_, list)) => list.push(note),
            None => c.notes.push((player, vec![note])),
        }
    }

    pub fn delete_note(&mut self, player: u32, k: usize) {
        let Some(c) = self.career.as_mut() else { return };
        if let Some((_, list)) = c.notes.iter_mut().find(|(id, _)| *id == player)
            && k < list.len()
        {
            list.remove(k);
        }
    }

    /// Your own rating of a player in half stars (1 to `MY_STARS_MAX`),
    /// None when you haven't rated him.
    pub fn my_stars(&self, player: u32) -> Option<u8> {
        self.career.as_ref()?.my_stars.get(&player).copied()
    }

    /// Rate a player yourself in half stars (1 to `MY_STARS_MAX`), or clear
    /// your rating with None. Yours alone: nothing else reads it.
    pub fn set_my_stars(&mut self, player: u32, halves: Option<u8>) -> Result<(), String> {
        let c = self.career.as_mut().ok_or("No career is open.")?;
        match halves {
            None => {
                c.my_stars.remove(&player);
            }
            Some(h) if (1..=MY_STARS_MAX).contains(&h) => {
                c.my_stars.insert(player, h);
            }
            Some(_) => return Err("A rating is half a star to ten stars, in half stars.".into()),
        }
        Ok(())
    }

    pub fn notes_on(&self, player: u32) -> &[Note] {
        self.career
            .as_ref()
            .and_then(|c| c.notes.iter().find(|(id, _)| *id == player))
            .map_or(&[], |(_, l)| l.as_slice())
    }
}

impl World {
    /// Your coach record: the one place your ratings, reputation, name and
    /// style live.
    pub fn your_coach(&self) -> Option<&super::coach::Coach> {
        self.coaches.get(self.career.as_ref()?.coach)
    }

    /// Your own ratings: you see them (people topic 15); nobody else's.
    pub fn your_ability(&self) -> Option<&super::coach::Ability> {
        let c = self.career.as_ref()?;
        self.coaches.get(c.coach).and_then(|co| co.ten())
    }

    /// Your ten as the ratings every other coach has (`Coach::measured`):
    /// what reads you beside them reads these.
    pub(crate) fn your_measured(&self) -> Option<super::coach::Ratings> {
        let c = self.career.as_ref()?;
        self.coaches.get(c.coach).map(|co| co.measured())
    }

    /// The plays you call yourself.
    pub fn your_extra(&self) -> Option<super::coach::Yours> {
        let c = self.career.as_ref()?;
        self.coaches.get(c.coach).and_then(|co| co.yours)
    }

    /// Your archetype and what you have done with it (`ten::archetype`).
    pub fn your_path(&self) -> Option<&super::ten::archetype::Path> {
        self.career.as_ref().map(|c| &c.you.path)
    }
}

impl World {
    /// Fills in, after a file loads, what the file's game didn't keep
    /// (section 8, the world importer): a world built before section 8 has
    /// no seat, no career and no kept games, which load as empty, and its
    /// people list gets the same room rule as a running world.
    pub fn after_load(&mut self) {
        // A file from when you could shop only one man at a time.
        let desk = &mut self.front_office.trades;
        desk.shops.extend(desk.one_shop.take());
        // A file from before the tallies (lane NB1) counts from this season.
        if self.tallies.season == 0 {
            self.tallies.season = self.year;
        }
        // A file from before minor bug 246 recruits with the new footprints
        // and grows its next classes from the states' new talent from the
        // day it loads.
        if self.mix_rev < 1 {
            let (overflow, year) = (self.overflow, self.year);
            for p in self.programs.iter_mut() {
                super::program::rebuild_footprint(p, &overflow, year);
            }
            super::refit_cultures(&mut self.states);
        }
        // A file from when each state's boys followed its count of programs
        // draws its next classes by the boys who really play there. The boys
        // already in school stay where they are. One from when every state's
        // schools were drawn at the same sizes takes the real ones too.
        if self.mix_rev < super::MIX_REV {
            for (info, real) in self.states.iter_mut().zip(super::state_share::all()) {
                info.class_share = real.boys;
            }
            super::school_sizes::after_load(self);
            self.mix_rev = super::MIX_REV;
        }
        super::program::admissions_after_load(self);
        super::program::students_after_load(self);
        super::lower::levels::waiting_after_load(self);
        // A file from when talent at 14 set a boy's pounds: his frame comes
        // back to what it is without his talent in it. A file from before
        // a frame kept its own height: the same for his inches. What he
        // weighs today and how tall he is stay.
        // A file from when a boy lost the skills his spot doesn't use: each
        // man gets his own back, so a safety has hands.
        if self.frame_rev < super::FRAME_REV {
            let (pounds, inches) = (self.frame_rev < 1, self.frame_rev < 2);
            for p in self.people.iter_mut() {
                if pounds {
                    crate::athlete::frame_after_load(&mut p.player);
                }
                if inches {
                    crate::athlete::frame_height_after_load(&mut p.player);
                }
                crate::athlete::skills_after_load(&mut p.player);
            }
            self.frame_rev = super::FRAME_REV;
        }
        // A file from before code oddity 29's fix: every pro's role from the
        // season he last played, not his college one.
        if self.pro_role_rev < super::pro::role::PRO_ROLE_REV {
            super::pro::role::write_all(self);
            self.pro_role_rev = super::pro::role::PRO_ROLE_REV;
        }
        // A file from before coach standing read the résumé: every
        // standing put on the trade's one scale from where it was built.
        if self.standing_rev < super::staff::STANDING_REV {
            super::staff::standing_after_load(self);
            self.standing_rev = super::staff::STANDING_REV;
        }
        // A file from before staffs could run the option: the service
        // academies' staffs learn it, and put it in next spring.
        if self.option_rev < super::option_staff::REV {
            super::option_staff::after_load(self);
            self.option_rev = super::option_staff::REV;
        }
        // Your high school staff's slots, and coordinators linked to the
        // school's own coaches (coaching careers gap 4).
        super::hs_assistants::after_load(self);
        // High school assistants on nobody's coaching tree join their head
        // coach's.
        super::staff::trees::after_load(self);
        let room = self.people.len() + self.people.len() / 3;
        self.people.shrink_to(room);
        // Each level's teams index its own list: a high school seat's
        // schools number far past the colleges, so one bound for all
        // dropped every high school game you kept at each load.
        let (colleges, nfl, schools) = (self.programs.len(), self.nfl.len(), self.high_schools.len());
        self.seat_games.retain(|g| {
            let n = match g.level {
                crate::calendar::Level::Nfl => nfl,
                crate::calendar::Level::HighSchool => schools,
                crate::calendar::Level::Other => usize::MAX,
                _ => colleges,
            };
            g.teams.iter().all(|&t| t < n)
        });
        super::scouting::after_load(self);
        // A file from before the academies' own clock: every man on an
        // academy's roster is its cadet (`eligibility::mark_cadets`).
        super::eligibility::mark_cadets(self);
        // A file from before lane DL9 reads each program's developer record.
        super::developer::after_load(self);
        // A file from before lane RW1 reads each program's room.
        super::room_read::after_load(self);
        // What a first college season adds to a kid's film (lane RR1).
        super::spot_room::after_load(self);
        // A portal market from before lane RR2 reads its public rooms.
        super::recruiting::market_after_load(self);
        // A file from before lane RW2 reads each program's pipeline and head
        // coach as gaps.
        super::dev_gap::after_load(self);
        // A file from before the one class rank reads its classes again.
        super::class_rank::after_load(self);
        self.fill_final_build_fields();
        // Faces (F3, F4): looks numbers and the Asian groups for an older file.
        self.faces_after_load();
        // Your designed plays become concepts again (section 6b).
        self.training.register_designs();
        super::folk::after_load(self);
        // Camp's "unhappy with his money" on a man who has since signed.
        super::people::pay_after_load(self);
        super::ground::after_load(self);
        // A save that had the no-fire override on: sandbox mode with that switch.
        super::sandbox::after_load(self);
        super::storylines::after_load(self);
        self.job_after_load();
        // A save from before a leaver's file closed (sanity check J4): what
        // it kept for men already gone from your team closes now.
        super::folk::leaving::after_load(self);
        // A world file from before the poll and award voters gets them now.
        super::voters::ensure(self);
        // Long snappers made before the final build at a lineman's weight
        // play at a snapper's (the 307-pound snapper).
        for p in self.people.iter_mut().filter(|p| p.player.position == crate::positions::Position::LS) {
            p.player.body.weight =
                p.player.body.weight.clamp(crate::athlete::LS_MIN_WEIGHT, crate::athlete::LS_MAX_WEIGHT);
        }
        // A career from before the lane-10 build: its school's people and
        // books are drawn now, its family settled where it is. The people
        // you answer to are the persons the meeting room knows.
        if let Some(h) = self.seat_school()
            && self.seat_head()
        {
            if self.front_office.school.school != Some(h) {
                super::front_office::school::open(self, h);
            } else {
                super::front_office::school::sync_people(self, h);
            }
        }
        let home = super::front_office::market::your_job(self)
            .and_then(|j| super::front_office::market::state_of(self, j.employer));
        let year = self.year;
        if let Some(c) = self.career.as_mut()
            && c.family.state.is_none()
        {
            c.family.state = home.or(Some(c.you.home_state));
            c.family.since = year - 1;
            c.family.mood = 0.62;
        }
        // A career from before coach life lane CL2 draws its people now.
        super::folk::your_people::after_load(self);
        super::finance::after_load(self);
        super::capital::rooms::after_load(self);
        // A file from before the support departments staffs them once.
        super::departments::ensure(self);
        // A file with the portal open from before every staff kept its own
        // reads of the men in it.
        super::recruiting::portal_files::after_load(self);
        // A save from after an expansion club joined may hold agents who
        // don't know it yet.
        let clubs = self.nfl.len();
        for a in self.market.agents.iter_mut() {
            if a.rel.len() < clubs {
                a.rel.resize(clubs, 0.0);
            }
        }
        // NIL is always yours (Cain 2026-11-07): a desk from before is
        // brought up to the new rules once, and every player of yours gets
        // a deal.
        super::front_office::college::after_load(self);
        super::front_office::finder::after_load(self);
        self.batch6_dates_after_load();
    }

    /// A save from before the job hook (sanity check Y1): whose desk it is,
    /// and, for a save already past a job change, what the job you left
    /// kept: its mail (from before you left, or before the job you have
    /// now) filed under its team, the leads and news your staff had there,
    /// its Ground when you are out of work, the stories whose only tie was
    /// that team, and its people side (`folk::job::after_load`).
    pub(crate) fn job_after_load(&mut self) {
        use super::desk::DeskOf;
        let now = super::folk::Team::seat(self);
        let last = self
            .career
            .as_ref()
            .and_then(|c| self.coaches.get(c.coach)?.history.last())
            .map(|s| super::folk::Team::from_employer(s.employer));
        let mut moved = None;
        if let Some(c) = self.career.as_mut()
            && c.desk.of == DeskOf::Unknown
        {
            let since = if now.is_some() { c.market.job_since } else { c.market.out_since };
            // A promotion at the same team kept its desk.
            if let (Some(t), Some(s)) = (last, since)
                && Some(t) != now
            {
                c.desk.file_under(t, |d| d < s);
                moved = Some(s);
            }
            c.desk.of = DeskOf::of(now);
            c.desk.of_since = since.or(Some(c.started));
        }
        // At the new job already: day one was read for it, but the old
        // job's leads and news were kept.
        if let Some(s) = moved
            && now.is_some()
        {
            self.ground.leads.retain(|l| l.since >= s);
            self.ground.news.retain(|n| n.date >= s);
        }
        let seeded = self.ground.seeded.map(|(_, p)| p as usize);
        if seeded.is_some() && seeded != super::ground::ai::seat_college(self) {
            super::ground::close(self);
        }
        super::storylines::seat_changed(self);
        // A save past a job change from before the people side had its
        // hook: what it still held of the job you left goes (`folk::job`).
        super::folk::job::after_load(self);
        // A save from before the coaches on your own staffs were kept among
        // the people who know you.
        super::front_office::market::known_after_load(self);
    }

    /// Dates and rules fixed in minor bugs batch 6 reach a saved year: the
    /// January window (B16) always; the 2026 cutdown (B35) while the old
    /// cutdown and the new one's trade window (two days before it) are both
    /// still ahead; and the practice squad size with its IPP place (B25).
    fn batch6_dates_after_load(&mut self) {
        let weeks = |y: i32| self.changes.rules(y).nfl_weeks as usize;
        let s = self.dates.season;
        let fresh = crate::calendar::YearDates::with_weeks(s, weeks(s), weeks(s - 1));
        self.dates.portal_open = fresh.portal_open;
        self.dates.portal_close = fresh.portal_close;
        if self.today < self.dates.cutdown.date && self.today <= fresh.cutdown.date.add(-2) {
            self.dates.cutdown = fresh.cutdown;
            self.dates.waiver_claims = fresh.waiver_claims;
            self.dates.practice_squads = fresh.practice_squads;
        }
        // The size the year started with: a squad vote at this year's March
        // meeting reaches the rules at the next year's start (`clock`), so a
        // load must not bring it in early.
        let voted: i32 = self
            .changes
            .applied
            .iter()
            .filter(|a| {
                a.change == crate::calendar::Change::RosterSize
                    && a.season == self.year
                    && a.detail.starts_with("practice squad")
            })
            .map(|a| if a.detail.contains("grows") { 1 } else { -1 })
            .sum();
        let mut at_start = self.changes.clone();
        at_start.squad_delta -= voted;
        self.rules.nfl_practice_squad = at_start.rules(self.year).nfl_practice_squad;
    }

    /// What a world file from before the final build lacks (lane 1): birth
    /// dates (A1), Aura (F15), followers and brand money, and learning
    /// aptitude (2026-12-04). Every value is
    /// keyed by the world's seed and the person's id, so the same file
    /// always fills the same way. Old files get no held-back boys (A2): a
    /// birthday inside each person's own class keeps every grade as it was.
    pub(crate) fn fill_final_build_fields(&mut self) {
        use crate::calendar::born;
        let seed = self.options.seed;
        let year = self.year;
        let mut fresh = false;
        for p in self.people.iter_mut() {
            if p.born == born::UNKNOWN {
                p.born = born::for_class(super::born_key(seed, p.player.id), p.class_of);
            }
            let t = &mut p.player.personality.traits;
            if t.aura == 0 {
                t.aura = crate::player::Traits::draw_aura(
                    super::born_key(seed, p.player.id) ^ 0xA07A,
                    t.ego.max(1),
                    t.leadership.max(1),
                );
                fresh = true;
            }
            // Learning aptitude (Cain, 2026-12-04): an older file's people
            // get theirs here; the grades they already have stay.
            if t.aptitude == 0 {
                t.aptitude = crate::player::Traits::draw_aptitude(super::born_key(seed, p.player.id) ^ 0xA971);
            }
        }
        for a in self.alumni.iter_mut().filter(|a| a.born == born::UNKNOWN) {
            let key = super::born_key(seed, a.year as u32) ^ a.name.len() as u64;
            a.born = born::for_class(key, a.class_of);
        }
        for c in self.coaches.iter_mut().filter(|c| c.born == born::UNKNOWN) {
            c.born = born::birth_date(super::staff::coach_born_key(seed, c.id), c.age, year);
        }
        if let Some(career) = self.career.as_mut() {
            let you = &mut career.you;
            if you.born == born::UNKNOWN {
                // Your coach record's birthday, filled just above: one date
                // for the age every screen shows.
                you.born = match self.coaches.get(career.coach) {
                    Some(c) => c.born,
                    None => born::birth_date(seed as u64 ^ 0x70_0B0E, you.setup.age, year),
                };
            }
            for a in career.hs_staff.iter_mut().filter(|a| a.born == born::UNKNOWN) {
                a.born = born::birth_date(assistant_born_key(&a.name, a.since), a.age, a.since.max(year - 40));
            }
        }
        // Followers and brand money as the year's book would have left them.
        if fresh {
            super::fame::fill(self);
        }
        super::fame::hs_nil_after_load(self);
        super::following::after_load(self);
    }
}
