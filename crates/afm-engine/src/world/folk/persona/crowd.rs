//! A group talk as a room (thread "Make group talks feel like a room",
//! Cain 2026-11-17, nine items agreed): the team meeting, the council,
//! a position room, the captains, the parents and the feeder coaches.
//!
//! Before this the conversation ran on one man (`talk::across`, the first
//! captain): his wants, patience and temper were the room's, he answered
//! every line, a line to everyone landed on every man the same way, and a
//! promise to the team was his alone. Here:
//!
//! 1. Each man takes a room line his own way: the ear's card names the
//!    room's groups (`Bloc`: the starters, the backups, the seniors, the
//!    newcomers, the offense, the defense, each position room), a line can
//!    land on each group its own way, and each man in a group hears it as
//!    one of them (`Item::Group`), sized by his own makeup; a line about
//!    jobs weighs more on an ambitious man (`ROLE_AMBITION`).
//! 2. Leaders pull the room (`adjust`): a man moves part of the way toward
//!    the leader he's closest to (`PULL`).
//! 3. A promise to the room is a promise to every man it covers (`covers`).
//! 4. Calling a man out in front of the room hits him harder (`PUBLIC`) and
//!    his close friends take a share (`SPILL`).
//! 5. Who speaks depends on the room (`voices`): in a full team meeting a
//!    leader answers for the room or the unit the line went to, or the man
//!    with the most at stake speaks up; in a small room each man answers for
//!    himself; at most one more man answers after (`second`).
//! 6. The room has its own patience and heat (`start`, `patience`, `heat`):
//!    it's lost when most men are; one hothead can walk out alone (`walks`).
//! 7. Asking the room: men speak by their honesty in front of others; a man
//!    who held back may ask to see you the next day (`held`).
//! 8. The room's read, by groups (`read`).
//!
//! Item 9, position room meetings, is `start_position_room`. Every size
//! here is proposed, not confirmed. Staff rooms are their own (the office,
//! each coach for himself): `plays` leaves them out.

use super::Them;
use super::ear::{Act, Hit, How, Item, Reading, Sized, Turn};
use super::knows::Topic;
use super::purpose::Purpose;
use super::room::{Channel, Group, Room, Seat};
use super::talk::feel::Feeling;
use super::talk::store::Open;
use super::talk::{self, hits, z};
use super::wants::{Boil, Heat, Kind as PKind, Patience};
use crate::player::Trait;
use crate::same::Same;
use crate::world::coach::Group as Pos;
use crate::world::folk::scene::{Kind, Scene, Who};
use crate::world::folk::{self as folk, Team, claims, seen, takeover, talks, ties};
use crate::world::{Stage, World};

/// A man moves this share of the way toward the leader he's closest to, at
/// the closest tie and the most sway. Proposed, not confirmed.
pub const PULL: f32 = 0.3;
/// A man called out in front of the room takes it this many times as hard
/// as in private. Proposed, not confirmed.
pub const PUBLIC: f32 = 1.5;
/// His close friends in the room take this share of it. Proposed, not
/// confirmed.
pub const SPILL: f32 = 0.3;
/// A line about jobs weighs this much more on a man for each point of
/// ambition over the middle. Proposed, not confirmed.
pub const ROLE_AMBITION: f32 = 0.3;
/// The room's patience under which it starts to drift. Proposed, not
/// confirmed.
pub const DRIFT: f32 = 0.35;
/// What a man must have at stake, sized, to speak up on his own. Proposed,
/// not confirmed.
pub const SPEAK: f32 = 0.03;
/// What a second man must have at stake (times his boldness and the room's
/// size) to answer after the first. Proposed, not confirmed.
pub const SECOND: f32 = 0.035;
/// In a full team meeting a man speaks up this much less than in a small
/// room. Proposed, not confirmed.
pub const BIG_ROOM: f32 = 0.35;
/// The most leaders a room has. Proposed, not confirmed.
pub const MAX_LEADERS: usize = 8;
/// A man counts as a leader of the room past this much leadership (a
/// standard deviation over the middle). Proposed, not confirmed.
pub const LEADER_Z: f32 = 1.0;
/// How bothered a man must be (his mood under zero, or the line's sting)
/// before he has something to say when you ask the room. Proposed, not
/// confirmed.
pub const WORRY: f32 = 0.12;
/// How hard a line must hit a man himself before he can walk out of a room
/// (trust and mood together). Proposed, not confirmed.
pub const WALK_HURT: f32 = 0.05;

/// Whether a room plays as a crowd: any group but your staff (a staff room
/// is the office's, where each coach speaks for himself).
pub fn plays(room: &Room) -> bool {
    matches!(room.channel, Channel::Group(g) if g != Group::Staff)
}

/// A full team meeting: few men speak.
pub fn big(room: &Room) -> bool {
    matches!(room.channel, Channel::Group(Group::Team)) || listeners(room).count() > 24
}

/// The men listening (not your own staff at the front of the room).
pub fn listeners(room: &Room) -> impl Iterator<Item = Them> + '_ {
    room.present.iter().filter(|p| p.seat != Seat::YourStaff).map(|p| p.who)
}

// ---------- 1. the room's groups ----------

/// A group in the room the ear can hear a line go to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bloc {
    Starters,
    Backups,
    Seniors,
    Newcomers,
    Offense,
    Defense,
    Room(Pos),
}

/// The key a group carries on the ear's card (`Them::Drawn`).
const BLOC: u64 = 0x424C_4F43_0000;

impl Bloc {
    fn code(self) -> u8 {
        match self {
            Bloc::Starters => 1,
            Bloc::Backups => 2,
            Bloc::Seniors => 3,
            Bloc::Newcomers => 4,
            Bloc::Offense => 5,
            Bloc::Defense => 6,
            Bloc::Room(g) => 16 + g as u8,
        }
    }

    pub fn from_code(c: u8) -> Option<Bloc> {
        Some(match c {
            1 => Bloc::Starters,
            2 => Bloc::Backups,
            3 => Bloc::Seniors,
            4 => Bloc::Newcomers,
            5 => Bloc::Offense,
            6 => Bloc::Defense,
            x if x >= 16 => Bloc::Room(*Pos::ALL.get(usize::from(x - 16))?),
            _ => return None,
        })
    }

    /// The group as a person on the ear's card.
    pub fn them(self) -> Them {
        Them::Drawn(PKind::Player, BLOC | u64::from(self.code()))
    }

    /// The group a card's person is, if he's one.
    pub fn of(t: Them) -> Option<Bloc> {
        match t {
            Them::Drawn(PKind::Player, k) if k & !0xFF == BLOC => Bloc::from_code((k & 0xFF) as u8),
            _ => None,
        }
    }

    /// The item a man in this group hears a line to it on.
    pub fn item(self) -> Item {
        Item::Group(self.code())
    }

    /// A group about jobs: who plays.
    pub fn about_jobs(self) -> bool {
        matches!(self, Bloc::Starters | Bloc::Backups)
    }

    /// "the starters", "the defense", "the receivers". At the NFL the
    /// seniors are the veterans and the newcomers the rookies.
    pub fn words(self, level: crate::calendar::Level) -> String {
        let nfl = level == crate::calendar::Level::Nfl;
        match self {
            Bloc::Starters => "the starters".into(),
            Bloc::Backups => "the backups".into(),
            Bloc::Seniors if nfl => "the veterans".into(),
            Bloc::Seniors => "the seniors".into(),
            Bloc::Newcomers if nfl => "the rookies".into(),
            Bloc::Newcomers => "the freshmen".into(),
            Bloc::Offense => "the offense".into(),
            Bloc::Defense => "the defense".into(),
            Bloc::Room(g) => format!("the {}", g.name()),
        }
    }

    /// The words take "is" ("the defense is"), not "are".
    pub fn one(self) -> bool {
        matches!(self, Bloc::Offense | Bloc::Defense | Bloc::Room(Pos::OL) | Bloc::Room(Pos::DL))
    }

    /// Whether a man is in the group.
    pub fn has(self, w: &World, i: usize) -> bool {
        let p = &w.people[i];
        let g = Pos::of(p.player.position);
        match self {
            Bloc::Starters => seen::starter(w, i),
            Bloc::Backups => !seen::starter(w, i),
            Bloc::Seniors => match p.stage {
                Stage::Pro => p.pro.as_ref().is_some_and(|c| c.seasons.len() >= 4),
                // His class as his roster lists it (a redshirt junior in
                // his fourth year is a junior, not a senior), not seasons played.
                Stage::College => crate::world::eligibility::class_now(w, p).0 >= 3,
                _ => crate::world::front_office::school::grade(w, p) == 12,
            },
            Bloc::Newcomers => match p.stage {
                Stage::Pro => p.pro.as_ref().is_none_or(|c| c.seasons.is_empty()),
                // New to the program: a freshman or a transfer in his first
                // year on the roster; a fifth year with one season played
                // isn't.
                Stage::College => {
                    crate::world::eligibility::years_on_team(p, crate::world::eligibility::next_season(w)) == 0
                }
                _ => crate::world::front_office::school::grade(w, p) == 9,
            },
            Bloc::Offense => g.offense(),
            Bloc::Defense => matches!(g, Pos::DL | Pos::LB | Pos::DB),
            Bloc::Room(x) => g == x,
        }
    }
}

/// The room's level, for its groups' words.
pub fn level(w: &World) -> crate::calendar::Level {
    Team::seat(w).map_or(crate::calendar::Level::College, |t| t.level())
}

/// The groups the ear's card names for a room: the ones with men in them
/// that aren't the whole room. A position room has no sides or rooms.
pub fn blocs(w: &World, room: &Room) -> Vec<Bloc> {
    let men: Vec<usize> = players(w, room);
    if men.len() < 2 {
        return Vec::new();
    }
    let position = matches!(room.channel, Channel::Group(Group::Position(_)));
    let mut all = vec![Bloc::Starters, Bloc::Backups, Bloc::Seniors, Bloc::Newcomers];
    if !position {
        all.extend([Bloc::Offense, Bloc::Defense]);
        all.extend(Pos::ALL.iter().map(|g| Bloc::Room(*g)));
    }
    all.into_iter()
        .filter(|b| {
            let n = men.iter().filter(|&&i| b.has(w, i)).count();
            n > 0 && n < men.len()
        })
        .collect()
}

/// The players in a room, by their place on the people list.
pub fn players(w: &World, room: &Room) -> Vec<usize> {
    listeners(room)
        .filter_map(|t| match t {
            Them::Player(id) => folk::person(w, id),
            _ => None,
        })
        .collect()
}

/// The men of the room in a group.
pub fn members(w: &World, room: &Room, b: Bloc) -> Vec<Them> {
    players(w, room).into_iter().filter(|&i| b.has(w, i)).map(|i| Them::Player(w.people[i].player.id)).collect()
}

/// The groups a man is in, of those the card names.
pub fn his_blocs(w: &World, i: usize, of: &[Bloc]) -> Vec<Bloc> {
    of.iter().copied().filter(|b| b.has(w, i)).collect()
}

/// The group a line opens by calling out ("Defense, ...", "Seniors: ...",
/// "Alright, o-line, ..."), from the words themselves. The ear is told to
/// tag such a line on the group, and doesn't always; the words settle it.
pub fn addressed(words: &str) -> Option<Bloc> {
    const NAMES: &[(&str, Bloc)] = &[
        ("offense", Bloc::Offense),
        ("offence", Bloc::Offense),
        ("defense", Bloc::Defense),
        ("defence", Bloc::Defense),
        ("starters", Bloc::Starters),
        ("ones", Bloc::Starters),
        ("first team", Bloc::Starters),
        ("backups", Bloc::Backups),
        ("back-ups", Bloc::Backups),
        ("twos", Bloc::Backups),
        ("second team", Bloc::Backups),
        ("reserves", Bloc::Backups),
        ("seniors", Bloc::Seniors),
        ("veterans", Bloc::Seniors),
        ("vets", Bloc::Seniors),
        ("upperclassmen", Bloc::Seniors),
        ("older guys", Bloc::Seniors),
        ("freshmen", Bloc::Newcomers),
        ("rookies", Bloc::Newcomers),
        ("newcomers", Bloc::Newcomers),
        ("new guys", Bloc::Newcomers),
        ("young guys", Bloc::Newcomers),
        ("quarterbacks", Bloc::Room(Pos::QB)),
        ("qbs", Bloc::Room(Pos::QB)),
        ("running backs", Bloc::Room(Pos::RB)),
        ("rbs", Bloc::Room(Pos::RB)),
        ("receivers", Bloc::Room(Pos::Receivers)),
        ("wide receivers", Bloc::Room(Pos::Receivers)),
        ("wideouts", Bloc::Room(Pos::Receivers)),
        ("o-line", Bloc::Room(Pos::OL)),
        ("o line", Bloc::Room(Pos::OL)),
        ("offensive line", Bloc::Room(Pos::OL)),
        ("d-line", Bloc::Room(Pos::DL)),
        ("d line", Bloc::Room(Pos::DL)),
        ("defensive line", Bloc::Room(Pos::DL)),
        ("linebackers", Bloc::Room(Pos::LB)),
        ("backers", Bloc::Room(Pos::LB)),
        ("secondary", Bloc::Room(Pos::DB)),
        ("defensive backs", Bloc::Room(Pos::DB)),
        ("dbs", Bloc::Room(Pos::DB)),
        ("specialists", Bloc::Room(Pos::Specialists)),
    ];
    let lower = words.to_lowercase();
    let mut rest = lower.trim_start();
    for lead in ["alright,", "all right,", "okay,", "ok,", "hey,", "listen,", "now,", "and"] {
        if let Some(r) = rest.strip_prefix(lead) {
            rest = r.trim_start();
        }
    }
    let head = rest.split([',', ':', ';', '!', '.', '\u{2014}']).next()?.trim();
    let mut head = head.strip_prefix("my ").or_else(|| head.strip_prefix("the ")).unwrap_or(head).trim();
    for tail in [" guys", " group", " room", " unit"] {
        head = head.strip_suffix(tail).unwrap_or(head);
    }
    // Only a call at the head of the line, set off from the rest ("Defense,
    // ..."): the exact name, so "the defense played hard" is no call.
    NAMES.iter().find(|(n, _)| *n == head).map(|x| x.1)
}

/// A line that opens by calling out one group, read by the ear as to the
/// whole room, goes to that group: its hits on the room move to the group's
/// tag, when the room has that group.
pub fn aim(w: &World, room: &Room, words: &str, mut r: Reading) -> Reading {
    let all = super::gameday::group::ROOM;
    let Some(b) = addressed(words) else { return r };
    if !blocs(w, room).contains(&b) || r.hits.iter().any(|h| Bloc::of(h.on).is_some()) {
        return r;
    }
    for h in r.hits.iter_mut().filter(|h| h.on == all) {
        h.on = b.them();
    }
    r
}

/// Every hit on the whole room or a group becomes one hit on each man in
/// it: on the room as one of them (`Item::Room`), or on his group
/// (`Item::Group`). A man a group's hit reached takes that, not the whole
/// room's reading of the same line (the nearer reading wins).
pub fn expand(w: &World, room: &Room, mut r: Reading) -> Reading {
    let all = super::gameday::group::ROOM;
    let mut out: Vec<Hit> = Vec::new();
    let mut reached: Vec<Them> = Vec::new();
    let push = |out: &mut Vec<Hit>, h: Hit| {
        if !out.contains(&h) {
            out.push(h);
        }
    };
    for h in r.hits.iter().filter(|h| Bloc::of(h.on).is_some()) {
        let b = Bloc::of(h.on).expect("a group");
        for m in members(w, room, b) {
            reached.push(m);
            push(&mut out, Hit { on: m, item: b.item(), how: h.how });
        }
    }
    for h in r.hits.drain(..) {
        if h.on == all {
            for m in listeners(room).filter(|m| !reached.contains(m)) {
                push(&mut out, Hit { on: m, item: Item::Room, how: h.how });
            }
        } else if Bloc::of(h.on).is_none() {
            push(&mut out, h);
        }
    }
    r.hits = out;
    r
}

/// How much a line to a group weighs for him: a line about jobs weighs more
/// on an ambitious man (item 1, "what he wants").
pub fn group_weight(w: &World, on: Them, code: u8) -> f32 {
    let base = super::gameday::group::ROOM_WEIGHT;
    match Bloc::from_code(code) {
        Some(b) if b.about_jobs() => base * (1.0 + ROLE_AMBITION * z(w, on, Trait::Ambition).max(0.0)),
        _ => base,
    }
}

