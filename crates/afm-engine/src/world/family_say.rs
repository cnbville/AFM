//! A family's own view of his schools (thread "Let families disagree with
//! their son", 2026-12-23).
//!
//! A recruit's decision weighs two people: himself, by his own wants and his
//! own feel for each school, and his family (or the handler who decides), by
//! theirs. How much the family's word counts is `Family::word`, from who
//! decides, the home and the boy. Until this lane a family's wants were its
//! son's with a little money, home and school added, and it felt about every
//! school what he felt, so the two almost never put different schools first.
//!
//! What the family has that he doesn't: its own wants
//! (`background::own_wishes`), its own feel for a place and its people, the
//! program a parent played for or went to school at, a brother it wants
//! close by, and the coach a brother played for, whom it trusts or doesn't.
//!
//! Every size here is proposed, not confirmed.

use super::background::{Bloodline, Decider, Wants};
use super::folk::ties;
use super::season::{key_normal, key_uniform};
use super::{Person, Stage, World};

/// How far a family's feel for a school follows his: they saw the same
/// campus and the same people on the same day (a correlation).
const FEEL_SHARED: f64 = 0.4;
/// The program a father played for, in his family's eyes, in appeal points
/// (the team a boy grew up with is worth 0.18 to him, a brother he wants to
/// follow 0.15). Family who played there is one of the ties real recruits
/// follow (Mirabile and Witte).
const FATHER_PLAYED: f64 = 0.12;
/// A parent's old school, where neither played.
const PARENT_WENT: f64 = 0.06;
/// Two sons on one campus: one trip, one set of coaches they know.
const BROTHERS_TOGETHER: f64 = 0.12;
/// What a brother's trust in his head coach is worth to his family, a point
/// of trust from the usual 0.6: a coach who did right by one son at 0.9 is
/// worth 0.09 with the next, one who burned him at 0.3 costs the same.
const COACH_PAST: f64 = 0.3;
const COACH_PAST_MOST: f64 = 0.1;
/// How many families have a parent who went to an FBS or FCS school they
/// still pull for: a share at every home and more where there is money.
const WENT: [f64; 2] = [0.04, 0.2];
/// How far one side must put its school ahead for it to be a disagreement,
/// in appeal points (the signing's own line, `recruiting::STEERED_GAP`).
pub(crate) const SPLIT_GAP: f64 = 0.06;

/// Whose eyes his schools are read with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum View {
    /// The decision: both, by how much the family's word counts.
    Both,
    /// His alone.
    His,
    /// His family's alone.
    Theirs,
}

/// The wants a view reads his schools by.
pub(crate) fn wants(p: &Person, v: View) -> Wants {
    match v {
        View::Both => p.family.decider_wants,
        View::His => p.family.own_wants,
        View::Theirs => p.family.family_wants(),
    }
}

/// What his family brings to the read of any school, looked up once for him.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Side {
    id: u64,
    word: f64,
    /// The program a parent played for or went to, and what it is worth.
    past: Option<(usize, f64)>,
    /// A brother's program: what it is worth to the family beyond what it
    /// is to him (`utility_fit` reads his side of it).
    brother: Option<(usize, f64)>,
    /// The head coach a brother played for, and what the family makes of him.
    coach: Option<(u32, f64)>,
}

impl Side {
    pub(crate) fn of(w: &World, p: &Person) -> Side {
        let f = &p.family;
        let id = p.player.id;
        if !f.has_say() {
            return Side { id: id as u64, ..Default::default() };
        }
        // A handler has no old school or brother in it.
        if f.decider == Decider::Handler {
            return Side { id: id as u64, word: f.word as f64, ..Default::default() };
        }
        let past =
            f.past.map(|j| (usize::from(j), if f.bloodline == Bloodline::None { PARENT_WENT } else { FATHER_PLAYED }));
        let brother = f.older_brother_at.map(|j| (j, BROTHERS_TOGETHER - super::recruiting::brother_pull(f)));
        let coach = f.older_brother_at.and_then(|_| {
            w.folk
                .ties
                .of_id(id)
                .filter(|t| t.kind == ties::Kind::Family && t.b == id)
                .find_map(|t| super::folk::person(w, t.a))
                .map(|k| &w.people[k])
                .filter(|q| q.stage == Stage::College && q.trust_in != u32::MAX)
                .map(|q| {
                    let by = COACH_PAST * (q.trust as f64 - 0.6);
                    (q.trust_in, by.clamp(-COACH_PAST_MOST, COACH_PAST_MOST))
                })
        });
        Side { id: id as u64, word: f.word as f64, past, brother, coach }
    }

