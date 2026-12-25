//! His real items a line can touch (section 5.2), in words for the ear's
//! card: his wants, what's on his mind from his fact sheet, his pride,
//! your promises to him, his close friends, his family, and what he told
//! you before. The ear must name one of these for a hit to count. A worry
//! you don't know is on the card too, since he feels it whether you know
//! or not; "Heard as" names it only once you know it (question 2).

use super::super::Them;
use super::super::ear::Item;
use super::super::wants::{Kind, Want, WantKind};
use crate::world::World;
use crate::world::folk::{self as folk, claims, talk_points as tp, ties};

/// The most fact sheet points the card lists. Proposed, not confirmed.
pub const MAX_POINTS: usize = 8;
/// The most friends the card lists. Proposed, not confirmed.
pub const MAX_FRIENDS: usize = 4;

/// A want in words.
pub fn want_words(k: WantKind) -> &'static str {
    match k {
        WantKind::Role => "his role: playing time, the job he sees for himself",
        WantKind::Money => "money: NIL, his pay",
        WantKind::Security => "security: a spot or a job that lasts",
        WantKind::Winning => "winning, and being somewhere that matters",
        WantKind::Place => "being close to home",
        WantKind::Development => "getting better, a path to the next level",
        WantKind::Academics => "his classes and his degree",
        WantKind::Name => "the program's name",
        WantKind::Loyalty => "loyalty to this team",
        WantKind::Family => "his family's good",
        WantKind::Friends => "his friends on the team",
        WantKind::Fee => "his fee",
        WantKind::Career => "his own next step",
        WantKind::Scheme => "his say in the scheme",
        WantKind::Club => "his club's plans",
        WantKind::Goals => "his goals for you",
        WantKind::Booster(_) => "what his money buys",
        WantKind::Kids => "his kids' futures",
        WantKind::Draft => "the draft",
        WantKind::Players => "his players coming with him",
        WantKind::Time => "time with you",
        WantKind::Scholarship => "a scholarship",
    }
}

/// A want in the words that fit who holds it, for the ear's card: a fact
/// is only tied to a want whose words it can be about. An athletic
/// director's money is the budget and a GM's club its roster and cap; as
/// "money: NIL, his pay" and "his club's plans" no fact said to them was
/// ever about it (talk arguments, `docs/design/talk-arguments.md`).
fn his_words(kind: Kind, k: WantKind) -> &'static str {
    match (kind, k) {
        // A man on your staff, support staff too, wants to keep his job
        // (talk direction lane TD11): a threat to it is about this want.
        (Kind::Staff, WantKind::Security) => "keeping his job, on a deal that lasts",
        (Kind::Staff | Kind::OtherCoach | Kind::HsCoach, WantKind::Money) => "his pay",
        (Kind::Boss, WantKind::Money) => "the budget: what the program costs and brings in",
        (Kind::Boss | Kind::Gm, WantKind::Winning) => "winning",
        (Kind::Gm, WantKind::Club) => "his club: its roster, its cap room, what a trade costs it and brings it",
        (Kind::Agent, WantKind::Money) => "his client's money: his pay, his guarantees, what the market bears",
        (Kind::Agent, WantKind::Security) => "his client's security: a spot on a roster that lasts",
        _ => want_words(k),
    }
}

/// Every item on his card, with its words, in a fixed order.
pub fn items(w: &World, him: Them, wants: &[Want]) -> Vec<(Item, String)> {
    let mut out = Vec::new();
    // The one across in her, his or their own words (`pronoun::of`).
    let p = crate::world::pronoun::of(w, him);
    // A candidate's wants as the job he's up for meets them (talk direction
    // item 12): "the offensive coordinator job", not "his own next step".
    let job = super::job::of_them(w, him);
    let kind = super::super::makeup::kind(w, him);
    for (k, x) in wants.iter().enumerate() {
        let met = if x.met { format!(" ({} {} it)", p.he(), p.has()) } else { String::new() };
        let words = job.as_ref().and_then(|j| j.after(x.kind, false)).unwrap_or_else(|| his_words(kind, x.kind).into());
        out.push((Item::Want(k as u8), format!("what {} {}: {}{met}", p.he(), want_verb(p), p.say(&words))));
    }
    out.push((Item::Life, life_words(w, him)));
    let Them::Player(id) = him else {
        // A coach on your ground or a recruit's family: what is between
        // you, from the one memory (Ground, GR62).
        if let Some(s) = crate::world::ground::card::talk_standing(w, him) {
            out.push((Item::HisWord, format!("where you stand with {}: {s}", p.him())));
        }
        for (d, m) in crate::world::ground::card::talk_lines(w, him) {
            out.push((
                Item::HisWord,
                format!("a moment {} keep{} ({}): \"{m}\"", p.he(), p.s(), claims::words::date_words(d)),
            ));
        }
        // Someone you're seeing remembers what you did (coach life lane
        // CL3: lane CL2's memory, read here first).
        if let Some(x) = crate::world::folk::dating::her_of(w, him) {
            for (d, m) in crate::world::folk::dating::moments(w, x) {
                out.push((Item::HisWord, format!("a moment {} keeps ({}): {m}", p.he(), claims::words::date_words(d))));
            }
        }
        out.push((Item::Pride, format!("{} pride", p.his())));
        return out;
    };
    let Some(i) = folk::person(w, id) else { return out };
    let sheet = claims::player(w, i);
    let mut seen = Vec::new();
    for p in sheet.points.iter().filter(|p| p.whose != claims::Whose::Yours && tp::talkable(p.kind)) {
        if seen.contains(&p.kind) {
            continue;
        }
        seen.push(p.kind);
        out.push((Item::Point(p.kind.key().to_string()), format!("on his mind: {}", folk::plain(&tp::worry_words(p)))));
        if seen.len() == MAX_POINTS {
            break;
        }
    }
    // A question his room asked you and you left open (group meetings GM2,
    // item 3): your line can take it up with him alone.
    out.extend(super::super::floor::left_items(w, id).into_iter().map(|(k, x)| (Item::Point(k), x)));
    out.push((Item::Pride, "his pride".into()));
    let to = him.promise_to();
    for (k, p) in w.folk.promises.iter().enumerate().filter(|(_, p)| Some(p.to) == to) {
        // One closed with nothing to judge is no word kept (`quiet`).
        let state = match p.kept {
            Some(true) if p.quiet() => "no longer stands",
            Some(true) => "kept",
            Some(false) => "broken",
            None => "open",
        };
        if p.kept == Some(true) && p.made.days_to(w.today) > 365 {
            continue;
        }
        // The promise's own words (a promise in your own words read "your
        // word" here before custom promises lane PW5).
        out.push((Item::Promise(k as u32), format!("your promise to him ({state}): {}", p.words())));
    }
    for f in ties::friends(w, id).into_iter().take(MAX_FRIENDS) {
        if let Some(j) = folk::person(w, f) {
            out.push((Item::Friend(f), format!("his friend {}", w.people[j].name)));
        }
    }
    out.push((Item::Family, "his family".into()));
    if w.folk.live.persona.talks.iter().any(|t| t.with == him && t.lines.iter().any(|l| !l.his.is_empty())) {
        out.push((Item::HisWord, "what he told you before".into()));
    }
    out
}

