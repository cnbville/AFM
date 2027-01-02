//! What the conversation page draws beside a v3 talk (lane N6's `talk`
//! block, filled by the game): that the talk plays on the ear and the
//! voice, how you reach him, and the Ideas list that takes the moves list's
//! place when a key is usable (question 7: no answer buttons, a list of
//! what is on his mind and what you could say, a click puts the words in
//! your box to change).
//!
//! Ideas hold only what you know: the points on his fact sheet your staff
//! has seen (`talk_points::chips`), your own promises to him, one close
//! friend and his family. Never a want by name, never a number. Other lanes
//! add their own fields to the same `talk` object; this merges, it never
//! replaces what is there.

use afm_engine::calendar::Level;
use afm_engine::text::upper_first;
use afm_engine::training::seat as ts;
use afm_engine::world::World;
use afm_engine::world::coach::{self, Role};
use afm_engine::world::folk::cast::Role as CastRole;
use afm_engine::world::folk::persona::crowd;
use afm_engine::world::folk::persona::gameday::group;
use afm_engine::world::folk::persona::knows::Topic;
use afm_engine::world::folk::persona::negotiate::Played;
use afm_engine::world::folk::persona::room::{Channel, Group};
use afm_engine::world::folk::persona::talk::{across, direction, job, stakes, store, wrap, your_call};
use afm_engine::world::folk::persona::wants::{Kind, WantKind};
use afm_engine::world::folk::persona::{Them, after, club, makeup};
use afm_engine::world::folk::scene::{Kind as SceneKind, Scene};
use afm_engine::world::folk::{self as folk, Team, arrests, claims, rules, talk_points as tp, ties};
use serde_json::{Value, json};

use super::table;
use super::talk::plays;
use crate::Game;

/// The most ideas shown. Proposed, not confirmed.
pub const MAX_IDEAS: usize = 6;

/// A scene reply that plays as a v3 talk gets its `talk` block.
pub fn flag(g: &Game, v: &mut Value) {
    let Some(id) = v.get("id").and_then(Value::as_u64) else { return };
    let Some(w) = g.world.as_ref() else { return };
    let Some(s) = w.folk.scenes.iter().find(|s| u64::from(s.id) == id) else { return };
    if v.get("say").is_none() || !plays(g, s) {
        return;
    }
    let room = super::talk::room_of(w, s);
    let mut t = v.get("talk").filter(|t| t.is_object()).cloned().unwrap_or_else(|| json!({}));
    t["persona"] = json!(true);
    t["channel"] = json!(channel_words(room.channel));
    // The one across in their own words, for the page's own lines ("Say
    // it the way you would say it to her"): `pronoun` on the screens.
    if let Some(him) = across(&room) {
        let p = afm_engine::world::pronoun::of(w, him);
        t["she"] = json!(p.she);
        t["they"] = json!(p.they);
    }
    // A room (group talks): its men seated by their rooms with where each
    // stands after the meeting so far (GM1), its own count, your team's
    // mark, the room's history with you, and ideas for the moment.
    if crowd::plays(&room) && group::is_group(s) {
        room_block(w, s, &room, &mut t);
        v["talk"] = t;
        heard_lines(g, s.id, v);
        return;
    }
    // What the talk is about, as a coach in your seat would know it: his
    // standing with you, his deal, the portal, the draft (`stakes::situation`).
    if let Some(him) = across(&room) {
        let about = stakes::situation(w, s, him);
        if !about.is_empty() {
            let mut left = t.get("left").and_then(Value::as_array).cloned().unwrap_or_default();
            left.insert(0, json!({ "k": "text", "label": "What's at stake", "paras": about }));
            t["left"] = json!(left);
        }
    }
    // What he's after, from your read of him and what he has told you
    // (talk replies item 14), and Ideas for every kind of person.
    if let Some(him) = across(&room) {
        let played = Played::new(w, s);
        let wants = super::talk::parts_for(s, &played).wanting.wants(w, him);
        let read = after::read(w, s.id, him, &wants);
        if !read.lines.is_empty() {
            let mut left = t.get("left").and_then(Value::as_array).cloned().unwrap_or_default();
            let at = left.len().min(1);
            // In the one across's own words: "What she's after" for your
            // director of academic support, "What they're after" for his
            // parents (Cain 2026-12-11).
            let p = afm_engine::world::pronoun::of(w, him);
            let mut paras =
                vec![format!("{}, from what you've seen of {} and what {} told you.", read.sure, p.him(), p.he_has())];
            paras.extend(read.lines.iter().map(|l| upper_first(l)));
            left.insert(at, json!({ "k": "text", "label": format!("What {} after", p.he_is()), "paras": paras }));
            t["left"] = json!(left);
        }
        // A meeting held for a reason of its own takes its ideas from
        // that reason (talk direction TD2), every other talk from what is on
        // his mind and his seat.
        let ideas = match meeting_ideas(w, s, him, &read) {
            Some(v) => v,
            None => match him {
                Them::Player(pid) => {
                    let mut v = want_idea(w, him, &read).into_iter().collect::<Vec<_>>();
                    for x in ideas(w, pid) {
                        add(&mut v, x);
                    }
                    v.truncate(MAX_IDEAS);
                    v
                }
                _ => ideas_for(w, s, him, &read),
            },
        };
        if !ideas.is_empty() && t.get("ideas").is_none() {
            t["ideas"] = json!(ideas);
        }
    }
    // The talk ended on a meeting that still holds a decision (`talk::wrap`):
    // no box, the meeting's own picks decide it.
    if afm_engine::world::folk::persona::talk::store::is_over(w, s.id) {
        t["over"] = json!(true);
    }
    // A broken rule or a case (`your_call::careful`): its answers stay on
    // the page beside the typed line, each asked again before it lands, and
    // the page says what ending the talk does.
    if !s.done && your_call::careful(s) {
        t["decide"] = json!(true);
        t["leave"] = json!(wrap::leaves(s));
    }
    // Your last line read as a goodbye: the page asks whether to wrap up.
    if g.ai.persona.wrap_asked(s.id) && !s.done {
        t["wrap_ask"] = json!(true);
    }
    // What waits on your say-so stays on the page until you answer it.
    let mut pending = g.ai.persona.pending(s.id);
    // Your word he holds you to, in a talk his own mind played (lane MT2):
    // stand by it or take it back.
    pending.extend(crate::live_talk::mind::player::confirm_items(g, s.id));
    if !pending.is_empty() {
        t["confirm"] = json!(pending);
    }
    // The deal on the table before what stands on the right, and what you
    // can promise him after it.
    let (deal, promises) = if s.done { (None, None) } else { (table::deal(g, w, s), table::promises(w, s)) };
    if deal.is_some() || promises.is_some() {
        let right = t.get("right").and_then(Value::as_array).cloned().unwrap_or_default();
        t["right"] = json!(deal.into_iter().chain(right).chain(promises).collect::<Vec<_>>());
    }
    v["talk"] = t;
    heard_lines(g, s.id, v);
}

