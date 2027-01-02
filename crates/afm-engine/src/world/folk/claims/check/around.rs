//! A typed fact said to anyone who is no player or recruit of yours: your
//! staff, your boss, a booster, an agent, another club's GM, a coach
//! elsewhere, a high school coach, a parent, a reporter (talks that weigh
//! what you say, lane WA5, `docs/design/talk-arguments.md`). Before it
//! every fact said to one of them read unknown, so "we won nine games" and
//! a made-up title counted the same: for nothing.
//!
//! What each of them can check is where he stands. The public record (your
//! results, a man's season, his play, his trouble with the law) anyone in
//! football knows. The man he speaks for or coaches he knows himself: an
//! agent his client's market and deal, a coach his own suitors and pay.
//! What goes on inside your building only the people in it see, and the
//! phone calls you got nobody but you: those rest on his trust in you, and
//! a false one is a lie he finds out about later.
//!
//! "Your" to a man with a team of his own is his team. When the words don't
//! say whose, a fact true of either is true, and one true of neither reads
//! unknown: never a lie he caught on a guess.
//!
//! Every size here is proposed, not confirmed.

use super::recruit;
use super::roster::{self, has};
use crate::world::Stage;
use crate::world::World;
use crate::world::folk::claims::team_of;
use crate::world::folk::claims::truth::{Lie, Stated, Truth, file_lie, is_standing, your_player};
use crate::world::folk::persona::negotiate::{self, Facet};
use crate::world::folk::persona::talk::leverage;
use crate::world::folk::persona::wants::Kind;
use crate::world::folk::persona::{Them, club, makeup};
use crate::world::folk::scene::Scene;
use crate::world::folk::{Team, person};

/// Pay said within this share of the real number is true ("you make
/// 800,000" of 780,000).
pub const PAY_SLACK: f64 = 0.10;

/// How long after you said it he finds out that a thing he took your word
/// for wasn't so: football talks, and it reaches him.
pub const FINDS_OUT: i32 = 45;

/// What checking a fact found, and whether he can check it himself as you
/// say it (else it rests on his trust in you).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Found {
    pub truth: Truth,
    pub knows: bool,
}

impl Found {
    const UNKNOWN: Found = Found { truth: Truth::Unknown, knows: true };

    fn known(t: Option<Truth>) -> Found {
        t.map_or(Found::UNKNOWN, |truth| Found { truth, knows: true })
    }
}

/// Facts anyone in football can look up.
fn public(kind: &str) -> bool {
    matches!(kind, "stat" | "off_field" | "depth_rank" | "role" | "snaps_share" | "touches" | "ranking")
}

/// Whose team the words name, to a man with a team of his own.
#[derive(Clone, Copy, PartialEq)]
enum Whose {
    Yours,
    His,
    Unsaid,
}

fn whose(v: &str) -> Whose {
    let t = recruit::tokens(v);
    let any = |words: &[&str]| t.iter().any(|x| words.contains(&x.as_str()));
    if any(&["we", "we're", "we've", "our", "ours", "us", "my", "me", "mine", "i", "i've", "i'm"]) {
        Whose::Yours
    } else if any(&["your", "you", "you're", "you've", "yours", "his", "their"]) {
        Whose::His
    } else {
        Whose::Unsaid
    }
}

/// The team he works for, when it isn't yours.
fn own_team(w: &World, him: Them, seat: Team) -> Option<Team> {
    match him {
        Them::Coach(c) => makeup::coach_team(w, c),
        Them::Cast(r, _) => Some(r.team),
        _ => None,
    }
    .filter(|&t| t != seat)
}