    /// His own feel for program `j`, in spreads.
    pub(crate) fn his_feel(&self, seed: u64, j: usize) -> f64 {
        key_normal(seed ^ 77 ^ j as u64, self.id)
    }

    /// His family's feel for program `j`, in spreads.
    pub(crate) fn their_feel(&self, seed: u64, j: usize) -> f64 {
        let his = self.his_feel(seed, j);
        if self.word <= 0.0 {
            return his;
        }
        FEEL_SHARED * his + (1.0 - FEEL_SHARED * FEEL_SHARED).sqrt() * key_normal(seed ^ 0xFA_4D ^ j as u64, self.id)
    }

    /// What the family's past is worth at program `j`, led by `head`.
    fn ties(&self, j: usize, head: Option<usize>) -> [f64; 3] {
        let at = |x: Option<(usize, f64)>| x.filter(|x| x.0 == j).map_or(0.0, |x| x.1);
        [at(self.past), at(self.brother), self.coach.filter(|c| head == Some(c.0 as usize)).map_or(0.0, |c| c.1)]
    }

    /// How much more program `j` (led by `head`) is worth to his family than
    /// to him before anyone's wants, in appeal points: its own feel and its
    /// past there. `sd` is a feel's spread.
    pub(crate) fn more(&self, seed: u64, j: usize, head: Option<usize>, sd: f64) -> f64 {
        if self.word <= 0.0 {
            return 0.0;
        }
        sd * (self.their_feel(seed, j) - self.his_feel(seed, j)) + self.ties(j, head).iter().sum::<f64>()
    }

    /// The feel for program `j` a view of it carries, in appeal points.
    pub(crate) fn feel(&self, seed: u64, j: usize, head: Option<usize>, sd: f64, v: View) -> f64 {
        let k = match v {
            View::Both => self.word,
            View::His => 0.0,
            View::Theirs => 1.0,
        };
        sd * self.his_feel(seed, j) + if k > 0.0 { k * self.more(seed, j, head, sd) } else { 0.0 }
    }
}

/// Why his family would rather have him somewhere else.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    Home,
    PlayingTime,
    Money,
    Development,
    Winning,
    Academics,
    /// A parent played or went to school there.
    Parent,
    /// His brother is there.
    Brother,
    /// The head coach a brother of his played for.
    Coach,
    /// They trust the people there more.
    People,
}

/// A family and its son who put different schools first.
#[derive(Clone, Copy, Debug)]
pub struct Split {
    /// The school he would pick himself.
    pub his: usize,
    /// The one his family would pick for him.
    pub theirs: usize,
    pub why: Why,
    /// The family's word alone decides it: the school his race puts first
    /// is theirs, not his.
    pub theirs_leads: bool,
}

/// Whether recruit `i` and his family put different schools first among the
/// ones that offered him today, and what makes the difference. None while
/// they agree, where either could live with the other's pick, once he has
/// signed, and for a man in the portal, who decides for himself.
pub fn split(w: &World, i: usize) -> Option<Split> {
    let p = w.people.get(i)?;
    if !p.family.has_say()
        || !matches!(p.stage, Stage::HighSchool | Stage::PrepSchool)
        || p.cal.signed.is_some()
        || p.cal.portal.is_some()
    {
        return None;
    }
    let schools = super::front_office::college::offered_by(w, i);
    if schools.len() < 2 {
        return None;
    }
    let first = |v: View| -> (usize, Vec<f64>) {
        let a = super::recruiting::appeals_by(w, i, &schools, v);
        let mut k = 0;
        for x in 1..a.len() {
            if a[x] > a[k] {
                k = x;
            }
        }
        (k, a)
    };
    let (h, his) = first(View::His);
    let (t, theirs) = first(View::Theirs);
    if h == t || theirs[t] - theirs[h] <= SPLIT_GAP || his[h] - his[t] <= SPLIT_GAP {
        return None;
    }
    let (both, _) = first(View::Both);
    let (a, b) = (schools[h], schools[t]);
    Some(Split { his: a, theirs: b, why: why(w, i, a, b), theirs_leads: both == t })
}

