//! The road out of a junior college (final college pass, piece 14).
//!
//! A junior college plays a man for two seasons (`eligibility::JUCO_SEASONS`)
//! and he can take three years over them: more than half of its first-years
//! sit one out. In real football about half of the men who finish go on to
//! a four-year school. 126 junior college programs have 3,632 former
//! players on four-year rosters: 1,431 in Division I, 1,414 in Division II,
//! 606 in the NAIA and 181 in Division III
//! (<https://www.pathley.ai/best/junior-college-mens-football>); 8.3% of FBS
//! and 8.0% of FCS players came from a two-year college (NCAA, 2020-21).
//!
//! What a man does each winter ([`Road`], read once a signing day):
//! - **A season left** ([`finished`] is no): he goes back for it unless a
//!   four-year school is worth more to him than his own. Before, his career
//!   ended two years after high school whether he had played both seasons
//!   or not: in February 2026 on seed 451 that was 4,358 of the 6,079 men
//!   two years or more out.
//! - **Both seasons played**: he takes the best place he is offered, and
//!   with none he keeps looking until June or his football is over.
//! - **A Division III place** costs him what it costs any student: there is
//!   no athletic scholarship, so only some can take it ([`pays_his_way`]).
//!   About one mover in twenty goes there in real football.

use super::coach::Group;
use super::data::Division;
use super::program::Program;
use super::season::key_uniform;
use super::{Person, World, eligibility, fortunes};
use crate::rng::clamp;
use crate::same::Same;

/// What a junior college man weighs an offer against.
pub(crate) struct Road {
    /// What going back to his junior college for the season he has left is
    /// worth to him, on the scale of a school's offer
    /// (`recruiting::run_signing_stage`); None once he has played both.
    pub back: Option<f64>,
    /// How sure he is of a place next winter, 0 to 1 ([`again`]).
    pub again: f64,
    /// Whether he could take a Division III place ([`pays_his_way`]).
    pub div3: bool,
}

impl Road {
    /// Whether he would take a place at `division` worth `u` to him.
    /// Going back for a season costs him `lost`, what he turns down with
    /// the offer (`recruiting::place_given_up`: a Division I scholarship),
    /// and it puts the `after` seasons he could still play after it at
    /// risk: the offer is sure, one next winter isn't.
    pub fn takes(&self, division: Division, u: f64, lost: f64, after: u32) -> bool {
        let at_risk = after as f64 * (1.0 - self.again) * u.max(0.0);
        self.could(division) && self.back.is_none_or(|b| u + at_risk > b - lost)
    }

    fn could(&self, division: Division) -> bool {
        self.div3 || division != Division::D3
    }

    /// How his road ends without a move up, by the levels of the schools
    /// that offered him.
    pub fn ended(&self, offers: impl Iterator<Item = Division>) -> &'static str {
        let (mut any, mut one_he_could) = (false, false);
        for d in offers {
            any = true;
            one_he_could |= self.could(d);
        }
        if any && !one_he_could { ONLY_DIV3 } else { "Never earned a move up from JUCO and left football." }
    }

    /// His line for the winter he turned down the four-year schools that
    /// offered him to go back to `school`; None when none he could have
    /// gone to did.
    pub fn went_back(&self, offers: impl Iterator<Item = Division>, age: u32, school: &str) -> Option<String> {
        let had = match offers.filter(|&d| self.could(d)).count() {
            0 => return None,
            1 => "an offer from a four-year school",
            _ => "offers from four-year schools",
        };
        Some(format!("At {age} he had {had} and went back to {school} for the season he had left there."))
    }
}

/// The ending of a man only Division III schools wanted, who couldn't take
/// their place (`wlog::rows` reads it).
pub(crate) const ONLY_DIV3: &str = "Only Division III schools had a place for him after JUCO. They give no athletic scholarships, his family didn't take on the cost, and he left football.";

/// How sure a man with a season left is of a place next winter, by the
/// `staffs` that have him within reach of one today ([`REACH`]), the one
/// that offers it among them: each may have none for him again
/// ([`GONE`]).
pub(crate) fn again(staffs: u32) -> f64 {
    1.0 - GONE.same_powi(staffs.max(1) as i32)
}

/// The chance that a staff with a place for him today has none for him a
/// winter later (proposed, not confirmed).
const GONE: f64 = 0.4;

/// How far down its board a staff's offers reach, in men for each place it
/// has at the position: most of the men above him choose another school
/// (proposed, not confirmed).
pub(crate) const REACH: f64 = 4.0;

/// Whether his junior college football is over: both of its seasons used,
/// the one just played counted.
pub(crate) fn finished(p: &Person) -> bool {
    !eligibility::juco_open(p)
}

/// Where his own staff has him among its men when he weighs going back, on
/// a recruiting board's scale (1 its first choice). His place shows in the
/// room itself; this is a man in the middle of a board (proposed, not
/// confirmed).
pub(crate) const STANDING: f64 = 0.6;

/// What the staff that has coached him since he arrived is worth to him, in
/// appeal points: the bond a recruiting staff builds (`fortunes::HC_BOND`,
/// `PC_BOND`), with all of the head coach's and his position coach's time.
pub(crate) fn own_staff(w: &World, p: &Person, prog: &Program) -> f64 {
    let hc = prog.head_coach.map_or(9.0, |c| fortunes::head_skill(w, c));
    let room = prog.position_coaches[Group::of(p.player.position) as usize];
    let pc = room.map_or(9.0, |c| w.coaches[c].measured().relationships);
    fortunes::HC_BOND * fortunes::bond_rate(hc) + fortunes::PC_BOND * fortunes::bond_rate(pc)
}

/// Whether he could take a Division III place: his family's money, and the
/// merit aid good grades bring there, have to carry a private college's
/// price, and he has to love the game enough to pay it, in both of the
/// years his degree still takes. One answer a man, whichever school asks.
/// Proposed, not confirmed: the chance for one year is the share of the
/// price covered times his love of the game over 20, about one in five for
/// a typical man, so about one in twenty for the two. The men these schools
/// want have better grades and more money than that.
pub(crate) fn pays_his_way(world_seed: u32, p: &Person) -> bool {
    let merit = MERIT * clamp(p.bg.gpa - 3.0, 0.0, 1.0);
    let covered = p.bg.money + merit * (1.0 - p.bg.money);
    let a_year = covered * p.player.personality.love_of_game / 20.0;
    key_uniform(world_seed as u64 ^ 0xD3_0FF, p.player.id as u64) < a_year * a_year
}

/// How much of what his family can't pay a 4.0 student's merit aid covers
/// at a Division III school (proposed, not confirmed).
const MERIT: f64 = 0.4;