// ---------- 2 and 4: leaders, and a man called out ----------

/// The room's leaders: its captains (or council, or the position room's
/// captain), then the men with the most leadership, at most `MAX_LEADERS`.
pub fn leaders(w: &World, s: Option<&Scene>, room: &Room) -> Vec<Them> {
    let named: Vec<Them> = s.map(|s| super::gameday::group::leads(w, s)).unwrap_or_default();
    let mut out: Vec<Them> = listeners(room).filter(|x| named.contains(x)).collect();
    let mut rest: Vec<(Them, f32)> = listeners(room)
        .filter(|x| matches!(x, Them::Player(_)) && !out.contains(x))
        .map(|x| (x, z(w, x, Trait::Leadership)))
        .filter(|x| x.1 >= LEADER_Z)
        .collect();
    rest.sort_by(|a, b| b.1.same_cmp(&a.1));
    out.extend(rest.into_iter().map(|x| x.0));
    out.truncate(MAX_LEADERS);
    out
}

/// A leader's sway: how far the men close to him follow him.
fn sway(w: &World, l: Them) -> f32 {
    (0.5 + 0.25 * z(w, l, Trait::Leadership)).clamp(0.25, 1.0)
}

/// How close a man is to a leader: their tie, or the same position room,
/// or the same side of the ball. Also whom a man who wasn't there hears a
/// meeting from (GM4, item 9).
pub(crate) fn closeness(w: &World, a: usize, b: usize) -> f32 {
    let (pa, pb) = (&w.people[a], &w.people[b]);
    let tie = f32::from(ties::between(w, pa.player.id, pb.player.id)) / 100.0;
    let (ga, gb) = (Pos::of(pa.player.position), Pos::of(pb.player.position));
    let room = if ga == gb {
        0.4
    } else if ga.offense() == gb.offense() && ga != Pos::Specialists && gb != Pos::Specialists {
        0.15
    } else {
        0.0
    };
    tie.max(room)
}

/// What a man took from a line: trust, mood and how it landed most.
pub type Took = (f32, f32, Option<How>);

/// What a line did to one man, summed: (trust, mood), and the way it hit
/// him hardest.
pub fn take(hits: &[Sized], who: Them) -> Took {
    let mut t = (0.0f32, 0.0f32);
    let mut best: Option<(How, f32)> = None;
    for h in hits.iter().filter(|h| h.hit.on == who) {
        t.0 += h.trust;
        t.1 += h.mood;
        let m = (h.trust + h.mood).abs();
        if best.is_none_or(|b| m > b.1) {
            best = Some((h.hit.how, m));
        }
    }
    (t.0, t.1, best.map(|b| b.0))
}

/// Items 2 and 4, on the sized hits of a line to a room before the caps: a
/// man called out in front of the room takes it harder and his friends
/// take a share; then each man moves part of the way toward the leader
/// he's closest to.
pub fn adjust(w: &World, s: Option<&Scene>, room: &Room, hits: &mut Vec<Sized>) {
    // 4. Called out in front of the room.
    let present: Vec<Them> = listeners(room).collect();
    let mut spill: Vec<Sized> = Vec::new();
    for h in hits.iter_mut() {
        let Them::Player(id) = h.hit.on else { continue };
        let own = !matches!(h.hit.item, Item::Room | Item::Group(_) | Item::Friend(_));
        let harsh = matches!(h.hit.how, How::Stung | How::Insulted | How::Threatened | How::Doubted);
        if !own || !harsh || h.trust + h.mood >= 0.0 {
            continue;
        }
        h.trust *= PUBLIC;
        h.mood *= PUBLIC;
        for f in ties::friends(w, id) {
            let on = Them::Player(f);
            if present.contains(&on) {
                spill.push(Sized {
                    hit: Hit { on, item: Item::Friend(id), how: How::Stung },
                    trust: SPILL * h.trust,
                    mood: SPILL * h.mood,
                    faded: false,
                });
            }
        }
    }
    hits.extend(spill);
    // 2. Leaders pull the room.
    let leads = leaders(w, s, room);
    if leads.is_empty() {
        return;
    }
    let lead_i: Vec<(Them, usize, Took, f32)> = leads
        .iter()
        .filter_map(|&l| match l {
            Them::Player(id) => folk::person(w, id).map(|i| (l, i, take(hits, l), sway(w, l))),
            _ => None,
        })
        .collect();
    let mut pulls: Vec<Sized> = Vec::new();
    for i in players(w, room) {
        let me = Them::Player(w.people[i].player.id);
        if leads.contains(&me) {
            continue;
        }
        let Some((l, _, lt, sw, close)) = lead_i
            .iter()
            .map(|(l, li, lt, sw)| (*l, *li, *lt, *sw, closeness(w, i, *li)))
            .max_by(|a, b| (a.4 * a.3).same_cmp(&(b.4 * b.3)))
        else {
            continue;
        };
        let share = PULL * close * sw;
        let Some(lhow) = lt.2 else { continue };
        if share < 0.01 {
            continue;
        }
        let mine = take(hits, me);
        let (dt, dm) = (share * (lt.0 - mine.0), share * (lt.1 - mine.1));
        if dt.abs() + dm.abs() < 0.001 {
            continue;
        }
        let Them::Player(lid) = l else { continue };
        let how =
            if dt + dm >= 0.0 { if lhow == How::Flattered { How::Respected } else { lhow } } else { How::Doubted };
        pulls.push(Sized { hit: Hit { on: me, item: Item::Friend(lid), how }, trust: dt, mood: dm, faded: false });
    }
    hits.extend(pulls);
}

// ---------- 5 and 7: who speaks ----------

/// Who answers a line to a room.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Voices {
    /// The man who answers first; none when the room stays quiet.
    pub first: Option<Them>,
    /// He speaks for himself, not for the room.
    pub own: bool,
    /// The men with something to say who kept it to themselves.
    pub held: Vec<Them>,
}

/// How readily a man speaks up in front of others.
pub fn bold(w: &World, who: Them) -> f32 {
    (1.0 + 0.3 * z(w, who, Trait::Ego) + 0.2 * z(w, who, Trait::Temper) + 0.3 * z(w, who, Trait::Leadership)
        - 0.15 * z(w, who, Trait::Professionalism))
    .clamp(0.3, 2.0)
}

/// Each man's take on a line before the room's own moves (his hits sized
/// on his makeup): signed.
pub(crate) fn takes(w: &World, room: &Room, reading: &Reading, open: &Open) -> Vec<(Them, f32)> {
    let mut out: Vec<(Them, f32)> = listeners(room).map(|x| (x, 0.0)).collect();
    for h in &reading.hits {
        let Some(x) = out.iter_mut().find(|x| x.0 == h.on) else { continue };
        if let Some(sz) = hits::size(w, h, &[], open) {
            x.1 += sz.trust + sz.mood;
        }
    }
    out
}

/// The men a line names by their own things (not the room, a group, or a
/// friend): the one it touched most first.
fn named(reading: &Reading, room: &Room) -> Vec<Them> {
    let mut out: Vec<(Them, usize)> = Vec::new();
    for h in reading.hits.iter().filter(|h| !matches!(h.item, Item::Room | Item::Group(_))) {
        if !listeners(room).any(|x| x == h.on) {
            continue;
        }
        match out.iter_mut().find(|x| x.0 == h.on) {
            Some(x) => x.1 += 1,
            None => out.push((h.on, 1)),
        }
    }
    out.sort_by_key(|x| std::cmp::Reverse(x.1));
    out.into_iter().map(|x| x.0).collect()
}

/// Whether the line asks the room as a whole (an open floor, how the room
/// feels, whether anyone has a problem).
pub fn asks_room(reading: &Reading) -> bool {
    let all = super::gameday::group::ROOM;
    reading.acts.iter().any(|a| match a {
        Act::Question { topic, about, words } => {
            about.is_none_or(|x| x == all || Bloc::of(x).is_some())
                && (matches!(topic, Topic::Nothing | Topic::Mood | Topic::Wants | Topic::HisWord) || open_floor(words))
        }
        _ => false,
    })
}

/// "Anyone have a problem with that?", "Any questions?", "Who's got
/// something?": a question that opens the floor, whatever it's about.
fn open_floor(words: &str) -> bool {
    let l = words.trim().to_lowercase();
    [
        "any ",
        "any?",
        "anyone",
        "anybody",
        "does anyone",
        "does anybody",
        "who has",
        "who's got",
        "who else",
        "questions",
    ]
    .iter()
    .any(|p| l.starts_with(p))
}

/// The groups a line went to, from the hits `expand` gave their men.
fn sent_to(reading: &Reading) -> Vec<Bloc> {
    let mut out = Vec::new();
    for h in &reading.hits {
        if let Item::Group(c) = h.item
            && let Some(b) = Bloc::from_code(c)
            && !out.contains(&b)
        {
            out.push(b);
        }
    }
    out
}

/// Who answers this line (item 5), and who keeps quiet when you ask the
/// room (item 7). `reading` reaches each man already (`expand`).
pub fn voices(w: &World, s: Option<&Scene>, room: &Room, reading: &Reading, open: &Open) -> Voices {
    let present: Vec<Them> = listeners(room).collect();
    let leads = leaders(w, s, room);
    let lead = || leads.first().copied().or_else(|| present.first().copied());
    // A man the line asks about by name answers it himself: he's sitting
    // there. So does one of your coaches in the room (GM5).
    for a in &reading.acts {
        if let Act::Question { about: Some(x), .. } = a
            && (present.contains(x) || staff(room).any(|c| c == *x))
        {
            return Voices { first: Some(*x), own: true, held: Vec::new() };
        }
    }
    // A man the line is to, by his own things.
    if let Some(x) = named(reading, room).first() {
        return Voices { first: Some(*x), own: true, held: Vec::new() };
    }
    let takes = takes(w, room, reading, open);
    let at = |x: Them| takes.iter().find(|t| t.0 == x).map_or(0.0, |t| t.1);
    let big = big(room);
    // You asked the room: the men with something on their mind speak by
    // how bold they are, how much they trust you and how many are
    // listening; the rest keep it for later.
    if asks_room(reading) {
        let mut worried: Vec<(Them, f32, f32)> = present
            .iter()
            .filter_map(|&x| {
                let mood = match x {
                    Them::Player(id) => folk::person(w, id).map_or(0.0, |i| w.people[i].mood),
                    _ => 0.0,
                };
                let worry = (-mood).max(0.0) + 5.0 * (-at(x)).max(0.0);
                (worry >= WORRY).then(|| {
                    let trust = talk::trust_of(w, x);
                    let room_k = if big { BIG_ROOM } else { 1.0 };
                    (x, worry, worry * bold(w, x) * (0.4 + trust) * room_k)
                })
            })
            .collect();
        worried.sort_by(|a, b| b.2.same_cmp(&a.2));
        let bar = if big { 0.2 } else { 0.08 };
        // In front of the whole team only a leader stands up, and he
        // speaks for the room, not for his own job (the replay: a backup
        // asking "where do I stand?" in front of a hundred men).
        let speaks = worried.iter().filter(|x| !big || leads.contains(&x.0)).find(|x| x.2 >= bar).map(|x| x.0);
        let mut held: Vec<(Them, f32)> = worried.iter().filter(|x| Some(x.0) != speaks).map(|x| (x.0, x.1)).collect();
        held.sort_by(|a, b| b.1.same_cmp(&a.1));
        let held: Vec<Them> = held.into_iter().take(3).map(|x| x.0).collect();
        return match speaks {
            Some(x) => Voices { first: Some(x), own: !big, held },
            // A full room stays quiet; a small one has its leader say so.
            None if big => Voices { first: None, own: false, held },
            None => Voices { first: lead(), own: false, held },
        };
    }
    // A line to one group: that group's leader answers for it, or the man in
    // it with the most at stake.
    let to = sent_to(reading);
    let whole = reading.hits.iter().any(|h| h.item == Item::Room);
    if to.len() == 1 && !whole {
        let mine = members(w, room, to[0]);
        let first = leads.iter().copied().find(|l| mine.contains(l)).or_else(|| {
            mine.iter().copied().max_by(|a, b| (z(w, *a, Trait::Leadership)).same_cmp(&z(w, *b, Trait::Leadership)))
        });
        if first.is_some() {
            return Voices { first, own: false, held: Vec::new() };
        }
    }
    // A small room: the man with the most at stake speaks for himself.
    if !big
        && let Some((x, v)) = present.iter().map(|&x| (x, at(x).abs() * bold(w, x))).max_by(|a, b| a.1.same_cmp(&b.1))
        && v >= SPEAK
    {
        return Voices { first: Some(x), own: true, held: Vec::new() };
    }
    // A leader answers for the room: the one on the side of the ball the
    // line went to most, else the first.
    let side = to.iter().find_map(|b| match b {
        Bloc::Offense => Some(true),
        Bloc::Defense => Some(false),
        Bloc::Room(g) if *g != Pos::Specialists => Some(g.offense()),
        _ => None,
    });
    let on_side = side.and_then(|off| {
        leads.iter().copied().find(|l| match l {
            Them::Player(id) => {
                folk::person(w, *id).is_some_and(|i| Pos::of(w.people[i].player.position).offense() == off)
            }
            _ => false,
        })
    });
    Voices { first: on_side.or_else(lead), own: false, held: Vec::new() }
}

/// The man who answers after the first, if one has enough at stake to
/// speak up in front of this room (item 5): a man the line moved the
/// other way from the first man's lean (GM1, `Turned.lean`: his own take
/// when he spoke for himself, the room's when he spoke for it) counts half
/// again.
pub fn second(w: &World, room: &Room, hits: &[Sized], first: Them, lean: f32) -> Option<Them> {
    let k = if big(room) { BIG_ROOM } else { 1.0 };
    let fs = lean.same_signum();
    listeners(room)
        .filter(|x| *x != first && matches!(x, Them::Player(_)))
        .map(|x| {
            let t = take(hits, x);
            let v = t.0 + t.1;
            let other = if fs != 0.0 && v.same_signum() != fs { 1.5 } else { 1.0 };
            (x, v.abs() * bold(w, x) * k * other)
        })
        .filter(|x| x.1 >= SECOND)
        .max_by(|a, b| a.1.same_cmp(&b.1))
        .map(|x| x.0)
}

// ---------- 6: the room's patience and heat ----------

/// The room's patience as the talk opens: its men's, on average.
pub fn start(w: &World, room: &Room, feel: &dyn Feeling) -> Patience {
    let v: Vec<f32> = listeners(room).map(|x| feel.start(w, x).0).collect();
    Patience(if v.is_empty() { 1.0 } else { v.iter().sum::<f32>() / v.len() as f32 })
}

/// The room's patience after a line: each man's own wear, on average (a
/// man the line reached wears as on a line that landed).
pub fn patience(
    w: &World,
    room: &Room,
    feel: &dyn Feeling,
    open: &Open,
    t: &Turn,
    progress: talk::feel::Progress,
) -> Patience {
    let mut sum = 0.0f32;
    let mut n = 0usize;
    for x in listeners(room) {
        let moved = take(&t.hits, x);
        let p = if (moved.0 + moved.1).abs() > 0.01 { talk::feel::Progress::Landed } else { progress };
        sum += feel.patience(w, x, open, t, p).0;
        n += 1;
    }
    if n == 0 { t.patience } else { Patience(sum / n as f32) }
}

/// The room's heat after a line: its men's, on average.
pub fn heat(w: &World, room: &Room, feel: &dyn Feeling, open: &Open, t: &Turn, caught: usize) -> Heat {
    let v: Vec<f32> = listeners(room).map(|x| feel.heat(w, x, open, t, caught).0).collect();
    Heat(if v.is_empty() { open.heat.0 } else { v.iter().sum::<f32>() / v.len() as f32 })
}