/// What moves his family from his school `a` to theirs, `b`: the part of
/// their read that differs most from his.
fn why(w: &World, i: usize, a: usize, b: usize) -> Why {
    let p = &w.people[i];
    let side = Side::of(w, p);
    let head = |j: usize| w.programs[j].head_coach;
    let (ta, tb) = (side.ties(a, head(a)), side.ties(b, head(b)));
    let parts = |v: View, j: usize| super::recruiting::parts_by(w, i, j, v);
    let (fa, fb, ha, hb) = (parts(View::Theirs, a), parts(View::Theirs, b), parts(View::His, a), parts(View::His, b));
    let d = |k: usize| (fb[k] - fa[k]) - (hb[k] - ha[k]);
    // The seventh part is everything else: his state and the team he grew up
    // with count by how much home does, and the feel and the past are
    // theirs.
    let past: f64 = (0..3).map(|k| tb[k] - ta[k]).sum();
    let seed = super::recruiting::feel_seed(w, p);
    let gap = |j: usize| super::recruiting::FEEL_SD * (side.their_feel(seed, j) - side.his_feel(seed, j));
    let people = gap(b) - gap(a);
    let list = [
        (Why::Home, d(0) + d(6) - past - people),
        (Why::PlayingTime, d(1)),
        (Why::Money, d(2)),
        (Why::Development, d(3)),
        (Why::Winning, d(4)),
        (Why::Academics, d(5)),
        (Why::Parent, tb[0] - ta[0]),
        (Why::Brother, tb[1] - ta[1]),
        (Why::Coach, tb[2] - ta[2]),
        (Why::People, people),
    ];
    let mut best = list[0];
    for x in &list[1..] {
        if x.1 > best.1 {
            best = *x;
        }
    }
    best.0
}

/// Who his family is in a sentence of his: "your family", or the handler.
fn who(p: &Person) -> &'static str {
    match p.family.decider {
        Decider::Handler => "the trainer close to your family",
        _ => "your family",
    }
}

impl Split {
    /// What draws his family to its school, in words that follow the name of
    /// it: "Kansas, for how close it is to home". `whose` is his brother's
    /// and his parents' owner: "your" in his mouth, "his" elsewhere.
    fn draw(&self, whose: &str) -> String {
        match self.why {
            Why::Home => "for how close it is to home".into(),
            Why::PlayingTime => "for how soon he'd play".into(),
            Why::Money => "for the money".into(),
            Why::Development => "for what it does for players' futures in football".into(),
            Why::Winning => "for how much it wins and its name".into(),
            Why::Academics => "for the degree".into(),
            Why::Parent => format!("because one of {whose} parents went there"),
            Why::Brother => format!("because {whose} brother is there"),
            Why::Coach => format!("because {whose} brother played for the head coach and the family trusts him"),
            Why::People => "because they trust the people there more".into(),
        }
    }

    /// The disagreement as he knows it, for his card.
    pub fn his_words(&self, w: &World, i: usize) -> String {
        let p = &w.people[i];
        let who = who(p);
        let last = match p.family.decider {
            Decider::Himself => "It's your call, and their word still counts with you",
            Decider::Handler => "He has a big say in it",
            _ => "They have the last word",
        };
        let handler = p.family.decider == Decider::Handler;
        format!(
            "You and {who} don't agree on where: you'd pick {}, {} would rather have you at {}, {}. {last}. You love \
             them and don't run them down; you say it when it fits, and never as a complaint about them",
            w.program_name(self.his),
            if handler { "he" } else { "they" },
            w.program_name(self.theirs),
            self.draw("your").replace("he'd", "you'd"),
        )
    }

    /// The disagreement as his family (or his handler) knows it, for the
    /// card of whoever speaks for him. `n` is his first name.
    pub fn their_words(&self, w: &World, i: usize, n: &str) -> String {
        let last = match w.people[i].family.decider {
            Decider::Himself => "It's his call, and he hears you",
            Decider::Handler => "You have a big say in it",
            _ => "You have the last word",
        };
        format!(
            "You and {n} don't agree on where: {n} would pick {}, you'd rather have him at {}, {}. {last}. You're on \
             his side all the same; you say it when it fits",
            w.program_name(self.his),
            w.program_name(self.theirs),
            self.draw("his").replace("they trust", "you trust").replace("the family trusts", "you trust"),
        )
    }

