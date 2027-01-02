//! A typed line in a talk, lane N4's way (two calls a line, agreed
//! 2026-11-14): `people_say {id, text}` builds the ear's card and returns a
//! ticket. When the ear's answer is back, `ai_poll` resolves its tags
//! (`ear::Tags`), the game plays its turn (`talk::Conversation`: what he
//! knows and tells, the hits sized inside today's caps, his asks, the
//! heat, the end) and makes it real, all under the lock. The same ticket
//! then carries the voice's call; his words take the scene's line if they
//! pass the filter, else a short line by how it went and the game's own
//! words for what it released.
//!
//! With no usable key nothing here runs: the box is never shown and the
//! chips play as before. Your players first: the one-on-one is the talk it
//! plays today (`ON`); the other facets join with their lanes.
//!
//! What waits on your confirm (question 4: an offer, a request he agreed
//! to, a decision) is kept by ticket (`Waits`) until you send
//! `talk_confirm {id, ticket, k, yes}`. Never saved: it isn't in the world
//! until you confirm.

use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use afm_ai::Failure;
use afm_engine::world::World;
use afm_engine::world::folk;
use afm_engine::world::folk::persona::Them;
use afm_engine::world::folk::persona::ear::{Confirm, Ends, Resolving, Turn};
use afm_engine::world::folk::persona::gameday::{decide, group};
use afm_engine::world::folk::persona::negotiate::{self, Played};
use afm_engine::world::folk::persona::room::Room;
use afm_engine::world::folk::persona::talk::dates::Dated;
use afm_engine::world::folk::persona::talk::{self, Conversation, Parts, Said, channels, store};
use afm_engine::world::folk::persona::terms::{Decision, Offer, Request as Ask, Valuing, Weighed};
use afm_engine::world::folk::persona::{asks, coaching, crowd, deals, meetings, office};
use afm_engine::world::folk::scene::{Kind, Scene};
use serde_json::{Value, json};

use super::{Resolve, VoiceCard, cards, ear, staff, voice};
use crate::live_talk::tickets::{self, Next, Step};
use crate::{Game, Reply};

/// How long a confirm waits. Proposed, not confirmed.
pub const WAIT_TTL: Duration = Duration::from_secs(900);

/// Whether a scene's typed lines play as a v3 talk: your one-on-ones, the
/// meetings with the people in your building (lane N5c), the draft side's
/// talks (lane N5e), the negotiation calls (lane N5b), a recruit's and a
/// transfer's talks and a college staff's call to you, the high school
/// coach (lane N5a), the group talks (the team talk, the first team
/// meeting, the council: lane N5d), and the older meetings (a parent's
/// call, discipline, the captains, the parents, a call from someone you
/// know, your job interview, the interview rooms...: `meetings`) when
/// someone is across.
pub fn plays(g: &Game, s: &Scene) -> bool {
    // The reward talk after a season over the bar is a choice between what
    // he puts on the table, so it plays by its picks (lane PB3).
    if afm_engine::world::folk::boss::by_picks(s) {
        return false;
    }
    if meetings::plays(s.kind) {
        return g.ai.persona_talks && g.world.as_ref().is_some_and(|w| meetings::has_room(w, s));
    }
    g.ai.persona_talks
        && (matches!(s.kind, Kind::OneOnOne | Kind::DraftTalk)
            || (office::plays(s.kind) && g.world.as_ref().is_some_and(|w| channels::room_of(w, s).is_some()))
            || negotiate::is_call(s)
            || talk::recruit::is_recruit(s.kind)
            || talk::hs_call::is_call(s.kind)
            || group::is_group(s))
}

/// One of the older meetings with nobody across to talk to (a briefing
/// with no staff): it takes no typed line, so none is read onto a chip.
pub fn nobody(g: &Game, s: &Scene) -> bool {
    g.ai.persona_talks
        && g.world.as_ref().is_some_and(|w| {
            (meetings::plays(s.kind) && !meetings::has_room(w, s))
                || (office::plays(s.kind) && channels::room_of(w, s).is_none())
        })
}

/// The room a scene's talk is held in: the open talk's, else the one its
/// lane sets (someone in your building, lane N5c; a negotiation's call,
/// lane N5b; a group's room, lane N5d), else a one-on-one
/// (`channels::room_of`, the engine's one reader, which also tells who a
/// talk is with when a new one begins).
pub fn room_of(w: &World, s: &Scene) -> Room {
    channels::room_of(w, s).unwrap_or_else(|| channels::one_on_one(s))
}

/// The parts a scene's talk is played with: lane N5c's for the people in
/// your building, lane N5e's for the draft side, else lane N1's people and
/// lane N3's deals and requests under a negotiation's own (lane N5b,
/// `negotiate::Played`).
pub fn parts_for<'a>(s: &Scene, played: &'a Played) -> Parts<'a> {
    parts_for_kind(s.kind, played)
}

/// `parts_for` by the scene's kind.
fn parts_for_kind(kind: Kind, played: &Played) -> Parts<'_> {
    if office::plays(kind) || meetings::plays(kind) || kind == Kind::DraftTalk {
        parts_of(kind)
    } else {
        played.parts()
    }
}

/// The lanes' own parts by the scene's kind (lanes N5c and N5e), else lane
/// N1's people and lane N3's deals and requests. The older meetings play on
/// lane N5c's office parts (lane N1's people with what your staff, your
/// boss and other coaches know and do; for anyone else they are lane N1's
/// and N3's own), and the interview rooms on lane N5e's.
pub fn parts_of(kind: Kind) -> Parts<'static> {
    if kind == Kind::CombineTalk {
        afm_engine::world::folk::persona::draft::facet::parts()
    } else if office::plays(kind) || meetings::plays(kind) {
        office::parts()
    } else if kind == Kind::DraftTalk {
        afm_engine::world::folk::persona::draft::facet::parts()
    } else {
        parts()
    }
}

/// What waits on your confirm, by ticket, and how each typed line was
/// heard, so a page drawn again (a reload, another screen and back) still
/// shows both. Neither is saved: a confirm is not in the world until you
/// make it, and "Heard as" is the screen's note on the line.
#[derive(Debug, Default)]
pub struct Waits {
    map: BTreeMap<u64, Waiting>,
    said: BTreeMap<u32, Vec<Heard>>,
    /// Talks whose last line read as a goodbye and wait on your Continue
    /// or End (`wrap_ask`).
    wraps: BTreeSet<u32>,
}

/// One typed line's "Heard as" and marks.
#[derive(Debug, Clone)]
struct Heard {
    words: String,
    heard: String,
    marks: Vec<Value>,
}

/// The most scenes whose lines are remembered. Proposed, not confirmed.
const KEEP_SCENES: usize = 64;