/// Each typed line of yours carries how it was heard, so a page drawn again
/// still shows "Heard as" and the marks (the lines come in the order you
/// said them).
fn heard_lines(g: &Game, scene: u32, v: &mut Value) {
    let mut said = g.ai.persona.heard_lines(scene);
    let Some(lines) = v.get_mut("lines").and_then(Value::as_array_mut) else { return };
    for l in lines.iter_mut().filter(|l| l["by"] == 1) {
        let Some(typed) = l["typed"].as_str().map(str::to_string) else { continue };
        let Some(at) = said.iter().position(|(w, _, _)| folk::plain(w) == typed) else { continue };
        let (_, heard, marks) = said.remove(at);
        l["heard"] = json!(heard);
        l["marks"] = json!(marks);
    }
}

/// How you reach him, for the page's header.
pub fn channel_words(c: Channel) -> &'static str {
    match c {
        Channel::InPerson(_) => "In person",
        Channel::Phone => "Phone call",
        Channel::Text => "Text",
        Channel::Video => "Video call",
        Channel::Through(_) => "Through someone else",
        Channel::Letter => "Letter",
        Channel::Group(Group::Team) => "The whole team",
        Channel::Group(_) => "A group",
    }
}

/// Adds an idea once: two readings that land on the same words show once.
fn add(out: &mut Vec<String>, x: String) {
    if !out.contains(&x) {
        out.push(x);
    }
}

/// Your word to him, where you gave one: a broken one first, then the
/// open ones (at most `open`).
fn your_word(w: &World, him: Them, open: usize, out: &mut Vec<String>) {
    let Some(to) = him.promise_to() else { return };
    let mine = || w.folk.promises.iter().filter(move |p| p.to == to);
    if matches!(him, Them::Player(_)) {
        for p in mine().filter(|p| p.kept == Some(false)).take(1) {
            add(out, format!("I let you down on {}. I own that.", folk::plain(&p.kind.words())));
        }
    }
    for p in mine().filter(|p| p.kept.is_none()).take(open) {
        add(out, format!("About my word to you: {}. I haven't forgotten it.", folk::plain(&p.kind.words())));
    }
}

/// What you could say, from what you know. Fixed order: your word to him,
/// what is on his mind (each point asked as you'd ask him, `tp::idea`), a
/// friend, his family.
pub fn ideas(w: &World, pid: u32) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let Some(i) = folk::person(w, pid) else { return out };
    your_word(w, Them::Player(pid), 2, &mut out);
    let sheet = claims::player(w, i);
    for p in tp::chips(&sheet) {
        if let Some(x) = tp::idea(p) {
            add(&mut out, x);
        }
    }
    // A man who does less on his own than most (open careers).
    if ts::hours_of(w, i).is_some_and(|own| own.hours() < 0.85 * own.typical) {
        add(&mut out, "I need more from you on your own: film at night, work after practice.".into());
    }
    if let Some(j) = ties::friends(w, pid).into_iter().find_map(|f| folk::person(w, f)) {
        let name = w.people[j].name.split_whitespace().next().unwrap_or("").to_string();
        if !name.is_empty() {
            add(&mut out, format!("How is {name} doing? You two are close."));
        }
    }
    add(&mut out, "How are things at home?".into());
    out.truncate(MAX_IDEAS);
    out
}

