//! Who speaks for a player's pay (Cain, 2026-12-25: "Frankly a player
//! asking for a new deal straight up to a coach is unheard of", "same goes
//! for ncaa").
//!
//! A player's wants are his own, and money is one of them: it moves how he
//! takes what you say and what he decides. But he never brings his deal, a
//! new one or a teammate's up with his coach. His agent calls the front
//! office; a college or high school player's family does it for him, the
//! people the world has beside him. When you ask, he tells you what he wants
//! (Cain 2027-01-02: "if I ask a player something, they just tell me") and
//! that they do the talking. What they ask for reaches
//! you as a report, and the yes or no is yours (`coming::Come::Pay`).
//!
//! Recruits and transfers weighing your offer do talk money with your
//! staff (the recruit negotiation design): nothing here touches them. Nor
//! a man on a call about his contract, who is there to talk about it.

use super::Them;
use super::knows::Topic;
use super::makeup;
use super::talk::direction::Subject;
use super::talk::store;
use super::wants::{Kind, WantKind};
use crate::world::World;
use crate::world::folk;
use crate::world::folk::scene::{Kind as SceneKind, Scene};
use crate::world::folk::talks;
use crate::world::pro::reopen;

/// Whether a want is about his pay. A player's security with his coach is
/// his place on the team ([`PLACE`]): the years and guarantees are his
/// agent's side of it.
pub fn is_pay(k: WantKind) -> bool {
    k == WantKind::Money
}

/// What security is to a player when his coach reads it or asks.
pub const PLACE: &str = "a place here that lasts";

/// Who speaks for a player's pay: his agent when he has one, his family
/// while he is in school, and only a pro with no agent himself.
pub fn speaker(w: &World, i: usize) -> Them {
    let p = &w.people[i];
    let id = p.player.id;
    match p.pro.as_ref() {
        Some(_) => super::negotiate::agent_of(w, i).map_or(Them::Player(id), Them::Agent),
        None => Them::Kin(id, 0),
    }
}

/// Whether this is a player who keeps his pay out of his talks with you.
pub fn keeps_quiet(w: &World, s: Option<&Scene>, him: Them) -> bool {
    matches!(him, Them::Player(_))
        && s.is_none_or(|s| s.kind != SceneKind::Negotiation)
        && matches!(makeup::kind(w, him), Kind::Player | Kind::Prospect)
}

/// Whether you put his pay on the table in this talk: a talk you called
/// about it, a question about it, or you took the talk there.
pub fn you_opened(w: &World, s: &Scene) -> bool {
    let called =
        s.kind == SceneKind::OneOnOne && !s.his_ask && talks::Topic::of(s.b).subject() == talks::Subject::Money;
    called
        || store::open(w, s.id).is_some_and(|o| {
            o.direction.now == Some(Subject::Money)
                || o.questions.iter().any(|q| matches!(q.0, Topic::Money | Topic::Nil))
        })
}

/// Whether his pay may show as something he is after in this talk: only
/// once you opened it, and never while the rules hold his deal shut.
pub fn shows(w: &World, s: &Scene, him: Them) -> bool {
    !keeps_quiet(w, Some(s), him) || you_opened(w, s) && barred(w, him).is_none()
}

/// The season his rookie deal is held shut through, if it is.
pub fn barred(w: &World, him: Them) -> Option<i32> {
    makeup::index(w, him).and_then(|i| reopen::barred_man(w, i))
}