/// The men a line sends out of the room on their own (a hothead past his
/// point walks out; the meeting goes on).
pub fn walks(w: &World, room: &Room, feel: &dyn Feeling, open: &Open, t: &Turn) -> Vec<Them> {
    let calm = Open { heat: Heat(0.0), ..open.clone() };
    listeners(room)
        // Only a line that hit him hard himself (called out, or his group
        // taken apart): a hard word to the whole room sends no one out (the
        // replay: a man stormed out on "every job is open"). The room's own
        // share, a friend's and how you said it don't count, however many
        // hard words the line had for everyone (GM3's replay: five men
        // walked out on "Some of you quit in the fourth quarter. If you
        // don't want to be here, the door's right there.").
        .filter(|x| {
            let (tr, m) = t
                .hits
                .iter()
                .filter(|h| h.hit.on == *x && !matches!(h.hit.item, Item::Room | Item::Friend(_) | Item::Manner))
                .fold((0.0f32, 0.0f32), |a, h| (a.0 + h.trust, a.1 + h.mood));
            tr + m <= -WALK_HURT
        })
        .filter(|x| feel.boil(w, *x, &calm, feel.heat(w, *x, &calm, t, 0)) == Some(Boil::WalksOut))
        .collect()
}

// ---------- 3: a promise to the room ----------

/// The men a promise made in the room is to: the man or group the ear
/// named, else everyone listening. One that puts him ahead of a teammate
/// is to the man who answered.
pub fn covers(w: &World, room: &Room, to: Option<Them>, kind: &str, answering: Them) -> Vec<Them> {
    if kind == "ahead_of" {
        return vec![answering];
    }
    match to {
        Some(x) if x == super::gameday::group::ROOM => listeners(room).collect(),
        Some(x) => match Bloc::of(x) {
            Some(b) => members(w, room, b),
            None if listeners(room).any(|y| y == x) => vec![x],
            None => listeners(room).collect(),
        },
        None => listeners(room).collect(),
    }
}

// ---------- 8: the room's read, by groups (GM1: one read, with directions) ----------

/// One bar for the room (group meetings GM1): a man a line, or the meeting
/// so far, moved by more than this counts as moved, in the scene's read,
/// in "Heard as", on his badge in the room list and in the summary. Before
/// it a badge called a hair "Nodding" while the read needed 0.01 to count
/// a man, so a room read "hard to tell" beside a list of nodding men.
/// Proposed, not confirmed.
pub const MOVED: f32 = 0.01;

/// The most groups a read names. Proposed, not confirmed.
pub const MAX_NAMED: usize = 3;

/// How a line went over with the room as a whole, by how many men it moved
/// each way (GM1: the room's own read comes first, always).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overall {
    /// Two in three or more moved your way.
    Lands,
    /// Two in five or more your way.
    Good,
    /// A few your way, the rest unmoved.
    SomeUp,
    /// Hardly anyone moved.
    Quiet,
    /// A few the other way, the rest unmoved.
    SomeDown,
    /// Two in five or more the other way.
    Bad,
    /// Two in three or more the other way.
    Misses,
    /// A quarter or more each way, leaning your way (1), against it (-1) or
    /// neither (0).
    Split(i8),
}

impl Overall {
    /// From each man's take on a line (or on the meeting so far).
    pub fn of(all: &[f32]) -> Overall {
        let n = all.len() as f32;
        let up = all.iter().filter(|v| **v > MOVED).count() as f32;
        let down = all.iter().filter(|v| **v < -MOVED).count() as f32;
        if n == 0.0 || up + down == 0.0 {
            return Overall::Quiet;
        }
        let mean = all.iter().sum::<f32>() / n;
        let lean = if mean > MOVED / 3.0 {
            1
        } else if mean < -MOVED / 3.0 {
            -1
        } else {
            0
        };
        if up >= 0.66 * n {
            Overall::Lands
        } else if down >= 0.66 * n {
            Overall::Misses
        } else if up >= 0.25 * n && down >= 0.25 * n {
            Overall::Split(lean)
        } else if up >= 0.4 * n {
            Overall::Good
        } else if down >= 0.4 * n {
            Overall::Bad
        } else if up > down {
            Overall::SomeUp
        } else if down > up {
            Overall::SomeDown
        } else {
            Overall::Quiet
        }
    }

    /// "Heard as"'s words for it.
    pub fn heard(self) -> &'static str {
        match self {
            Overall::Lands => "it landed with most of the room",
            Overall::Good => "it landed with a good part of the room",
            Overall::SomeUp => "a few warmed to it, the rest took it in quietly",
            Overall::Quiet => "the room took it in without a stir",
            Overall::SomeDown => "a few cooled on it, the rest took it in quietly",
            Overall::Bad => "it didn't land with a good part of the room",
            Overall::Misses => "it didn't land with most of the room",
            Overall::Split(1) => "the room is split, leaning with you",
            Overall::Split(-1) => "the room is split, leaning against it",
            Overall::Split(_) => "the room is split down the middle",
        }
    }

    /// The scene's ways of saying it: a meeting never hears one twice.
    pub fn lines(self) -> &'static [&'static str] {
        match self {
            Overall::Lands => &[
                "It lands with the room.",
                "Heads nod all over the room.",
                "The room is with you on that one.",
                "That one lands.",
            ],
            Overall::Good => &[
                "It lands with a good part of the room.",
                "Plenty of heads nod.",
                "A good part of the room is with you on it.",
            ],
            Overall::SomeUp => &[
                "A few heads nod. The rest take it in.",
                "It warms a few of them. The rest sit still.",
                "Most of them take it in quietly; a few nod.",
            ],
            Overall::Quiet => &[
                "They take it in.",
                "The room takes it in without a sound.",
                "Nobody moves much.",
                "They listen. Nothing shows.",
            ],
            Overall::SomeDown => &[
                "A few of them shift in their seats. The rest take it in.",
                "It cools a few of them. The rest sit still.",
                "Most of them take it in quietly; a few look away.",
            ],
            Overall::Bad => &[
                "It doesn't land with a good part of the room.",
                "Plenty of them look away.",
                "A good part of the room isn't with you on it.",
            ],
            Overall::Misses => {
                &["It doesn't land. The room goes quiet.", "The room goes cold.", "That one falls flat."]
            }
            Overall::Split(1) => &[
                "The room is split, more of them with you than not.",
                "It splits the room, more of it your way.",
                "Some nod, some don't; more of them are with you.",
            ],
            Overall::Split(-1) => &[
                "The room is split, more of them against it than with you.",
                "It splits the room, more of it against you.",
                "Some nod; more of them don't.",
            ],
            Overall::Split(_) => &[
                "The room is split down the middle.",
                "It splits the room in two.",
                "Half of them nod. The other half don't.",
            ],
        }
    }
}

/// A group the read names: its words, how far the line moved it on
/// average, and the way it hit most of the men it moved that way.
#[derive(Clone, Debug, PartialEq)]
pub struct Named {
    pub bloc: Bloc,
    pub words: String,
    pub v: f32,
    pub how: Option<How>,
}

/// How a line went over in the room (item 8; GM1, one read): the room's
/// own read first, then the groups that stand out either way. The scene's
/// line and "Heard as" are both made from it, so they never say different
/// things (Cain's first meeting: "the quarterbacks stung; the room is
/// split" in Heard as, "The quarterbacks nod along" in the scene). A man
/// by name comes from what he shows (`standouts`, GM3): before it the read
/// named a man by his hidden take ("Jones folds his arms") whatever his
/// face showed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Read {
    /// The room as a whole; none when the line went to groups alone.
    pub overall: Option<Overall>,
    pub groups: Vec<Named>,
    /// The short read for "Heard as".
    pub heard: String,
}

/// A named group's read, both ways: "Heard as"'s words ("fired up {}") and
/// the scene's, for one group ("is fired up") and for more ("are fired
/// up").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Way {
    heard: &'static str,
    one: &'static str,
    many: &'static str,
}

/// Which way a line moved a group (GM1: a sting that fires a group up
/// reads "fired up", never "stung").
fn way(how: Option<How>, v: f32) -> Way {
    let w = |heard, one, many| Way { heard, one, many };
    if v.abs() <= MOVED {
        return w("{} took it in quietly", "takes it in", "take it in");
    }
    match (how, v > 0.0) {
        (Some(How::Reassured), true) => w("reassured {}", "looks reassured", "look reassured"),
        (Some(How::Reassured), false) => w("didn't reassure {}", "doesn't look reassured", "don't look reassured"),
        (Some(How::Respected), true) => w("honored {}", "sits up a little straighter", "sit up a little straighter"),
        (Some(How::Respected), false) => w("didn't win over {}", "doesn't look won over", "don't look won over"),
        (Some(How::Stung | How::Insulted | How::Doubted | How::Threatened), true) => {
            w("fired up {}", "is fired up", "are fired up")
        }
        (Some(How::Stung), false) => w("stung {}", "looks stung", "look stung"),
        (Some(How::Insulted), false) => w("insulted {}", "looks insulted", "look insulted"),
        (Some(How::Doubted), false) => w("rubbed {} the wrong way", "bristles", "bristle"),
        (Some(How::Threatened), false) => w("rattled {}", "looks rattled", "look rattled"),
        (Some(How::Flattered), true) => w("pumped up {}", "is pumped", "are pumped"),
        (Some(How::Flattered), false) => w("rang hollow with {}", "isn't buying it", "aren't buying it"),
        (Some(How::Staked), true) => w("got {} believing", "stands a little taller", "stand a little taller"),
        (Some(How::Staked), false) => w("didn't sell {}", "isn't buying it", "aren't buying it"),
        (Some(How::Pressed), true) => w("got through to {}", "takes the challenge", "take the challenge"),
        (Some(How::Pressed), false) => w("put {} on notice", "feels the heat", "feel the heat"),
        // A recruit's hard truth (talk arguments lane WA3); no room hears one.
        (Some(How::Straight), _) => w("leveled with {}", "nods", "nod"),
        // What the line was for (`purpose::recast`, item 20).
        (Some(How::Rallied), true) => w("fired up {}", "is fired up", "are fired up"),
        (Some(How::Rallied), false) => w("left {} flat", "doesn't catch the fire", "don't catch the fire"),
        (Some(How::Dared), true) => w("got {} wanting to prove it", "wants to prove it", "want to prove it"),
        (Some(How::Dared), false) => w("shook {}", "looks shaken", "look shaken"),
        (Some(How::Believed), true) => w("got {} believing", "takes the challenge", "take the challenge"),
        (Some(How::Believed), false) => w("weighed on {}", "feels the weight of it", "feel the weight of it"),
        (Some(How::Standard), true) => w("got the bar across to {}", "takes the standard", "take the standard"),
        (Some(How::Standard), false) => w("put {} on notice", "feels the heat", "feel the heat"),
        (Some(How::Candid), true) => {
            w("earned respect from {} for the honesty", "respects the honesty", "respect the honesty")
        }
        (Some(How::Candid), false) => w("sobered {}", "looks sobered", "look sobered"),
        (Some(How::Teased), true) => w("got a grin out of {}", "grins", "grin"),
        (Some(How::Teased), false) => w("didn't amuse {}", "isn't amused", "aren't amused"),
        (None, true) => w("landed with {}", "is with you", "are with you"),
        (None, false) => w("didn't land with {}", "isn't sold", "aren't sold"),
    }
}

/// What the line did to one man, for the read (GM1): his trust and mood
/// summed, and the way of the hit that moved him most in that direction
/// (a man stung and then pulled up by his leader reads by the pull).
pub fn way_of(hits: &[Sized], who: Them) -> (f32, Option<How>) {
    let mine: Vec<&Sized> = hits.iter().filter(|h| h.hit.on == who).collect();
    let v: f32 = mine.iter().map(|h| h.trust + h.mood).sum();
    let size = |h: &&Sized| h.trust + h.mood;
    let along =
        mine.iter().filter(|h| (size(h) >= 0.0) == (v >= 0.0)).max_by(|a, b| size(a).abs().same_cmp(&size(b).abs()));
    let any = mine.iter().max_by(|a, b| size(a).abs().same_cmp(&size(b).abs()));
    (v, along.or(any).map(|h| h.hit.how))
}

impl Read {
    /// The read as a line on the screen: the first way of saying it this
    /// meeting hasn't heard yet (GM1: no narration line repeats in a
    /// meeting), or nothing when every way has been said.
    pub fn line(&self, past: &[String]) -> String {
        let overall: &[&str] = self.overall.map_or(&[], |o| o.lines());
        let groups = self.group_lines();
        for k in 0..overall.len().max(1) {
            let mut parts: Vec<String> = Vec::new();
            if !overall.is_empty() {
                parts.push(overall[k].to_string());
            }
            parts.extend(groups.iter().cloned());
            let line = parts.join(" ");
            if !line.is_empty() && !past.contains(&line) {
                return line;
            }
        }
        String::new()
    }

    /// The groups in the scene's words, those the line moved the same way
    /// said together ("The quarterbacks and the running backs are fired
    /// up.").
    fn group_lines(&self) -> Vec<String> {
        let mut by: Vec<(Way, Vec<&Named>)> = Vec::new();
        for g in &self.groups {
            let wy = way(g.how, g.v);
            match by.iter_mut().find(|x| x.0.one == wy.one) {
                Some(x) => x.1.push(g),
                None => by.push((wy, vec![g])),
            }
        }
        by.into_iter()
            .map(|(wy, gs)| {
                let words: Vec<String> = gs.iter().map(|g| g.words.clone()).collect();
                let verb = if gs.len() == 1 && gs[0].bloc.one() { wy.one } else { wy.many };
                format!("{} {verb}.", crate::text::upper_first(&crate::world::legacy::and_list(&words)))
            })
            .collect()
    }

    /// Whether it says nothing beyond a room that took it in quietly.
    pub fn quiet(&self) -> bool {
        self.groups.is_empty() && matches!(self.overall, None | Some(Overall::Quiet))
    }
}

/// The groups the read names: the sides and the position rooms in a full
/// room, the starters and the backups in a position room.
fn read_blocs(room: &Room) -> Vec<Bloc> {
    if matches!(room.channel, Channel::Group(Group::Position(_))) {
        vec![Bloc::Starters, Bloc::Backups, Bloc::Seniors, Bloc::Newcomers]
    } else {
        let mut v = vec![Bloc::Starters, Bloc::Backups, Bloc::Seniors, Bloc::Newcomers, Bloc::Offense, Bloc::Defense];
        v.extend(Pos::ALL.iter().map(|g| Bloc::Room(*g)));
        v
    }
}