    /// The disagreement said out loud with no school named, by him or by
    /// whoever decides for him.
    pub fn said(&self, himself: bool) -> String {
        let x = self.plain();
        if himself {
            let x = x.replace("he'd", "I'd").replace("his brother", "my brother");
            format!("We don't all see it the same yet, though. My family would rather have me {x}.")
        } else {
            format!("He and I don't see it the same yet, though. I'd rather have him {x}.")
                .replace("they trust", "I trust")
        }
    }

    /// What his family wants more than he does, for your staff's file and
    /// the plain lines: no school named.
    pub fn plain(&self) -> &'static str {
        match self.why {
            Why::Home => "closer to home",
            Why::PlayingTime => "where he'd play sooner",
            Why::Money => "where the money is better",
            Why::Development => "where players get to the league",
            Why::Winning => "at a bigger winner",
            Why::Academics => "where the degree is worth more",
            Why::Parent => "at a parent's old school",
            Why::Brother => "with his brother",
            Why::Coach => "with a coach his brother played for",
            Why::People => "with a staff they trust more",
        }
    }
}

/// What the file says once somebody in the family has told you who decides.
pub fn file_words(w: &World, i: usize) -> Option<String> {
    let s = split(w, i)?;
    let handler = w.people[i].family.decider == Decider::Handler;
    Some(if handler {
        format!("They don't agree on where: the trainer wants him {}.", s.plain())
    } else {
        format!("He and his family don't agree on where: they want him {}.", s.plain())
    })
}

/// The program each new boy's parent went to, on keyed draws: a father who
/// played college or pro football played somewhere; some other parents went
/// to a school with a team they still follow. `local` is his state's
/// programs and `national` the country's, each with its fan base's pull.
pub(crate) fn draw_past(
    p: &mut Person,
    seed: u64,
    local: &[(usize, f64)],
    national: &[(usize, f64)],
    pick: impl Fn(&[(usize, f64)], f64) -> Option<usize>,
) {
    if !p.family.has_say() {
        return;
    }
    let id = p.player.id as u64;
    let u = |k: u64| key_uniform(seed ^ k, id);
    // How many went to a school like that, and how many of them near home.
    let (some, near) = match p.family.bloodline {
        Bloodline::NflPlayer => (1.0, 0.4),
        Bloodline::CollegePlayer => (1.0, 0.65),
        Bloodline::None => (WENT[0] + WENT[1] * p.bg.money, 0.8),
    };
    if u(0x57B1) >= some {
        return;
    }
    let list = if local.is_empty() || u(0x57B2) >= near { national } else { local };
    p.family.past = pick(list, u(0x57B3)).map(|t| u16::try_from(t).expect("a program index"));
}

/// A file from before families had wishes of their own: the high schoolers
/// who haven't settled anything yet get theirs. One who has committed or
/// signed, holds your offer or has told you what weighs at his home keeps
/// what he had.
pub(crate) fn after_load(w: &mut World) {
    let open = |w: &World, p: &Person| {
        !p.family.has_say()
            && matches!(p.stage, Stage::HighSchool | Stage::PrepSchool)
            && p.cal.commit.is_none()
            && p.cal.signed.is_none()
            && w.folk.pulls.of(p.player.id).next().is_none()
            && !super::front_office::college::offered_here(w, p.player.id)
    };
    let who: Vec<usize> = (0..w.people.len()).filter(|&i| open(w, &w.people[i])).collect();
    if who.is_empty() || !super::background::wishes_on() {
        return;
    }
    let seed = w.options.seed as u64;
    for &i in &who {
        let p = &mut w.people[i];
        let k = (key_uniform(seed ^ 0x57B0, p.player.id as u64) * u32::MAX as f64) as u32;
        super::background::own_wishes(&p.bg, &mut p.family, k);
        super::background::listens(&mut p.family, &p.player.personality);
    }
    w.draw_pasts(&who);
}
