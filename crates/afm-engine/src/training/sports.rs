//! A high schooler's other sports (people topic 6, decided: other sports
//! split a high schooler's training time, a second or third by season):
//! one in the winter (basketball or wrestling) and one in the spring
//! (track or baseball). One decision, kept on the person
//! (`Person::sports`), that every reader uses: the spring's track meets
//! (`world::times`), his training week, his coaches' and scouts' words,
//! Find recruits, the talks and the meetings. Before 2026-12-24 the meets
//! drew their own runners, so a boy listed as a track athlete could have
//! no meet times and a boy with meet times could be listed at another
//! sport, and the listing was read again from his body every time, so it
//! changed as he grew.
//!
//! It is made when he comes into the world (`draw`) from his body, speed
//! and football spot, and looked at again each summer (`summer`) for a
//! season he has free: a boy who got fast takes up track, one who grew
//! long plays basketball. A sport he plays he keeps.

use crate::attributes::Attr;
use crate::calendar::Date;
use crate::player::Player;
use crate::positions::Position;
use crate::rng::clamp;
use crate::same::Same;
use crate::world::season::key_uniform;
use crate::world::{Stage, World};

use super::FAMILIES;
use super::rules::Block;

/// A high schooler's other sport.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Sport {
    Basketball,
    Wrestling,
    /// Track, the sprints: he runs at the meets (`world::times`).
    Track,
    Baseball,
    /// Track, the throws: the shot and the discus.
    Throws,
}

impl Sport {
    /// Its name; a thrower is on the track team too.
    pub fn name(self) -> &'static str {
        ["basketball", "wrestling", "track", "baseball", "track"][self as usize]
    }

    /// What he does in it, as a sentence says it.
    pub fn does(self) -> &'static str {
        ["plays basketball", "wrestles", "runs track", "plays baseball", "throws the shot"][self as usize]
    }

    /// The sport's high school season (the usual NFHS calendar; states
    /// differ by a few weeks).
    pub fn in_season(self, d: Date) -> bool {
        let (_, m, day) = d.parts();
        let md = m * 100 + day;
        match self {
            Sport::Basketball => !(311..1115).contains(&md),
            Sport::Wrestling => !(301..1115).contains(&md),
            Sport::Track | Sport::Throws => (301..=531).contains(&md),
            Sport::Baseball => (215..=531).contains(&md),
        }
    }

    /// What a week of the sport does to his football training, family by
    /// family (proposed, not confirmed: basketball costs the winter
    /// lifting and keeps him quick and fit; wrestling builds strength,
    /// hand fighting and conditioning; track grows speed and costs
    /// strength work; baseball competes with spring ball).
    pub fn ratio(self) -> [f64; FAMILIES] {
        // strength, speed, conditioning, technique, contact, kicking, mental
        match self {
            Sport::Basketball => [0.65, 1.06, 1.12, 0.75, 0.8, 1.0, 0.9],
            Sport::Wrestling => [1.04, 1.0, 1.15, 0.8, 1.08, 1.0, 0.9],
            Sport::Track | Sport::Throws => [0.8, 1.15, 1.1, 0.75, 0.85, 1.0, 0.9],
            Sport::Baseball => [0.85, 1.0, 0.95, 0.65, 0.8, 1.0, 0.85],
        }
    }

    /// Whether it is a winter sport.
    fn winter(self) -> bool {
        matches!(self, Sport::Basketball | Sport::Wrestling)
    }
}

/// A person's other sports: his winter's and his spring's. Not decided yet
/// (`Sports::default`) only for a man who never went through a high school
/// here, and in a file from before it was kept (`after_load`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Sports(u8);

/// The bit that says it was decided; the winter's sport is in the two bits
/// above it, the spring's in the two above those.
const DECIDED: u8 = 1;

impl Sports {
    /// Decided: these two (a sport in the other's season is left out).
    pub fn of(winter: Option<Sport>, spring: Option<Sport>) -> Sports {
        let w = match winter {
            Some(Sport::Basketball) => 1,
            Some(Sport::Wrestling) => 2,
            _ => 0,
        };
        let s = match spring {
            Some(Sport::Track) => 1,
            Some(Sport::Throws) => 2,
            Some(Sport::Baseball) => 3,
            _ => 0,
        };
        Sports(DECIDED | w << 1 | s << 3)
    }