/// An idea from the top of your read of what he's after: the question a
/// coach in your seat would ask about it, in your own voice (talk
/// direction TD2). Never the want's label dropped into a stock line (the
/// Pinkney meeting's "talk to me about the money"), never his number.
/// Claude's words, proposed, not confirmed.
fn want_idea(w: &World, him: Them, read: &after::After) -> Option<String> {
    let first = read.lines.first()?;
    if first.starts_with("You've given him") {
        return None;
    }
    if read.sure == "An early read" {
        return Some("What matters most to you in all this?".into());
    }
    let player = matches!(makeup::kind(w, him), Kind::Player);
    Some(match read.top? {
        WantKind::Role => "How do you see your role here?".into(),
        WantKind::Money if player => "How are things on the money side for you?".into(),
        WantKind::Money => "Where do you need to be on the money?".into(),
        WantKind::Security => "What would make you feel secure here?".into(),
        WantKind::Winning => "Do you believe we can win here?".into(),
        WantKind::Place => "How much does being close to home matter to you?".into(),
        WantKind::Development => "What do you want to get better at?".into(),
        WantKind::Academics if player => "How are your classes going?".into(),
        WantKind::Academics => "How much does the degree matter to you?".into(),
        WantKind::Name => "How much does the team's name matter to you?".into(),
        WantKind::Loyalty => "What keeps you here?".into(),
        WantKind::Family => "How is your family doing?".into(),
        WantKind::Friends => "Who are you closest to on the team?".into(),
        WantKind::Career => "Where do you want to be in a few years?".into(),
        WantKind::Scheme => "How much say do you want in what we run?".into(),
        WantKind::Draft => "What are you hearing about the draft?".into(),
        WantKind::Scholarship => "How are you managing, paying your own way?".into(),
        _ => return None,
    })
}

/// Ideas for a meeting held for a reason of its own (talk direction TD2):
/// the job in an interview, the ruling on a broken rule or an arrest, a
/// holdover's job on the line, letting a man go, a reference on a coach
/// you might hire. They follow the meeting and the talk so far (a question
/// already asked drops), never his wants or his seat alone: the Pinkney
/// discipline meeting offered "talk to me about the money". None for a
/// talk with no purpose of its own. Claude's words, proposed, not
/// confirmed.
fn meeting_ideas(w: &World, s: &Scene, him: Them, read: &after::After) -> Option<Vec<String>> {
    // A question already asked drops, and so does one on what you put off
    // for later or closed (talk direction TD3: you set the talk's course).
    let asked = |t: Topic| {
        store::open(w, s.id).is_some_and(|o| {
            o.questions.iter().any(|q| q.0 == t) || direction::of_topic(t).is_some_and(|x| o.direction.put_off(x))
        })
    };
    let mut out: Vec<String> = Vec::new();
    match (s.kind, him) {
        (SceneKind::Interview, Them::Coach(c)) => interview(&job::of(w, c)?, read, &asked, &put_off(w, s), &mut out),
        (SceneKind::Discipline, Them::Player(pid)) => {
            discipline(s, &mut out);
            if s.picks.iter().any(|p| p.code == afm_engine::world::folk::captain::taken::SEASON) {
                add(&mut out, "You're not going to be a captain after this.".into());
            }
            your_word(w, him, 1, &mut out);
            // His life away from football can be why: a coach asks.
            if let Some(i) = folk::person(w, pid) {
                let sheet = claims::player(w, i);
                for p in tp::chips(&sheet).into_iter().filter(|p| p.kind.is_life()) {
                    if let Some(x) = tp::idea(p) {
                        add(&mut out, x);
                    }
                }
            }
        }
        (SceneKind::Holdover, Them::Coach(c)) if s.a == c as u64 => holdover(w, c, &mut out),
        (SceneKind::Firing, Them::Coach(c)) if s.a == c as u64 => {
            add(&mut out, "I'm making a change, and I wanted you to hear it from me.".into());
            add(&mut out, format!("Thank you for what you gave this {}.", house(w)));
            add(&mut out, "What can I do to help you land somewhere?".into());
        }
        // A captain alone in your office, or on the phone (talk direction
        // TD15): what he hears, what he needs and the room he leads.
        (SceneKind::Leaders, Them::Player(_)) => {
            add(&mut out, "How did you take the change?".into());
            add(&mut out, "What are you hearing in the locker room?".into());
            add(&mut out, "What do you need from me?".into());
            add(&mut out, "I need you to help me lead this room.".into());
        }
        // A captain about the place that opened (`folk::captain::meet`).
        (SceneKind::Captains, Them::Player(_)) if s.b == afm_engine::world::folk::captain::taken::ASKS => {
            add(&mut out, "What have you seen from him since?".into());
            add(&mut out, "How does the room see him now?".into());
            add(&mut out, "He has to earn it a while longer.".into());
        }
        (SceneKind::Captains, Them::Player(_)) => {
            add(&mut out, "Who do the guys look to?".into());
            add(&mut out, "How is the room taking it?".into());
            add(&mut out, "What does this team need from its captains?".into());
        }
        // Your owner on a coordinator: what he sees, what a no costs, and
        // what you'd need from him.
        (SceneKind::BossMeeting, _) if afm_engine::world::folk::owner_press::ours(s) => {
            let last = w.coaches.get(s.b as usize)?.name.split_whitespace().last().unwrap_or("him").to_string();
            add(&mut out, format!("What is it you're seeing from {last}?"));
            add(&mut out, "What happens if I say no?".into());
            add(&mut out, format!("Give {last} more time. Here's why I think it turns."));
        }
        // A staff proposal: the case he came in with, never his own job or
        // the room in general (Cain 2026-12-26).
        (SceneKind::Proposal, Them::Coach(_) | Them::Cast(..)) => proposal(w, s, &mut out)?,
        (SceneKind::Reference, _) => {
            let c = w.coaches.get(s.a as usize)?;
            let name = c.name.split_whitespace().next().unwrap_or("him").to_string();
            add(&mut out, format!("What kind of coach is {name}?"));
            add(&mut out, format!("How does {name} handle players and staff?"));
            add(&mut out, format!("Would you hire {name} again?"));
            add(&mut out, format!("Is there anything about {name} that worries you?"));
        }
        _ => return None,
    }
    if !matches!(s.kind, SceneKind::Discipline | SceneKind::Proposal) {
        your_word(w, him, 1, &mut out);
    }
    out.truncate(MAX_IDEAS);
    Some(out)
}