#[derive(Debug)]
struct Waiting {
    scene: u32,
    him: Them,
    /// Each item, until it's confirmed or dropped.
    items: Vec<Option<Confirm>>,
    /// Each item's line as first drawn, read against the world then (a
    /// redraw has no world to read).
    words: Vec<String>,
    /// Each item's read beside it, as first drawn (a recruit's offer: where
    /// it would stand).
    stands: Vec<Option<Value>>,
    born: Instant,
}

impl Waits {
    pub fn prune(&mut self) {
        self.map.retain(|_, w| w.born.elapsed() < WAIT_TTL);
    }
    pub fn len(&self) -> usize {
        self.map.len()
    }
    /// Whether a ticket still holds anything that waits on your confirm.
    pub fn holds(&self, ticket: u64) -> bool {
        self.map.get(&ticket).is_some_and(|w| w.items.iter().any(Option::is_some))
    }
    /// The offer that waits on your confirm in a scene, the last one said.
    pub fn offer_waiting(&self, scene: u32) -> Option<&Offer> {
        self.map.values().rev().filter(|w| w.scene == scene).flat_map(|w| w.items.iter().rev().flatten()).find_map(
            |c| {
                if let Confirm::Offer(o) = c { Some(o) } else { None }
            },
        )
    }
    /// What waits on your confirm in a scene, as the page draws it.
    pub fn pending(&self, scene: u32) -> Vec<Value> {
        self.map
            .iter()
            .filter(|(_, w)| w.scene == scene)
            .flat_map(|(ticket, w)| {
                w.items.iter().enumerate().filter_map(move |(k, c)| {
                    let c = c.as_ref()?;
                    let text = w.words.get(k).cloned().unwrap_or_else(|| confirm_words(c));
                    let mut v = json!({ "cmd": "talk_confirm", "args": { "id": w.scene, "ticket": ticket, "k": k },
                        "text": text });
                    if let Some(Some(r)) = w.stands.get(k) {
                        v["stand"] = r.clone();
                    }
                    Some(v)
                })
            })
            .collect()
    }
    pub(crate) fn remember(&mut self, scene: u32, words: &str, heard: &str, marks: &[Value]) {
        if self.said.len() >= KEEP_SCENES && !self.said.contains_key(&scene) {
            self.said.pop_first();
        }
        self.said.entry(scene).or_default().push(Heard {
            words: words.to_string(),
            heard: heard.to_string(),
            marks: marks.to_vec(),
        });
    }
    /// How your typed lines in a scene were heard, in the order you said them.
    pub fn heard_lines(&self, scene: u32) -> Vec<(String, String, Vec<Value>)> {
        self.said
            .get(&scene)
            .map(|v| v.iter().map(|h| (h.words.clone(), h.heard.clone(), h.marks.clone())).collect())
            .unwrap_or_default()
    }
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }
    /// A talk whose last line read as a goodbye and waits on your answer:
    /// "What you just said wrapped the talk up. Do you want to continue?"
    pub fn wrap_asked(&self, scene: u32) -> bool {
        self.wraps.contains(&scene)
    }
}

/// The parts a talk is played with: lane N1's people and lane N3's deals
/// and requests.
pub fn parts() -> Parts<'static> {
    Parts::today()
}

/// `people_say` on a talk that plays v3: `{id, text}`.
pub fn say(g: &mut Game, id: u32, text: String) -> Reply {
    // Typing on is an answer to "do you want to continue?".
    g.ai.persona.wraps.remove(&id);
    let w = g.world.as_ref().ok_or("No world is loaded.")?;
    let s = w.folk.scenes.iter().find(|s| s.id == id).ok_or("No such meeting.")?;
    let room = room_of(w, s);
    let played = Played::new(w, s);
    let p = parts_for(s, &played);
    let (card, keys) =
        if group::is_group(s) { super::group::ear(w, s, &room, &p, &text) } else { cards::ear(w, s, &room, &p, &text) };
    let body = card.text(&format!("{} ({})", crate::views::date_text(w.today), w.today));
    let req = match card.calls.is_empty() {
        true => ear::request(&body),
        false if card.careful => ear::request_careful(&body),
        false => ear::request_waiting(&body),
    };
    if let Some(f) = g.ai.browser_fake() {
        f.push(ear::EAR, Ok(stand_in(&card)));
    }
    let at = s.lines.len();
    let next = ear_step(id, at, text, keys);
    tickets::start(g, req, next, false).map(|t| json!({ "ticket": t })).map_err(|f| f.note())
}

/// The browser build's stand-in ear (`AFM_AI_FAKE=1`): a line with a
/// question mark is a question about how he's doing, one that says
/// "promise" a promise of a start by midseason, one that says "bench" a
/// decision to bench him (it waits on your confirm), one that says "offer"
/// a deal with its first number as millions a year and its second as years
/// ("I'll offer 8 for 3"); anything else touches nothing. It lets the page's marks and confirm cards be checked in the
/// browser with no key.
pub(crate) fn stand_in(card: &super::EarCard) -> Value {
    let line = card.line.to_lowercase();
    let mut acts = Vec::new();
    let act = |kind: &str, what: &str, topic: &str, when: &str| {
        json!({ "act": kind, "topic": topic, "about": "", "claim": "none", "value": "",
            "deal": "none", "what": what, "when": when, "words": "" })
    };
    if line.contains('?') {
        acts.push(act("question", "", "Mood", ""));
    }
    if line.contains("promise") {
        acts.push(act("promise", "start", "none", "midseason"));
    }
    if line.contains("bench") {
        acts.push(act("decision", "benched", "none", ""));
    }
    if line.contains("offer") {
        let mut n = line.split(|c: char| !c.is_ascii_digit() && c != '.').filter_map(|x| x.parse::<f64>().ok());
        let mut a = act("offer", "", "none", "");
        a["words"] = json!(card.line);
        a["gives"] = [("money", 1.0e6), ("years", 1.0)]
            .iter()
            .filter_map(|(k, by)| n.next().map(|x| json!({ "give": k, "number": x * by, "who": "" })))
            .collect();
        acts.push(a);
    }
    // A promise on a fact the game doesn't keep (custom promises lane PW2):
    // "Heard as" names what's missing.
    if line.contains("jersey") {
        let mut a = act("promise", "fact", "none", "");
        a["fact"] = json!({ "key": "no_fact", "arg": "", "mark": "is", "number": null, "times": false,
            "seasons": 0, "side": "none", "written": false, "missing": "his jersey number" });
        acts.push(a);
    }
    // The manner (coach voice): a "!" or capitals is hot, a curse
    // profane, and a curse with "you" in it aimed at the man.
    let swore = ["fuck", "shit", "damn", "hell"].iter().any(|x| line.contains(x));
    let hot = card.line.contains('!') || card.line.chars().filter(|c| c.is_ascii_uppercase()).count() > 8;
    let manner = json!({
        "heat": if hot { "hot" } else { "even" },
        "language": if swore { "profane" } else { "clean" },
        "aim": if swore && line.contains("you") { "man" } else { "out" },
        "care": "neutral",
        "say": if line.contains('?') { "ask" } else { "tell" },
    });
    let v = json!({ "acts": acts, "hits": [], "dodged": false, "not_talk": false, "manner": manner });
    afm_ai::fake::body(&v.to_string(), 900, 60)
}

