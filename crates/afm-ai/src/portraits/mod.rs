//! Portraits of your own team: the picture service, the spend book, the
//! library and the worker (`docs/design/portraits.md`, step 3).
//!
//! - `painter`: one request to OpenAI and every way it can end, and the fake
//!   service the tests and the browser build use.
//! - `book`: the spend book. A request is written down before it is sent,
//!   and one whose end is unclear counts as paid.
//! - `library`: the pictures, the waiting list and your settings on disk, in
//!   one folder outside the saves.
//! - `worker`: makes the waiting pictures one at a time, in a process of its
//!   own, so neither a load that replaces the game nor quitting AFM loses a
//!   picture on its way.
//!
//! The rule under all of it: a picture that may have been paid for is never
//! asked for again unless you ask, and nothing is sent when the month's
//! limit, the spend book or the disk stands in the way. No game or world
//! type lives here.

pub mod book;
pub mod library;
pub mod painter;
pub mod worker;

#[cfg(test)]
mod service_tests;

pub use book::{Book, End, Month};
pub use library::{Folder, Job, PicId, Settings, faking};
pub use painter::{Ask, FakePainter, Fault, OpenAi, PaintKey, Painted, Painter, Used};
pub use worker::State;

/// The picture model, one setting (Cain chose Sunburst from the trial's
/// pictures, 2026-12-24: "sunburst look good as hell").
pub const MODEL: &str = "gpt-image-2.6-sunburst";

/// A portrait's size in pixels, and the size his drawn head is sent at.
pub const SIZE: (u32, u32) = (896, 1120);

/// Nano (billionths of a dollar) per dollar.
pub const DOLLAR: u64 = 1_000_000_000;

/// What a month may cost until you change it (Cain, 2026-12-24; confirmed).
pub const LIMIT: u64 = 10 * DOLLAR;

/// The highest monthly limit the game takes (proposed, not confirmed).
pub const LIMIT_MOST: u64 = 100 * DOLLAR;

/// What one portrait costs, for the price you see before you agree: the
/// trial's 4.3 cents.
pub const PRICE: u64 = 43_000_000;

/// What the book sets aside for a request before it is sent, and what one
/// with an unclear end counts as: a little over the trial's dearest picture
/// (proposed, not confirmed).
pub const RESERVE: u64 = 50_000_000;

/// Unix time in seconds.
pub fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}