/// Item 8, GM1: how the line went over, the room's own read first, then
/// the groups that stand out from it either way (the groups it went to
/// first). A man by name comes from what he shows (`standouts`, GM3);
/// never who answers: the reply says that.
pub fn read(w: &World, room: &Room, hits: &[Sized]) -> Read {
    let lvl = level(w);
    let men: Vec<(usize, Them, f32, Option<How>)> = players(w, room)
        .into_iter()
        .map(|i| {
            let x = Them::Player(w.people[i].player.id);
            let (v, how) = way_of(hits, x);
            (i, x, v, how)
        })
        .collect();
    let others: Vec<f32> =
        listeners(room).filter(|x| !matches!(x, Them::Player(_))).map(|x| way_of(hits, x).0).collect();
    let all: Vec<f32> = men.iter().map(|m| m.2).chain(others.iter().copied()).collect();
    let mean = if all.is_empty() { 0.0 } else { all.iter().sum::<f32>() / all.len() as f32 };
    // The groups the line went to, as the ear aimed it: those are named
    // first, however close to the room they sit ("Defense, ..." reads as
    // the defense, never as its linebackers and its secondary).
    let mut aimed: Vec<Bloc> = Vec::new();
    for h in hits {
        if let Item::Group(c) = h.hit.item
            && let Some(b) = Bloc::from_code(c)
            && !aimed.contains(&b)
        {
            aimed.push(b);
        }
    }
    // A line to the whole room reads the room first; one to groups alone
    // reads those groups.
    let whole = aimed.is_empty() || hits.iter().any(|h| h.hit.item == Item::Room);
    // The groups that stand out from the room, either way, the furthest
    // first: half again the room's own read and past the room's bar (a few
    // men in a small room always differ a little, which is no read).
    let mut stand: Vec<Named> = Vec::new();
    for b in aimed.iter().copied().chain(read_blocs(room).into_iter().filter(|b| !aimed.contains(b))) {
        let to = aimed.contains(&b);
        let mine: Vec<&(usize, Them, f32, Option<How>)> = men.iter().filter(|m| b.has(w, m.0)).collect();
        if mine.is_empty() || (!to && mine.len() < 2) || mine.len() == men.len() {
            continue;
        }
        let v = mine.iter().map(|m| m.2).sum::<f32>() / mine.len() as f32;
        if !to || whole {
            if v.abs() <= MOVED {
                continue;
            }
            if !to && (v - mean).abs() < 0.012f32.max(0.5 * mean.abs()) {
                continue;
            }
        }
        // The way the line hit most of the men it moved this way.
        let mut hows: Vec<(How, usize)> = Vec::new();
        for m in mine.iter().filter(|m| (m.2 > 0.0) == (v > 0.0)) {
            if let Some(h) = m.3 {
                match hows.iter_mut().find(|x| x.0 == h) {
                    Some(x) => x.1 += 1,
                    None => hows.push((h, 1)),
                }
            }
        }
        let how = hows.into_iter().max_by_key(|x| x.1).map(|x| x.0);
        stand.push(Named { bloc: b, words: b.words(lvl), v, how });
    }
    // The aimed groups first, then a side before its rooms, then the
    // furthest from the room.
    let side = |x: Bloc| matches!(x, Bloc::Offense | Bloc::Defense);
    stand.sort_by(|a, b| {
        aimed
            .contains(&b.bloc)
            .cmp(&aimed.contains(&a.bloc))
            .then(side(b.bloc).cmp(&side(a.bloc)))
            .then((b.v - mean).abs().same_cmp(&(a.v - mean).abs()))
    });
    // A side covers its rooms the same way: a room that went the other way
    // from its side is still named.
    let mut groups: Vec<Named> = Vec::new();
    for x in stand {
        let covered = groups.iter().any(|y| {
            let under = match (y.bloc, x.bloc) {
                (Bloc::Offense, Bloc::Room(g)) => g.offense(),
                (Bloc::Defense, Bloc::Room(g)) => !g.offense() && g != Pos::Specialists,
                _ => false,
            };
            under && (y.v > 0.0) == (x.v > 0.0)
        });
        if !covered && groups.len() < MAX_NAMED {
            groups.push(x);
        }
    }
    let overall = (whole || groups.is_empty()).then(|| Overall::of(&all));
    let mut heard: Vec<String> = overall.iter().map(|o| o.heard().to_string()).collect();
    let mut by: Vec<(&'static str, Vec<String>)> = Vec::new();
    for g in &groups {
        let h = way(g.how, g.v).heard;
        match by.iter_mut().find(|x| x.0 == h) {
            Some(x) => x.1.push(g.words.clone()),
            None => by.push((h, vec![g.words.clone()])),
        }
    }
    heard.extend(by.into_iter().map(|(h, ws)| h.replace("{}", &crate::world::legacy::and_list(&ws))));
    Read { overall, groups, heard: heard.join("; ") }
}

// ---------- GM1: the meeting so far, and each man's badge ----------

/// Where a man stands after the meeting so far (GM1): what every line did
/// to his trust and mood, summed, and the way the line that moved him most
/// each way hit him. His badge on the room list and the summary read it.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Stand {
    pub who: Them,
    /// Trust and mood moved over the meeting, signed.
    pub v: f32,
    /// The way the line that warmed him most hit him, and how much.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub up: Option<(How, f32)>,
    /// The way the line that cooled him most hit him, and how much.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub down: Option<(How, f32)>,
}

impl Stand {
    /// The way the meeting moved him, on the side he stands.
    pub fn how(&self) -> Option<How> {
        let (a, b) = if self.v >= 0.0 { (self.up, self.down) } else { (self.down, self.up) };
        a.or(b).map(|x| x.0)
    }
}

/// Adds a line's takes to the meeting's stands (`Open.stands`).
pub fn add_stands(stands: &mut Vec<Stand>, room: &Room, hits: &[Sized]) {
    for x in listeners(room) {
        let (v, how) = way_of(hits, x);
        let Some(how) = how else { continue };
        let k = match stands.iter().position(|s| s.who == x) {
            Some(k) => k,
            None => {
                stands.push(Stand { who: x, v: 0.0, up: None, down: None });
                stands.len() - 1
            }
        };
        let s = &mut stands[k];
        s.v += v;
        let side = if v >= 0.0 { &mut s.up } else { &mut s.down };
        if side.is_none_or(|(_, m)| v.abs() > m) {
            *side = Some((how, v.abs()));
        }
    }
}

/// A man's badge on the room list (GM1): where he stands after the meeting
/// so far, on the room's one bar (`MOVED`); none while it hasn't moved him
/// (the list says he's listening).
pub fn tag(st: &Stand) -> Option<&'static str> {
    let v = st.v;
    if v.abs() <= MOVED {
        return None;
    }
    let how = st.how();
    Some(if v < 0.0 {
        match how {
            Some(How::Insulted) => "Insulted",
            Some(How::Threatened) => "Rattled",
            Some(How::Stung) => "Stung",
            Some(How::Doubted) => "Bristling",
            Some(How::Dared) => "Shaken",
            Some(How::Candid) => "Sobered",
            Some(How::Believed | How::Standard) => "Feeling the heat",
            Some(How::Rallied) => "Flat",
            Some(How::Teased) => "Not amused",
            _ if v < -0.03 => "Not buying it",
            _ => "Unsure",
        }
    } else {
        match how {
            Some(How::Stung | How::Insulted | How::Doubted | How::Threatened | How::Rallied) => "Fired up",
            Some(How::Flattered) => "Pumped",
            Some(How::Dared) => "Wants to prove it",
            Some(How::Believed) => "Believing",
            Some(How::Standard) => "Locked in",
            Some(How::Candid) => "Respects it",
            Some(How::Teased) => "Grinning",
            _ if v > 0.04 => "With you",
            _ => "Warming",
        }
    })
}

/// The room's own badge (GM1): where the room stands after the meeting so
/// far, read like a line's; none while it hasn't moved. `n` counts every
/// man in the room, those the meeting hasn't moved included.
pub fn room_tag(stands: &[Stand], n: usize) -> Option<(&'static str, f32)> {
    let mut all: Vec<f32> = stands.iter().map(|s| s.v).collect();
    all.resize(n.max(all.len()), 0.0);
    let mean = if all.is_empty() { 0.0 } else { all.iter().sum::<f32>() / all.len() as f32 };
    let words = match Overall::of(&all) {
        Overall::Lands => "With you",
        Overall::Good => "Leaning your way",
        Overall::SomeUp => "Warming",
        Overall::Quiet => return None,
        Overall::SomeDown => "Cooling",
        Overall::Bad => "Leaning away",
        Overall::Misses => "Against you",
        Overall::Split(_) => "Split",
    };
    Some((words, mean))
}

// ---------- 7: a man who held back ----------

/// The days over which the men who held back come by (GM4, item 7): the
/// first the next day, the last on the third. Proposed, not confirmed.
pub const HELD_DAYS: i32 = 3;
/// The most men who come by after one meeting. Proposed, not confirmed.
pub const HELD_MOST: usize = 5;
/// The trust in you a man needs to come by himself (today's bar).
pub const HELD_TRUST: f32 = 0.35;

/// What a man who held back has on his mind: what weighs on him most (his
/// fact sheet's lead), else where he stands.
pub fn held_topic(w: &World, i: usize) -> crate::world::folk::talk_points::Topic {
    use crate::world::folk::talk_points::{self as tp, Topic as Tp};
    match tp::leads(&claims::player(w, i)) {
        Some(p) => Tp::Point(p.kind),
        None if seen::starter(w, i) => talks::Subject::Team.into(),
        None => talks::Subject::Role.into(),
    }
}

/// Everyone who kept it to himself in front of the room (item 7; GM4: at
/// the meeting's end), the most bothered first: each man who trusts you
/// enough comes by your office with what he held, over the next three
/// days and at most five a meeting; one already on your calendar counts
/// as coming. Returns the men coming, for the meeting's summary (GM1), and
/// the rest, who take it to their position coach (`after_meeting`).
pub fn held(w: &mut World, held: &[Them]) -> (Vec<Them>, Vec<Them>) {
    let (mut coming, mut rest) = (Vec::new(), Vec::new());
    let Some(team) = Team::seat(w) else { return (coming, rest) };
    let roster = team.roster(w);
    for x in held {
        let Them::Player(id) = *x else { continue };
        let Some(i) = folk::person(w, id) else { continue };
        if !roster.contains(&i) {
            continue;
        }
        if coming.len() >= HELD_MOST || talk::trust_of(w, *x) < HELD_TRUST {
            rest.push(*x);
            continue;
        }
        let booked = w.folk.scenes.iter().any(|s| !s.done && s.kind == Kind::OneOnOne && s.a == u64::from(id));
        if !booked {
            let k = coming.len() as i32;
            let d = w.today.add(1 + k * HELD_DAYS / HELD_MOST as i32);
            let mut s = Scene::new(Kind::OneOnOne, d, format!("{} wants a word after the meeting", w.people[i].name));
            s.a = u64::from(id);
            s.b = held_topic(w, i).code();
            s.place = "Your office".into();
            s.his_ask = true;
            folk::scene::add(w, s);
        }
        coming.push(*x);
    }
    (coming, rest)
}

// ---------- 9: position room meetings ----------

/// The men in a position room on your roster today (not the ones gone for
/// the draft).
pub fn position_men(w: &World, team: Team, g: Pos) -> Vec<usize> {
    super::gameday::group::in_room(w, team).into_iter().filter(|&i| Pos::of(w.people[i].player.position) == g).collect()
}

/// Opens a meeting with one position room (item 9): once a week a room,
/// half an hour of your week, with the room's position coach at the front.
pub fn start_position_room(w: &mut World, g: Pos) -> Result<u32, String> {
    let team = Team::seat(w).ok_or("You have no team.")?;
    if !w.runs_room(g) {
        return Err(format!(
            "The {} room is {}'s to call together. Your job covers {}.",
            g.name(),
            folk::head_coach(w),
            w.your_controls()
        ));
    }
    let code = g as u64;
    if let Some(s) = w.folk.scenes.iter().find(|s| !s.done && s.kind == Kind::PositionRoom && s.a == code) {
        return Ok(s.id);
    }
    if position_men(w, team, g).is_empty() {
        return Err(format!("You have no {} to meet.", g.name()));
    }
    let wk = w.today.add(-w.today.weekday().index());
    if w.folk.scenes.iter().any(|s| s.kind == Kind::PositionRoom && s.a == code && s.done && s.date >= wk) {
        return Err(format!("You met the {} this week.", g.name()));
    }
    if !talks::spend(w, 0.5) {
        return Err("Your week is full.".into());
    }
    let mut s = Scene::new(Kind::PositionRoom, w.today, format!("The {} room", g.name()));
    s.stops = false;
    s.team = Some(team);
    s.a = code;
    s.place = format!("The {} meeting room", g.name());
    Ok(folk::scene::add(w, s))
}

/// The position room a scene meets.
pub fn position_of(s: &Scene) -> Option<Pos> {
    (s.kind == Kind::PositionRoom).then(|| Pos::ALL.get(s.a as usize).copied()).flatten()
}

/// Your position coach for a room, on your staff today: a coach of the
/// world at a college; at your high school the man who coaches it, or the
/// coordinator who covers it (`assistant::room_coach`).
pub fn position_coach(w: &World, team: Team, g: Pos) -> Option<Them> {
    crate::world::staff::holder(w, team.employer(), crate::world::coach::Role::PositionCoach(g))
        .map(Them::Coach)
        .or_else(|| super::assistant::room_coach(w, team, g))
}

/// The position room's opening: who's there, and the chips.
pub fn position_open(w: &mut World, s: &mut Scene) {
    let (Some(team), Some(g)) = (s.team.or(Team::seat(w)), position_of(s)) else {
        s.end();
        return;
    };
    let men = position_men(w, team, g);
    s.who.push(Who::Group(format!("The {} ({} players)", g.name(), men.len())));
    for &i in &men {
        s.who.push(Who::Player(w.people[i].player.id));
    }
    let names: Vec<String> = men.iter().take(12).map(|&i| folk::player_link(w, i)).collect();
    let more = men.len().saturating_sub(12);
    let coach = position_coach(w, team, g)
        .map(|c| format!("{} is at the board. ", talk::channels::name(w, c)))
        .unwrap_or_default();
    s.narrate(format!(
        "{}. {coach}Around the table: {}{}.",
        s.place,
        names.join(", "),
        if more > 0 { format!(" and {more} more") } else { String::new() }
    ));
    s.pick(610, "Where's this room at?", "Ask the room", "calm", "They tell you what they see, as far as they will.");
    s.pick(611, "That's all for today.", "Wrap it up", "calm", "");
}

/// The position room's chips: 610 asks how the room is (once), 611 ends it.
pub fn position_answer(w: &mut World, s: &mut Scene, code: u32) {
    s.you(&folk::scene::your_name(w), if code == 610 { "Where's this room at?" } else { "That's all for today." });
    let (Some(team), Some(g)) = (s.team.or(Team::seat(w)), position_of(s)) else {
        s.end();
        return;
    };
    if code != 610 {
        s.end();
        return;
    }
    let men = position_men(w, team, g);
    for line in super::gameday::group::read_of(w, &men, &men) {
        match line {
            (Some(by), text) => s.them(&by, text, None),
            (None, text) => s.narrate(text),
        }
    }
    s.pick(611, "That's all for today.", "Wrap it up", "calm", "");
}

/// What a line to a room did beyond one man's answer (`Turn.crowd`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Turned {
    /// The man who answered speaks for himself, not for the room.
    pub own: bool,
    /// Nobody answered: you asked a full room and it stayed quiet.
    pub silent: bool,
    /// A second man answers after the first.
    pub second: Option<Them>,
    /// The men with something to say who kept it to themselves.
    pub held: Vec<Them>,
    /// The room's question a man stood up to ask on this line, for the
    /// men who share it (group meetings GM2, item 1).
    pub asked: Option<super::floor::Asked>,
    /// The room's question this line answered, and the men who share it
    /// (GM2, item 2): a promise in the answer is to each of them.
    pub answered: Option<super::floor::Answered>,
    /// The men who walked out on this line.
    pub walked: Vec<Them>,
    /// Each man's body language after this line (GM3): his row in the room
    /// list, and his own card when he speaks.
    pub signs: Vec<Shown>,
    /// The men who stand out after this line, in the scene's words (GM3).
    pub standouts: Option<String>,
    /// The room started to drift on this line.
    pub drift: bool,
    /// The first man's lean (GM1): his own take when he spoke for himself,
    /// the room's when he spoke for it. It picks the second man (`second`);
    /// the second man's voice hears the first man's own words.
    pub lean: f32,
    /// The room's sounds on this line (GM1): said on the screen, never a
    /// reply.
    pub sounds: Vec<String>,
    /// The line called for the room's answer together (or a laugh): the
    /// sounds stand in for silence and for a quiet read.
    pub together: bool,
    /// Your coach who speaks on this line in his room, and how he stands
    /// with you (GM5): backing you or against you he is a voice before the
    /// room's man answers; cool, his face says it (`faces`).
    pub staff: Option<(Them, Backing)>,
    /// Your staff's faces on this line (GM5), for the screen after the
    /// room's read: never a reply.
    pub faces: Vec<String>,
}

/// The first man's lean (GM1): his own take when he speaks for himself,
/// the room's on average when he speaks for it (his card carries the
/// room's read, and he answers by it).
pub fn lean(room: &Room, hits: &[Sized], first: Them, own: bool) -> f32 {
    let sum = |x: Them| {
        let t = take(hits, x);
        t.0 + t.1
    };
    if own {
        return sum(first);
    }
    let all: Vec<f32> = listeners(room).map(sum).collect();
    if all.is_empty() { 0.0 } else { all.iter().sum::<f32>() / all.len() as f32 }
}