/// The ear's step, inside `ai_poll` under the lock.
fn ear_step(id: u32, at: usize, words: String, keys: super::EarKeys) -> Next {
    Box::new(move |g, r| {
        let reply = match r {
            Ok(x) => x,
            Err(f) => return Step::off(&f),
        };
        let Some(v) = reply.json else { return Step::off(&Failure::BadReply("no reading".into())) };
        let Some(mut er) = ear::reply(&v) else { return Step::off(&Failure::BadReply("no reading".into())) };
        let Some(w) = g.world.as_mut() else { return Step::Done(tickets::off("No world is loaded.")) };
        let Some(s) = w.folk.scenes.iter().find(|s| s.id == id).cloned() else {
            return Step::Done(tickets::off("No such meeting."));
        };
        if s.done || s.lines.len() != at {
            return Step::Done(tickets::off(crate::live_talk::say::MOVED_ON));
        }
        let room = match store::room(w, id) {
            Some(r) => r,
            None => {
                let r = room_of(w, &s);
                store::begin(w, id, r.clone());
                r
            }
        };
        let played = Played::new(w, &s);
        // The man the talk is about: the player across, or a call's client,
        // prospect or trade target.
        let about = match talk::across(&room) {
            Some(Them::Player(pid)) => Some(pid),
            _ => negotiate::subject(w, played.facet),
        }
        .and_then(|pid| folk::person(w, pid));
        super::actions::answer_only(&s, &mut er);
        let tags = ear::Tags::on(w, about);
        let reading = tags.resolve(&er, &keys);
        // A line the ear read as a goodbye doesn't close the talk by itself:
        // it counts as said and you're asked whether to wrap up
        // (`ear::ask_wrap`).
        let (reading, wrap_ask) = ear::ask_wrap(ear::asks_once(ear::sent_out(reading, &room, &words)), &words);
        let reading =
            if matches!(talk::across(&room), Some(Them::Player(_))) { ear::own_work(reading) } else { reading };
        let promises = tags.promises(&er, &keys);
        // What the line is for decides how its content lands (the ear reads
        // a line's purpose, items 4 to 15): a sting said to rally is a lift,
        // a dare is a dare, a future he earns said to encourage him is no
        // promise unless you give your word.
        let reading = afm_engine::world::folk::persona::purpose::recast(w, &room, &words, reading);
        let mut plans = tags.plans(&er, &keys, &words, false);
        let (reading, mut promises) = ear::plan_holds(reading, promises, &er, &words);
        if reading.purpose.is_some_and(|p| p.encourages())
            && !afm_engine::world::folk::persona::purpose::word_given(&words)
        {
            promises.clear();
            plans.clear();
        }
        let is_group = group::is_group(&s);
        // In a staff room the coach the line fits answers it, himself (Cain
        // 2026-11-17: one nameless "he" answered for the holdover staff).
        let room = match coaching::answerer(w, &room, &reading) {
            Some(who) => {
                store::reseat(w, id, who);
                coaching::lead_with(room, who)
            }
            None => room,
        };
        // A line to the whole room, or to one of its groups, is one hit on
        // each man in it (lane N5d; group talks, item 1); a line that calls
        // one man by name at its head is his (group meetings GM2, the night
        // proxy's pick).
        let reading = if is_group {
            let reading = afm_engine::world::folk::persona::floor::to_one(w, &room, &words, reading);
            crowd::expand(w, &room, crowd::aim(w, &room, &words, reading))
        } else {
            reading
        };

        let conv = Conversation {
            parts: parts_for(&s, &played),
            said: Said { scene: id, words: words.clone(), reading, promises, plans },
        };
        let mut t = conv.turn(w, &room, &conv.said.reading);
        // A negotiation's own answer, claim and asks (lane N5b).
        let mut notes = negotiate::said(w, played.facet, &mut t);
        // The game's own actions said in the line (talk replies item 13):
        // each waits on your confirm, or he hears why it can't run.
        super::actions::said(w, &s, &er, &keys, &mut t, &mut notes);
        // The day you gave a recruit in it waits on your confirm too.
        super::actions::dated(w, talk::across(&room), &mut t);
        // The game's own staff notes under his line (a firm recruit: what
        // might unsettle him).
        notes.extend(t.notes.iter().cloned());
        let mut heard = cards::heard(w, &room, &t);
        let on = |f: &dyn Fn(&folk::plans::PlanRead) -> bool| conv.said.plans.iter().any(f);
        let counts = |x: Them, p: &folk::plans::PlanRead| match x {
            Them::Player(pid) | Them::Kin(pid, _) => folk::plans::counts(w, pid, p),
            Them::Coach(c) => folk::plans::coach_counts(w, c, p),
            _ => false,
        };
        let who = if is_group {
            // One man's plan said in the room, or the whole room's.
            on(&|p| {
                let men = afm_engine::world::folk::persona::floor::covers(
                    w,
                    &room,
                    None,
                    p.read.to,
                    &p.read.kind,
                    talk::across(&room).unwrap_or(p.read.to.unwrap_or(Them::Player(0))),
                );
                men.into_iter().any(|x| counts(x, p))
            })
            .then_some("they'll")
        } else {
            talk::across(&room).filter(|&x| on(&|p| counts(x, p))).map(|_| "he'll")
        };
        if let Some(who) = who {
            heard = heard.replace("a plan, not a promise", &format!("a plan {who} count on, not a promise"));
        }
        let mut vc = cards::voice(w, &s, &room, &conv.parts, &t, &words, &keys);
        // A room: how it took the line, by groups (group talks, item 8), for
        // the screen and for the man who answers; and the man who answers
        // after him (item 5), on his own card.
        let read = is_group.then(|| crowd::read(w, &room, &t.hits));
        // The room's sounds are in his ears too (GM1): a loud "Yes sir!" or
        // a laugh before he speaks.
        let sounds = t.crowd.as_ref().map(|c| c.sounds.join(" ")).unwrap_or_default();
        let room_words = |read: &crowd::Read, who: Them| {
            let mut v = vec![
                format!(
                    "{}, every one of them listening",
                    cards::channel_words(room.channel, afm_engine::world::pronoun::Pro::THEY)
                ),
                format!("How the room took the coach's line: {}", read.line(&[])),
            ];
            if !sounds.is_empty() {
                v.push(format!("What the room did out loud, just now: {}", folk::plain(&sounds)));
            }
            // What the room sees of him, and why (GM3): his words fit it,
            // and he can say why when the coach calls him on it.
            v.extend(
                t.crowd
                    .as_ref()
                    .and_then(|c| c.signs.iter().find(|x| x.who == who))
                    .and_then(|x| crowd::sign_card(w, x)),
            );
            v
        };
        if let Some(r) = &read
            && let Some(him) = cards::answering(&room, &t)
        {
            vc.room = room_words(r, him);
            // He speaks from his own take, the one his badge shows (the
            // ear's purpose, item 22).
            if matches!(him, Them::Player(_)) {
                vc.room.push(crowd::own_take(&t.hits, him));
            }
        }
        // One of your coaches asked by name answers for himself, never with
        // his own job or wants in front of his players (GM5).
        if let Some(c) = staff::answering(&room, &t) {
            staff::trim(w, &room, c, &mut vc);
        }
        // Your coach in his room (GM5): backing you, or against you when
        // what's between you is nasty, he speaks right after you and before
        // the room's man, whose card hears his words once they are in. A
        // holdover who stays cool says nothing: his face is on the screen.
        let coach = t.crowd.as_ref().and_then(|c| c.staff).filter(|x| x.1 != crowd::Backing::Cool).map(|(c, b)| {
            let (mut vc_c, t_c, plain) = staff::speaking(w, &s, &room, &conv.parts, &t, &words, &keys, c, b);
            // A coach has no sign of his own in the room's list (GM3): his
            // face is GM5's `faces`.
            if let Some(r) = &read {
                vc_c.room = room_words(r, c);
            }
            (c, vc_c, t_c, plain)
        });
        // The second man speaks after the first, and his card gets the first
        // man's own words once they are said (group meetings GM1).
        let second = t.crowd.as_ref().and_then(|c| c.second).map(|x| {
            let first = t.speaker.map_or(x, |f| f.0);
            let t2 = Turn {
                speaker: Some((x, afm_engine::world::folk::persona::room::Seat::Listener)),
                crowd: Some(crowd::Turned { own: true, ..crowd::Turned::default() }),
                hits: t.hits.clone(),
                heat: t.heat,
                patience: t.patience,
                manner: t.manner.clone(),
                say: afm_engine::world::folk::persona::ear::Say {
                    released: vec![crowd::take_words(w, &t.hits, x, first)],
                    ..Default::default()
                },
                ..Turn::default()
            };
            let mut vc2 = cards::voice(w, &s, &room, &conv.parts, &t2, &words, &keys);
            // The room's verdict on what the line argued is his too (talk
            // arguments lane WA4).
            vc2.weighed = vc.weighed.clone();
            if let Some(r) = &read {
                vc2.room = room_words(r, x);
            }
            let plain = crowd::second_words(w, &t.hits, x);
            Queued { vc: vc2, t: t2, plain: Some(plain), hears: Some(first), notes: Vec::new() }
        });
        conv.apply(w, &t);
        negotiate::applied(w, played.facet, id, &t, &conv.said.promises);
        // The room's read, its sounds, who walked out, the room drifting, a
        // full room that stays quiet (group talks, items 6-8; GM1: one read,
        // the room's sounds, and no line said twice in a meeting).
        if let Some(sc) = w.folk.scenes.iter().find(|x| x.id == id) {
            let past = crowd::narration(sc);
            let mut lines: Vec<String> = Vec::new();
            let together = t.crowd.as_ref().is_some_and(|c| c.together);
            if let Some(r) = &read
                && !(together && r.quiet())
            {
                lines.push(r.line(&past));
            }
            if let Some(c) = &t.crowd {
                // Your staff's faces are part of the read (GM5).
                lines.extend(c.faces.iter().cloned());
                lines.extend(c.sounds.iter().cloned());
                // The men who stand out, by what they show (GM3).
                lines.extend(c.standouts.iter().cloned());
                lines.extend(c.walked.iter().map(|x| crowd::walked_words(w, *x)));
                if c.drift {
                    lines.extend(crowd::fresh(&past, crowd::DRIFTING));
                }
                if c.silent && !c.together {
                    lines.extend(crowd::fresh(&past, crowd::silence(!c.held.is_empty())));
                }
            }
            lines.retain(|l| !l.is_empty());
            if let Some(sc) = w.folk.scenes.iter_mut().find(|x| x.id == id) {
                for l in lines {
                    sc.narrate(l);
                }
            }
        }
        let silent = t.crowd.as_ref().is_some_and(|c| c.silent);
        // What lane N5c makes of it: a reference's read on the coach's page,
        // a boss's no kept on record (the older meetings' bosses too).
        if meetings::plays(s.kind) {
            meetings::after(w, id, &room, &conv.said.reading, &t);
        }
        if office::plays(s.kind) || meetings::plays(s.kind) {
            let lines = office::after(w, id, &room, &conv.said.reading, &t);
            if let Some(sc) = w.folk.scenes.iter_mut().find(|x| x.id == id) {
                for l in lines {
                    sc.narrate(l);
                }
            }
        }
        let marks = marks(w, &t);
        let confirm = waits(g, id, &room, &t);
        // A full room you asked that stays quiet: nobody answers.
        if silent {
            staff_notes(g, id, &notes);
            return Step::Done(done(g, id, Outcome { words, heard, marks, confirm, wrap_ask }));
        }
        let out = Outcome { words, heard, marks, confirm, wrap_ask };
        if g.ai.usable() {
            // The voices in order: your coach first when he speaks, then the
            // room's man hearing him; else the room's man, then the second.
            let mut rest: Vec<Queued> = Vec::new();
            let (vc, t, plain, notes) = match coach {
                Some((c, vc_c, t_c, plain)) => {
                    rest.push(Queued { vc, t, plain: None, hears: Some(c), notes });
                    (vc_c, t_c, Some(plain), Vec::new())
                }
                None => {
                    rest.extend(second);
                    (vc, t, None, notes)
                }
            };
            let (req, card_text) = voice::request(&vc, g.ai.voice().model());
            fake_line(g, &vc, "I hear you, Coach.");
            return Step::Call(req, voice_step(id, out, vc, card_text, t, notes, plain, rest));
        }
        if let Some((_, _, _, plain)) = coach
            && let Some(sc) = g.world.as_mut().and_then(|w| w.folk.scenes.iter_mut().find(|s| s.id == id))
        {
            sc.narrate(plain);
        }
        his_line(g, id, &vc, &t, None, &vc.text());
        if let Some(plain) = second.and_then(|x| x.plain)
            && let Some(sc) = g.world.as_mut().and_then(|w| w.folk.scenes.iter_mut().find(|s| s.id == id))
        {
            sc.narrate(plain);
        }
        staff_notes(g, id, &notes);
        Step::Done(done(g, id, out))
    })
}