/// Checks one fact said to `him`.
pub fn read(w: &World, s: &Scene, him: Them, st: &Stated) -> Found {
    let Some(seat) = Team::seat(w) else { return Found::UNKNOWN };
    // Where your player will stand is a promise, whoever hears it for him.
    if your_player(w, s).is_some_and(|id| is_standing(st, id)) {
        return Found { truth: Truth::Later, knows: true };
    }
    let kind = makeup::kind(w, him);
    let v = st.value.to_lowercase();
    // Your NFL club's draft picks are on the league's books, whoever hears
    // it: "we have 0 picks in 2026" read unknown, so his own general manager
    // never said so (Cain 2027-01-02).
    if let Team::Nfl(t) = seat
        && (own_team(w, him, seat).is_none() || whose(&v) == Whose::Yours)
        && let Some(truth) = club::claim(w, t, &v)
    {
        return Found { truth, knows: true };
    }
    // The man he speaks for or the call is about, whom a fact that names
    // nobody can be about.
    let subject = match him {
        Them::Kin(id, _) => Some(id),
        _ => negotiate::subject(w, negotiate::facet(w, s)),
    };
    // A man of either team the words name outright, whom the talk's people
    // don't list ("five clubs called about Segraves"), before the man the
    // talk is about.
    let st = &match st.about {
        None if !matches!(st.kind.as_str(), "record" | "young_players") => {
            Stated { about: named(w, [Some(seat), own_team(w, him, seat)], &v), ..st.clone() }
        }
        _ => st.clone(),
    };
    // His own man: a client, a son.
    let speaks_for = matches!(him, Them::Agent(_) | Them::Kin(..));
    match st.kind.as_str() {
        "interest" => return interest(w, s, him, kind, st, &v),
        "money" | "nil_amount" => return Found::known(pay(w, him, kind, st.about.or(subject), &v)),
        "record" | "young_players" => return Found::known(team_fact(w, him, seat, st, &v)),
        "stat" if st.about.is_none() && (subject.is_none() || roster::team_words(&v)) => {
            return Found::known(team_fact(w, him, seat, st, &v));
        }
        _ => {}
    }
    let Some(i) = st.about.or(subject).and_then(|id| person(w, id)) else { return Found::UNKNOWN };
    let p = &w.people[i];
    // A recruit you talk about: the public services, and what your staff
    // and his own coach know of his offers.
    if p.stage == Stage::HighSchool && team_of(w, i) != Some(seat) {
        let Team::College(j) = seat else { return Found::UNKNOWN };
        let his = matches!(kind, Kind::Staff | Kind::HsCoach | Kind::Circle);
        return match recruit::about(w, i, j, &st.kind, &v) {
            Some(truth) => Found { truth, knows: his || public(&st.kind) },
            None => Found::UNKNOWN,
        };
    }
    // A pro without a club is read on his last seasons, as yours would be.
    let Some(team) = team_of(w, i).or(p.pro.as_ref().map(|_| seat)) else { return Found::UNKNOWN };
    let about = Stated { about: Some(p.player.id), ..st.clone() };
    let truth = if team == seat {
        match team_of(w, i) {
            Some(_) => roster::of_team(w, seat, None, &about),
            None if st.kind == "stat" => roster::stat(w, seat, p.player.id, &v).unwrap_or(Truth::Unknown),
            None => Truth::Unknown,
        }
    } else if matches!(st.kind.as_str(), "stat" | "off_field" | "injury" | "status") {
        // Another team's man: what his team's own talks would check, never
        // your games' snaps.
        roster::of_team(w, team, None, &about)
    } else {
        Truth::Unknown
    };
    let inside = team == seat && matches!(kind, Kind::Staff | Kind::Boss | Kind::Compliance);
    let his_own = speaks_for && subject == Some(p.player.id) || own_team(w, him, seat) == Some(team);
    Found { truth, knows: inside || his_own || public(&st.kind) }
}

/// The one man on these teams whose full name is in the words.
fn named(w: &World, teams: [Option<Team>; 2], v: &str) -> Option<u32> {
    let men = teams.into_iter().flatten().flat_map(|t| t.roster(w)).filter(|&i| {
        let name = w.people[i].name.to_lowercase();
        !name.is_empty() && v.contains(&name)
    });
    let mut ids: Vec<u32> = men.map(|i| w.people[i].player.id).collect();
    ids.sort_unstable();
    ids.dedup();
    if let [one] = ids[..] { Some(one) } else { None }
}

/// A fact about a team, yours or his: its record, titles, picks and class,
/// its season line, its young men.
fn team_fact(w: &World, him: Them, seat: Team, st: &Stated, v: &str) -> Option<Truth> {
    let of = |team: Team| {
        let t = match st.kind.as_str() {
            "stat" => super::team::line(w, team, coaches(w, him), v),
            // A coordinator's own side, when the words name none.
            "record" => {
                super::team::line(w, team, coaches(w, him), v).or_else(|| Some(roster::of_team(w, team, None, st)))
            }
            _ => Some(roster::of_team(w, team, None, st)),
        };
        t.filter(|t| *t != Truth::Unknown)
    };
    let Some(his) = own_team(w, him, seat) else { return of(seat) };
    match whose(v) {
        Whose::Yours => of(seat),
        Whose::His => of(his),
        Whose::Unsaid => [of(seat), of(his)].into_iter().flatten().find(|t| *t == Truth::True),
    }
}

/// The side of the ball a coordinator calls: true the offense.
fn coaches(w: &World, him: Them) -> Option<bool> {
    let Them::Coach(c) = him else { return None };
    w.coaches.get(c)?.job?.role.offense()
}

/// How much interest the words claim.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Much {
    Nobody,
    Some,
    /// This many, or at most this many ("only one other club").
    Count(usize, bool),
}

fn much(v: &str) -> Much {
    let t = recruit::tokens(v);
    let nobody = ["nobody", "no one", "no other", "no team", "no club", "no school", "not a single", "isn't any"];
    if has(v, &nobody) || t.iter().any(|x| matches!(x.as_str(), "none" | "zero")) {
        return Much::Nobody;
    }
    match recruit::count_in(&t) {
        Some(n) if n >= 1.0 => Much::Count(n as usize, has(v, &["only", "just"])),
        _ => Much::Some,
    }
}

impl Much {
    fn holds(self, real: usize) -> bool {
        match self {
            Much::Nobody => real == 0,
            Much::Some => real > 0,
            Much::Count(n, true) => real <= n,
            Much::Count(n, false) => real >= n,
        }
    }
}