/// How he lives with it, for his card: whose business his pay is, and the
/// rule that shuts his deal while it does.
pub fn card(w: &World, him: Them) -> Option<String> {
    let i = makeup::index(w, him)?;
    let (whose, to) = match speaker(w, i) {
        Them::Agent(_) => ("your agent's business with the front office", "your agent"),
        Them::Kin(..) => ("your family's business with the people who run the program's money", "your family"),
        _ => ("business for the front office", "the front office"),
    };
    let mut out = format!(
        "Your pay is {whose}, never yours with the coach: you don't bring up your deal, a new one, what you make or what a teammate makes. If he asks you about it himself, you say what you want, the number, and that {to} does the talking"
    );
    // His own answer, though: nobody else can say yes to less for him.
    if super::negotiate::pay_cut::cuttable(w, w.people[i].player.id).is_ok_and(|x| x.is_some()) {
        out.push_str(
            ". One thing about it is yours to answer: if he asks you to play for less, you say yes, no or what you'd need first yourself, and never send him to your family for it",
        );
    }
    if let Some(y) = barred(w, him) {
        out.push_str(&format!(
            ". The rules allow no new deal on your rookie contract before the {y} season is over: you know that, and nobody is asking for one"
        ));
    }
    Some(out)
}

/// Whether a player is on a team whose money you can speak for, so his
/// people can come to you with a request at all.
pub(super) fn can_ask(w: &World, i: usize) -> bool {
    match folk::Team::seat(w) {
        Some(folk::Team::Nfl(_)) => crate::world::front_office::nfl::negotiable(w, i).is_some(),
        Some(folk::Team::College(_)) => true,
        _ => false,
    }
}

/// A request about his pay as the front office, or the people who run the
/// program's money, report it to you: who called, what he makes, what
/// players like him get, and the teammate whose pay set it off.
pub(super) fn report(w: &World, i: usize, mate: Option<&str>) -> String {
    let p = &w.people[i];
    let name = &p.name;
    let bothers = mate.map_or_else(String::new, |m| format!(" What {m} makes bothers him."));
    match speaker(w, i) {
        Them::Kin(..) => format!("{name}'s family called about his money. They want more for him here.{bothers}"),
        Them::Agent(a) => format!(
            "{}, {name}'s agent, called the front office. He wants a new deal for him.{bothers}",
            w.market.agents[a].name
        ),
        _ => format!("{name} has no agent. He asked the front office about a new deal.{bothers}"),
    }
}

/// The numbers behind the request: what he makes and what players like him
/// get, as your people read it.
pub fn numbers(w: &World, i: usize) -> Option<String> {
    use super::terms::money_words;
    use crate::world::folk::claims::Reader;
    let id = w.people[i].player.id;
    let (paid, fair) = match w.people[i].pro.as_ref() {
        Some(_) => crate::world::people::pay_and_worth(w, i)?,
        None => {
            let r = Reader::new(w);
            (r.deal(id), r.going_rate(id)?)
        }
    };
    let paid = if paid < 1.0 { "nothing".to_string() } else { format!("about {} a year", money_words(paid)) };
    Some(format!("He makes {paid} here. Your people put players like him at about {} a year.", money_words(fair)))
}

/// What your people say about waiting: the front office on his contract,
/// the people who run the program's money on the year he is in. The word is
/// theirs, the yes or no is yours.
pub fn view(w: &World, i: usize) -> Option<String> {
    let p = &w.people[i];
    let Some(c) = p.pro.as_ref() else {
        let room = crate::world::front_office::college::money_room(w, p.player.id);
        return Some(match room {
            Some(x) if x >= 1_000.0 => format!(
                "There is about {} left to hand out this year. Nothing has to change now, but another school can offer him more once the portal opens.",
                super::terms::money_words(x)
            ),
            Some(_) => "There is nothing left to hand out this year without taking it from someone else. Another school can offer him more once the portal opens.".into(),
            None => "Nothing has to change now, but another school can offer him more once the portal opens.".into(),
        });
    };
    let k = c.contract.as_ref()?;
    let last = k.last_year();
    let mut out = if last < w.year {
        "His deal is up: do nothing and he reaches the market when the league year opens, unless you tag him."
            .to_string()
    } else if last == w.year {
        format!("His deal ends after the {last} season: do nothing and he can reach the market, or it takes a tag.")
    } else {
        format!(
            "He's signed through the {last} season, so you can wait. If he keeps playing like this, the price goes up."
        )
    };
    let age = p.age_on(w.today);
    if age >= 30 {
        out.push_str(&format!(" At {age}, the years at the end of a long deal are the risk."));
    }
    Some(out)
}