/// A staff proposal's ideas: what he sees, who plays instead, what it
/// could cost, before you say yes or no.
fn proposal(w: &World, s: &Scene, out: &mut Vec<String>) -> Option<()> {
    let name = |id: u64| {
        let i = folk::person(w, id as u32)?;
        Some(folk::plain(&w.people[i].name))
    };
    let mut say = |x: String| add(out, x);
    match s.c {
        1 | 5 => {
            let (young, vet) = (name(s.b >> 32)?, name(s.b & 0xFFFF_FFFF)?);
            say(format!("What has {young} shown you that {vet} hasn't?"));
            say(format!("Where would {young} hurt us right now?"));
            say(format!("How do you think {vet} takes it?"));
            say(format!("Could we work {young} in and keep {vet} as the starter?"));
        }
        2 => {
            let him = name(s.b)?;
            say(format!("What are you seeing with {him}?"));
            say(format!("What's the risk if {him} plays?"));
            say("Who takes his snaps if he sits?".into());
            say("How long until he's right again?".into());
        }
        4 => {
            say("Who would you hold out, and who plays?".into());
            say("What can this game still change for us?".into());
            say("Do we lose our edge if they sit?".into());
        }
        _ => return None,
    }
    Some(())
}

/// Whether you put a want's subject off for later or closed it in this
/// talk (talk direction TD3): no idea asks him about it.
fn put_off<'a>(w: &'a World, s: &'a Scene) -> impl Fn(WantKind) -> bool + 'a {
    move |k| store::open(w, s.id).is_some_and(|o| o.direction.put_off(direction::of_want(k)))
}

/// An interview's ideas (item 11's job and the screen picks): him and how
/// he came up, what he'd need to take the job, how he'd run his side or
/// coach his room, whether he's ready to call plays when he never has,
/// his players for a high school coach, the top of your read against the
/// job, and his questions for you, as a real interview runs.
fn interview(
    j: &job::Job,
    read: &after::After,
    asked: &dyn Fn(Topic) -> bool,
    put_off: &dyn Fn(WantKind) -> bool,
    out: &mut Vec<String>,
) {
    if !asked(Topic::Home) {
        add(out, "Tell me about yourself and how you came up.".into());
    }
    if !asked(Topic::Wants) {
        add(out, format!("What would you need to take {}?", j.short()));
    }
    if !asked(Topic::Football) {
        add(
            out,
            match j.role {
                Role::OffensiveCoordinator | Role::DefensiveCoordinator => {
                    format!("How would you run the {} here?", j.side().unwrap_or("offense"))
                }
                Role::PositionCoach(coach::Group::Specialists) => "How would you run our special teams?".into(),
                Role::PositionCoach(g) => format!("How would you coach our {}?", g.name()),
                Role::HeadCoach => format!("How would you run this {}?", j.team.house()),
            },
        );
        if j.first_coordinator && j.calls == Some(true) {
            add(out, "What makes you ready to call plays?".into());
        }
    }
    if j.players && !asked(Topic::Football) {
        add(out, "Which of your players could help us?".into());
    }
    let top = read.top.filter(|k| !put_off(*k)).and_then(|k| match k {
        WantKind::Scheme if j.calls == Some(false) => Some("How would you work with me calling the plays?".to_string()),
        WantKind::Money => Some("Where do you need to be on the money?".into()),
        WantKind::Security => Some("How many years would you need?".into()),
        WantKind::Winning => Some(format!("What do you make of where this {} is?", j.team.house())),
        WantKind::Family if j.moves.is_some() => Some("How would your family take a move here?".into()),
        _ => None,
    });
    if let Some(x) = top {
        add(out, x);
    }
    add(out, "What questions do you have for me?".into());
}