/// A voice that follows another on the same line (group talks, item 5;
/// GM1, GM5): his own card and turn, his answer said plainly when his voice
/// fails (none: the game's own fallback line), the man whose words his card
/// hears once they are in, and your staff's notes under his line.
struct Queued {
    vc: VoiceCard,
    t: Turn,
    plain: Option<String>,
    hears: Option<Them>,
    notes: Vec<String>,
}

/// The browser build's stand-in voice: the card's first released line.
fn fake_line(g: &mut Game, vc: &VoiceCard, or: &str) {
    if let Some(f) = g.ai.browser_fake() {
        let line = vc.released.first().cloned().unwrap_or_else(|| or.into());
        f.push(voice::VOICE, Ok(afm_ai::fake::body(&json!({ "line": line, "colour": "" }).to_string(), 600, 40)));
    }
}

/// The voice's step: his words, or the fallback (`plain`, said as it is,
/// never as the card's own words); then the next voice on the line, its
/// card made once this line is in (GM1).
#[allow(clippy::too_many_arguments)]
fn voice_step(
    id: u32,
    out: Outcome,
    vc: VoiceCard,
    card_text: String,
    t: Turn,
    notes: Vec<String>,
    plain: Option<String>,
    mut rest: Vec<Queued>,
) -> Next {
    Box::new(move |g, r| {
        let said = r.ok().and_then(|x| x.json);
        match plain {
            Some(p) if said.as_ref().and_then(|v| voice::read(v, &card_text)).is_none() => {
                if let Some(sc) = g.world.as_mut().and_then(|w| w.folk.scenes.iter_mut().find(|s| s.id == id)) {
                    sc.narrate(p);
                }
            }
            _ => his_line(g, id, &vc, &t, said.as_ref(), &card_text),
        }
        staff_notes(g, id, &notes);
        if !rest.is_empty() {
            let mut x = rest.remove(0);
            if let (Some(w), Some(h)) = (g.world.as_ref(), x.hears) {
                cards::hears_first(w, id, &mut x.vc, h);
            }
            let (req, text) = voice::request(&x.vc, g.ai.voice().model());
            fake_line(g, &x.vc, "I'm with him, Coach.");
            return Step::Call(req, voice_step(id, out, x.vc, text, x.t, x.notes, x.plain, rest));
        }
        Step::Done(done(g, id, out))
    })
}