/// How a line moved one man, in his own words ("fired him up", "stung
/// him"), for the second man's card.
fn him_words(how: Option<How>, v: f32) -> &'static str {
    if v.abs() <= MOVED {
        return "barely moved him";
    }
    match (how, v > 0.0) {
        (Some(How::Reassured), true) => "reassured him",
        (Some(How::Reassured), false) => "didn't reassure him",
        (Some(How::Respected), true) => "made him feel respected",
        (Some(How::Respected), false) => "didn't win him over",
        (Some(How::Stung | How::Insulted | How::Doubted | How::Threatened), true) => "fired him up",
        (Some(How::Stung), false) => "stung him",
        (Some(How::Insulted), false) => "insulted him",
        (Some(How::Doubted), false) => "rubbed him the wrong way",
        (Some(How::Threatened), false) => "rattled him",
        (Some(How::Flattered), true) => "pumped him up",
        (Some(How::Flattered), false) => "rang hollow to him",
        (Some(How::Staked), true) => "made him believe",
        (Some(How::Staked), false) => "didn't sell him",
        (Some(How::Pressed), true) => "got through to him",
        (Some(How::Pressed), false) => "put him on notice",
        (Some(How::Straight), _) => "leveled with him",
        (Some(How::Rallied), true) => "fired him up",
        (Some(How::Rallied), false) => "left him flat",
        (Some(How::Dared), true) => "got him wanting to prove it",
        (Some(How::Dared), false) => "shook him",
        (Some(How::Believed), true) => "got him believing",
        (Some(How::Believed), false) => "weighed on him",
        (Some(How::Standard), true) => "got the bar across to him",
        (Some(How::Standard), false) => "put him on notice",
        (Some(How::Candid), true) => "won his respect for the honesty",
        (Some(How::Candid), false) => "sobered him",
        (Some(How::Teased), true) => "got a grin out of him",
        (Some(How::Teased), false) => "didn't amuse him",
        (None, true) => "landed with him",
        (None, false) => "didn't land with him",
    }
}

/// A man's name for the screen: a player's as a link to his page.
fn link_name(w: &World, who: Them) -> String {
    match who {
        Them::Player(id) => folk::person(w, id).map(|i| folk::player_link(w, i)),
        _ => None,
    }
    .unwrap_or_else(|| super::talk::channels::name(w, who))
}

/// What the second man says, for his voice card (item 5; GM1, he hears
/// the first): the group he heard the line as one of, which way it took
/// him, and that he speaks right after the first man. His card is made
/// once the first man's line is in (`live_talk`'s second step), so his
/// voice reads the first man's own words and backs him up or says its own
/// piece by his own take. No lean of the game's stands in for those words:
/// on the real model (2026-12-10) a captain the room's read called against
/// the coach answered "Nobody in here is arguing that, Coach".
pub fn take_words(w: &World, hits: &[Sized], who: Them, first: Them) -> String {
    let (v, how) = way_of(hits, who);
    let group = hits.iter().filter(|h| h.hit.on == who).find_map(|h| match h.hit.item {
        Item::Group(c) => Bloc::from_code(c),
        _ => None,
    });
    let as_one = group.map(|b| format!(" as one of {}", b.words(level(w)))).unwrap_or_default();
    let felt = him_words(how, v);
    let mine = if v >= 0.0 { "he's with the coach on it" } else { "he doesn't like it" };
    let first = folk::plain(&super::talk::channels::name(w, first));
    format!(
        "He heard the coach's line{as_one} and it {felt}: {mine}. He speaks right after {first}, for himself, briefly, in front of everyone: he backs {first} up if {first}'s words match his own take, and says his own piece if they don't"
    )
}

/// The first man's own take, for his voice card (the ear's purpose, item
/// 22): what the line did to him, which is what his badge on the room list
/// shows. He speaks from it even when he answers for the room, so a man
/// shown as "Stung" doesn't say "Hell yeah, Coach".
pub fn own_take(hits: &[Sized], who: Them) -> String {
    let (v, how) = way_of(hits, who);
    let felt = him_words(how, v).replace(" him", " you").replace(" his ", " your ");
    let mine = if v.abs() <= MOVED {
        "you don't feel much either way"
    } else if v > 0.0 {
        "you're with the coach on it"
    } else {
        "you don't like it"
    };
    format!(
        "Your own take on the coach's line: it {felt}, and {mine}. Your words and your tone come from that take, even when you speak for the room: a man it stung doesn't cheer it, and a man it fired up doesn't sulk"
    )
}

/// Whether how he took your delivery agrees with his whole take on the
/// line (item 22): a delivery he liked inside a line that stung him isn't
/// his answer, nor the other way round.
pub fn manner_agrees(hits: &[Sized], who: Them, delivery: Option<How>) -> bool {
    let (v, _) = way_of(hits, who);
    let Some(d) = delivery else { return true };
    let liked = matches!(d, How::Respected | How::Reassured);
    v.abs() <= MOVED || liked == (v > 0.0)
}

/// The second man, said plainly when his voice fails (GM1): his own take,
/// never a claim on what the first man said.
pub fn second_words(w: &World, hits: &[Sized], who: Them) -> String {
    let (v, _) = way_of(hits, who);
    let name = link_name(w, who);
    if v >= 0.0 {
        format!("{name} speaks up too: he's with you on it.")
    } else {
        format!("{name} speaks up too: he doesn't like it.")
    }
}

/// A man walking out, for the screen.
pub fn walked_words(w: &World, who: Them) -> String {
    format!("{} shoves his chair back and walks out.", link_name(w, who))
}

// ---------- GM1: no repeats ----------

/// The first of a line's ways of saying it this meeting hasn't heard yet
/// (GM1: no narration line repeats in a meeting); none when every one has
/// been said.
pub fn fresh<S: AsRef<str>>(past: &[String], options: &[S]) -> Option<String> {
    options.iter().map(|o| o.as_ref()).find(|o| !past.iter().any(|p| p == o)).map(str::to_string)
}

/// The scene's narration so far, for `fresh`.
pub fn narration(s: &Scene) -> Vec<String> {
    s.lines.iter().filter(|l| l.by == 0).map(|l| l.text.clone()).collect()
}

/// Nobody answers a full room you asked (item 7), said a new way each time.
pub fn silence(held: bool) -> &'static [&'static str] {
    if held {
        &[
            "Nobody says a word. A few of them look like they have something on their mind.",
            "No hands go up, though a few of them look like they want to say something.",
            "The room stays quiet. A couple of guys trade a look.",
        ]
    } else {
        &["Nobody says a word.", "No hands go up.", "The room stays quiet.", "Silence. Nobody moves."]
    }
}

/// The room starting to drift (item 6), said a new way each time.
pub const DRIFTING: &[&str] = &[
    "Guys are starting to check the clock.",
    "A few of them are checking the clock now.",
    "The room is starting to drift.",
];

// ---------- GM1: the room's sounds ----------

/// A man answers with the room past minus this (his meeting so far x 4,
/// his trust over the middle, half his mood): a man who isn't against you
/// answers a new coach. Proposed, not confirmed.
pub const WITH: f32 = 0.05;
/// Past this he's eager: loud when the line or the room has heat.
/// Proposed, not confirmed.
pub const EAGER: f32 = 0.1;
/// Under minus this he's cold, and stays quiet. Proposed, not confirmed.
pub const COLD: f32 = 0.15;
/// A short call: how much the line must move a man, his boldness
/// (`bold`), the line's heat, and the chance he says it out loud.
/// Proposed, not confirmed.
pub const CALL_TAKE: f32 = 0.04;
pub const CALL_BOLD: f32 = 1.3;
pub const CALL_HEAT: f32 = 0.45;
pub const CALL_CHANCE: f32 = 0.5;

/// What a line asks of the room together (GM1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Call {
    /// How they are ("how's everyone feeling?").
    Feeling,
    /// A yes ("you with me?", "are we clear?").
    Yes,
    /// A no: a rally's or a dare's question that wants the past refused
    /// (ear purpose item 5), answered as it was asked.
    No,
}

/// Words in a rally's question that ask them to refuse something: its
/// answer is a no.
const NO_CALLS: &[&str] =
    &["again", "let that", "let them", "keep losing", "settle", "accept", "okay with", "ok with", "used to"];

const FEELING_CALLS: &[&str] = &[
    "how's everyone",
    "how is everyone",
    "how's everybody",
    "how is everybody",
    "how are we feeling",
    "how we feeling",
    "how are we doing",
    "how we doing",
    "how are y'all",
    "how y'all",
    "how are you all",
    "how are you guys",
    "how you guys",
    "how's it going",
    "how is it going",
    "how are you doing",
    "how you doing",
    "everybody good",
    "everyone good",
    "we good",
];

const YES_CALLS: &[&str] = &[
    "with me",
    "we clear",
    "am i clear",
    "that clear",
    "understood",
    "understand",
    "got it",
    "hear me",
    "let me hear",
    "you ready",
    "y'all ready",
    "who's ready",
    "we ready",
    "make sense",
    "sound good",
    "fair enough",
    "can i get",
    "say it with me",
    "agreed",
];

/// Whether a line calls for the room's answer together, and which: in its
/// last sentence, said as a question or a shout. Never an open floor
/// ("any questions?"), which asks for questions.
pub fn calls(words: &str, reading: &Reading) -> Option<Call> {
    let l = words.trim().to_lowercase().replace('\u{2019}', "'");
    let end = l.trim_end_matches(|c: char| c == '"' || c == '\'' || c.is_whitespace());
    if !(end.ends_with('?') || end.ends_with('!')) {
        return None;
    }
    let last = end.trim_end_matches(['?', '!', '.']).rsplit(['.', '!', '?']).next().unwrap_or("").trim();
    if open_floor(last) {
        return None;
    }
    let all = super::gameday::group::ROOM;
    let mood = reading.acts.iter().any(|a| {
        matches!(a, Act::Question { topic: Topic::Mood, about, .. }
            if about.is_none_or(|x| x == all || Bloc::of(x).is_some()))
    });
    // A rally or a dare asked as a question owes no answer (ear purpose
    // item 5): the room is fired up or not, it doesn't say how it feels.
    let stirring = matches!(reading.purpose, Some(Purpose::Rally | Purpose::Dare));
    if stirring && end.ends_with('?') {
        return Some(if NO_CALLS.iter().any(|c| last.contains(c)) { Call::No } else { Call::Yes });
    }
    if !stirring && (mood || FEELING_CALLS.iter().any(|c| last.contains(c))) {
        return Some(Call::Feeling);
    }
    let right = last == "right" || last.ends_with(", right") || last.ends_with(" right");
    (right || YES_CALLS.iter().any(|c| last.contains(c))).then_some(Call::Yes)
}

const FEEL_LOUD: &[&str] = &[
    "\"Good, Coach!\" It comes back loud, from every row.",
    "A loud \"Good, Coach!\" from the whole room.",
    "The room booms back: \"Good, Coach!\"",
];
const FEEL_SOLID: &[&str] = &[
    "\"Good, Coach,\" from most of the room.",
    "Most of the room answers together: \"Good, Coach.\"",
    "\"We're good, Coach,\" from most of them.",
];
const FEEL_SOME: &[&str] = &[
    "A scattered \"Good, Coach\" from the front rows. The back stays quiet.",
    "Some of them answer, \"Good, Coach.\" Plenty don't.",
    "A few \"Good, Coach\"es from the front. The back rows stay quiet.",
];
const YES_LOUD: &[&str] = &[
    "A loud \"Yes sir!\" from the whole room.",
    "\"Yes sir!\" It comes back loud, from every row.",
    "The room roars back: \"Yes sir!\"",
];
const YES_SOLID: &[&str] = &[
    "\"Yes, Coach,\" from most of the room.",
    "Most of the room answers together: \"Yes, Coach.\"",
    "\"Yes sir,\" from most of them.",
];
const YES_SOME: &[&str] = &[
    "A scattered \"Yes, Coach\" from the front rows. The back stays quiet.",
    "Some of them answer, \"Yes, Coach.\" Plenty don't.",
    "A few \"Yes sir\"s from the front. The back rows stay quiet.",
];
const RALLY_LOUD: &[&str] = &[
    "The room gets loud. Somebody in the back yells, \"Let's go!\"",
    "Fists on the tables. The whole room is up.",
    "A roar from the back rows, and the front joins it.",
];
const RALLY_SOME: &[&str] = &[
    "A few shouts from the front rows. The back stays quiet.",
    "Some of them pound the tables. Plenty just sit there.",
    "A couple of \"Let's go\"s from the front.",
];
const NO_LOUD: &[&str] = &[
    "A loud \"No sir!\" from the whole room.",
    "\"No sir!\" It comes back loud, from every row.",
    "The room roars back: \"No sir!\"",
];
const NO_SOLID: &[&str] = &[
    "\"No, Coach,\" from most of the room.",
    "Most of the room answers together: \"No sir.\"",
    "\"No sir,\" from most of them.",
];
const NO_SOME: &[&str] = &[
    "A scattered \"No, Coach\" from the front rows. The back stays quiet.",
    "Some of them answer, \"No sir.\" Plenty don't.",
    "A few \"No sir\"s from the front. The back rows stay quiet.",
];
const MUMBLES: &[&str] =
    &["A few mumbles. Nobody looks up.", "A low mumble, and not much else.", "Mumbles. A couple of shrugs."];
const SILENT: &[&str] =
    &["Silence. A few of them look at each other.", "Nobody answers. Somebody coughs.", "Dead quiet."];
const LAUGH: &[&str] = &["The room laughs.", "That gets a big laugh.", "Laughter, even from the back rows."];
const LAUGH_SOME: &[&str] =
    &["A few laughs from the front.", "Some of them laugh. The back doesn't.", "Scattered laughs."];
const GROANS: &[&str] = &["A couple of groans.", "Groans. Somebody shakes his head.", "Nobody laughs."];

/// The room's sounds on a line (GM1).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Sounds {
    pub lines: Vec<String>,
    /// The line called for the room's answer together or a laugh.
    pub together: bool,
}

/// A roll for a man on a line, the same each time the line is replayed.
fn roll(scene: u32, line: u8, x: Them) -> f32 {
    let k = super::talk::store::word_key(x);
    let mut h = (u64::from(scene) << 8 | u64::from(line)) ^ k.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    h ^= h >> 33;
    h = h.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    h ^= h >> 33;
    (h % 10_000) as f32 / 10_000.0
}