/// A discipline meeting's ideas: what he did, said to him, and his side of
/// it; a repeat named as one; what he thinks should happen. An arrest: that
/// night, what you need to know before you decide, his family. His case
/// over: where his head is now.
fn discipline(s: &Scene, out: &mut Vec<String>) {
    if s.b == arrests::ARREST {
        add(out, "Tell me what happened that night.".into());
        add(out, "Is there anything I need to know before I decide?".into());
        add(out, "How is your family taking it?".into());
        return;
    }
    if s.b == arrests::COURT {
        add(out, "Your case is over. Where's your head now?".into());
        add(out, "What have you learned from all this?".into());
        add(out, "Before I decide, is there anything I should know?".into());
        return;
    }
    let level = s.team.map_or(Level::College, |t| t.level());
    let kind = rules::RuleKind::ALL[s.b as usize % rules::RuleKind::ALL.len()];
    add(out, format!("{}. Walk me through it.", kind.to_him(level)));
    add(
        out,
        match s.c {
            c if c <= 0 => "Is something going on that I should know about?".into(),
            c => format!("That's the {} time. What's going on with you?", nth(c as usize + 1)),
        },
    );
    add(out, "You know the standard here. What do you think should happen?".into());
}

/// "second", "third": a repeat's count in words.
fn nth(n: usize) -> String {
    match n {
        2 => "second".into(),
        3 => "third".into(),
        4 => "fourth".into(),
        5 => "fifth".into(),
        n => format!("{n}th"),
    }
}

/// A holdover's ideas: his last season, whom he can vouch for, what he'd
/// change, what he'd bring to your staff, his questions for you.
fn holdover(w: &World, c: usize, out: &mut Vec<String>) {
    let role = w.coaches.get(c).and_then(|x| x.job).map(|j| j.role);
    let (last, men) = match role {
        Some(Role::OffensiveCoordinator) => ("on offense", "on your side of the ball"),
        Some(Role::DefensiveCoordinator) => ("on defense", "on your side of the ball"),
        Some(Role::PositionCoach(coach::Group::Specialists)) => ("on special teams", "on your units"),
        _ => ("with your room", "in your room"),
    };
    add(out, format!("Walk me through last season {last}."));
    add(out, format!("Who {men} can I count on?"));
    add(out, "What would you change with this group?".into());
    add(out, "What would you bring to my staff?".into());
    add(out, "What questions do you have for me?".into());
}

/// What is worth asking someone in a seat on your staff: a coach about his
/// side of the ball or his room, a support head about what his department
/// sees (TD2: the trainer is asked about the injured, not "your room").
fn staff_seat(w: &World, him: Them) -> Vec<&'static str> {
    match him {
        Them::Coach(c) => match w.coaches.get(c).and_then(|x| x.job).map(|j| j.role) {
            Some(Role::OffensiveCoordinator | Role::DefensiveCoordinator) => {
                vec!["How is your side of the ball coming along?", "Who on your side of the ball is ready for more?"]
            }
            _ => vec!["How is your room coming along?", "Who in your room is ready for more?"],
        },
        Them::Cast(r, _) => match r.role {
            CastRole::Academic => {
                vec![
                    "Who on the roster is struggling in the classroom?",
                    "What do you need from me to keep them eligible?",
                ]
            }
            CastRole::Trainer => vec!["Who's hurt, and who's close to coming back?", "Who are you worried about?"],
            CastRole::Strength => {
                vec!["Who's made the biggest jump in the weight room?", "Who isn't putting in the work?"]
            }
            CastRole::Personnel => vec!["Who on your board should I be watching?", "Where are we thin?"],
            CastRole::ChiefOfStaff => vec!["What needs my attention this week?", "What can you take off my plate?"],
            CastRole::Comms => vec!["What are the reporters asking about?", "What do you need from me this week?"],
            CastRole::CapManager => vec!["Where do we stand against the cap?", "Where could we make room?"],
            _ => vec!["What do you need from me?", "What's working, and what isn't?"],
        },
        _ => vec!["What do you need from me?", "What's working, and what isn't?"],
    }
}

/// What your team's people call it ("the club", "the program").
fn house(w: &World) -> &'static str {
    Team::seat(w).map_or("program", Team::house)
}