/// Your staff's notes under his line (a negotiation's: your read of a
/// claim, your cap, the call back to come).
fn staff_notes(g: &mut Game, id: u32, notes: &[String]) {
    let Some(w) = g.world.as_mut() else { return };
    if let Some(s) = w.folk.scenes.iter_mut().find(|s| s.id == id) {
        for n in notes {
            s.narrate(folk::plain(n));
        }
    }
}

/// His line on the scene: the voice's if it passed the filter, else the
/// fallback with the game's own words for what it released.
fn his_line(g: &mut Game, id: u32, vc: &VoiceCard, t: &Turn, said: Option<&Value>, card_text: &str) {
    let Some(w) = g.world.as_mut() else { return };
    let tell = Some(t.say.tell.clone()).filter(|x| !x.is_empty());
    // Who answered: his parents doing the talking, his agent on the money.
    let by = t.speaker.map(|(x, _)| x);
    // What he asked earlier and let go stays let go: the card says so, and
    // the voice still pressed it on every line after (`voice::let_go`, only
    // what presses those asks).
    let read = said.and_then(|v| voice::read(v, card_text));
    let read = match read {
        Some((line, colour)) if !vc.asked_before.is_empty() && !vc.pressing => {
            voice::let_go(&line, &vc.asked_before, !vc.asks.is_empty()).map(|line| (line, colour))
        }
        x => x,
    };
    // His last line when time is up asks nothing new: the call ends right
    // after it, with no line of yours to answer it.
    let read = match read {
        Some((line, colour)) if matches!(t.ends, Some(Ends::Time)) => Some((voice::no_new_question(&line), colour)),
        x => x,
    };
    match read {
        Some((line, colour)) => {
            // What he chose to tell of his life is kept as told, and his
            // question back as his question (talk direction lane TD5).
            let (shared, back) = said.map(|v| voice::picks(v, &line)).unwrap_or_default();
            store::tell(w, &t.say.could, shared.as_deref(), t.say.most);
            let room = store::room(w, id);
            if let Some((about, words)) = back
                && t.ends.is_none()
                && let Some(who) =
                    room.as_ref().filter(|r| !crowd::plays(r)).and_then(|r| by.or_else(|| talk::across(r)))
            {
                store::asked_back(w, id, who, about, words);
            }
            talk::reply(w, id, &line, by, tell, colour);
        }
        None => {
            talk::reply(w, id, &voice::fallback(vc, t), by, tell, None);
            // The game says plainly what he tells: what it decided, then
            // as much of his life as he'd tell at once.
            let told = store::tell(w, &t.say.could, None, t.say.most);
            if let Some(s) = w.folk.scenes.iter_mut().find(|s| s.id == id) {
                for r in t.say.released.iter().chain(&told) {
                    s.narrate(folk::plain(&cards::about_them(vc.pro, r)));
                }
            }
        }
    }
}

/// Each claim you made, as the game marks it.
fn marks(w: &World, t: &Turn) -> Vec<Value> {
    t.claims
        .iter()
        .filter_map(|(f, truth)| {
            let mark = truth.mark()?;
            Some(json!({ "text": format!("{}: {}", f.kind.replace('_', " "), f.value), "mark": mark }))
        })
        .chain(t.promised.iter().filter_map(|k| {
            let p = w.folk.promises.get(*k as usize)?;
            Some(json!({ "text": format!("promise: {}", p.kind.words()), "mark": "later" }))
        }))
        .collect()
}

