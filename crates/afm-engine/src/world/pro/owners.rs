//! NFL owners as people (logic lane L1, "NFL clubs never change owners"):
//! each club's controlling owner has an age, a family and a way he came to
//! the club, and the club changes hands the ways real ones do. He dies at
//! the life table's rate for a wealthy man and the club goes to the heir in
//! the building (the Maras, the Hunts, Gayle Benson), or with no heir to an
//! estate that sells it (Jack Kent Cooke, Ralph Wilson, Pat Bowlen's
//! trust); an old owner steps aside for his heir; an owner sells (Snyder,
//! Richardson, Weaver). A new owner did not hire the general manager or the
//! head coach he finds: a buyer starts with little trust in them and gives
//! them no grace, so many clubs sweep both within two Black Mondays (the
//! Browns 2012, the Jaguars 2013, the Commanders 2024); an heir does so by
//! how much he means to run things himself. The Packers have no owner: the
//! board elects a president, who retires at 70.
//!
//! One writer, `take_over`, changes everything an owner is: the public
//! record on the club's books (`finance::nfl::Club`, his name, age, since,
//! how he came and his heir), his hidden traits (`office::Owner`) and the
//! league table's owner rating (`league::Team::owner`).
//!
//! Real record 1995-2025 (Claude's count from memory of the clubs' own
//! histories, proposed, not confirmed): about 16 controlling sales, 5 of
//! them by an estate; about 20 controlling owners died, 15 of them followed
//! by family; a handful of living handovers to family. Every size here is
//! proposed, not confirmed until a world measures it.

use crate::calendar::{Date, Level, Loudness};
use crate::rng::{Rng, clamp};
use crate::world::World;
use crate::world::ethnicity::Ethnicity;
use crate::world::finance::{dollars, draw, story};
use crate::world::franchise;

/// How a controlling owner came to his club.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Came {
    /// He held it before the world began, or founded it.
    #[default]
    Held,
    /// He bought control.
    Bought,
    /// It came to him from family, at a death or a handover.
    Inherited,
    /// A trustee runs it for an estate until it sells.
    Estate,
    /// Elected by a board (the Packers' president).
    Elected,
}

/// The family member in line to take control.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct Kin {
    pub name: String,
    pub she: bool,
    pub born: i32,
    /// His wife (or her husband), not a child.
    pub spouse: bool,
}

/// The Packers' index: owned by their shareholders, run by an elected
/// president.
pub const PACKERS: usize = 11;
/// The Packers' president retires at this age (their bylaws; Mark Murphy
/// stepped down at 70 in 2025).
pub const PACKERS_RETIRE: i32 = 70;
/// Owners die at this share of the life table's rate: the richest 1% of
/// American men live about 7 years longer than the average man from 40
/// (Chetty and others, JAMA 2016: 87.3 years), which on a death rate that
/// doubles every 7.4 years is about half the rate. Owners of NFL clubs are
/// richer still; 0.55 kept the world's deaths near the real 1995-2025
/// count of about 0.7 a year (`tests::nfl_owners`).
pub const WEALTHY: f64 = 0.55;
/// Chance an owner has an heir in the building: at the world's start, for
/// a buyer (Pegula, Khan, Kroenke, Wilf; not Bisciotti or Ross), and for
/// a family owner's own children. About one controlling owner's death in
/// four left no heir to run the club (Cooke, Wilson, Allen, Bowlen).
pub const HEIR_START: f64 = 0.7;
pub const HEIR_BUYER: f64 = 0.6;
pub const HEIR_FAMILY: f64 = 0.75;
/// Of heirs, the share who are his wife rather than a child (Gayle Benson,
/// Janice McNair, Martha Ford: about 3 of 17 family successions).
pub const HEIR_SPOUSE: f64 = 0.2;
/// A child heir who is a daughter (Amy Adams Strunk, Sheila Ford Hamp,
/// Carlie Irsay-Gordon).
pub const HEIR_DAUGHTER: f64 = 0.3;
/// Each May an estate sells with this chance (Wilson's the same year,
/// Hess's a year on, Cooke's two, Bowlen's three).
pub const ESTATE_SALE: f64 = 0.5;
/// A living owner's yearly chance to sell control (about 11 living sales
/// in 31 years), times `SALE_HEIR` with an heir in the building and
/// `SALE_NO_HEIR` without; none in his first four years.
pub const SALE_BASE: f64 = 0.02;
pub const SALE_HEIR: f64 = 0.6;
pub const SALE_NO_HEIR: f64 = 1.8;
/// An owner past 70 with an heir hands control over with this chance a
/// year for each year past 70 (Robert Irsay's stroke, the Bidwills, the
/// Hunts).
pub const STEP_ASIDE: f64 = 0.002;
/// An heir's hidden traits sit this far toward his parent's (the Rooneys
/// and Maras run it the family way; Mark Davis is not Al).
pub const HEIR_LIKE_PARENT: f64 = 0.5;
/// A buyer's trust in the general manager he finds (a new GM starts at
/// 0.7): he did not pick him, and fades toward neutral from here.
pub const INHERITED_TRUST: f64 = 0.25;
/// What a buyer adds to his Black Monday read of a head coach he found, in
/// his first two seasons, and the grace he takes away (`not_his`).
pub const NOT_HIS: f64 = 0.15;