/// Ideas for anyone who isn't a player of yours (talk replies item 14):
/// your word to him, his counter on the table, the top of your read of
/// what he's after, and what someone in his seat is worth asking.
pub fn ideas_for(w: &World, s: &Scene, him: Them, read: &after::After) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    your_word(w, him, 1, &mut out);
    if store::open(w, s.id).is_some_and(|o| o.counter.is_some()) {
        out.push("Meet me partway on that number and we have a deal.".into());
    }
    if let Some(x) = want_idea(w, him, read).filter(|_| !read.top.is_some_and(put_off(w, s))) {
        add(&mut out, x);
    }
    // Your NFL bosses are asked about the club, its picks first while it's
    // short of them (Cain 2027-01-02: his general manager was to be asked
    // about "the program").
    if makeup::kind(w, him) == Kind::Boss
        && let Some(t) = club::minds_picks(w, him)
    {
        add(&mut out, "What do you need from me this year?".into());
        if club::short(w, t) {
            add(&mut out, "How do we get draft picks back?".into());
        }
        add(&mut out, "Where do you see the club in two years?".into());
    }
    let seat: Vec<&str> = match makeup::kind(w, him) {
        Kind::Boss if club::minds_picks(w, him).is_some() => vec![],
        Kind::Staff => staff_seat(w, him),
        Kind::HsCoach => {
            vec![
                "Who are the kids in your program I should know about?",
                "What do your kids need from a staff like mine?",
            ]
        }
        Kind::Family => vec!["What do you want for him here?", "What worries you about this for him?"],
        Kind::Agent => vec!["Where does your client need to be?", "What matters to him besides the money?"],
        Kind::Boss => vec!["What do you need from me this year?", "Where do you see the program in two years?"],
        Kind::Booster => {
            vec!["What would you like to see your support build?", "What would make you proud of this program?"]
        }
        Kind::Gm => vec!["What are you looking to do this year?", "Which of your men would you move?"],
        Kind::Recruit | Kind::Transfer => {
            vec!["What are you looking for in a school?", "Who are you leaning toward, and why?"]
        }
        Kind::OtherCoach => vec!["What are you hearing around the league?", "How is your season going?"],
        Kind::Partner => vec!["Tell me about where you grew up.", "What do you do on a day off?"],
        _ => vec![],
    };
    for x in seat {
        add(&mut out, x.to_string());
    }
    out.truncate(MAX_IDEAS);
    out
}

