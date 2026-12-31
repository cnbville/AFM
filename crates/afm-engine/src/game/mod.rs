//! Section 3: the match engine and the stats database.
//!
//! Every game at every level runs on this one engine (topic 0): 22 tracked
//! players, battles decided by attributes, real rules per level, coaches
//! calling plays, and a full play log from which every stat is computed.
//! See `docs/design/match-engine.md` and `docs/match-engine.md`.

pub mod answers;
pub mod books;
pub mod calling;
pub mod chart;
pub mod designer;
pub mod drives;
pub mod experiment;
pub mod first_look;
pub mod flow;
pub mod fouls;
pub mod garbage;
pub mod geom;
pub mod groups;
pub mod guess;
pub mod guide;
pub mod kicking;
pub mod live;
pub mod option;
pub mod playbook;
pub mod pose;
pub mod pull;
#[cfg(any(test, feature = "engine-reads"))]
pub mod reads;
pub mod repeat;
pub mod replay;
pub mod roster;
pub mod roster_fit;
pub mod rules;
pub mod scrimmage;
pub mod sheet;
pub mod sideline;
pub mod sim;
pub mod standing;
pub mod stats;
pub mod synthetic;
pub mod tables;
pub mod talk;
pub mod wants_ball;
pub mod week;
pub mod win_chance;

pub use books::Book;
pub use calling::Film;
pub use flow::{
    GameResult, GameSetup, Venue, league_men, play_game, play_game_ctl, quick_game, quick_game_book, quick_game_in,
    quick_game_with, third_backs, thirds_ahead,
};
pub use replay::ReplaySetup;
pub use roster::{Caller, Front, GamePlayer, GameTeam, OffScheme, Shell, Staff};
pub use rules::Rules;
pub use sim::Conditions;
pub use stats::{GameStats, PlayRecord, PlayType, StatLine, TeamStats};