    pub fn decided(self) -> bool {
        self.0 & DECIDED != 0
    }

    /// Both in four bits, for a boy's past in football (`roots::Past`).
    pub(crate) fn packed(self) -> u8 {
        self.0 >> 1
    }

    pub(crate) fn unpacked(bits: u8) -> Sports {
        Sports(DECIDED | (bits & 15) << 1)
    }

    /// Written to a world file only once decided.
    pub(crate) fn blank(&self) -> bool {
        self.0 == 0
    }

    pub fn winter(self) -> Option<Sport> {
        [None, Some(Sport::Basketball), Some(Sport::Wrestling), None][(self.0 >> 1 & 3) as usize]
    }

    pub fn spring(self) -> Option<Sport> {
        [None, Some(Sport::Track), Some(Sport::Throws), Some(Sport::Baseball)][(self.0 >> 3 & 3) as usize]
    }

    /// His sports, the winter's first.
    pub fn all(self) -> impl Iterator<Item = Sport> {
        self.winter().into_iter().chain(self.spring())
    }

    /// Whether he plays it.
    pub fn plays(self, s: Sport) -> bool {
        self.all().any(|x| x == s)
    }

    /// The one he is at today: the winter's until its season ends, then the
    /// spring's.
    pub fn now(self, d: Date) -> Option<Sport> {
        self.all().find(|s| s.in_season(d))
    }

    /// "basketball and track", or None.
    pub fn words(self) -> Option<String> {
        let v: Vec<&str> = self.all().map(Sport::name).collect();
        (!v.is_empty()).then(|| v.join(" and "))
    }

    /// "plays basketball and runs track", or None.
    pub fn does(self) -> Option<String> {
        let v: Vec<&str> = self.all().map(Sport::does).collect();
        (!v.is_empty()).then(|| v.join(" and "))
    }

    /// The same with one of them his for sure: a boy who came out for
    /// football from it.
    pub(crate) fn with(self, s: Sport) -> Sports {
        if s.winter() { Sports::of(Some(s), self.spring()) } else { Sports::of(self.winter(), Some(s)) }
    }
}

/// The other sport's pull on a high schooler's football week now: in its
/// season and outside football's camp and season.
pub fn ratio_now(s: Sports, block: Block, d: Date) -> Option<(Sport, [f64; FAMILIES])> {
    if !matches!(block, Block::Winter | Block::Spring | Block::Summer | Block::Quiet) {
        return None;
    }
    s.now(d).map(|s| (s, s.ratio()))
}

// --- The decision ------------------------------------------------------------------------

/// How likely he is to play each sport as he is today (sizes proposed, not
/// confirmed; set on a class grown from 14 to 17, `sports_check grow`). Together they
/// keep the share of boys with another sport where it was (about half) and
/// split it as the NFHS's 2024-25 boys do: outdoor track 644,235,
/// basketball 540,704, baseball 472,598 and wrestling 300,214. The old
/// listing was cut for grown men's ratings, so 38% of boys played baseball
/// and one in 300 basketball or wrestled. The better athletes play more:
/// about three in four of the best, half the backs and receivers among
/// them at track (Texas's FBS signees of 2022-24, 66.5% and 55%).
#[derive(Clone, Copy, Debug)]
struct Odds {
    basketball: f64,
    wrestling: f64,
    sprints: f64,
    throws: f64,
    baseball: f64,
}

/// The middle high school football player on his 14th, 15th, 16th and 17th
/// birthdays: his height, and the ratings that grow with him (a class grown
/// through high school, `sports_check grow`). A boy is read against the
/// boys his age, so growing up alone gives nobody a sport.
const HEIGHT: [f64; 4] = [65.7, 67.9, 69.6, 70.5];
const AGILITY: [f64; 4] = [34.8, 37.9, 40.6, 42.8];
const STRENGTH: [f64; 4] = [22.0, 24.5, 27.0, 29.6];
const PACE: [f64; 4] = [32.5, 35.6, 37.9, 39.8];
const ARM: f64 = 21.5;