/// The page's block for a room (group talks; group meetings GM1): the room
/// itself first with where it stands after the meeting so far, then every
/// man seated as the room is (a full team: the leaders in the front row,
/// then each position room, the old coach's men together near the back at
/// your first meeting, as its opening says), each with his marks (captain
/// or leader, senior) and a badge for where he stands after the meeting so
/// far, on the room's one bar (`crowd::MOVED`). A row's `sign` (his body
/// language, GM3) shows under it when set. Then the room's count as the
/// talk counts it, your team's mark in place of a face, what's at stake
/// between you and the room, and ideas for the moment.
fn room_block(
    w: &World,
    s: &afm_engine::world::folk::scene::Scene,
    room: &afm_engine::world::folk::persona::room::Room,
    t: &mut Value,
) {
    use afm_engine::world::coach::Group as Pos;
    use afm_engine::world::folk::persona::room::Seat;
    use afm_engine::world::folk::persona::talk::{channels, store};
    use afm_engine::world::folk::scene::Kind as SceneKind;
    use afm_engine::world::folk::{seen, takeover};
    let open = store::open(w, s.id);
    let stands: Vec<crowd::Stand> = open.map(|o| o.stands.clone()).unwrap_or_default();
    let leads = crowd::leaders(w, Some(s), room);
    // Each man's body language (GM3): after the last line, or as the room
    // sits at the opening before your first.
    let signs: Vec<crowd::Shown> = match open.filter(|o| o.lines > 0) {
        Some(o) => o.signs.clone(),
        None => crowd::signs(w, room, s.id, 0, &[], &[], &[], &leads),
    };
    let team = s.team.or(folk::Team::seat(w));
    let captains: Vec<Them> = team
        .map(|tm| {
            takeover::captains_of(w, tm)
                .into_iter()
                .filter(|&i| folk::captain::is_captain(w, tm, i))
                .map(|i| Them::Player(w.people[i].player.id))
                .collect()
        })
        .unwrap_or_default();
    let men: Vec<Them> = crowd::listeners(room).collect();
    let nfl = crowd::level(w) == afm_engine::calendar::Level::Nfl;
    // A full team sits by its rooms; the old coach's men sit together near
    // the back at your first meeting.
    let seated = matches!(room.channel, Channel::Group(Group::Team));
    let old = if s.kind == SceneKind::TeamMeeting { w.folk.takeover.as_ref().and_then(|x| x.old_coach) } else { None };
    // (section, its words, lead, starter, senior, name, row)
    let mut rows: Vec<(usize, String, bool, bool, bool, String, Value)> = Vec::new();
    for &x in &men {
        let i = match x {
            Them::Player(id) => folk::person(w, id),
            _ => None,
        };
        let st = stands.iter().find(|k| k.who == x);
        let v = st.map_or(0.0, |k| k.v);
        let lead = leads.contains(&x);
        let senior = i.is_some_and(|i| crowd::Bloc::Seniors.has(w, i));
        let starter = i.is_some_and(|i| seen::starter(w, i));
        let pos = i.map(|i| format!("{:?}", w.people[i].player.position));
        let mark = if captains.contains(&x) {
            Some("Captain")
        } else if lead {
            Some("Leader")
        } else {
            None
        };
        let year = senior.then_some(if nfl { "Veteran" } else { "Senior" });
        let line = [pos, mark.map(str::to_string), year.map(str::to_string)]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" · ");
        let close = |i: usize| old.is_some() && takeover::tie_to_old(w, i, old) > takeover::CLOSE_TO_OLD;
        let (k, seat) = match i {
            _ if !seated => (0, String::new()),
            _ if lead => (0, "Front row".to_string()),
            Some(i) if close(i) => (
                99,
                format!(
                    "Close to {}, together near the back",
                    old.map(|o| w.coaches[o].name.clone()).unwrap_or_default()
                ),
            ),
            Some(i) => {
                let g = Pos::of(w.people[i].player.position);
                (1 + g as usize, upper_first(g.name()))
            }
            None => (98, "Also here".to_string()),
        };
        let name = channels::name(w, x);
        let ini: String = name.split_whitespace().filter_map(|c| c.chars().next()).take(2).collect();
        let kind = if v > crowd::MOVED {
            "good"
        } else if v < -crowd::MOVED {
            "bad"
        } else {
            ""
        };
        let tag = st.and_then(crowd::tag).unwrap_or("Listening");
        let sign = signs.iter().find(|k| k.who == x).and_then(|k| crowd::sign_words(w, k));
        let row = json!({ "name": name, "link": super::super::links::them(w, x), "ini": ini, "tag": tag, "tagKind": kind, "line": line, "seat": seat, "sign": sign });
        rows.push((k, seat, lead, starter, senior, folk::plain(&name), row));
    }
    // Seats don't move as the meeting goes: by section, then the leaders,
    // the starters and the seniors, then by name.
    rows.sort_by(|a, b| a.0.cmp(&b.0).then(b.2.cmp(&a.2)).then(b.3.cmp(&a.3)).then(b.4.cmp(&a.4)).then(a.5.cmp(&b.5)));
    let (tag, kind) = match crowd::room_tag(&stands, men.len()) {
        Some((words, mean)) => (
            words,
            if mean > crowd::MOVED / 3.0 {
                "good"
            } else if mean < -crowd::MOVED / 3.0 {
                "bad"
            } else {
                ""
            },
        ),
        None => ("", ""),
    };
    let mut people: Vec<Value> =
        vec![json!({ "lead": true, "name": s.title.clone(), "ini": "", "tag": tag, "tagKind": kind, "line": "" })];
    people.extend(rows.into_iter().map(|r| r.6));
    // Your staff at the front of a position room, and along the wall at a
    // full team meeting (GM5): each with his job, and the men who came up
    // under the man you replaced marked as his.
    let old_name = crowd::old_coach(w).and_then(|o| w.coaches.get(o)).map(|c| c.name.clone());
    for p in room.present.iter().filter(|p| p.seat == Seat::YourStaff) {
        let name = channels::name(w, p.who);
        let ini: String = name.split_whitespace().filter_map(|c| c.chars().next()).take(2).collect();
        let mut line: Vec<String> = Vec::new();
        if let Some(job) = afm_engine::world::folk::persona::assistant::role_words(w, p.who) {
            line.push(upper_first(&job));
        }
        if crowd::tied_to_old(w, p.who)
            && let Some(o) = &old_name
        {
            line.push(format!("Came up under {o}"));
        }
        let seat = if seated { "Along the wall" } else { "" };
        people.push(json!({ "name": name, "link": super::super::links::them(w, p.who), "ini": ini, "tag": "Your staff", "line": line.join(" · "), "seat": seat }));
    }
    t["room"] = json!(people);
    t["roomN"] = json!(men.len());
    if let Some(team) = afm_engine::world::folk::Team::seat(w) {
        use crate::views::{TeamRef, team_colors, team_name};
        let r = match team {
            afm_engine::world::folk::Team::College(p) => Some(TeamRef::College(p)),
            afm_engine::world::folk::Team::Nfl(c) => Some(TeamRef::Nfl(c)),
            afm_engine::world::folk::Team::High(h) => Some(TeamRef::HighSchool(h)),
            afm_engine::world::folk::Team::Other(_) => None,
        };
        if let Some(r) = r {
            t["team"] = json!({ "name": team_name(w, r), "colors": team_colors(w, r), "ref": r.json() });
        }
    }
    let about = afm_engine::world::folk::persona::talk::between::room(w);
    if !about.is_empty() {
        let mut left = t.get("left").and_then(Value::as_array).cloned().unwrap_or_default();
        left.insert(0, json!({ "k": "text", "label": "You and the room", "paras": about }));
        t["left"] = json!(left);
    }
    if t.get("ideas").is_none() {
        t["ideas"] = json!(room_ideas(w, s, room, &leads));
    }
}

/// When work starts, said to a room at your first meeting: "We start
/// spring practice on 3 March. Be ready."
fn start_words(p: &claims::Point) -> Option<String> {
    let what = p.get("what")?;
    let when = p.get("when")?;
    Some(match p.check("what") {
        Some("spring_game" | "opener" | "testing") => format!("{} is {when}. Be ready.", upper_first(what)),
        _ => format!("We start {what} {when}. Be ready."),
    })
}