/// Keeps what waits on your confirm and lists it for the screen.
fn waits(g: &mut Game, id: u32, room: &Room, t: &Turn) -> Vec<Value> {
    if t.confirm.is_empty() {
        return Vec::new();
    }
    let Some(him) = talk::across(room) else { return Vec::new() };
    let ticket = tickets::polling(g).unwrap_or(0);
    let f = g.world.as_ref().and_then(|w| w.folk.scenes.iter().find(|s| s.id == id).map(|s| (w, s)));
    let words: Vec<String> = t
        .confirm
        .iter()
        .map(|c| match (c, f) {
            (Confirm::Offer(o), Some((w, s))) => {
                let mut text =
                    negotiate::confirm_words(w, negotiate::facet(w, s), o).unwrap_or_else(|| confirm_words(c));
                // With a day on it, what the day means is on the card.
                if let Some(Dated::With(by)) = t.dated {
                    text.push_str(&format!(
                        ". It's his until {}: without his word by then the offer is gone, and his place goes to the next man.",
                        afm_engine::calendar::date_words(by)
                    ));
                }
                text
            }
            (Confirm::Request(r @ Ask::Money(_)), Some((w, _))) => {
                format!("Go ahead: {}", asks::request_words_in(w, r))
            }
            // The man it's on, by name (Cain 2026-11-16: "his coach is let
            // go" on the card for letting the coordinator himself go).
            (Confirm::Decision(d), Some((w, _)))
                if !matches!(d, Decision::CoachLetGo) || matches!(him, Them::Coach(_)) =>
            {
                format!("Make it so: {}", channels::decision_named(*d, &folk::plain(&channels::name(w, him))))
            }
            // An ask put to someone else in the room: his name on it.
            (Confirm::RequestOf(doer, r), Some((w, _))) => {
                format!("Go ahead: {} ({})", asks::request_words_in(w, r), folk::plain(&channels::name(w, *doer)))
            }
            _ => confirm_words(c),
        })
        .collect();
    // A recruit's offer shows your staff's read of where it would stand,
    // and the offer it replaces (recruit negotiation, items 1 and 3).
    let reads: Vec<Option<Value>> = t
        .confirm
        .iter()
        .map(|c| match (c, f) {
            (Confirm::Offer(o), Some((w, s))) if talk::recruit::is_recruit(s.kind) => {
                talk::recruit::card_read(w, him, o).map(|(r, was)| {
                    let mut v = json!({ "words": r.words, "tone": r.tone, "m": (r.meter * 20.0).round() / 20.0 });
                    if let Some(was) = was {
                        v["replaces"] = json!(format!("Replaces the offer his family is weighing: {was}"));
                    }
                    v
                })
            }
            _ => None,
        })
        .collect();
    let list: Vec<Value> = words
        .iter()
        .enumerate()
        .map(|(k, text)| {
            let mut v = json!({ "cmd": "talk_confirm", "args": { "id": id, "ticket": ticket, "k": k }, "text": text });
            if let Some(Some(r)) = reads.get(k) {
                v["stand"] = r.clone();
            }
            v
        })
        .collect();
    g.ai.persona.map.insert(
        ticket,
        Waiting {
            scene: id,
            him,
            items: t.confirm.iter().cloned().map(Some).collect(),
            words,
            stands: reads,
            born: Instant::now(),
        },
    );
    list
}

/// Actions you said on your word in a talk his own mind plays (lane MT2,
/// talks as a shortcut): kept by the line's ticket as the old route keeps
/// its own, so `talk_confirm` runs them through the same screens'
/// commands. The screen's list of them.
pub fn hold(
    g: &mut Game,
    id: u32,
    him: Them,
    actions: Vec<afm_engine::world::folk::persona::ear::Action>,
) -> (u64, Vec<Value>) {
    let Some(ticket) = tickets::polling(g).filter(|_| !actions.is_empty()) else { return (0, Vec::new()) };
    let words: Vec<String> = actions.iter().map(|a| a.card.clone()).collect();
    let list = words
        .iter()
        .enumerate()
        .map(|(k, text)| json!({ "cmd": "talk_confirm", "args": { "id": id, "ticket": ticket, "k": k }, "text": text }))
        .collect();
    let stands = vec![None; actions.len()];
    let items = actions.into_iter().map(|a| Some(Confirm::Action(a))).collect();
    g.ai.persona.map.insert(ticket, Waiting { scene: id, him, items, words, stands, born: Instant::now() });
    (ticket, list)
}

fn confirm_words(c: &Confirm) -> String {
    match c {
        Confirm::Request(Ask::Other(x)) if x == talk::recruit::VISIT => "Set his official visit".into(),
        Confirm::Offer(o) => format!("Make the offer: {}", folk::plain(&o.words)),
        Confirm::Request(r) | Confirm::RequestOf(_, r) => format!("Go ahead: {}", asks::request_words(r)),
        Confirm::Decision(d) => format!("Make it so: {}", channels::decision_words(*d)),
        Confirm::Action(a) => a.card.clone(),
    }
}

/// `talk_confirm {id, ticket, k, yes}`: runs what you confirmed by the
/// game's own rules, or drops it.
pub fn confirm(g: &mut Game, args: &Value) -> Reply {
    let id = args.get("id").and_then(Value::as_u64).ok_or("Missing id.")? as u32;
    let ticket = args.get("ticket").and_then(Value::as_u64).ok_or("Missing ticket.")?;
    let k = args.get("k").and_then(Value::as_u64).ok_or("Missing k.")? as usize;
    let yes = args.get("yes").and_then(Value::as_bool).unwrap_or(true);
    let wt = g.ai.persona.map.get_mut(&ticket).ok_or("That answer is gone.")?;
    if wt.scene != id {
        return Err("That isn't on the table.".into());
    }
    let him = wt.him;
    // Each item is confirmed or dropped once; the rest stay.
    let item = wt.items.get_mut(k).and_then(Option::take).ok_or("That isn't on the table.")?;
    if wt.items.iter().all(Option::is_none) {
        g.ai.persona.map.remove(&ticket);
    }
    // A move that is the meeting's own decision (letting the coach go in
    // his firing meeting, a punishment in a discipline meeting) lands as
    // the meeting's own answer and closes it, so ending the talk leaves
    // nothing that still waits on you (`wrap::own_answer`; Cain 2026-12-10:
    // "why does this show up while i made no promise to rehire them").
    if yes {
        let w = g.world.as_mut().ok_or("No world is loaded.")?;
        let open = w.folk.scenes.iter().find(|s| s.id == id && !s.done);
        let own = open.and_then(|s| talk::wrap::own_answer(s, him, &item));
        if let Some(code) = own {
            talk::wrap::decide(w, id, code)?;
            return g.run("people_scene", &json!({ "id": id }));
        }
    }
    // The game's own actions run through the screens' commands (talk
    // replies item 13): one you said, or an ask he agreed to that a screen
    // makes real. A "Not that" on your word to him about his work leaves
    // it a promise he holds you to.
    let action = match &item {
        Confirm::Action(a) => Some(a.clone()),
        Confirm::Request(r) => g.world.as_ref().and_then(|w| super::actions::of_request(w, him, r)),
        Confirm::Decision(d) => g.world.as_ref().and_then(|w| super::actions::of_decision(w, him, *d)),
        _ => None,
    };
    if let Some(a) = action {
        let lines = if yes {
            // An ask or a decision keeps its own effects on him (his take,
            // his mood); the screen then makes the move itself.
            let mut out: Vec<String> = match &item {
                Confirm::Action(_) => Vec::new(),
                _ => g.world.as_mut().map(|w| run(w, id, him, &item)).unwrap_or_default(),
            };
            out.retain(|l| !l.starts_with("He agreed to "));
            out.extend(super::actions::run(g, &a));
            out
        } else {
            g.world.as_mut().and_then(|w| super::actions::dropped(w, &a)).into_iter().collect()
        };
        // An action on your word in a talk his own mind plays: done, it is
        // your word kept; turned down, your word stands as he holds it.
        crate::live_talk::mind::player::acted(g, ticket, &a, yes);
        if let Some(s) = g.world.as_mut().and_then(|w| w.folk.scenes.iter_mut().find(|s| s.id == id)) {
            for l in lines {
                s.narrate(l);
            }
        }
        return g.run("people_scene", &json!({ "id": id }));
    }
    let w = g.world.as_mut().ok_or("No world is loaded.")?;
    if yes {
        let lines = office::confirm(w, id, him, &item).unwrap_or_else(|| run(w, id, him, &item));
        if let Some(s) = w.folk.scenes.iter_mut().find(|s| s.id == id) {
            for l in lines {
                s.narrate(l);
            }
        }
    }
    g.run("people_scene", &json!({ "id": id }))
}