/// "wants", or "want" for two people as one.
fn want_verb(p: crate::world::pronoun::Pro) -> &'static str {
    if p.they { "want" } else { "wants" }
}

/// The most things he told you about his life named on his item.
pub const LIFE_TOLD: usize = 5;

/// His life item (personal talk): his life away from football, and the
/// newest things he has told you of it, so the ear hears you remember.
fn life_words(w: &World, him: Them) -> String {
    let p = crate::world::pronoun::of(w, him);
    let told: Vec<String> =
        super::store::shared(w, him).into_iter().filter(|(yours, _)| !yours).map(|(_, x)| folk::plain(&x)).collect();
    let newest: Vec<String> = told.iter().rev().take(LIFE_TOLD).rev().cloned().collect();
    if newest.is_empty() {
        format!("{} life away from football", p.his())
    } else {
        format!(
            "{} life away from football; what {} {} told you of it: {}",
            p.his(),
            p.he(),
            p.has(),
            newest.join("; ")
        )
    }
}

/// Whether you already know this item about him, so "Heard as" may name
/// it (question 2): a point only once it's known to you; your promises,
/// his friends, his family and his pride always; his wants only through
/// what your read of him shows, so never by name here.
pub fn known(w: &World, him: Them, item: &Item) -> bool {
    match item {
        // Your own school's point to a recruit: yours to know (lane N5a).
        Item::Point(key) if pitch_point(key).is_some() => true,
        Item::Point(key) if super::super::floor::is_key(key) => true,
        Item::Point(key) => {
            let (Them::Player(id), Some(k)) = (him, claims::Kind::from_key(key)) else { return false };
            folk::person(w, id).and_then(|i| claims::player(w, i).get(k).map(|p| p.known)).unwrap_or(false)
        }
        Item::Want(_) => false,
        _ => true,
    }
}

/// An item's short name for "Heard as", once you know it.
pub fn short(w: &World, him: Them, item: &Item) -> String {
    match item {
        Item::Point(key) if pitch_point(key).is_some() => {
            pitch_point(key).and_then(|k| k.group()).map_or(String::new(), |g| crate::text::lower(g.name()))
        }
        Item::Point(key) if super::super::floor::is_key(key) => "the question his room asked you".into(),
        Item::Point(key) => {
            let (Them::Player(id), Some(k)) = (him, claims::Kind::from_key(key)) else { return String::new() };
            folk::person(w, id)
                .and_then(|i| {
                    claims::player(w, i).get(k).map(|p| crate::text::lower_first(&folk::plain(&tp::chip_name(p))))
                })
                .unwrap_or_default()
        }
        Item::Pride => format!("{} pride", pro(w, him).his()),
        Item::Promise(k) => w.folk.promises.get(*k as usize).map_or("your promise".into(), |p| {
            let x = p.words();
            if x.starts_with("that ") { format!("your promise {x}") } else { x }
        }),
        Item::Friend(f) => {
            folk::person(w, *f).map_or(format!("{} friend", pro(w, him).his()), |j| w.people[j].name.clone())
        }
        Item::Family => format!("{} family", pro(w, him).his()),
        Item::HisWord => format!("what {} told you", pro(w, him).he()),
        Item::Life => format!("{} life", pro(w, him).his()),
        Item::Room => "the team".into(),
        Item::Group(c) => super::super::crowd::Bloc::from_code(*c)
            .map_or("the team".into(), |b| b.words(super::super::crowd::level(w))),
        Item::Manner => "how you said it".into(),
        Item::Want(_) => String::new(),
    }
}

fn pro(w: &World, him: Them) -> crate::world::pronoun::Pro {
    crate::world::pronoun::of(w, him)
}

/// A point of your school's case to a recruit (`Family::Pitch`), by key.
fn pitch_point(key: &str) -> Option<claims::Kind> {
    claims::Kind::from_key(key).filter(|k| matches!(k.family(), claims::Family::Pitch(_)))
}