/// Who wants whom. An agent knows who has called on his client; a coach who
/// has called on him. Your own calls (another school after you, clubs asking
/// about your man) only you know, so they rest on his trust in you.
fn interest(w: &World, s: &Scene, him: Them, kind: Kind, st: &Stated, v: &str) -> Found {
    let m = much(v);
    let mine = whose(v) == Whose::Yours;
    match (kind, negotiate::facet(w, s)) {
        (_, Facet::Agent { client, .. }) if st.about.is_none_or(|a| a == w.people[client].player.id) => {
            let real = negotiate::leverage::other_bidders(w, client);
            Found::known(real.map(|n| recruit::truth(m.holds(n))))
        }
        (Kind::Gm, Facet::Gm { club, about }) => {
            let Some(i) = st.about.and_then(|a| person(w, a)).or(about) else { return Found::UNKNOWN };
            // His own man's market he knows; yours he has only your word
            // for.
            let his = team_of(w, i) == Some(Team::Nfl(club));
            match negotiate::leverage::buyers(w, club, i) {
                Some(n) => Found { truth: recruit::truth(m.holds(n)), knows: his },
                None => Found::UNKNOWN,
            }
        }
        // Said to your boss with nobody named, it is about you, whether the
        // reader kept the "me" or not ("two other schools have called").
        (Kind::Boss, _) if st.about.is_none() && whose(v) != Whose::His => {
            let Some(real) = after_you(w) else { return Found::UNKNOWN };
            Found { truth: recruit::truth(m.holds(real)), knows: false }
        }
        // "Nobody's looking to replace you" is about his job here, not who
        // would hire him.
        (Kind::Staff | Kind::OtherCoach | Kind::HsCoach, _) if v.contains("replac") => Found::UNKNOWN,
        (Kind::Staff | Kind::OtherCoach | Kind::HsCoach, _) if st.about.is_none() && !mine => {
            let Them::Coach(c) = him else { return Found::UNKNOWN };
            // Wanted: somebody would hire him. Cold: nobody would. Between
            // the two neither is a fact.
            let hot = leverage::market(w, c);
            Found::known(match (m, hot) {
                (Much::Nobody, Some("cold")) | (Much::Some, Some("wanted")) => Some(Truth::True),
                (Much::Nobody, Some("wanted")) | (Much::Some, Some("cold")) => Some(Truth::False),
                _ => None,
            })
        }
        _ => Found::UNKNOWN,
    }
}

/// The other teams with an offer on your table today.
fn after_you(w: &World) -> Option<usize> {
    let car = w.career.as_ref()?;
    let here = makeup::your_coach(w).and_then(|c| w.coaches[c].job).map(|j| j.employer);
    Some(car.market.offers.iter().filter(|o| Some(o.employer) != here && o.until >= w.today).count())
}

/// Words that put a number on what he makes now, not on what you'd pay.
const NOW_PAID: [&str; 11] = [
    "makes",
    "making",
    "earns",
    "earning",
    "his current",
    "his deal now",
    "is paid",
    "he's on",
    "is on",
    "right now",
    "currently",
];

/// Pay said as a fact: his own, or the deal of the man the talk is about.
fn pay(w: &World, him: Them, kind: Kind, about: Option<u32>, v: &str) -> Option<Truth> {
    let n = recruit::dollars(v)?;
    let real = match him {
        Them::Coach(c) if whose(v) == Whose::His => w.coaches.get(c)?.contract.as_ref()?.salary,
        _ if matches!(kind, Kind::Agent | Kind::Gm) => {
            // What he makes now, never what you'd pay him.
            let real = w.people[person(w, about?)?].pro.as_ref()?.contract.as_ref()?.apy();
            if !has(v, &NOW_PAID) {
                // "Eleven million a year" of his own man, as the ear often
                // keeps it: right, it is what he makes; else it may be a
                // number you'd pay, never a lie on a guess.
                return (whose(v) != Whose::Yours && paid(n, real)).then_some(Truth::True);
            }
            real
        }
        _ => return None,
    };
    Some(recruit::truth(paid(n, real)))
}

/// A number said for his pay is what he makes, near enough.
fn paid(n: f64, real: f64) -> bool {
    (n - real).abs() <= PAY_SLACK * real
}

/// Keeps a false thing said to a man who had to take your word for it: he
/// finds out in time, and it costs him what a broken word does
/// (`truth::check_lies`). Said again, it is the lie he already heard. An
/// agent or a man the world keeps no word for hears none.
pub(crate) fn keep_lie(w: &mut World, him: Them, fact: &Stated) {
    let Some(to) = him.promise_to() else { return };
    if w.folk.live.lies.iter().any(|l| !l.seen && l.to == to && l.fact.kind == fact.kind && l.fact.about == fact.about)
    {
        return;
    }
    let who = crate::world::folk::persona::talk::channels::name(w, him);
    let today = w.today;
    file_lie(
        w,
        Lie {
            to,
            fact: Stated { want: None, ..fact.clone() },
            said: today,
            sees: today.add(FINDS_OUT),
            seen: false,
            who,
            recruit: false,
        },
    );
}