/// The room's sounds on a line (GM1): its answer together when the line
/// calls for one, by how many are with you and the heat (the line's or
/// the room's): a loud "Yes sir!", a scattered "Good, Coach", mumbles,
/// silence; a laugh or groans for a joke; or one short call from a bold
/// man the line fired up ("Let's go!") or a mutter from one it turned
/// cold. Said on the screen, never a reply, never a line this meeting has
/// heard already, and only in a room of players. `skip` holds the men who
/// answer the line.
#[allow(clippy::too_many_arguments)]
pub fn sounds(
    w: &World,
    room: &Room,
    open: &Open,
    t: &Turn,
    reading: &Reading,
    words: &str,
    past: &[String],
    skip: &[Them],
) -> Sounds {
    let men = players(w, room);
    if men.len() < 2 {
        return Sounds::default();
    }
    let mut stands = open.stands.clone();
    add_stands(&mut stands, room, &t.hits);
    let warm: Vec<f32> = men
        .iter()
        .map(|&i| {
            let x = Them::Player(w.people[i].player.id);
            let v = stands.iter().find(|s| s.who == x).map_or(0.0, |s| s.v);
            4.0 * v + (talk::trust_of(w, x) - 0.5) + 0.5 * w.people[i].mood
        })
        .collect();
    let n = warm.len() as f32;
    let share = |f: fn(f32) -> bool| warm.iter().filter(|v| f(**v)).count() as f32 / n;
    let eager = share(|v| v > EAGER);
    let with = share(|v| v >= -WITH);
    let cold = share(|v| v < -COLD);
    let line_heat = reading.manner.map_or(0.0, |m| m.heat);
    // A woman coach hears "Yes ma'am!" (`Pro::sir`, the one pronoun read).
    let sir = crate::world::pronoun::you(w).sir();
    let said = |opts: &[&str]| -> Vec<String> {
        opts.iter()
            .map(|o| o.replace("Yes sir", &format!("Yes {sir}")).replace("No sir", &format!("No {sir}")))
            .collect()
    };
    let together = |opts: &[&str]| Sounds { lines: fresh(past, &said(opts)).into_iter().collect(), together: true };
    if reading.joke {
        return together(if with >= 0.75 && eager >= 0.25 {
            LAUGH
        } else if with >= 0.45 {
            LAUGH_SOME
        } else {
            GROANS
        });
    }
    if let Some(c) = calls(words, reading) {
        let (loud, solid, some) = match c {
            Call::Feeling => (FEEL_LOUD, FEEL_SOLID, FEEL_SOME),
            Call::Yes => (YES_LOUD, YES_SOLID, YES_SOME),
            Call::No => (NO_LOUD, NO_SOLID, NO_SOME),
        };
        return together(if eager >= 0.5 && line_heat.max(t.heat.0) >= CALL_HEAT {
            loud
        } else if with >= 0.75 {
            solid
        } else if with >= 0.45 {
            some
        } else if cold < 0.5 {
            MUMBLES
        } else {
            SILENT
        });
    }
    // A rally or a dare lifts a room that's with you into noise of its own
    // (ear purpose item 20); a room that isn't stays to the one call.
    if matches!(reading.purpose, Some(Purpose::Rally | Purpose::Dare)) {
        // The noise is this line's: the men it lifted, in a room that's
        // with you.
        let lifted =
            men.iter().filter(|&&i| way_of(&t.hits, Them::Player(w.people[i].player.id)).0 > 0.0).count() as f32 / n;
        let hot = line_heat.max(t.heat.0) >= CALL_HEAT;
        if lifted >= 0.5 && eager >= 0.5 && hot {
            return together(RALLY_LOUD);
        }
        if lifted >= 0.3 && with >= 0.6 {
            return together(RALLY_SOME);
        }
    }
    // One short call at most: the man the line moved hardest who'd say it.
    let mut best: Option<(f32, bool, usize)> = None;
    for &i in &men {
        let x = Them::Player(w.people[i].player.id);
        if skip.contains(&x) {
            continue;
        }
        let (v, _) = way_of(&t.hits, x);
        let b = bold(w, x);
        let hot = v >= CALL_TAKE && b >= CALL_BOLD && line_heat >= CALL_HEAT;
        let sour = v <= -CALL_TAKE && b >= 1.0;
        if !(hot || sour) {
            continue;
        }
        let s = v.abs() * b;
        if best.is_none_or(|x| s > x.0) {
            best = Some((s, hot, i));
        }
    }
    let Some((_, hot, i)) = best else { return Sounds::default() };
    if roll(open.scene, open.lines, Them::Player(w.people[i].player.id)) >= CALL_CHANCE {
        return Sounds::default();
    }
    let opts: Vec<String> = if hot {
        let name = folk::player_link(w, i);
        vec![
            format!("\"Let's go!\" That's {name}."),
            format!("{name} slaps the table: \"Let's go!\""),
            format!("\"That's right, Coach!\" That's {name}."),
        ]
    } else {
        vec![
            "From the back, somebody mutters, \"Here we go.\"".into(),
            "Somebody mutters, \"Here we go again.\"".into(),
            "A snort from somewhere in the back.".into(),
        ]
    };
    Sounds { lines: fresh(past, &opts).into_iter().collect(), together: false }
}

// ---------- GM3: body language ----------

/// Each standard deviation of professionalism hides this share of what a
/// man feels; temper and ego show more (group meetings GM3, item 4).
/// Proposed, not confirmed.
pub const HIDE_PRO: f32 = 0.3;
pub const SHOW_TEMPER: f32 = 0.2;
pub const SHOW_EGO: f32 = 0.1;
/// A roll per man per meeting: the sign's noise, about this share of the
/// signal. Proposed, not confirmed.
pub const SIGN_NOISE: f32 = 0.3;
/// A man's warmth, read as the room's sounds read it (`WITH`): the
/// meeting so far times `SIGN_SO_FAR`, the last line again times
/// `SIGN_LAST`, his trust over the middle, his mood times `SIGN_MOOD`,
/// less his ties to the man you replaced times `SIGN_TIE`. Proposed, not
/// confirmed.
pub const SIGN_SO_FAR: f32 = 4.0;
pub const SIGN_LAST: f32 = 2.0;
pub const SIGN_MOOD: f32 = 0.5;
pub const SIGN_TIE: f32 = 0.15;
/// What shows past these: a nod, then leaning in; under minus `SIGN_NOD`
/// folded arms or eyes on the floor; under minus `SIGN_HOOD` the hood, on
/// a guarded man (not a hurt one) more than `HOOD_PRO` standard
/// deviations under the middle in professionalism. Proposed, not
/// confirmed.
pub const SIGN_NOD: f32 = 0.06;
pub const SIGN_LEAN: f32 = 0.15;
pub const SIGN_HOOD: f32 = 0.3;
pub const HOOD_PRO: f32 = 1.0;
/// His mind elsewhere: his lean toward the portal times `SIGN_PORTAL` and
/// the life point most on his mind (his fact sheet) times `SIGN_LIFE`,
/// shown by his makeup; past `SIGN_PHONE` his phone is out. Half of what
/// the meeting warms him puts it away. Proposed, not confirmed.
pub const SIGN_PORTAL: f32 = 0.4;
pub const SIGN_LIFE: f32 = 0.3;
pub const SIGN_PHONE: f32 = 0.15;
/// A man who shows this share of what he feels or less, with something to
/// show, gives you nothing. Proposed, not confirmed.
pub const POKER: f32 = 0.55;
/// Two close teammates (one position room, or a tie of 40) the line moved
/// the same way past `LOOK_TAKE`, as it shows on them, trade a look, at
/// `LOOK_CHANCE` a line;
/// `MAX_LOOKS` looks a line at most in a full room, one in a small one.
/// Proposed, not confirmed.
pub const LOOK_TAKE: f32 = 0.02;
pub const LOOK_CHANCE: f32 = 0.35;
pub const MAX_LOOKS: usize = 3;
/// A newcomer who shows nothing of his own watches the captain to see
/// which way he goes, one in this many (a roll per meeting). Proposed, not
/// confirmed.
pub const CAPTAIN_CHANCE: f32 = 0.5;
/// The most men the scene names after a line, and the least a sign must
/// stand out by to be said. Proposed, not confirmed.
pub const MAX_STANDOUTS: usize = 2;
pub const STANDS_OUT: f32 = 0.04;

/// A man's body language in a room (GM3, item 4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Sign {
    LeaningIn,
    Nodding,
    Still,
    ArmsFolded,
    EyesDown,
    HoodUp,
    PhoneOut,
    /// Watching the captain (`Shown.with`) to see which way he goes.
    Captain,
    /// He hides it well: he gives you nothing, which is a read too.
    Nothing,
    // What a warm man shows when the line was said to drive or tease them
    // (the ear reads a line's purpose, item 20): a fired-up room shows
    // it's fired up.
    /// On the edge of his seat: a rally fired him up.
    Amped,
    /// Jaw set: he took the dare, the challenge or the bar.
    JawSet,
    /// Grinning: the banter landed.
    Grinning,
}

/// Why a man shows what he shows (GM3). Never on the screen: the same sign
/// can have different causes (a phone out over the portal, or over a sick
/// parent), and the room sees only the sign. His own card carries it, so
/// he can say why when you call him on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Cause {
    /// What you've said in this meeting.
    Meeting,
    /// How he came in: his trust in you and his mood.
    Came,
    /// His ties to the man you replaced.
    OldCoach,
    /// The portal.
    Portal,
    /// His life away from football: the life point most on his mind (his
    /// fact sheet).
    Life(claims::Kind),
    /// A newcomer who doesn't know yet which way to go.
    Unsure,
    /// His makeup: he keeps it off his face.
    Hides,
}

/// What a man shows in the room after a line (GM3), the same for everyone
/// who looks: no rating of yours reads it.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Shown {
    pub who: Them,
    pub sign: Sign,
    /// The captain he watches.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub with: Option<Them>,
    /// A teammate he traded a look with on this line.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub look: Option<Them>,
    pub why: Cause,
    /// The line it started on (0: the meeting's opening).
    #[serde(default)]
    pub since: u8,
    /// How strongly it shows: the scene names the men who show the most.
    #[serde(default)]
    pub size: f32,
    /// The coach has spoken to him by name in this meeting: with the head
    /// coach's eyes on him his phone stays away and his hood down for the
    /// rest of it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub named: bool,
}

/// A draw for a man in a meeting, 0-1, the same each time the meeting is
/// replayed; `salt` keeps one draw apart from another.
fn draw(scene: u32, salt: u64, x: Them) -> f32 {
    let k = super::talk::store::word_key(x);
    let mut h = (u64::from(scene) << 24 | salt) ^ k.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5349_474E_0000_0000;
    h ^= h >> 33;
    h = h.wrapping_mul(0xFF51_AFD7_ED55_8CCD);
    h ^= h >> 33;
    h = h.wrapping_mul(0xC4CE_B9FE_1A85_EC53);
    h ^= h >> 33;
    (h % 10_000) as f32 / 10_000.0
}

/// Each man's body language after a line (GM3, item 4), or at the
/// meeting's opening (`line` 0, with no stands and no hits): from his take
/// on the last line and on the meeting so far, his mood, his trust, his
/// lean toward the portal, the life point most on his mind and his ties to
/// the man you replaced, shown as his makeup lets it (`HIDE_PRO`,
/// `SHOW_TEMPER`, `SHOW_EGO`) with a roll of noise for the meeting
/// (`SIGN_NOISE`). A man the coach has spoken to by name in the meeting
/// keeps his phone away and his hood down (`Shown.named`). `before` holds
/// the signs after the line before, for how long each has held. Players
/// only.
#[allow(clippy::too_many_arguments)]
pub fn signs(
    w: &World,
    room: &Room,
    scene: u32,
    line: u8,
    stands: &[Stand],
    hits: &[Sized],
    before: &[Shown],
    leads: &[Them],
) -> Vec<Shown> {
    let men = players(w, room);
    if men.is_empty() {
        return Vec::new();
    }
    let team = Team::seat(w);
    let old = w.folk.takeover.as_ref().filter(|t| t.team.is_some() && t.team == team).and_then(|t| t.old_coach);
    // The life point most on each man's mind, from his fact sheet.
    let sheets: Vec<claims::Sheet> = team.map(|t| claims::roster(w, t)).unwrap_or_default();
    let life = |id: u32| -> Option<(claims::Kind, f32)> {
        let s = sheets.iter().find(|s| s.about == Some(id))?;
        s.points.iter().find(|p| p.kind.is_life()).map(|p| (p.kind, p.mind))
    };
    let here: Vec<Them> = listeners(room).collect();
    let captain = leads.iter().copied().find(|x| matches!(x, Them::Player(_)) && here.contains(x));
    let hurts = |h: Option<How>| matches!(h, Some(How::Stung | How::Threatened));
    let mut out: Vec<Shown> = Vec::with_capacity(men.len());
    let mut lasts: Vec<f32> = Vec::with_capacity(men.len());
    for &i in &men {
        let p = &w.people[i];
        let x = Them::Player(p.player.id);
        let stand = stands.iter().find(|s| s.who == x);
        let (last, how) = way_of(hits, x);
        // A line to him by his own things (not the room's, his group's or a
        // friend's), on this line or before in the meeting.
        let named = before.iter().any(|b| b.who == x && b.named)
            || hits.iter().any(|h| {
                h.hit.on == x && !matches!(h.hit.item, Item::Room | Item::Group(_) | Item::Friend(_) | Item::Manner)
            });
        let trust = talk::trust_of(w, x);
        let tie = takeover::tie_to_old(w, i, old);
        // What goes into it, each its own cause.
        let meeting = SIGN_SO_FAR * stand.map_or(0.0, |s| s.v) + SIGN_LAST * last;
        let came = (trust - 0.5) + SIGN_MOOD * p.mood;
        let ties = -SIGN_TIE * tie;
        let warm = meeting + came + ties;
        // How much of it shows, by his makeup in standard deviations (a
        // trait is drawn around 10 with a spread of 3.5).
        let sd = |t: Trait| ((p.player.personality.traits.get(t) - 10.0) / 3.5) as f32;
        let pro = sd(Trait::Professionalism);
        let show = (1.0 - HIDE_PRO * pro + SHOW_TEMPER * sd(Trait::Temper) + SHOW_EGO * sd(Trait::Ego)).clamp(0.1, 2.0);
        let roll = 2.0 * (draw(scene, 1, x) + draw(scene, 2, x) + draw(scene, 3, x) - 1.5);
        let noise = (1.0 + SIGN_NOISE * roll).max(0.1);
        let shows = warm * show * noise;
        // His mind elsewhere: the portal (a college player who could still
        // leave) and his life away from football.
        let lean = if p.stage == Stage::College && could_leave(w, x) { p.cal.lean.max(0.0) as f32 } else { 0.0 };
        let (life_kind, mind) = life(p.player.id).map_or((None, 0.0), |(k, m)| (Some(k), m));
        let away = (SIGN_PORTAL * lean + SIGN_LIFE * mind) * show * noise - 0.5 * shows.max(0.0);
        let causes = [(Cause::Meeting, meeting), (Cause::Came, came), (Cause::OldCoach, ties)];
        let worst = causes.iter().min_by(|a, b| a.1.same_cmp(&b.1)).map_or(Cause::Meeting, |c| c.0);
        let best = causes.iter().max_by(|a, b| a.1.same_cmp(&b.1)).map_or(Cause::Meeting, |c| c.0);
        // Hurt, he drops his eyes; guarded, he folds his arms.
        let way = if last < 0.0 { how } else { stand.and_then(Stand::how) };
        let cooled = (-meeting).max(0.0);
        let hurt = (-SIGN_MOOD * p.mood).max(0.0) + if hurts(way) { cooled } else { 0.0 };
        let guard = SIGN_TIE * tie + (0.5 - trust).max(0.0) + if hurts(way) { 0.0 } else { cooled };
        let (sign, why, size) = if away >= SIGN_PHONE && !named {
            let why = match life_kind {
                Some(k) if SIGN_LIFE * mind >= SIGN_PORTAL * lean => Cause::Life(k),
                _ => Cause::Portal,
            };
            (Sign::PhoneOut, why, away)
        } else if shows <= -SIGN_HOOD && pro < -HOOD_PRO && guard >= hurt && !named {
            // Shutting you out is a guarded man's, not a hurt one's: after
            // a line that stung him he looks at the floor.
            (Sign::HoodUp, worst, -shows)
        } else if shows <= -SIGN_NOD {
            (if hurt > guard { Sign::EyesDown } else { Sign::ArmsFolded }, worst, -shows)
        } else if shows >= SIGN_LEAN {
            (Sign::LeaningIn, best, shows)
        } else if shows >= SIGN_NOD && meeting > 0.0 {
            // A nod is to something said: before your first word a warm
            // man sits still, or leans in.
            (Sign::Nodding, best, shows)
        } else if show <= POKER && warm.abs() >= SIGN_NOD {
            (Sign::Nothing, Cause::Hides, warm.abs() * (1.0 - show))
        } else if captain.is_some_and(|c| c != x)
            && !leads.contains(&x)
            && Bloc::Newcomers.has(w, i)
            && draw(scene, 4, x) < CAPTAIN_CHANCE
        {
            (Sign::Captain, Cause::Unsure, 0.0)
        } else {
            (Sign::Still, Cause::Meeting, 0.0)
        };
        // A warm man shows what the line was for: fired up by a rally, his
        // jaw set by a dare, a challenge or the bar, grinning at banter.
        let sign = match (sign, how) {
            (Sign::LeaningIn | Sign::Nodding, Some(How::Rallied)) if last > 0.0 => Sign::Amped,
            (Sign::LeaningIn | Sign::Nodding, Some(How::Dared | How::Believed | How::Standard)) if last > 0.0 => {
                Sign::JawSet
            }
            (Sign::LeaningIn | Sign::Nodding | Sign::Still, Some(How::Teased)) if last > 0.0 => Sign::Grinning,
            (s, _) => s,
        };
        let with = if sign == Sign::Captain { captain } else { None };
        let since = before.iter().find(|b| b.who == x && b.sign == sign && b.with == with).map_or(line, |b| b.since);
        out.push(Shown { who: x, sign, with, look: None, why, since, size, named });
        // The line's take as it shows on him.
        lasts.push(last * show * noise);
    }
    // Two close teammates the line moved the same way trade a look: never
    // a man on his phone, under his hood or giving nothing away.
    let mut moved: Vec<usize> = (0..out.len())
        .filter(|&k| {
            lasts[k].abs() >= LOOK_TAKE && !matches!(out[k].sign, Sign::PhoneOut | Sign::HoodUp | Sign::Nothing)
        })
        .collect();
    moved.sort_by(|a, b| lasts[*b].abs().same_cmp(&lasts[*a].abs()));
    let most = if big(room) { MAX_LOOKS } else { 1 };
    let mut looks = 0;
    for (n, &a) in moved.iter().enumerate() {
        if looks >= most {
            break;
        }
        if out[a].look.is_some() || draw(scene, 0x100 | u64::from(line), out[a].who) >= LOOK_CHANCE {
            continue;
        }
        let b = moved[n + 1..].iter().copied().find(|&b| {
            out[b].look.is_none() && (lasts[b] > 0.0) == (lasts[a] > 0.0) && closeness(w, men[a], men[b]) >= 0.4
        });
        if let Some(b) = b {
            out[a].look = Some(out[b].who);
            out[b].look = Some(out[a].who);
            looks += 1;
        }
    }
    out
}