fn odds(p: &Player) -> Odds {
    let a = &p.attributes;
    let years = clamp(crate::body::age_now(p) - 14.0, 0.0, 3.0);
    let at = |t: &[f64; 4]| {
        let k = (years as usize).min(2);
        t[k] + (t[k + 1] - t[k]) * (years - k as f64)
    };
    use Position::*;
    let pos = p.position;
    // How far a number over the middle boy's pulls, by the point.
    let pull = |over: f64, per: f64, top: f64| clamp(1.0 + per * over, 0.2, top);
    let strong = a.get(Attr::Strength) - at(&STRENGTH);
    // Length and feet.
    let basketball = match pos {
        QB | WR | TE => 0.155,
        DT | IOL | K | P | LS => 0.05,
        _ => 0.115,
    } * clamp(1.0 + 0.22 * (crate::body::body_now(p).height - at(&HEIGHT)), 0.1, 2.2)
        * pull(a.get(Attr::Agility) - at(&AGILITY), 0.022, 1.5);
    let wrestling = match pos {
        LB | RB | DT | IOL => 0.145,
        EDGE | OT | S => 0.095,
        TE | CB | QB | WR => 0.05,
        K | P | LS => 0.04,
    } * pull(strong, 0.022, 1.5);
    // The faster he is the likelier he runs (S6a).
    let pace = 0.9 * a.get(Attr::Speed) + 0.1 * a.get(Attr::Acceleration);
    let sprints = match pos {
        WR | CB | RB | S => 0.34,
        QB | TE | LB | EDGE => 0.18,
        DT | OT | IOL => 0.045,
        K | P | LS => 0.08,
    } * clamp(0.6 + 0.036 * (pace - at(&PACE)), 0.2, 2.0);
    let throws = match pos {
        DT | OT | IOL => 0.19,
        EDGE | TE | LB => 0.045,
        _ => 0.0,
    } * pull(strong, 0.04, 2.0);
    let baseball = match pos {
        QB => 0.28,
        DT | OT | IOL => 0.10,
        K | P | LS => 0.15,
        _ => 0.17,
    } * pull(a.get(Attr::ArmStrength) - ARM, 0.015, 1.6);
    Odds { basketball, wrestling, sprints, throws, baseball }
}

/// His own draw for a sport, the same his whole high school career: a
/// summer's second look only finds a sport his body has grown into.
fn luck(seed: u32, p: &Player, s: Sport) -> f64 {
    key_uniform(seed as u64 ^ 0x5907_0000 ^ (s as u64 + 1) << 40, p.id as u64)
}

/// Of the season's sports he would play, the one that suits him by most.
/// Each has its own draw, so a boy who grows long comes to basketball, not
/// to the next sport on a list.
fn suits<const N: usize>(p: &Player, seed: u32, from: [(Sport, f64); N]) -> Option<Sport> {
    from.into_iter()
        .map(|(s, odds)| (s, odds - luck(seed, p, s), odds))
        .filter(|x| x.1 > 0.0)
        .max_by(|a, b| (a.1 / a.2).same_cmp(&(b.1 / b.2)))
        .map(|x| x.0)
}

fn winter_of(p: &Player, seed: u32) -> Option<Sport> {
    let o = odds(p);
    suits(p, seed, [(Sport::Basketball, o.basketball), (Sport::Wrestling, o.wrestling)])
}

fn spring_of(p: &Player, seed: u32) -> Option<Sport> {
    let o = odds(p);
    suits(p, seed, [(Sport::Track, o.sprints), (Sport::Throws, o.throws), (Sport::Baseball, o.baseball)])
}

/// A new boy's other sports, once his first staff has placed him.
pub fn draw(p: &Player, seed: u32) -> Sports {
    look_again(Sports::default(), p, seed)
}

/// The sports he plays, and one for each season he has free if he has grown
/// into it.
pub fn look_again(s: Sports, p: &Player, seed: u32) -> Sports {
    Sports::of(s.winter().or_else(|| winter_of(p, seed)), s.spring().or_else(|| spring_of(p, seed)))
}