fn rng_for(w: &World, salt: u32, t: usize, year: i32) -> Rng {
    Rng::new(w.options.seed ^ salt ^ (year as u32) << 6 ^ t as u32)
}

/// How hard a new owner treats the men he found, 0-1: a buyer fully, an
/// heir by how much he means to run things (his meddling), a trustee or a
/// board not at all.
pub fn sweep(came: Came, meddling: f64) -> f64 {
    match came {
        Came::Bought => 1.0,
        Came::Inherited => clamp(meddling, 0.0, 1.0),
        Came::Held | Came::Estate | Came::Elected => 0.0,
    }
}

/// How far club `t`'s owner treats a head coach whose first season in the
/// job is `first` as not his own man in season `season`: only in the
/// owner's first two seasons, only for a coach hired before he took over.
pub fn not_his(w: &World, t: usize, season: i32, first: i32) -> f64 {
    let Some(c) = w.finance.nfl.get(t) else { return 0.0 };
    if season - c.owner_since > 1 || first > c.owner_since {
        return 0.0;
    }
    let meddling = w.clubs.get(t).map_or(0.0, |cl| cl.office.owner.meddling);
    sweep(c.owner_came, meddling)
}

/// A family member in line, or none: a child about 30 years younger, or
/// his wife about his age.
pub(crate) fn draw_heir(rng: &mut Rng, share: f64, owner: &str, born: i32, she: bool) -> Option<Kin> {
    if !rng.chance(share) {
        return None;
    }
    let spouse = rng.chance(HEIR_SPOUSE);
    let (kin_she, kin_born) =
        if spouse { (!she, born + rng.int(-2, 8)) } else { (rng.chance(HEIR_DAUGHTER), born + rng.int(26, 36)) };
    let first = crate::world::folk::cast::person_name(Ethnicity::White, kin_born, kin_she, rng);
    let first = first.split_whitespace().next().unwrap_or("Pat").to_string();
    let surname = owner.rsplit(' ').next().unwrap_or("").to_string();
    Some(Kin { name: format!("{first} {surname}"), she: kin_she, born: kin_born, spouse })
}

/// How a club's first owner came and his heir, once his age is on the
/// books (the world's start): the Packers' president is elected and has no
/// heir; any other owner held the club, with an heir at `HEIR_START`.
pub(crate) fn start(w: &mut World, t: usize) {
    let Some(c) = w.finance.nfl.get(t) else { return };
    let mut rng = rng_for(w, 0x0A4E_F111, t, 0);
    let packers = t == PACKERS;
    let heir = if packers { None } else { draw_heir(&mut rng, HEIR_START, &c.owner_name, c.owner_born, false) };
    let c = &mut w.finance.nfl[t];
    c.owner_came = if packers { Came::Elected } else { Came::Held };
    c.heir = heir;
}

/// Older world files: an owner's age (48-76 today) where the books lack
/// it, then how he came and his heir.
pub(crate) fn fill(w: &mut World) {
    let year = w.year;
    for t in 0..w.finance.nfl.len() {
        if w.finance.nfl[t].owner_born != 0 {
            continue;
        }
        let mut rng = rng_for(w, 0x0A4E_B044, t, 0);
        w.finance.nfl[t].owner_born = year - rng.int(48, 76);
        start(w, t);
    }
}

/// Every day: an owner may die (the life table at his age and sex, times
/// `WEALTHY`). The club passes at once to his heir, or to an estate that
/// sells it at a later May meeting; the Packers' board elects a new
/// president.
pub(crate) fn day(w: &mut World, d: Date) {
    let year = d.year();
    for t in franchise::active_teams_in(w, w.year) {
        let Some(c) = w.finance.nfl.get(t) else { continue };
        if c.owner_born == 0 || c.owner_came == Came::Estate {
            continue;
        }
        let age = (year - c.owner_born) as f64;
        let q = crate::world::folk::your_people::death_chance(age, c.owner_she) * WEALTHY;
        if draw(w, 0x0DEA, (t as u64) << 32 ^ d.0 as u64, year) >= q / 365.0 {
            continue;
        }
        let next = if t == PACKERS {
            Next::Elected
        } else if c.heir.is_some() {
            Next::Heir
        } else {
            Next::Estate
        };
        take_over(w, t, next, Why::Died);
    }
}