/// Who a man is, the first time a full room's scene names him: "a backup
/// safety", "a freshman receiver", "a starting guard".
fn who_he_is(w: &World, i: usize) -> String {
    let p = &w.people[i];
    let pos = crate::world::storylines::tell::pos_word(p.player.position.name());
    if Bloc::Newcomers.has(w, i) {
        let new = if level(w) == crate::calendar::Level::Nfl { "rookie" } else { "freshman" };
        format!("a {new} {pos}")
    } else if seen::starter(w, i) {
        format!("a starting {pos}")
    } else {
        format!("a backup {pos}")
    }
}

/// The men who stand out after a line (GM3, item 4), in the scene's words:
/// a sign that just showed or just went, one held a while, a look two
/// teammates trade, the newcomers watching the captain; a leader before
/// the rest, a phone or a hood before a nod. At most `MAX_STANDOUTS`,
/// never the men who answer the line (the reply says that), never a
/// sentence this meeting has heard. In a full room a man the meeting
/// hasn't named yet comes with who he is ("Marcus Cole, a backup safety,
/// keeps checking his phone.").
pub fn standouts(
    w: &World,
    room: &Room,
    before: &[Shown],
    now: &[Shown],
    leads: &[Them],
    skip: &[Them],
    past: &[String],
) -> Option<String> {
    let full = big(room);
    let said = |s: &str| past.iter().any(|p| p.contains(s));
    let name = |x: Them| -> String {
        let link = link_name(w, x);
        let i = match x {
            Them::Player(id) => folk::person(w, id),
            _ => None,
        };
        match i {
            Some(i) if full && !leads.contains(&x) && !said(&link) => format!("{link}, {},", who_he_is(w, i)),
            _ => link,
        }
    };
    // (how much it stands out, its ways of saying it, the men in it, the
    // name its ways start with)
    let mut cands: Vec<(f32, Vec<String>, Vec<Them>, String)> = Vec::new();
    for s in now.iter().filter(|s| !skip.contains(&s.who)) {
        let lead = if leads.contains(&s.who) { 1.5 } else { 1.0 };
        // A look on this line, said once for the pair.
        if let Some(o) = s.look
            && !skip.contains(&o)
            && super::talk::store::word_key(s.who) < super::talk::store::word_key(o)
        {
            let (a, b) = (link_name(w, s.who), link_name(w, o));
            cands.push((
                0.1 * lead,
                vec![
                    format!("{a} and {b} trade a look."),
                    format!("{a} glances over at {b}."),
                    format!("{a} and {b} exchange a look."),
                ],
                vec![s.who, o],
                a,
            ));
        }
        let was = before.iter().find(|b| b.who == s.who);
        let n = name(s.who);
        // A sign he dropped: arms unfolded, the hood back, the phone away.
        let gone: Option<(f32, Vec<String>)> = was.filter(|b| b.sign != s.sign).and_then(|b| {
            let ways = match b.sign {
                Sign::ArmsFolded if !matches!(s.sign, Sign::HoodUp | Sign::EyesDown) => {
                    vec![format!("{n} unfolds his arms."), format!("{n} finally unfolds his arms.")]
                }
                Sign::HoodUp => vec![format!("{n} pushes his hood back."), format!("{n} takes his hood down.")],
                Sign::PhoneOut => {
                    vec![format!("{n} puts his phone away."), format!("{n} slides his phone into his pocket.")]
                }
                Sign::EyesDown if !matches!(s.sign, Sign::ArmsFolded | Sign::HoodUp) => {
                    vec![format!("{n} looks up."), format!("{n} finally looks up at you.")]
                }
                _ => return None,
            };
            Some((b.size * 1.2 * lead, ways))
        });
        if let Some((score, ways)) = gone {
            cands.push((score, ways, vec![s.who], n));
            continue;
        }
        let new = was.is_none_or(|b| b.sign != s.sign);
        let tails: &[&str] = match (s.sign, new) {
            (Sign::PhoneOut, true) => &["has his phone out under the table.", "is looking at his phone."],
            (Sign::PhoneOut, false) => &["keeps checking his phone.", "is still on his phone."],
            (Sign::HoodUp, true) => &["pulls his hood up.", "sinks into his hoodie."],
            (Sign::HoodUp, false) => &["still has his hood up.", "hasn't taken his hood down."],
            (Sign::ArmsFolded, true) => &["folds his arms.", "sits back and folds his arms."],
            (Sign::ArmsFolded, false) => &["hasn't unfolded his arms.", "still has his arms folded."],
            (Sign::EyesDown, true) => &["stares at the floor.", "drops his eyes."],
            (Sign::EyesDown, false) => &["still hasn't looked up.", "is still looking at the floor."],
            (Sign::LeaningIn, true) => &["leans forward.", "sits up and leans in."],
            (Sign::LeaningIn, false) => &["is still leaning in.", "hasn't taken his eyes off you."],
            (Sign::Nodding, true) => &["nods along.", "is nodding."],
            (Sign::Nodding, false) => &["keeps nodding."],
            (Sign::Nothing, _) => &["gives you nothing.", "keeps his face still."],
            (Sign::Amped, true) => &["is on the edge of his seat.", "slaps the table."],
            (Sign::Amped, false) => &["is still on the edge of his seat."],
            (Sign::JawSet, true) => &["sets his jaw.", "stares right back at you."],
            (Sign::JawSet, false) => &["still has his jaw set."],
            (Sign::Grinning, true) => &["grins.", "laughs and shakes his head."],
            (Sign::Grinning, false) => &["is still grinning."],
            (Sign::Captain | Sign::Still, _) => &[],
        };
        // A sign he holds is said once: the scene doesn't tell you on every
        // line that he still hasn't looked up (the third replay named one
        // man's eyes on the floor three lines running).
        let link = link_name(w, s.who);
        let told = (!new || s.sign == Sign::Nothing)
            && past.iter().any(|p| p.contains(&link) && tails.iter().any(|t| p.contains(t)));
        let ways: Vec<String> = if told { Vec::new() } else { tails.iter().map(|t| format!("{n} {t}")).collect() };
        let kind = match s.sign {
            Sign::PhoneOut | Sign::HoodUp => 1.3,
            Sign::ArmsFolded | Sign::EyesDown => 1.0,
            Sign::LeaningIn | Sign::Amped | Sign::JawSet => 0.8,
            Sign::Grinning => 0.6,
            Sign::Nothing => 0.6,
            Sign::Nodding => 0.4,
            Sign::Captain | Sign::Still => 0.0,
        };
        if !ways.is_empty() {
            cands.push((s.size * kind * if new { 1.6 } else { 0.7 } * lead, ways, vec![s.who], n));
        }
    }
    // The newcomers who watch the captain, said together.
    let watch: Vec<&Shown> = now.iter().filter(|s| s.sign == Sign::Captain && !skip.contains(&s.who)).collect();
    if let Some(c) = watch.first().and_then(|s| s.with) {
        let cn = link_name(w, c);
        let newly = watch.iter().any(|s| before.iter().find(|b| b.who == s.who).is_none_or(|b| b.sign != s.sign));
        let them = Bloc::Newcomers.words(level(w));
        let ways = match watch.len() {
            1 => vec![format!("{} looks over at {cn} before he reacts.", name(watch[0].who))],
            2 => vec![format!("Two of {them} keep glancing at {cn}.")],
            _ => vec![
                format!("A few of {them} keep glancing at {cn}."),
                format!("{} watch {cn} to see which way he goes.", crate::text::upper_first(&them)),
            ],
        };
        cands.push((if newly { 0.07 } else { 0.03 } * 1.5, ways, watch.iter().map(|s| s.who).collect(), String::new()));
    }
    cands.retain(|c| c.0 >= STANDS_OUT);
    cands.sort_by(|a, b| b.0.same_cmp(&a.0));
    let mut out: Vec<String> = Vec::new();
    let mut named: Vec<Them> = Vec::new();
    // What each sentence said past the man's name: two men who lean in on
    // one line lean in two ways ("leans forward", "sits up and leans in").
    let mut done: Vec<String> = Vec::new();
    for (_, ways, who, lead) in cands {
        if out.len() >= MAX_STANDOUTS {
            break;
        }
        if who.iter().any(|x| named.contains(x)) {
            continue;
        }
        let tail = |s: &String| s.strip_prefix(lead.as_str()).unwrap_or(s).to_string();
        let fresh_way = ways.iter().find(|s| !said(s) && !done.contains(&tail(s)));
        let Some(way) = fresh_way.or_else(|| ways.iter().find(|s| !said(s))).cloned() else { continue };
        done.push(tail(&way));
        named.extend(who);
        out.push(way);
    }
    (!out.is_empty()).then(|| out.join(" "))
}

/// A man's sign for his row in the room list (GM3), in plain words; none
/// while he sits still (the row's badge says he's listening).
pub fn sign_words(w: &World, s: &Shown) -> Option<String> {
    let first = |x: Them| folk::plain(&link_name(w, x)).split_whitespace().next().unwrap_or_default().to_string();
    if let Some(o) = s.look {
        return Some(format!("Traded a look with {}", first(o)));
    }
    Some(match s.sign {
        Sign::LeaningIn => "Leaning in".into(),
        Sign::Nodding => "Nodding along".into(),
        Sign::ArmsFolded => "Arms folded".into(),
        Sign::EyesDown => "Eyes on the floor".into(),
        Sign::HoodUp => "Hood up".into(),
        Sign::PhoneOut => "On his phone".into(),
        Sign::Captain => format!("Watching {}", s.with.map(first).unwrap_or_else(|| "the captain".into())),
        Sign::Nothing => "Gives you nothing".into(),
        Sign::Amped => "On the edge of his seat".into(),
        Sign::JawSet => "Jaw set".into(),
        Sign::Grinning => "Grinning".into(),
        Sign::Still => return None,
    })
}

/// A man's own sign and its cause, for his card when he speaks in the room
/// (GM3): the room sees the sign, and he knows why. Never said as
/// narration; his words fit it, and he can say why when the coach calls
/// him on it.
pub fn sign_card(w: &World, s: &Shown) -> Option<String> {
    let old =
        || w.folk.takeover.as_ref().and_then(|t| t.old_coach).and_then(|o| w.coaches.get(o)).map(|c| c.name.clone());
    // The head coach is he or she as you set your coach (`pronoun::you`).
    let he = crate::world::pronoun::you(w).he();
    let why = match s.why {
        Cause::Meeting => "it's what the coach has said so far".to_string(),
        Cause::Came => format!("it's how you came in today, before {he} said a word"),
        Cause::OldCoach => match old() {
            Some(o) => format!("you were close to {o}, the man {he} replaced"),
            None => format!("you were close to the man {he} replaced"),
        },
        Cause::Portal => "you've been looking at the transfer portal".to_string(),
        Cause::Life(k) => match k {
            claims::Kind::SickParent => "you're texting home about your parent, who is seriously ill".into(),
            claims::Kind::Death => "you're texting family: you just lost someone close to you".into(),
            claims::Kind::Divorce => "you're texting about your divorce".into(),
            claims::Kind::MoneyLost => "you're dealing with the money you lost to a bad adviser".into(),
            claims::Kind::Homesick => "you're texting home: you miss it".into(),
            claims::Kind::Birth => "you're checking on your newborn".into(),
            claims::Kind::Wedding => "you're texting your wife".into(),
            _ => "something away from football is on your mind".into(),
        },
        Cause::Unsure => "you're new and want to see which way the captain goes before you do".to_string(),
        Cause::Hides => "you keep what you feel off your face".to_string(),
    };
    let what = match s.sign {
        Sign::LeaningIn => "you're leaning in".to_string(),
        Sign::Nodding => "you've been nodding along".to_string(),
        Sign::ArmsFolded => "your arms are folded".to_string(),
        Sign::EyesDown => "you're looking at the floor".to_string(),
        Sign::HoodUp => "your hood is up".to_string(),
        Sign::PhoneOut => "you've had your phone out".to_string(),
        Sign::Captain => {
            format!("you've been watching {}", s.with.map(|c| folk::plain(&link_name(w, c))).unwrap_or_default())
        }
        Sign::Nothing => "you give the room nothing".to_string(),
        Sign::Amped => "you're on the edge of your seat".to_string(),
        Sign::JawSet => "your jaw is set".to_string(),
        Sign::Grinning => "you're grinning".to_string(),
        Sign::Still => return None,
    };
    Some(format!(
        "What the room sees of you right now: {what} ({why}). Your words fit it; never describe it, and say why only if the coach calls you on it"
    ))
}

// ---------- GM1: the summary when a meeting ends ----------

/// A question a man raised in front of the room (GM1's summary): who, in
/// the game's words for it ("he asks where he stands ..."), the line he
/// raised it on, and whether your next line answered it.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Raised {
    pub who: Them,
    pub words: String,
    #[serde(default)]
    pub line: u8,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub answered: bool,
    /// What it's about, when it's the room's own question from the floor
    /// (group meetings GM2): none for a man's own ask.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<super::floor::On>,
    /// The men who share it (GM2): your answer reaches each of them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub men: Vec<Them>,
    /// Answered for the whole staff at once (GM2): a line that said when
    /// you'll decide on every coach answers each room's question about its
    /// own coach, so nobody asks his after it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub whole: bool,
}

/// In a meeting kept before GM3 (no signs), you'd guess a man is looking
/// at the portal (or, in high school, at another school) when the meeting
/// cooled him past this; since GM3 the guess reads what you saw. Proposed,
/// not confirmed.
pub const LOOKING: f32 = 0.03;

/// Whether a man could still leave: a college player with a season left
/// after this one, a high school boy before his senior year.
fn could_leave(w: &World, x: Them) -> bool {
    let Them::Player(id) = x else { return false };
    let Some(i) = folk::person(w, id) else { return false };
    let p = &w.people[i];
    match p.stage {
        Stage::College => p
            .college
            .and_then(|c| w.programs.get(c))
            .is_some_and(|pr| !crate::world::eligibility::exhausted_after(p, pr.division, w.year)),
        Stage::Pro => false,
        _ => crate::world::front_office::school::grade(w, p) < 12,
    }
}