/// Each summer (after the school year, `times::day`) a high schooler looks
/// again at a season he has free: he may have grown into a sport.
pub(crate) fn summer(w: &mut World) {
    use rayon::prelude::*;
    let seed = w.options.seed;
    w.people.par_iter_mut().with_min_len(4096).for_each(|p| {
        if p.stage == Stage::HighSchool {
            p.sports = look_again(p.sports, &p.player, seed);
        }
    });
}

// --- Files from before it was kept -------------------------------------------------------

/// A file from before 2026-12-24: each boy's sports decided once, on what
/// the game has already shown of him. The public record comes first: a boy
/// timed at a track meet runs track. The listing the screens showed
/// (`listed_before`) keeps the rest, beside it: his winter sport, baseball
/// when he has no meet times, the shot for a big man listed at track. One
/// listed at track who has been through a high school spring with no meet
/// time never ran, so he doesn't. One whose first spring is still ahead has
/// shown nothing of the seasons he has free, so those are drawn as a new
/// boy's; the others look at theirs in July (`summer`).
pub(crate) fn after_load(w: &mut World) {
    if w.people.iter().any(|p| p.sports.decided()) {
        return;
    }
    use crate::world::times::{At, track_dates};
    use rayon::prelude::*;
    let (today, seed) = (w.today, w.options.seed);
    let ran = |id: u32| w.times.of(id).iter().any(|t| matches!(t.at, At::Meet | At::StateMeet));
    // The last spring whose meets are over.
    let last = if today > track_dates(today.year()).2 { today.year() } else { today.year() - 1 };
    let decided: Vec<Sports> = w
        .people
        .par_iter()
        .with_min_len(4096)
        .map(|p| {
            if p.stage == Stage::Pro {
                return Sports::default();
            }
            let listed = listed_before(&p.player);
            let spring = if ran(p.player.id) {
                Some(Sport::Track)
            } else {
                match listed {
                    Some(Sport::Track) if p.player.body.weight >= 250.0 => Some(Sport::Throws),
                    // His first spring is the year three before he graduates.
                    Some(Sport::Track) if last >= p.class_of - 3 => None,
                    x => x.filter(|s| !s.winter()),
                }
            };
            let winter = listed.filter(|s| s.winter());
            let kept = Sports::of(winter, spring);
            if p.stage == Stage::HighSchool && last < p.class_of - 3 {
                return look_again(kept, &p.player, seed);
            }
            kept
        })
        .collect();
    for (p, s) in w.people.iter_mut().zip(decided) {
        p.sports = s;
    }
    // An athlete you talked into coming out keeps the sport he came from.
    let came: Vec<(u32, Sport)> = w
        .scouting
        .own
        .athletes
        .iter()
        .filter_map(|t| {
            let s = crate::world::scouting::own::SPORTS.iter().find(|x| x.0 == t.sport)?.3?;
            Some((t.id?, s))
        })
        .collect();
    for (id, s) in came {
        if let Some(i) = w.person_at(id)
            && w.people[i].stage == Stage::HighSchool
            && !(s == Sport::Baseball && w.people[i].sports.plays(Sport::Track))
        {
            w.people[i].sports = w.people[i].sports.with(s);
        }
    }
}

/// The other sport the game listed for a boy before it was kept, read from
/// his body every time (for old files only).
fn listed_before(p: &Player) -> Option<Sport> {
    let u = super::offseason::hash01(p.id, 0x5907);
    if u > 0.42 || p.position.is_specialist() && u > 0.2 {
        return None;
    }
    let a = &p.attributes;
    let (h, wt) = (p.body.height, p.body.weight);
    let pick = super::offseason::hash01(p.id, 0x5908);
    Some(if a.get(Attr::Speed) >= 70.0 && pick < 0.7 {
        Sport::Track
    } else if h >= 74.0 && a.get(Attr::Agility) >= 55.0 && wt < 240.0 && pick < 0.75 {
        Sport::Basketball
    } else if wt >= 190.0 && a.get(Attr::Strength) >= 55.0 && pick < 0.6 {
        Sport::Wrestling
    } else if wt >= 260.0 {
        Sport::Track
    } else {
        Sport::Baseball
    })
}