/// What a line to a talk that is over gets: the meeting waits on your
/// decision.
pub const OVER: &str = "The talk is over. What's left is your call.";

/// `talk_wrap`: `{id}` ends the talk the way a goodbye does, with no cost
/// for leaving (thread "Let talking end meetings cleanly"): a one-on-one
/// lands as its end chip does, a meeting closes with what you didn't argue
/// standing, and a decision it holds that still waits on you moves to its
/// own screen (`talk::wrap`). Only on a talk that plays v3. With `keep: true` it is the
/// answer Continue to "What you just said wrapped the talk up": the talk
/// stays open as if the line hadn't ended it.
pub fn wrap(g: &mut Game, args: &Value) -> Reply {
    let id = args.get("id").and_then(Value::as_u64).ok_or("Missing id.")? as u32;
    g.ai.persona.wraps.remove(&id);
    if args.get("keep").and_then(Value::as_bool).unwrap_or(false) {
        return g.run("people_scene", &json!({ "id": id }));
    }
    let w = g.world.as_ref().ok_or("No world is loaded.")?;
    let s = w.folk.scenes.iter().find(|s| s.id == id).ok_or("No such meeting.")?;
    if s.done {
        return Err("That talk is over.".into());
    }
    if !plays(g, s) {
        return Err("This talk ends on its own picks.".into());
    }
    let w = g.world.as_mut().ok_or("No world is loaded.")?;
    talk::end(w, id);
    g.run("people_scene", &json!({ "id": id }))
}

/// Runs one confirmed item: a request through `Acting::run`, an offer
/// through its desk (a negotiation's, lane N5b; a recruit's, lane N5a) or
/// lane N3's `agree`, a cut through the desk and any other decision on its
/// own screen until its lane wires it.
fn run(w: &mut World, scene: u32, him: Them, c: &Confirm) -> Vec<String> {
    let played = match w.folk.scenes.iter().find(|s| s.id == scene) {
        Some(s) => Played::new(w, s),
        None => Played::of(negotiate::Facet::None),
    };
    let kind = w.folk.scenes.iter().find(|s| s.id == scene).map_or(Kind::OneOnOne, |s| s.kind);
    let recruit = w.folk.scenes.iter().find(|s| s.id == scene).cloned().filter(|s| talk::recruit::is_recruit(s.kind));
    match c {
        // A recruit's visit: the desk sets it on its first open date, and
        // he may still say no.
        Confirm::Request(Ask::Other(x)) if x == talk::recruit::VISIT => {
            vec![recruit.map_or_else(|| "That talk is over.".into(), |s| talk::recruit::set_visit(w, &s))]
        }
        // A recruit's offer: weighed again as you confirm (nothing moved
        // in between). Taking time, it's left with his family and they
        // answer on their day; a yes is made real on the recruiting desk.
        Confirm::Offer(o) if recruit.is_some() => match talk::DEALS.weigh(w, him, o) {
            Weighed::Later(by) => {
                // A raise while they decide replaces the first number
                // (recruit negotiation, item 3).
                let replaced = talk::recruit::left_with(w, him);
                deals::offered(w, him, o, &Weighed::Later(by));
                let by = w.folk.live.persona.owed.iter().find(|x| x.with == him).map_or(by, |x| x.by);
                let mut out = vec![format!(
                    "You leave it with them: {}. Their answer comes by {}.",
                    folk::plain(&o.words),
                    afm_engine::calendar::date_words(by)
                )];
                if let Some(was) = replaced {
                    out.push(format!("It replaces the offer you left with them before ({was})."));
                }
                out
            }
            Weighed::Yes => {
                let a = deals::agree(w, &talk::DEALS, him, o);
                let mut out = vec![format!("Agreed: {}.", folk::plain(&o.words))];
                out.extend(a.done.iter().cloned());
                out.extend(talk::recruit::real(w, him, &a));
                // His number to commit today: he commits on your confirm
                // (recruit negotiation, items 2 and 5).
                out.extend(talk::recruit::commit_on_offer(w, him));
                // Else the day you named goes on it (exploding offers).
                out.extend(talk::dates::with_offer(w, him, o));
                // Committed (on the money's own check or here), he has
                // nothing left to get back to you on.
                if talk::recruit::committed_to_you(w, him) {
                    for x in &mut out {
                        if let Some(k) = x.find(" He'll get back to you by ") {
                            let end = x[k + 1..].find(". ").map_or(x.len(), |e| k + 1 + e + 1);
                            x.replace_range(k..end, "");
                        }
                    }
                }
                out
            }
            _ => vec!["They've thought better of it: it's off the table.".into()],
        },
        Confirm::Request(r) => {
            let ran = parts_for_kind(kind, &played).acting.run(w, him, r);
            ran.done
        }
        // An ask put to someone else in the room runs on him (ear audit
        // item 4): your scout's look, an agent's word in the right ears.
        Confirm::RequestOf(doer, r) => parts_for_kind(kind, &played).acting.run(w, *doer, r).done,
        Confirm::Offer(o) => {
            if let Some(lines) = negotiate::make_real(w, played.facet, him, o) {
                return lines;
            }
            // Lane N3 makes it real: its promises through P1, his lean,
            // and the deal kept with your words.
            let a = deals::agree(w, &talk::DEALS, him, o);
            let mut out = vec![format!("Agreed: {}.", folk::plain(&o.words))];
            out.extend(a.done);
            // What your player gives back for it is his side of the same
            // deal, and starts with yours.
            if asks::own(w, him) && matches!(him, Them::Player(_)) {
                for r in o.back.iter().filter(|r| !asks::costs_you(r)) {
                    out.extend(parts_for_kind(kind, &played).acting.run(w, him, r).done);
                }
            }
            out
        }
        Confirm::Decision(d) => decide::run(w, him, *d)
            .or_else(|| negotiate::decide(w, him, *d))
            .unwrap_or_else(|| vec![format!("Make it real on its own screen: {}.", channels::decision_words(*d))]),
        // Run through the screens before this (`confirm`).
        Confirm::Action(_) => Vec::new(),
    }
}