/// The meeting in a few lines when it ends, however it ends (GM1): who
/// warmed to you and who cooled, who you'd guess is looking at the portal
/// from what you saw, every promise and to whom, the questions left open,
/// and who's coming to see you.
pub fn summary(w: &World, o: &Open) -> Vec<String> {
    let and = crate::world::legacy::and_list;
    let names = |xs: &[Them]| -> String {
        let mut v: Vec<String> = xs.iter().take(3).map(|x| link_name(w, *x)).collect();
        if xs.len() > 3 {
            v.push(format!("{} more", xs.len() - 3));
        }
        and(&v)
    };
    // Everyone who was there, the men who walked out too.
    let mut men: Vec<Them> = listeners(&o.room).collect();
    for s in &o.stands {
        if !men.contains(&s.who) {
            men.push(s.who);
        }
    }
    let n = men.len();
    let mut out: Vec<String> = Vec::new();
    if o.patience.0 <= 0.0 {
        out.push("You lost the room before the end.".into());
    }
    let mut warmed: Vec<&Stand> = o.stands.iter().filter(|s| s.v > MOVED).collect();
    warmed.sort_by(|a, b| b.v.same_cmp(&a.v));
    let mut cooled: Vec<&Stand> = o.stands.iter().filter(|s| s.v < -MOVED).collect();
    cooled.sort_by(|a, b| a.v.same_cmp(&b.v));
    let most = |v: &[&Stand]| and(&v.iter().take(3).map(|s| link_name(w, s.who)).collect::<Vec<_>>());
    let who = |v: &[&Stand]| v.iter().map(|s| s.who).collect::<Vec<Them>>();
    if warmed.is_empty() && cooled.is_empty() {
        out.push("The room took it all in. Nobody moved much either way.".into());
    }
    if !warmed.is_empty() {
        out.push(if warmed.len() <= 3 {
            format!("{} warmed to you.", names(&who(&warmed)))
        } else {
            format!("{} of {n} warmed to you, most of all {}.", warmed.len(), most(&warmed))
        });
    }
    if !cooled.is_empty() {
        out.push(if cooled.len() <= 3 {
            format!("{} cooled on you.", names(&who(&cooled)))
        } else {
            format!("{} of {n} cooled on you, most of all {}.", cooled.len(), most(&cooled))
        });
    }
    // Who you'd guess is looking around, from what you saw (GM3): a man
    // who walked out, a phone out or a hood up at the end, arms folded
    // past twice a nod's size. Eyes on the floor is a man who took it
    // hard, not one on his way out. A man who kept his face still gives
    // you no guess, and the guess can be wrong (the phone is a sick
    // parent). A meeting kept before GM3 has no signs, and its guess
    // reads the meeting's takes (`LOOKING`).
    let here: Vec<Them> = listeners(&o.room).collect();
    let mut seen_leaving: Vec<(Them, f32)> =
        o.stands.iter().filter(|s| !here.contains(&s.who)).map(|s| (s.who, f32::MAX)).collect();
    seen_leaving.extend(
        o.signs
            .iter()
            .filter(|s| match s.sign {
                Sign::PhoneOut | Sign::HoodUp => true,
                Sign::ArmsFolded => s.size >= 2.0 * SIGN_NOD,
                _ => false,
            })
            .map(|s| (s.who, s.size)),
    );
    seen_leaving.sort_by(|a, b| b.1.same_cmp(&a.1));
    let leaving: Vec<Them> = if o.signs.is_empty() {
        cooled.iter().filter(|s| s.v <= -LOOKING).map(|s| s.who).filter(|x| could_leave(w, *x)).take(3).collect()
    } else {
        seen_leaving.into_iter().map(|x| x.0).filter(|x| could_leave(w, *x)).take(3).collect()
    };
    if !leaving.is_empty() {
        match level(w) {
            crate::calendar::Level::College => {
                out.push(format!("From what you saw, {} could be looking at the portal.", names(&leaving)))
            }
            crate::calendar::Level::HighSchool => {
                out.push(format!("From what you saw, {} could be thinking about another school.", names(&leaving)))
            }
            _ => {}
        }
    }
    // Every promise and to whom: one said to the room is one to each man
    // it covers, said once here.
    let mut said: Vec<(String, Vec<Them>)> = Vec::new();
    for &k in &o.promised {
        let Some(p) = w.folk.promises.get(k as usize) else { continue };
        let Some(x) = men.iter().copied().find(|x| x.promise_to() == Some(p.to)) else { continue };
        let words = folk::plain(&p.words());
        match said.iter_mut().find(|s| s.0 == words) {
            Some(s) if !s.1.contains(&x) => s.1.push(x),
            Some(_) => {}
            None => said.push((words, vec![x])),
        }
    }
    let lvl = level(w);
    for (words, to) in said {
        let group = blocs(w, &o.room).into_iter().find(|b| {
            let m = members(w, &o.room, *b);
            m.len() == to.len() && m.iter().all(|x| to.contains(x))
        });
        let to = if n > 1 && to.len() * 10 >= n * 9 {
            "everyone in the room".to_string()
        } else if let Some(b) = group {
            b.words(lvl)
        } else {
            names(&to)
        };
        out.push(format!("You promised {to} {words}."));
    }
    for a in o.room_asks.iter().filter(|a| !a.answered) {
        let name = link_name(w, a.who);
        let q = match a.words.strip_prefix("he asks ") {
            Some(r) => format!("{name} asked {r}"),
            None => format!("{name}: {}", a.words),
        };
        out.push(format!("Still open: {q}."));
    }
    if !o.coming.is_empty() {
        let verb = if o.coming.len() == 1 { "wants" } else { "want" };
        // When each comes by (GM4): tomorrow, or over the next few days.
        let tomorrow = w.today.add(1);
        let later = o.coming.iter().any(|x| {
            w.folk
                .scenes
                .iter()
                .any(|s| !s.done && s.kind == Kind::OneOnOne && Them::Player(s.a as u32) == *x && s.date > tomorrow)
        });
        let when = if later { "over the next few days" } else { "tomorrow" };
        out.push(format!("{} {verb} a word with you {when}.", names(&o.coming)));
    }
    let quiet = o.held_back.iter().filter(|x| !o.coming.contains(x)).count();
    match quiet {
        0 => {}
        1 => out.push("One more looked like he had something on his mind.".into()),
        k => out.push(format!("{k} more looked like they had something on their mind.")),
    }
    out
}

// ---------- GM5: your staff in the room ----------

/// How one of your coaches stands with you in front of his players
/// (group meetings GM5, item 10).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backing {
    /// He backs your line, in his own words, with a detail of his own from
    /// his room.
    Backs,
    /// A holdover still tied to the man you replaced: he lets your line go
    /// by and adds nothing.
    Cool,
    /// What's between you is nasty (`Respect::Worn`): he cuts across you in
    /// front of his players.
    Against,
}

/// A coach's backing adds his bond with each man times this to how your
/// line lands with him (item 10). Proposed, not confirmed.
pub const BACKING: f32 = 0.2;

/// A holdover who came up under the man you replaced stays cool in front of
/// his players while his trust in you is under this (his first impressions
/// start him at 0.35 + 0.1 x your fit, the rest of the staff at 0.46 + 0.1 x
/// fit: `takeover::first_impressions`). Proxy pick, Cain to confirm.
pub const COOL_TRUST: f32 = 0.5;

/// Your coaches in the room (GM5): at the board in a position room, along
/// the wall at a full team meeting.
pub fn staff(room: &Room) -> impl Iterator<Item = Them> + '_ {
    room.present.iter().filter(|p| p.seat == Seat::YourStaff).map(|p| p.who)
}

/// Your staff today, every coach on it but you: the men along the wall at
/// a full team meeting (GM5). A college staff keeps its coordinators and
/// position coaches as people, an NFL club its coordinators; at your high
/// school the teachers who coach a room stand with its coordinators
/// (`assistant`).
pub fn your_staff(w: &World, team: Team) -> Vec<Them> {
    let you = super::makeup::your_coach(w).map(Them::Coach);
    let coaches = folk::facts::assistants(w, team).into_iter().map(|x| Them::Coach(x.0));
    let mut out: Vec<Them> = Vec::new();
    for c in coaches.chain(super::assistant::position_coaches(w, team)) {
        if Some(c) != you && !out.contains(&c) {
            out.push(c);
        }
    }
    out
}

/// The man you replaced, while the takeover is of the seat you hold.
pub fn old_coach(w: &World) -> Option<usize> {
    let t = w.folk.takeover.as_ref()?;
    if t.team.is_some() && t.team != Team::seat(w) {
        return None;
    }
    t.old_coach
}

/// A coach of yours who came up under the man you replaced (his mentor) and
/// stayed on from his staff (`takeover::first_impressions` starts him
/// cooler). A man you interviewed and hired is yours.
pub fn tied_to_old(w: &World, who: Them) -> bool {
    let (Some(o), Them::Coach(c)) = (old_coach(w), who) else { return false };
    c != o
        && w.coaches.get(c).is_some_and(|co| co.mentor == Some(o))
        && super::makeup::your_coach(w) != Some(c)
        && !w.folk.staff.interviewed.iter().any(|x| x.0 == c)
}

/// How he stands with you in front of his players (GM5): against you only
/// when what's between you is nasty (`Respect::Worn`: his trust at
/// `NASTY_TRUST` or under), cool while a holdover tied to the old coach
/// hasn't come round (`COOL_TRUST`), and otherwise with you.
pub fn backing(w: &World, me: Them) -> Backing {
    if talk::leverage::respect(w, me) == talk::leverage::Respect::Worn {
        return Backing::Against;
    }
    if tied_to_old(w, me) && talk::trust_of(w, me) < COOL_TRUST {
        return Backing::Cool;
    }
    Backing::Backs
}

/// Whether your position coach speaks on this line in his room meeting
/// (GM5), and how: a line you said to the room or one of its groups that
/// moved it. Not when someone was asked by name (he answers), a question to
/// the room (his players answer that), a line to one man or a few (a line
/// to one man is his, GM2's pick), or when he spoke since your last line.
/// None outside a position room or with no coach at the board. `hits` are
/// the line's, sized, before the room's own moves.
pub fn speaks(
    w: &World,
    s: Option<&Scene>,
    room: &Room,
    reading: &Reading,
    hits: &[Sized],
    first: Option<Them>,
) -> Option<(Them, Backing)> {
    if !matches!(room.channel, Channel::Group(Group::Position(_))) {
        return None;
    }
    let me = staff(room).next()?;
    let asked = reading.acts.iter().any(|a| matches!(a, Act::Question { about: Some(x), .. } if *x != super::gameday::group::ROOM && Bloc::of(*x).is_none()));
    if first == Some(me) || asked || asks_room(reading) {
        return None;
    }
    // A line to the room: one the ear heard as the room's or a group's, or
    // one that reached most of its men by their own things (a small room's
    // "you got pushed around in the run game" stings each man's pride: the
    // replay of 2026-12-11). A line to one man, or a few, is theirs.
    let men: Vec<Them> = listeners(room).collect();
    let reached = men.iter().filter(|x| reading.hits.iter().any(|h| h.on == **x)).count();
    let to_room = reading.hits.iter().any(|h| matches!(h.item, Item::Room | Item::Group(_))) || 2 * reached > men.len();
    if men.is_empty() || !to_room {
        return None;
    }
    let moved = men
        .iter()
        .map(|&x| {
            let t = take(hits, x);
            (t.0 + t.1).abs()
        })
        .sum::<f32>()
        / men.len() as f32;
    if moved < MOVED {
        return None;
    }
    // Not two lines running: he spoke, or his face was read, since your
    // last line.
    let name = folk::plain(&super::talk::channels::name(w, me));
    if s.is_some_and(|s| {
        s.lines
            .iter()
            .rev()
            .take_while(|l| l.by != 1)
            .any(|l| (l.by == 3 && l.name == name) || (l.by == 0 && folk::plain(&l.text).starts_with(&name)))
    }) {
        return None;
    }
    Some((me, backing(w, me)))
}

/// His backing on each of his men (GM5, item 10): his bond with the man
/// times `BACKING` added to how your line lands with him. Backing you, a
/// line that went over with the man goes further and one that didn't is
/// softened; against you, the other way; cool, nothing. It scales the
/// man's own hits on this line, before the room's own moves (`adjust`) and
/// the caps, which still hold him inside a chip's range.
pub fn back(w: &World, room: &Room, coach: Them, b: Backing, hits: &mut [Sized]) {
    // The world keeps a bond with its own coaches (`folk::bonds`); a high
    // school teacher's word carries no more than it says.
    let Them::Coach(c) = coach else { return };
    let sign = match b {
        Backing::Backs => 1.0,
        Backing::Against => -1.0,
        Backing::Cool => return,
    };
    let men: Vec<Them> = listeners(room).collect();
    for x in men {
        let Them::Player(id) = x else { continue };
        let close = folk::bonds::close(w, id, Some(c));
        if close <= 0.0 {
            continue;
        }
        let t = take(hits, x);
        let l = t.0 + t.1;
        if l == 0.0 {
            continue;
        }
        let k = 1.0 + sign * BACKING * close * l.same_signum();
        for h in hits.iter_mut().filter(|h| h.hit.on == x) {
            h.trust *= k;
            h.mood *= k;
        }
    }
}

/// A line about the man you replaced lands on the men of your staff in the
/// room who came up under him (GM5): on their pride, the same way, since
/// they were his. The game sizes them, and the caps of the people in your
/// building hold them (`office::cap`).
pub fn old_staff_hits(w: &World, room: &Room, reading: &Reading) -> Vec<Hit> {
    let Some(o) = old_coach(w) else { return Vec::new() };
    let on_old: Vec<How> = reading.hits.iter().filter(|h| h.on == Them::Coach(o)).map(|h| h.how).collect();
    if on_old.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for c in staff(room).filter(|&c| tied_to_old(w, c)) {
        for &how in &on_old {
            out.push(Hit { on: c, item: Item::Pride, how });
        }
    }
    out
}

/// Warm words or hard ones, by how the ear heard a line.
fn warm(how: How) -> bool {
    matches!(how, How::Reassured | How::Respected | How::Flattered | How::Staked) || how.lifting()
}

/// Your staff's faces on a line (GM5): along the wall at a full team
/// meeting or at the board in a position room, their faces are part of the
/// room's read. A line about the man you replaced shows on the faces of
/// the men who came up under him; a line about one of them, on his; a
/// holdover who stays cool lets it go by. The man who answers or speaks on
/// the line is left out (his words say it). At most two lines, each said
/// a new way each time.
pub fn faces(
    w: &World,
    room: &Room,
    reading: &Reading,
    past: &[String],
    voice: Option<(Them, Backing)>,
    answers: Them,
) -> Vec<String> {
    let wall = matches!(room.channel, Channel::Group(Group::Team));
    let old = old_coach(w);
    let old_name = old.and_then(|o| w.coaches.get(o)).map(|c| c.name.clone()).unwrap_or_default();
    let mut out: Vec<String> = Vec::new();
    let mut said = past.to_vec();
    let mut put = |out: &mut Vec<String>, opts: Vec<String>| {
        if out.len() < 2
            && let Some(l) = fresh(&said, &opts)
        {
            said.push(l.clone());
            out.push(l);
        }
    };
    for me in staff(room) {
        if me == answers || voice.is_some_and(|v| v.0 == me && v.1 != Backing::Cool) {
            continue;
        }
        let name = super::talk::channels::name(w, me);
        let pro = super::makeup::Makeup::z(super::makeup::makeup(w, me).professionalism) >= 0.5;
        let place = if wall { "along the wall" } else { "at the board" };
        let came = if old_name.is_empty() { String::new() } else { format!(" He came up under {old_name}.") };
        // A line about him.
        if let Some(h) = reading.hits.iter().find(|h| h.on == me) {
            let opts = if warm(h.how) {
                vec![
                    format!("{name} looks at the floor {place}, but he's pleased."),
                    format!("{name} nods once {place}, a little embarrassed."),
                ]
            } else {
                vec![format!("{name} stares straight ahead {place}."), format!("{name}'s face goes red {place}.")]
            };
            put(&mut out, opts);
            continue;
        }
        // A line about the man he came up under.
        if tied_to_old(w, me)
            && let Some(o) = old
            && let Some(h) = reading.hits.iter().find(|h| h.on == Them::Coach(o))
        {
            let opts = match (warm(h.how), pro) {
                (true, _) => vec![
                    format!("{name} gives a small nod {place} at that.{came}"),
                    format!("{name} nods slowly {place}.{came}"),
                ],
                (false, true) => vec![
                    format!("{name} keeps his face still {place}, but his jaw sets.{came}"),
                    format!("{name} keeps his eyes on the floor {place}.{came}"),
                ],
                (false, false) => vec![
                    format!("{name}'s face hardens {place}.{came}"),
                    format!("{name} folds his arms {place} and looks away.{came}"),
                ],
            };
            put(&mut out, opts);
            continue;
        }
        // A holdover who stays cool in his own room: he adds nothing.
        if voice == Some((me, Backing::Cool)) {
            put(
                &mut out,
                vec![
                    format!("{name} lets that go by {place}. He doesn't add a word.{came}"),
                    format!("{name} nods, slow, and says nothing."),
                    format!("{name} looks at his players, not at you. He adds nothing."),
                ],
            );
        }
    }
    out
}

/// What his line is, said plainly when his voice fails (GM5).
pub fn staff_words(w: &World, who: Them, b: Backing) -> String {
    let name = super::talk::channels::name(w, who);
    match b {
        Backing::Backs => format!("{name} backs you up in front of his room."),
        Backing::Against => format!("{name} cuts in: he doesn't see it your way."),
        Backing::Cool => format!("{name} lets that go by. He doesn't add a word."),
    }
}