/// The spring meeting (third Tuesday of May): estates sell, old owners
/// step aside for their heirs, living owners sell.
pub(crate) fn meeting(w: &mut World) {
    let year = w.year;
    for t in franchise::active_teams_in(w, year) {
        if t == PACKERS {
            continue;
        }
        let Some(c) = w.finance.nfl.get(t) else { continue };
        if c.moving.is_some() || c.owner_born == 0 {
            continue;
        }
        let age = year - c.owner_born;
        let tenure = year - c.owner_since;
        let r = draw(w, 0x5A1E, t as u64, year);
        if c.owner_came == Came::Estate {
            if r < ESTATE_SALE {
                take_over(w, t, Next::Buyer, Why::EstateSale);
            }
            continue;
        }
        let aside = if c.heir.is_some() { STEP_ASIDE * (age - 70).max(0) as f64 } else { 0.0 };
        let sale = if tenure >= 4 { SALE_BASE * if c.heir.is_some() { SALE_HEIR } else { SALE_NO_HEIR } } else { 0.0 };
        if r < aside {
            take_over(w, t, Next::Heir, Why::StepsAside);
        } else if r < aside + sale {
            take_over(w, t, Next::Buyer, Why::Sells);
        }
    }
}

/// The Packers' shareholders' meeting (July): a president at the age limit
/// retires and the board elects the next.
pub(crate) fn packers_board(w: &mut World) {
    let t = PACKERS;
    let Some(c) = w.finance.nfl.get(t) else { return };
    if c.owner_born != 0 && w.year - c.owner_born >= PACKERS_RETIRE && franchise::active_in(w, t, w.year) {
        take_over(w, t, Next::Elected, Why::Retires);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Next {
    Heir,
    Buyer,
    Estate,
    Elected,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Why {
    Died,
    StepsAside,
    Sells,
    EstateSale,
    Retires,
}

/// The one place a club changes hands: the public record, the hidden
/// traits, the league table's owner rating, his trust in the GM he finds
/// and the news.
pub(crate) fn take_over(w: &mut World, t: usize, next: Next, why: Why) {
    let year = w.year;
    let today_year = w.today.year();
    let mut rng = rng_for(w, 0x0A4E_0000 ^ ((w.today.0 as u32) << 12), t, year);
    let c = &w.finance.nfl[t];
    let old = c.owner_name.clone();
    let old_since = c.owner_since;
    let old_age = today_year - c.owner_born;
    let old_she = c.owner_she;
    let heir = c.heir.clone();
    let old_traits = w.clubs.get(t).map(|cl| cl.office.owner.clone()).unwrap_or_default();
    let mut eth_kept = c.owner_eth;
    let (name, she, born, came) = match next {
        Next::Heir => {
            let k = heir.clone().unwrap_or_default();
            (k.name, k.she, k.born, Came::Inherited)
        }
        Next::Buyer => {
            let eth = if rng.chance(0.12) {
                use crate::world::ethnicity::ASIAN_SPLIT;
                let [e, se, so] = ASIAN_SPLIT;
                rng.weighted(&[(Ethnicity::EastAsian, e), (Ethnicity::SoutheastAsian, se), (Ethnicity::SouthAsian, so)])
            } else {
                Ethnicity::White
            };
            let born = year - rng.int(45, 70);
            eth_kept = (eth != Ethnicity::White).then_some(eth);
            (crate::world::names::person_name(eth, born, &mut rng), false, born, Came::Bought)
        }
        Next::Estate | Next::Elected => {
            eth_kept = None;
            let she = rng.chance(0.25);
            let born = year - rng.int(50, 64);
            (crate::world::folk::cast::person_name(Ethnicity::White, born, she, &mut rng), she, born, Came::Estate)
        }
    };
    let came = if next == Next::Elected { Came::Elected } else { came };
    // His hidden traits: a buyer's and a board's choice are his own, an
    // heir's lean toward his parent's, a trustee's are a caretaker's.
    let fresh = super::office::new_owner(&mut rng);
    let mut o = match came {
        Came::Inherited => {
            let k = HEIR_LIKE_PARENT;
            let mix = |a: f64, b: f64| k * a + (1.0 - k) * b;
            super::office::Owner {
                meddling: mix(old_traits.meddling, fresh.meddling),
                cash_will: mix(old_traits.cash_will, fresh.cash_will),
                patience: mix(old_traits.patience, fresh.patience),
                pr: mix(old_traits.pr, fresh.pr),
                draft_override: mix(old_traits.draft_override, fresh.draft_override),
                ..fresh
            }
        }
        Came::Estate => super::office::Owner {
            meddling: 0.3 * fresh.meddling,
            pr: 0.5 * fresh.pr,
            draft_override: 0.0,
            cash_will: old_traits.cash_will,
            ..fresh
        },
        _ => fresh,
    };
    o.pet = None;
    // He did not hire the GM he finds: a buyer starts low, an heir by how
    // much he means to run things, a trustee or a board where it stood.
    let s = sweep(came, o.meddling);
    o.trust = old_traits.trust + s * (INHERITED_TRUST - old_traits.trust);
    // The league table's owner rating (spending; his patience with the coach is `patience` above)
    // is his too: a family's leans toward the parent's, a trustee keeps it.
    let rating = crate::league::new_staff_rating(&mut rng);
    if let Some(team) = w.nfl.get_mut(t) {
        team.owner = match came {
            Came::Inherited => HEIR_LIKE_PARENT * team.owner + (1.0 - HEIR_LIKE_PARENT) * rating,
            Came::Estate => team.owner,
            _ => rating,
        };
    }
    let new_heir = match came {
        Came::Bought => draw_heir(&mut rng, HEIR_BUYER, &name, born, she),
        Came::Inherited => draw_heir(&mut rng, HEIR_FAMILY, &name, born, she),
        Came::Held | Came::Estate | Came::Elected => None,
    };
    if let Some(cl) = w.clubs.get_mut(t) {
        if came == Came::Bought {
            cl.office.power = super::office::draw_power(&mut rng, &o);
        }
        cl.office.owner = o;
    }
    let price = w.finance.nfl[t].value as f64 * rng.range(1.02, 1.3);
    let c = &mut w.finance.nfl[t];
    c.owner_name = name.clone();
    c.owner_since = year;
    c.owner_born = born;
    c.owner_she = she;
    c.owner_eth = eth_kept;
    c.owner_came = came;
    // The estate keeps the dead owner's heir-less line; a living seller's
    // family leaves with him.
    c.heir = new_heir;
    if came == Came::Bought {
        c.amenities = clamp(c.amenities as f64 + rng.normal(0.08, 0.15), 0.05, 1.0) as f32;
        c.family = clamp(rng.normal(0.55, 0.2), 0.0, 1.0) as f32;
    }
    let team = w.nfl[t].name;
    let since = if old_since < year { format!(", the {team}' owner since {old_since},") } else { String::new() };
    let (his, he) = if old_she { ("her", "She") } else { ("his", "He") };
    let kin = |k: &Option<Kin>| -> String {
        let who = match k {
            Some(k) if k.spouse => {
                if k.she {
                    "wife"
                } else {
                    "husband"
                }
            }
            Some(k) if k.she => "daughter",
            _ => "son",
        };
        format!("{his} {who}")
    };
    let (text, loud) = match (why, next) {
        (Why::Died, Next::Heir) => (
            format!("{old}{since} dies at {old_age}. Control of the club passes to {} {name}.", kin(&heir)),
            Loudness::Big,
        ),
        (Why::Died, Next::Estate) => (
            format!(
                "{old}{since} dies at {old_age} with no heir to run the club. {he} leaves the {team} to {his} estate, with {name} as trustee, until it is sold."
            ),
            Loudness::Big,
        ),
        (Why::Died, _) => (
            format!("Packers president {old} dies at {old_age}. The board elects {name} to succeed him."),
            Loudness::Medium,
        ),
        (Why::StepsAside, _) => {
            (format!("{old}, {old_age}, hands control of the {team} to {} {name}.", kin(&heir)), Loudness::Medium)
        }
        (Why::Sells, _) => (
            format!(
                "The owners approve the sale of the {team}: {name} buys the club from {old} for {}.",
                dollars(price)
            ),
            Loudness::Big,
        ),
        (Why::EstateSale, _) => (
            format!(
                "The owners approve the sale of the {team}: {name} buys the club from the estate for {}.",
                dollars(price)
            ),
            Loudness::Big,
        ),
        (Why::Retires, _) => (
            format!("Packers president {old} retires at {old_age}, the age limit. The board elects {name}."),
            Loudness::Medium,
        ),
    };
    let e = story(w, Level::Nfl, loud, text).team(t);
    crate::world::finance::post(w, e);
}