/// What a line came to: your words, how they were heard, the marks and what
/// waits on your confirm.
struct Outcome {
    words: String,
    heard: String,
    marks: Vec<Value>,
    confirm: Vec<Value>,
    /// Your line read as a goodbye: the page asks whether to wrap up.
    wrap_ask: bool,
}

/// The poll's done answer: "Heard as", the marks, what waits on your
/// confirm, and the scene's normal reply.
fn done(g: &mut Game, id: u32, out: Outcome) -> Value {
    let Outcome { words, heard, marks, confirm, wrap_ask } = out;
    if wrap_ask {
        g.ai.persona.wraps.insert(id);
    }
    g.ai.persona.remember(id, &words, &heard, &marks);
    let reply = g.run("people_scene", &json!({ "id": id })).unwrap_or(Value::Null);
    let mut v = json!({ "state": "done", "heard": heard, "marks": marks, "reply": reply });
    if !confirm.is_empty() {
        v["confirm"] = Value::Array(confirm);
    }
    v
}

#[cfg(test)]
#[path = "talk_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "table_tests.rs"]
mod table_tests;

#[cfg(test)]
#[path = "your_call_tests.rs"]
mod your_call_tests;

#[cfg(test)]
#[path = "your_call_player_tests.rs"]
mod your_call_player_tests;

#[cfg(test)]
#[path = "purpose_tests.rs"]
mod purpose_tests;

#[cfg(test)]
#[path = "voice_model_tests.rs"]
mod voice_model_tests;

#[cfg(test)]
#[path = "cache_tests.rs"]
mod cache_tests;

#[cfg(test)]
#[path = "recruit_tests.rs"]
mod recruit_tests;

#[cfg(test)]
#[path = "future_tests.rs"]
mod future_tests;

#[cfg(test)]
#[path = "fact_tests.rs"]
mod fact_tests;

#[cfg(test)]
#[path = "stay_tests.rs"]
mod stay_tests;

#[cfg(test)]
#[path = "cut_tests.rs"]
mod cut_tests;

#[cfg(test)]
#[path = "n7_tests.rs"]
pub(crate) mod n7_tests;

#[cfg(test)]
#[path = "stake_tests.rs"]
mod stake_tests;

#[cfg(test)]
#[path = "meetings_tests.rs"]
mod meetings_tests;

#[cfg(test)]
#[path = "weighed_tests.rs"]
mod weighed_tests;

#[cfg(test)]
#[path = "weigh_yours_tests.rs"]
mod weigh_yours_tests;

#[cfg(test)]
#[path = "weigh_around_tests.rs"]
pub(crate) mod weigh_around_tests;

#[cfg(test)]
#[path = "wrap_tests.rs"]
mod wrap_tests;

#[cfg(test)]
#[path = "goals_tests.rs"]
mod goals_tests;

#[cfg(test)]
#[path = "commit_tests.rs"]
mod commit_tests;

#[cfg(test)]
#[path = "argument_tests.rs"]
mod argument_tests;

#[cfg(test)]
#[path = "replay_tests.rs"]
mod replay_tests;
#[cfg(test)]
#[path = "straight_tests.rs"]
mod straight_tests;

#[cfg(test)]
#[path = "landing_tests.rs"]
mod landing_tests;

#[cfg(test)]
#[path = "felt_tests.rs"]
mod felt_tests;

#[cfg(test)]
#[path = "personal_tests.rs"]
mod personal_tests;

#[cfg(test)]
#[path = "choose_tests.rs"]
mod choose_tests;

#[cfg(test)]
#[path = "replies_tests.rs"]
mod replies_tests;

#[cfg(test)]
#[path = "job_tests.rs"]
mod job_tests;

#[cfg(test)]
#[path = "own_coaching_tests.rs"]
mod own_coaching_tests;

#[cfg(test)]
#[path = "shortcut_tests.rs"]
mod shortcut_tests;

#[cfg(test)]
#[path = "date_tests.rs"]
mod date_tests;

#[cfg(test)]
#[path = "check_in_tests.rs"]
mod check_in_tests;

#[cfg(test)]
#[path = "booster_tests.rs"]
mod booster_tests;

#[cfg(test)]
#[path = "leverage_tests.rs"]
mod leverage_tests;

#[cfg(test)]
#[path = "leverage_player_tests.rs"]
mod leverage_player_tests;

#[cfg(test)]
#[path = "dodge_tests.rs"]
mod dodge_tests;

#[cfg(test)]
#[path = "leverage_recruit_tests.rs"]
mod leverage_recruit_tests;

#[cfg(test)]
#[path = "offer_flow_tests.rs"]
mod offer_flow_tests;

#[cfg(test)]
#[path = "offer_date_tests.rs"]
mod offer_date_tests;

#[cfg(test)]
#[path = "call_about_tests.rs"]
mod call_about_tests;

#[cfg(test)]
#[path = "speaker_tests.rs"]
mod speaker_tests;

#[cfg(test)]
#[path = "pronoun_tests.rs"]
mod pronoun_tests;

#[cfg(test)]
#[path = "lead_tests.rs"]
mod lead_tests;

#[cfg(test)]
#[path = "direction_tests.rs"]
mod direction_tests;

#[cfg(test)]
#[path = "plan_tests.rs"]
mod plan_tests;
#[cfg(test)]
#[path = "word_tests.rs"]
mod word_tests;

#[cfg(test)]
#[path = "staff_nil_tests.rs"]
mod staff_nil_tests;

#[cfg(test)]
#[path = "season_promise_tests.rs"]
mod season_promise_tests;

#[cfg(test)]
#[path = "repeat_tests.rs"]
mod repeat_tests;

#[cfg(test)]
#[path = "new_coach_tests.rs"]
mod new_coach_tests;

#[cfg(test)]
#[path = "your_call_case_tests.rs"]
mod your_call_case_tests;

#[cfg(test)]
#[path = "owner_press_tests.rs"]
mod owner_press_tests;