/// What you could say to a room, by the moment (group meetings GM1): your
/// first meeting is who you are, your standards, your staff and when work
/// starts; a team talk after a loss, a win, in a rival week or once the
/// season is over says what fits it; a position room its jobs; the
/// captains and the council what they hear; parents and feeder coaches
/// their own. To the room, to its groups, to its leader by name; never one
/// man's own business in front of everyone.
pub fn room_ideas(
    w: &World,
    s: &afm_engine::world::folk::scene::Scene,
    room: &afm_engine::world::folk::persona::room::Room,
    leads: &[Them],
) -> Vec<String> {
    use afm_engine::world::folk::claims::team_rooms;
    use afm_engine::world::folk::scene::Kind as SceneKind;
    let lvl = crowd::level(w);
    let blocs = crowd::blocs(w, room);
    let has = |b: crowd::Bloc| blocs.contains(&b);
    let team = s.team.or(folk::Team::seat(w));
    let leader = leads.first().and_then(|x| match x {
        Them::Player(id) => folk::person(w, *id),
        _ => None,
    });
    let leader = leader.map(|i| w.people[i].name.split_whitespace().next().unwrap_or("").to_string());
    let seniors = has(crowd::Bloc::Seniors).then(|| {
        format!("{}, this is your team now. I need you to lead it.", upper_first(&crowd::Bloc::Seniors.words(lvl)))
    });
    let mut out: Vec<String> = Vec::new();
    match s.kind {
        SceneKind::TeamMeeting => {
            out.push("Let me tell you who I am and why I'm here.".into());
            out.push("Here's what I expect from every man in this room, every day.".into());
            out.push("My staff is coming together. You'll meet your position coaches this week.".into());
            out.extend(team.and_then(|tm| team_rooms::arrival(w, tm).ahead).and_then(|p| start_words(&p)));
            out.extend(seniors);
            out.push("Any questions for me?".into());
        }
        SceneKind::PositionRoom => {
            out.push("Every job in this room is open. Nobody plays on what he did last year.".into());
            out.push("What does this room need from me?".into());
            out.extend(leader.filter(|n| !n.is_empty()).map(|n| format!("{n}, where's this room at?")));
            out.push("Who in here is ready for more?".into());
            out.push("Any questions for me?".into());
        }
        SceneKind::Council | SceneKind::Leaders => {
            out.push("What are you hearing in the locker room?".into());
            out.push("What's one thing we need to fix as a team?".into());
            out.push("I need you to hold the room to our standard.".into());
            out.push("Who needs us to look after him right now?".into());
        }
        SceneKind::Parents => {
            out.push("Here's how we'll take care of your sons.".into());
            out.push("What worries you about this season?".into());
            out.push("Any questions for me?".into());
        }
        SceneKind::Feeder => {
            out.push("What do your kids need from a staff like mine?".into());
            out.push("Who are the kids in your programs I should know about?".into());
            out.push("How can we help you run your programs?".into());
        }
        _ => {
            let wk = team.map(|tm| team_rooms::week(w, tm));
            let opp = wk.as_ref().and_then(|x| x.next.as_ref()).and_then(|p| p.get("opp")).map(str::to_string);
            match &wk {
                Some(x) if x.lost() => {
                    out.push("That one's on all of us, me first. Here's what we fix this week.".into());
                    out.push(match &opp {
                        Some(o) => format!("Nobody in this room hangs his head. We've got {o} next."),
                        None => "Nobody in this room hangs his head.".into(),
                    });
                    out.extend(leader.clone().filter(|n| !n.is_empty()).map(|n| format!("{n}, where's this room at?")));
                }
                Some(x) if x.won() => {
                    out.push("Enjoy it tonight. Tomorrow we go back to work.".into());
                    out.push("That's what it looks like when we play for each other.".into());
                    out.extend(opp.as_ref().map(|o| format!("{o} is coming, and they watched that tape too.")));
                }
                Some(x) if x.rival_week() => {
                    out.push("You all know what this week is.".into());
                    out.extend(opp.as_ref().map(|o| format!("This is {o} week. Nobody in this building forgets it.")));
                }
                Some(x) if x.season().is_some() => {
                    out.push("Look around. This is who we go to work with next year.".into());
                    out.push("What we did this year is over. What we build now is next year.".into());
                    out.extend(seniors.clone());
                }
                _ => {
                    out.extend(seniors.clone());
                    if has(crowd::Bloc::Starters) {
                        out.push("Every job in this room is open. Nobody plays on what he did last year.".into());
                    }
                    if has(crowd::Bloc::Defense) {
                        out.push("Defense, I want you flying to the ball on every snap.".into());
                    }
                    out.extend(leader.clone().filter(|n| !n.is_empty()).map(|n| format!("{n}, where's this room at?")));
                }
            }
            out.push("Anyone have a problem with how we're going to do things?".into());
            out.push("Any questions for me?".into());
        }
    }
    let mut seen: Vec<String> = Vec::new();
    out.retain(|x| {
        let fresh = !seen.contains(x);
        seen.push(x.clone());
        fresh
    });
    out.truncate(MAX_IDEAS);
    out
}
