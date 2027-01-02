//! Your players' one-on-ones on the mind (lane MT2 of
//! `docs/design/talk-understanding.md`, sections 5, 7, 8 and 10).
//!
//! A typed line to one of your college players is one call to his mind
//! (`super::turn`'s steps, on a ticket): his picture from the world, the
//! talk so far from the book, your line. What he decides is booked once
//! and carried out by the world (`mind_player`): the portal's day reads a
//! stay, a go or a wait. Your word, quoted by him, is read onto the
//! promise ledger by the ear on your quoted words alone, in the unit you
//! said, and shown at once with a card to take it back. Trust and mood
//! move once at the talk's end, to where he says he stands.
//!
//! A man who waited thinks again on his day, outside a talk, by one call
//! (`wakes`), started after any command and read back on the next.
//!
//! The same steps play a donor's talk (lane MT1, `super::donor`): each
//! step reads whose mind it is from the talk's `Them` and his frame.
//!
//! The old route (the ear's labels, the game's turn, the voice) still
//! plays everyone else, and your players when `Ai::minds` is off (the
//! comparison group in the tests). With no key nothing here runs: the
//! chips and the formulas answer, starting from what he had decided.
//! Sizes are proposed, not confirmed.

use std::collections::{BTreeMap, BTreeSet};

use afm_ai::{Failure, Request};
use afm_engine::positions::Position;
use afm_engine::world::World;
use afm_engine::world::folk;
use afm_engine::world::folk::persona::Them;
use afm_engine::world::folk::persona::home::{self, Layer};
use afm_engine::world::folk::persona::mind::{Frame, Move, Source, WordState, spoken};
use afm_engine::world::folk::persona::mind_player as mp;
use afm_engine::world::folk::persona::negotiate::pay_cut;
use afm_engine::world::folk::persona::room::{Channel, Room};
use afm_engine::world::folk::persona::speech;
use afm_engine::world::folk::persona::talk::{self, between, channels, leverage, standing, who};
use afm_engine::world::folk::persona::terms::Request as Ask;
use afm_engine::world::folk::scene::{Kind, Scene};
use serde_json::{Value, json};

use super::{
    Exchange, Kind as MindKind, Look, MIND, Outcome, Picture, Ready, donor, first_look, model_for, request_for,
    second_look, wake_request_for,
};
use afm_engine::world::folk::talks;

use crate::live_talk::persona::{Resolve, actions, cards, ear};
use crate::live_talk::tickets::{self, Next, Step};
use crate::{Game, Reply};

/// What the game keeps about mind talks while it runs (never saved): the
/// game's notes for each line, the words you stood by, and the calls of
/// men thinking again.
#[derive(Debug, Default)]
pub struct MindTalks {
    /// The game's notes to send before your next line in a scene.
    next: BTreeMap<u32, Vec<String>>,
    /// The notes each line was sent with, so the talk is sent the same way
    /// again (the cache holds).
    sent: BTreeMap<(u32, u16), Vec<String>>,
    /// Your words you said you stand by ("Do it" on the card).
    stood: BTreeSet<u32>,
    /// Men thinking again: the ticket and the decision it is for.
    wakes: Vec<(u64, u32)>,
    /// The game's actions said on your word, waiting on your confirm: the
    /// line's ticket they are kept under (`persona::talk::hold`) and the
    /// word they are on.
    doing: BTreeMap<u64, (u32, Option<u32>)>,
}

impl MindTalks {
    /// His calls still out, men thinking again.
    pub fn thinking(&self) -> usize {
        self.wakes.len()
    }
}

/// Whether a scene's typed lines play on his mind: a one-on-one with one
/// of your college players, while the mind is on. A talk begun on the old
/// route stays on it.
pub fn plays(g: &Game, s: &Scene) -> bool {
    if !(g.ai.minds && g.ai.persona_talks) || s.kind != Kind::OneOnOne {
        return false;
    }
    let Some(w) = g.world.as_ref() else { return false };
    if talk::store::open(w, s.id).is_some_and(|o| o.lines > 0) {
        return false;
    }
    yours(w, s.a as u32)
}

/// One of your college players (the minds' kind in this lane).
fn yours(w: &World, id: u32) -> bool {
    let Some(i) = folk::person(w, id) else { return false };
    let p = &w.people[i];
    p.stage == afm_engine::world::Stage::College && w.seat_college().is_some_and(|c| p.college == Some(c))
}

/// The talk's frame: today, what he can decide, the dates he knows, the
/// window, the names in his picture and your lines so far.
pub fn frame(w: &World, id: u32, coach_lines: Vec<String>) -> Frame {
    let window = mp::window_for(w, id);
    let moves = folk::person(w, id).map_or_else(Vec::new, |i| mp::moves(w, i, window.as_ref()));
    Frame {
        with: Them::Player(id),
        today: w.today,
        moves,
        events: mp::events(w, id),
        window,
        names: Vec::new(),
        coach_lines,
        means: None,
        pay: pay_cut::cuttable(w, id).ok().flatten(),
        own_work: mp::owns_his_hours(w, id),
    }
}

fn joined(v: &[String]) -> String {
    v.iter().map(|x| x.trim()).filter(|x| !x.is_empty()).map(sentence).collect::<Vec<_>>().join("\n")
}

/// A quote closed once: "...word." with no second full stop.
fn quoted(q: &str) -> String {
    let q = q.trim();
    if q.ends_with(['.', '!', '?']) { format!("\"{q}\"") } else { format!("\"{q}\".") }
}

/// What he waits to see, as part of a sentence: no capital, no stop.
fn clause(x: &str) -> String {
    afm_engine::text::lower_first(x.trim().trim_end_matches(['.', '!', '?', ';', ',']))
}

fn sentence(x: &str) -> String {
    let x = x.trim();
    let end = x.trim_end_matches('"');
    if end.ends_with(['.', '!', '?', ':']) { x.to_string() } else { format!("{x}.") }
}

/// His picture (section 5), from the world as of now: what he knows,
/// never a task, an order, a verdict or a rate. `opening` is how this
/// conversation began, before your first typed line.
pub fn picture(w: &World, id: u32, opening: &[String]) -> Picture {
    let him = Them::Player(id);
    let room = Room { channel: Channel::Phone, present: Vec::new() };
    let wh = who::who(w, him, &room);
    let you = folk::scene::your_name(w);
    // Who he is: himself, his makeup, his football and how he talks.
    let mut who_lines = vec![cards::person(w, him), wh.background.clone()];
    who_lines.extend(wh.personality.iter().cloned());
    who_lines.push(wh.football.clone());
    who_lines.extend(wh.own_game.iter().map(|x| format!("Your own read of your game: {x}")));
    who_lines.extend(speech::habits(w, him, &you).into_iter().map(|x| format!("How you talk: {x}")));
    // His situation today: how he feels, where he stands, his hand.
    let mut sit = standing::words(w, him);
    // His whole hand while his place is on the line or a window is his to
    // act in; otherwise where he stands, with no case for a negotiation.
    let deciding = mp::portal_window(w).is_some() && folk::person(w, id).is_some_and(|i| mp::can_move(w, i));
    let lev = leverage::read(w, None, him);
    let hand = deciding || lev.as_ref().is_some_and(|l| l.on_the_line);
    if let Some(l) = lev.as_ref() {
        sit.extend(l.picture_facts(deciding));
    }
    // A captain knows he is one; with his whole hand it is among the
    // reasons each way.
    let captain = folk::person(w, id)
        .zip(folk::Team::seat(w))
        .is_some_and(|(i, t)| afm_engine::world::folk::captain::is_captain(w, t, i));
    if captain && !hand {
        sit.push("You're a captain: the room listens to you.".to_string());
    }
    // What he knows of his season, his room, your team and the program
    // (talk arguments WA4 on the mind): the facts your claims are checked
    // against, so he weighs them himself.
    if let Some(i) = folk::person(w, id) {
        sit.extend(afm_engine::world::folk::claims::check::known::player(w, i));
    }
    if !opening.is_empty() {
        sit.push(format!("How this conversation began:\n{}", opening.join("\n")));
    }
    // His life: what the world keeps about it, and what you two told each
    // other before. Deeper things he tells when you ask.
    let mut life = Vec::new();
    let bits = home::bits(w, him);
    // The world's lines about him are in the third person.
    life.push("In these lines \"he\" is you.".to_string());
    if !wh.mood.trim().is_empty() {
        life.push(sentence(&afm_engine::text::upper_first(wh.mood.trim())));
    }
    for b in bits {
        match b.layer {
            Layer::Surface => life.push(b.words),
            _ => life.push(format!("{} (private: you tell him if he asks)", sentence(&b.words).trim_end_matches('.'))),
        }
    }
    for (yours, x) in talk::store::shared(w, him) {
        life.push(if yours { format!("The coach told you: {x}") } else { format!("You told the coach before: {x}") });
    }
    // You and him: who the coach is, your history, his own notes and what
    // stands between you.
    let mut btw = vec![format!("The coach: {}.", cards::coach(w))];
    let style = cards::coach_style(w, him, "you", "have");
    if !style.is_empty() {
        btw.push(format!("How the coach talks: {style}."));
    }
    btw.extend(between::words(w, him));
    let m = &w.folk.live.persona.minds;
    let mut notes: Vec<_> = m.notes.iter().filter(|n| n.with == him).collect();
    notes.sort_by_key(|n| n.ticket);
    for n in notes.iter().rev().take(4).rev() {
        btw.push(format!("Your own note after talking with him on {}: {}", spoken(n.day), n.words));
    }
    for wd in m.open_words(him) {
        btw.push(format!("The coach gave you his word on {}: {}", spoken(wd.day), quoted(&wd.quote)));
    }
    for wd in m.words.iter().filter(|x| x.with == him && x.state == WordState::WentBack) {
        btw.push(format!("The coach went back on his word to you: {}", quoted(&wd.quote)));
    }
    if let Some(win) = mp::window_for(w, id)
        && let Some(d) = m.current(him, Some(win.key.as_str()))
    {
        let what = match d.mv {
            Move::PlayBowl => "play in the game".to_string(),
            Move::SkipBowl => "sit the game out".to_string(),
            mv => format!("{} for this window", mv.key()),
        };
        let mut x = format!("On {} you decided to {what}", spoken(d.day));
        if let Some(wt) = d.wait.as_ref() {
            x.push_str(&format!(", waiting to see {} until {}", clause(&wt.to_see), spoken(wt.last)));
        }
        if !d.reason.is_empty() {
            x.push_str(&format!(": {}", d.reason.trim_end_matches('.')));
        }
        btw.push(x);
    }
    let rules = rules(w, id);
    Picture {
        who: joined(&who_lines),
        situation: joined(&sit),
        knows: knows(w, him),
        life: life.join("\n"),
        between: joined(&btw),
        rules,
        money: String::new(),
    }
}

/// Everything he knows a question could be about, for his picture.
pub(super) fn knows(w: &World, him: Them) -> String {
    let parts = crate::live_talk::persona::talk::parts();
    afm_engine::world::folk::persona::brief::of(w, parts.knows, None, him).join("\n")
}

/// The rules he lives under, as a college player knows them.
fn rules(w: &World, id: u32) -> String {
    // How he pays for school is his own fact, on his situation
    // (`standing::words`), never assumed here.
    let mut out = vec![
        "Your head coach decides who plays.".to_string(),
        "Transferring is your own decision: you enter your name in the transfer portal during a window, and once it is in other schools may contact you."
            .to_string(),
    ];
    if folk::person(w, id).is_some_and(|i| !mp::can_move(w, i)) {
        out.push("Staying or transferring isn't open to you right now.".to_string());
    }
    if let Some(i) = folk::person(w, id) {
        out.extend(afm_engine::world::folk::persona::own_pay::card(w, Them::Player(w.people[i].player.id)));
        out.extend(pay_cut::card(w, i));
    }
    if afm_engine::world::bowl_talk::doubt(w, id).is_some() {
        out.push(
            "Sitting out a bowl to get ready for the draft is your own choice. It costs you no scholarship, and many players headed for the draft do it."
                .to_string(),
        );
    }
    out.join("\n")
}

/// The game's lines before your first typed line: how the talk began,
/// after who asked for it when he did (`Scene::his_ask`): the scene's
/// narration says "He asked", which reads as the coach in his picture.
fn opening(s: &Scene, first_typed: usize) -> Vec<String> {
    let asked = s.his_ask.then(|| "[You asked the coach for this meeting. He didn't call you in.]".to_string());
    asked
        .into_iter()
        .chain(s.lines[..first_typed.min(s.lines.len())].iter().map(|l| match l.by {
            0 => format!("[{}]", folk::plain(&l.text)),
            1 => format!("Coach: {}", folk::plain(&l.text)),
            _ => format!("You: {}", folk::plain(&l.text)),
        }))
        .collect()
}

/// The talk so far from the book: each of your lines with his record, and
/// the line in the scene your first typed line took.
fn so_far(g: &Game, w: &World, s: &Scene, him: Them) -> (Vec<Exchange>, Vec<String>, usize) {
    let m = &w.folk.live.persona.minds;
    let mut turns: Vec<_> = m
        .turns
        .iter()
        .filter(|t| t.with == him)
        .filter_map(|t| match t.source {
            Source::Talk { scene, line } if scene == s.id => Some((line, t)),
            _ => None,
        })
        .collect();
    turns.sort_by_key(|x| x.0);
    let first = turns.first().map_or(s.lines.len(), |x| x.0 as usize);
    let mut talk = Vec::new();
    let mut coach = Vec::new();
    for (line, t) in turns {
        let note = m.notes.iter().find(|n| n.ticket == t.ticket && n.with == t.with).map(|n| n.words.clone());
        let mut his = json!({ "line": t.line, "note": note.unwrap_or_default() });
        if let Some(d) = t.decision.and_then(|k| m.decisions.get(k as usize)) {
            his["decision"] = json!({ "move": d.mv.key(), "reason": d.reason });
            if !d.money.is_empty() {
                his["decision"]["money"] = json!(d.money.iter().map(|p| donor::part_json(w, p)).collect::<Vec<_>>());
            }
        }
        if let Some(wd) = t.word.and_then(|k| m.words.get(k as usize)) {
            his["coach_word"] = json!({ "quote": wd.quote });
        }
        let notes = g.ai.mind.sent.get(&(s.id, line)).cloned().unwrap_or_default();
        coach.push(t.coach.clone());
        talk.push(Exchange { notes, coach: t.coach.clone(), his });
    }
    (talk, coach, first)
}

/// The talk's frame for whoever's mind plays it.
fn frame_for(w: &World, him: Them, coach_lines: Vec<String>) -> Frame {
    match him {
        Them::Player(id) => frame(w, id, coach_lines),
        _ => donor::frame(w, him, coach_lines.clone()).unwrap_or(Frame {
            with: him,
            today: w.today,
            moves: Vec::new(),
            events: Vec::new(),
            window: None,
            names: Vec::new(),
            coach_lines,
            means: None,
            pay: None,
            own_work: false,
        }),
    }
}

/// His picture, whoever's mind plays the talk.
fn picture_for(w: &World, him: Them, opening: &[String]) -> Picture {
    match him {
        Them::Player(id) => picture(w, id, opening),
        _ => donor::picture(w, him, opening),
    }
}

/// The stand-in mind's reply for the browser build, by kind.
fn stand_in_for(frame: &Frame, line: &str) -> Value {
    match MindKind::of(frame) {
        MindKind::Player | MindKind::OpenPlayer => stand_in(frame, line),
        MindKind::Donor => donor::stand_in(frame, line),
    }
}

/// `people_say` on a talk his mind plays: `{id, text}`.
pub fn say(g: &mut Game, id: u32, text: String) -> Reply {
    let w = g.world.as_ref().ok_or("No world is loaded.")?;
    let s = w.folk.scenes.iter().find(|s| s.id == id).ok_or("No such meeting.")?;
    let him = Them::Player(s.a as u32);
    say_with(g, id, text, him)
}

/// A typed line to whoever's mind plays the talk (your player, or a donor
/// with lane MT1).
pub fn say_with(g: &mut Game, id: u32, text: String, him: Them) -> Reply {
    // No ticket is booked for a call that can't be sent.
    if let Some(f) = g.ai.why_not(false).or_else(|| g.ai.client().is_none().then_some(Failure::NoKey)) {
        return Err(f.note());
    }
    let w = g.world.as_ref().ok_or("No world is loaded.")?;
    let s = w.folk.scenes.iter().find(|s| s.id == id).ok_or("No such meeting.")?.clone();
    let (talk, mut lines, first) = so_far(g, w, &s, him);
    lines.push(text.clone());
    let mut frame = frame_for(w, him, lines);
    let pic = picture_for(w, him, &opening(&s, first));
    let pic_text = pic.text(&frame);
    frame.names = vec![pic_text.clone()];
    let notes = g.ai.mind.next.get(&id).cloned().unwrap_or_default();
    let model = model_for(&frame, g.ai.voice().model());
    let req = request_for(MindKind::of(&frame), &pic_text, &talk, &notes, &text, &model);
    if let Some(f) = g.ai.browser_fake() {
        f.push(MIND, Ok(stand_in_for(&frame, &text)));
    }
    let at = s.lines.len();
    let ticket = g.world.as_mut().map_or(0, |w| w.folk.live.persona.minds.ticket());
    let line = Line { id, him, at, text, frame, pic: pic_text, notes, ticket };
    let next = first_step(line, req.clone());
    tickets::start(g, req, next, false).map(|t| json!({ "ticket": t })).map_err(|f| f.note())
}

/// One line on its way: everything its steps need.
struct Line {
    id: u32,
    him: Them,
    /// The scene's length when you said it: the talk hasn't moved on.
    at: usize,
    text: String,
    frame: Frame,
    pic: String,
    notes: Vec<String>,
    ticket: u64,
}

fn reply_of(r: Result<afm_ai::Reply, Failure>) -> Result<(Value, u64), Failure> {
    let x = r?;
    let nano = x.nano;
    x.json.map(|v| (v, nano)).ok_or_else(|| Failure::BadReply("no record".into()))
}

fn first_step(line: Line, req: Request) -> Next {
    Box::new(move |g, r| {
        let (v, nano) = match reply_of(r) {
            Ok(x) => x,
            Err(f) => return Step::off(&f),
        };
        match first_look(&line.frame, &line.pic, &line.notes, false, &req, v, nano) {
            Look::Ready(ready) => land(g, line, *ready),
            Look::Failed(why) => failed(&why),
            Look::Again(again) => {
                if let Some(f) = g.ai.browser_fake() {
                    f.push(MIND, Ok(stand_in_for(&line.frame, &line.text)));
                }
                Step::Call(again, second_step(line, nano))
            }
        }
    })
}

fn second_step(line: Line, before: u64) -> Next {
    Box::new(move |g, r| {
        let (v, nano) = match reply_of(r) {
            Ok(x) => x,
            Err(f) => return Step::off(&f),
        };
        match second_look(&line.frame, &line.pic, &line.notes, false, v, before + nano) {
            Outcome::Ready(ready) => land(g, line, *ready),
            Outcome::Failed(why) => failed(&why),
        }
    })
}

/// A line that books nothing: you can say yours again.
fn failed(why: &str) -> Step {
    let mut v = tickets::off(&format!("He didn't answer that one ({why}). Say it again."));
    v["retry"] = json!(true);
    Step::Done(v)
}

/// His checked turn lands: your line and his on the scene, booked once,
/// his decision carried out, your word read onto the ledger.
fn land(g: &mut Game, line: Line, ready: Ready) -> Step {
    let Some(w) = g.world.as_mut() else { return Step::Done(tickets::off("No world is loaded.")) };
    let Some(s) = w.folk.scenes.iter().find(|s| s.id == line.id) else {
        return Step::Done(tickets::off("No such meeting."));
    };
    if s.done || s.lines.len() != line.at {
        return Step::Done(tickets::off(crate::live_talk::say::MOVED_ON));
    }
    let source = Source::Talk { scene: line.id, line: line.at as u16 };
    let k = ready.book(&mut w.folk.live.persona.minds, &line.frame, source, line.ticket);
    let you = folk::scene::your_name(w);
    let name = channels::name(w, line.him);
    let his_line = w.folk.live.persona.minds.turns[k].line.clone();
    if let Some(sc) = w.folk.scenes.iter_mut().find(|s| s.id == line.id) {
        sc.you(&you, line.text.clone());
        if let Some(l) = sc.lines.last_mut() {
            l.typed = Some(line.text.clone());
        }
        if !his_line.trim().is_empty() {
            sc.them(&name, his_line, None);
        }
    }
    g.ai.mind.sent.insert((line.id, line.at as u16), line.notes.clone());
    g.ai.mind.next.remove(&line.id);
    let Some(w) = g.world.as_mut() else { return Step::Done(tickets::off("No world is loaded.")) };
    let turn = w.folk.live.persona.minds.turns[k].clone();
    if let Some(d) = turn.decision {
        carry_out(w, line.him, d);
    }
    let mut heard = booked_words(w, &turn, ready.not_done.as_deref());
    // His word on work of his own starts real sessions; without one, how
    // much he does by himself moves by what he made up his mind to.
    let sworn = ready.checked.rec.work_word.as_deref().filter(|_| !turn.stale);
    if let (Them::Player(id), Some(on)) = (line.him, sworn) {
        heard.extend(mp::work_word(w, id, on));
    } else if let (Them::Player(id), Some(more)) = (line.him, ready.checked.rec.own_work) {
        heard.extend(mp::own_work(w, id, more));
    }
    // His yes or no to another position, before anything you do about him in
    // this line is read against your word.
    let answer = ready.checked.rec.new_position.filter(|_| !turn.stale);
    if let (Them::Player(pid), Some(a)) = (line.him, answer) {
        heard.extend(mp::spot_answer(w, pid, a));
    }
    // A donor's word is judged by the world on a recruit signing, or kept
    // as said (lane MT1): no ledger read.
    let Them::Player(pid) = line.him else {
        heard.extend(donor::word_words(w, &turn));
        return Step::Done(done(g, line.id, &line.text, heard, Vec::new()));
    };
    let condition = ready.checked.rec.coach_word.as_ref().map_or_else(|| "none".to_string(), |c| c.condition.clone());
    // Your word: read onto the ledger once, by the ear on your quoted words
    // alone (section 7). A word he quoted again is the one he holds.
    let word = turn.word.filter(|&wk| w.folk.live.persona.minds.words[wk as usize].promise.is_none());
    let quote = word.map(|wk| w.folk.live.persona.minds.words[wk as usize].quote.clone());
    // What you said you're doing about him: the game's actions are read on
    // those words (walk-on gap W1), on the same call as your word when it
    // holds them.
    let does = ready.checked.rec.coach_does.clone().filter(|d| !quote.as_deref().is_some_and(|q| within(d, q)));
    // What you told him you mean to do, short of your word: read onto the
    // plans he counts on (`folk::plans`). Your word itself is the promise.
    let plan = ready.checked.rec.coach_plan.clone().filter(|p| !quote.as_deref().is_some_and(|q| within(p, q)));
    // A word he quoted again shows the promise it already is.
    let marks = turn
        .word
        .filter(|_| word.is_none())
        .and_then(|wk| ledger_mark(g.world.as_ref()?, wk as usize))
        .into_iter()
        .collect();
    let said = Said {
        id: line.id,
        text: line.text,
        pid,
        word,
        condition,
        marks,
        plan,
        agreed: answer.filter(|a| a.yes).map(|a| a.to),
        less_pay: ready.checked.rec.less_pay.filter(|_| !turn.stale),
    };
    match (quote, does) {
        (Some(q), does) => {
            let Some((req, keys)) = ear_on(g, said.id, &q) else {
                return Step::Done(done(g, said.id, &said.text, heard, Vec::new()));
            };
            Step::Call(
                req,
                Box::new(move |g, r| {
                    let er = r.ok().and_then(|x| x.json).and_then(|v| ear::reply(&v));
                    let read = er.as_ref().zip(g.world.as_ref()).and_then(|(er, w)| {
                        let tags = ear::Tags::on(w, folk::person(w, said.pid));
                        tags.promises(er, &keys).into_iter().next().or_else(|| tags.quoted(&q))
                    });
                    match does {
                        // His words for what you do aren't in your word: one
                        // more read, on them.
                        Some(d) => does_step(g, said, d, Some(read), heard),
                        None => {
                            let acts = er
                                .as_ref()
                                .zip(g.world.as_ref())
                                .map_or_else(Vec::new, |(er, w)| actions::read(w, er, &keys));
                            plan_step(g, said, Some(read), acts, heard)
                        }
                    }
                }),
            )
        }
        (None, Some(d)) => does_step(g, said, d, None, heard),
        (None, None) => plan_step(g, said, None, Vec::new(), heard),
    }
}

/// A line's own parts after his turn is booked, for the reads on your
/// words that follow.
struct Said {
    id: u32,
    text: String,
    pid: u32,
    /// Your new word he quoted, still to read onto the ledger.
    word: Option<u32>,
    condition: String,
    /// The mark of a word he quoted again.
    marks: Vec<Value>,
    /// Your plan as he quoted it, still to read.
    plan: Option<String>,
    /// The new position he said yes to in this line.
    agreed: Option<Position>,
    /// The lower pay he said yes to in this line.
    less_pay: Option<f64>,
}

/// Whether one quote's words sit inside another's.
fn within(part: &str, whole: &str) -> bool {
    afm_engine::world::folk::persona::mind::quoted(part, &[whole.to_string()])
}

/// The ear's call on your quoted words (one call, only when there are new
/// words to read): its request and its card's keys.
fn ear_on(g: &Game, scene: u32, quote: &str) -> Option<(Request, crate::live_talk::persona::EarKeys)> {
    let w = g.world.as_ref()?;
    let s = w.folk.scenes.iter().find(|s| s.id == scene)?;
    let room = channels::one_on_one(s);
    let p = crate::live_talk::persona::talk::parts();
    let (card, keys) = cards::ear(w, s, &room, &p, quote);
    let body = card.text(&format!("{} ({})", crate::views::date_text(w.today), w.today));
    if let Some(f) = g.ai.browser_fake() {
        f.push(ear::EAR, Ok(crate::live_talk::persona::talk::stand_in(&card)));
    }
    Some((ear::request(&body), keys))
}

/// The ear on what you said you're doing about him: the game's actions in
/// it. `read` is your word's ledger read, when there was one.
fn does_step(
    g: &mut Game,
    said: Said,
    does: String,
    read: Option<Option<afm_engine::world::folk::scene::PromiseRead>>,
    heard: Vec<String>,
) -> Step {
    let Some((req, keys)) = ear_on(g, said.id, &does) else {
        return Step::Done(finish(g, said, read, Vec::new(), heard));
    };
    Step::Call(
        req,
        Box::new(move |g, r| {
            let (mut said, mut heard) = (said, heard);
            let er = r.ok().and_then(|x| x.json).and_then(|v| ear::reply(&v));
            let acts = er.as_ref().zip(g.world.as_ref()).map_or_else(Vec::new, |(er, w)| actions::read(w, er, &keys));
            // A plan in the same words is on this reading; one the game can
            // do now waits on your confirm instead.
            if let Some(p) = said.plan.take_if(|p| within(p, &does))
                && !acts.iter().any(Result::is_ok)
            {
                told(g, said.pid, &p, er.as_ref(), &keys, &mut heard);
            }
            plan_step(g, said, read, acts, heard)
        }),
    )
}

/// The ear on your plan as he quoted it, when there is one still to read,
/// then the line's end.
fn plan_step(
    g: &mut Game,
    mut said: Said,
    read: Option<Option<afm_engine::world::folk::scene::PromiseRead>>,
    acts: Vec<Result<afm_engine::world::folk::persona::ear::Action, (String, String)>>,
    heard: Vec<String>,
) -> Step {
    let Some(plan) = said.plan.take() else { return Step::Done(finish(g, said, read, acts, heard)) };
    let Some((req, keys)) = ear_on(g, said.id, &plan) else {
        return Step::Done(finish(g, said, read, acts, heard));
    };
    Step::Call(
        req,
        Box::new(move |g, r| {
            let mut heard = heard;
            let er = r.ok().and_then(|x| x.json).and_then(|v| ear::reply(&v));
            told(g, said.pid, &plan, er.as_ref(), &keys, &mut heard);
            Step::Done(finish(g, said, read, acts, heard))
        }),
    )
}

/// Your plan kept as he heard it (`folk::plans::tell`), after any older
/// one its words change: his trust for that is his own to move in a talk
/// his mind plays.
fn told(
    g: &mut Game,
    pid: u32,
    plan: &str,
    er: Option<&crate::live_talk::persona::EarReply>,
    keys: &crate::live_talk::persona::EarKeys,
    heard: &mut Vec<String>,
) {
    use afm_engine::world::folk::{persona::talk::plans_undone, plans};
    let Some(w) = g.world.as_mut() else { return };
    let mut held = false;
    let mut undone = false;
    if let Some(er) = er {
        let tags = ear::Tags::on(w, folk::person(w, pid));
        for k in plans_undone(w, pid, &tags.resolve(er, keys)) {
            if let Some(x) = plans::withdrawn(w, k as usize) {
                heard.push(x);
                undone = true;
            }
        }
        for p in tags.plans(er, keys, plan, true) {
            held |= plans::tell(w, pid, Some(&p), plan).is_some();
        }
    }
    if held {
        heard.push(format!("He'll count on your plan, short of a promise: {}", quoted(plan)));
    } else if !undone {
        plans::tell(w, pid, None, plan);
    }
}

/// The line's end: your word onto the ledger (when there was a new one),
/// the actions held for your confirm, and the done answer.
fn finish(
    g: &mut Game,
    said: Said,
    read: Option<Option<afm_engine::world::folk::scene::PromiseRead>>,
    mut acts: Vec<Result<afm_engine::world::folk::persona::ear::Action, (String, String)>>,
    mut heard: Vec<String>,
) -> Value {
    let acting = acts.iter().any(Result::is_ok);
    // A move he said yes to is offered on a card, as an ask he agrees to is
    // on every other talk, unless it's on his plan or already on the table.
    if let (Some(to), Some(w)) = (said.agreed, g.world.as_ref())
        && w.training.plan_of(said.pid).moving.is_none_or(|m| m.0 != to as u8)
        && !acts.iter().flatten().any(|a| a.key == "move_position")
        && let Some(a) = actions::of_request(w, Them::Player(said.pid), &Ask::Position(to as u8))
    {
        acts.push(Ok(a));
    }
    // Less pay he said yes to is written on his deal once you confirm.
    if let (Some(x), Some(w)) = (said.less_pay, g.world.as_ref()) {
        match actions::less_pay(w, said.pid, x) {
            Ok(Some(a)) => acts.push(Ok(a)),
            Ok(None) => {}
            Err(why) => acts.push(Err(("nil_agreed".into(), why))),
        }
    }
    let marks = match (said.word, read) {
        (Some(wk), Some(read)) => word_onto_ledger(g, said.id, wk, read, &said.condition, acting, &mut heard),
        _ => said.marks,
    };
    let held = act_on_word(g, said.id, Them::Player(said.pid), said.word, acts, &mut heard);
    done_with(g, said.id, &said.text, heard, marks, held)
}

/// Your quoted word onto the ledger (`mind_player::word_promise`), with
/// what "Heard as" says of it. Its condition is the one his mind read in
/// your words (`condition`), never a keyword's guess; one it couldn't tell
/// keeps the word as said, off the ledger (section 7, point 5). A word
/// that is one of the game's actions (`acting`) is that action, not a
/// promise the ledger judges.
fn word_onto_ledger(
    g: &mut Game,
    scene: u32,
    wk: u32,
    read: Option<afm_engine::world::folk::scene::PromiseRead>,
    condition: &str,
    acting: bool,
    heard: &mut Vec<String>,
) -> Vec<Value> {
    let Some(w) = g.world.as_mut() else { return Vec::new() };
    let quote = w.folk.live.persona.minds.words[wk as usize].quote.clone();
    match read {
        _ if condition == "unclear" => heard.push(format!(
            "Your word \"{quote}\" is kept as you said it: what it depends on isn't clear enough to judge."
        )),
        Some(mut r) => {
            if condition == "none" {
                r.condition.clear();
                r.condition_words.clear();
            } else {
                r.condition = condition.to_string();
            }
            if let Err(why) = mp::word_promise(w, wk as usize, &r, scene) {
                heard.push(format!("Your word \"{quote}\" is kept as you said it: {why}."));
            }
        }
        None if acting => {}
        None => heard
            .push(format!("Your word \"{quote}\" is kept as you said it; the game found nothing in it it can judge.")),
    }
    ledger_mark(w, wk as usize).into_iter().collect()
}

/// The game's actions your word names (talks as a shortcut, talk replies
/// item 13, on this route): each one a screen can do today waits on one
/// confirm card, kept as the old route keeps its own (`persona::talk::hold`)
/// and run through the screens' commands; one it can't is said in "Heard
/// as" and told to him with your next line. The cards, for the screen.
fn act_on_word(
    g: &mut Game,
    scene: u32,
    him: Them,
    wk: Option<u32>,
    acts: Vec<Result<afm_engine::world::folk::persona::ear::Action, (String, String)>>,
    heard: &mut Vec<String>,
) -> Vec<Value> {
    let mut ok = Vec::new();
    for x in acts {
        match x {
            Ok(a) => {
                heard.push(format!("To do: {}. It's done once you confirm it.", actions::card_short(&a.card)));
                ok.push(a);
            }
            Err((_, why)) => {
                heard.push(format!("Can't do that now: {why}"));
                g.ai.mind.next.entry(scene).or_default().push(format!("The coach can't do what he said today: {why}"));
            }
        }
    }
    let (ticket, list) = crate::live_talk::persona::talk::hold(g, scene, him, ok);
    if !list.is_empty() {
        g.ai.mind.doing.insert(ticket, (scene, wk));
    }
    list
}

/// `talk_confirm` on an action your word named: done, your word is kept
/// and he hears it with your next line; turned down, your word stands as
/// he holds it, on the ledger when it was about his own work (the old
/// route's `actions::dropped`), its card to stand by or take back again.
pub fn acted(g: &mut Game, ticket: u64, a: &afm_engine::world::folk::persona::ear::Action, yes: bool) {
    let Some(&(scene, wk)) = g.ai.mind.doing.get(&ticket) else { return };
    if !g.ai.persona.holds(ticket) {
        g.ai.mind.doing.remove(&ticket);
    }
    if yes {
        if let Some(wk) = wk {
            g.ai.mind.stood.insert(wk);
        }
        g.ai.mind
            .next
            .entry(scene)
            .or_default()
            .push(format!("The coach did what he said: {}.", actions::card_short(&a.card)));
        return;
    }
    // Turned down, a word about his own work is on the ledger
    // (`actions::dropped`): your quoted word is that promise.
    let (Some(wk), Some(code), Some(id)) = (wk, a.word, a.about) else { return };
    let Some(w) = g.world.as_mut() else { return };
    if w.folk.live.persona.minds.words.get(wk as usize).is_none_or(|wd| wd.promise.is_some()) {
        return;
    }
    let to = talks::PromiseTo::Player(id);
    let kind = talks::PromiseKind::Work(code);
    if let Some(k) = w.folk.promises.iter().position(|p| p.to == to && p.kind == kind && p.kept.is_none()) {
        let made = w.folk.promises[k].made;
        w.folk.live.persona.minds.words[wk as usize].promise = Some((made, k as u32));
    }
}

/// The mark for your word's promise on the ledger.
fn ledger_mark(w: &World, wk: usize) -> Option<Value> {
    let k = mp::promise_of(w, wk)?;
    let p = w.folk.promises.get(k)?;
    Some(json!({ "text": format!("your word: {}", p.kind.words()), "mark": "later" }))
}

/// Carries out a decision just booked, by whose it is.
fn carry_out(w: &mut World, him: Them, d: u32) {
    match him {
        Them::Player(_) => mp::carry_out(w, d),
        _ => afm_engine::world::folk::persona::mind_donor::carry_out(w, d),
    }
}

/// "Heard as" for a mind's turn: only what was booked (section 7, point 3).
fn booked_words(w: &World, t: &afm_engine::world::folk::persona::mind::Turn, not_done: Option<&str>) -> Vec<String> {
    let m = &w.folk.live.persona.minds;
    let mut out = Vec::new();
    if let Some(d) = t.decision.and_then(|k| m.decisions.get(k as usize)) {
        if let Some(x) = donor::decided_words(w, d) {
            out.push(x);
        } else {
            out.push(match (d.mv, d.wait.as_ref()) {
                (Move::Stay, _) => "He decided: he stays through this window.".to_string(),
                (Move::Go, _) => "He decided: he enters the transfer portal.".to_string(),
                (Move::PlayBowl, _) => "He decided: he plays in the game.".to_string(),
                (Move::SkipBowl, _) => "He decided: he sits the game out.".to_string(),
                (Move::Wait, Some(wt)) if wt.passes => {
                    format!("He decided to wait to see {}, and passes on this window.", clause(&wt.to_see))
                }
                (Move::Wait, Some(wt)) => {
                    format!("He decided to wait to see {}, until {}.", clause(&wt.to_see), spoken(wt.last))
                }
                (mv, _) => format!("He decided: {}.", mv.words()),
            });
        }
    }
    if let Some(why) = not_done {
        out.push(format!("Not done: {why}"));
    }
    if let Some(wd) = t.word.and_then(|k| m.words.get(k as usize)).filter(|wd| wd.source == t.source) {
        out.push(format!("He holds you to your word: {}", quoted(&wd.quote)));
    }
    if let Some(g) = t.given.and_then(|k| m.given.get(k as usize)) {
        out.push(format!("His word to you: {}.", g.terms.trim_end_matches('.')));
    }
    out
}

/// The poll's done answer, as the v3 talk's: "Heard as", the marks, what
/// waits on you and the scene.
fn done(g: &mut Game, id: u32, text: &str, heard: Vec<String>, marks: Vec<Value>) -> Value {
    done_with(g, id, text, heard, marks, Vec::new())
}

/// The done answer with the actions your word named, waiting on your
/// confirm (`held`), first.
fn done_with(g: &mut Game, id: u32, text: &str, heard: Vec<String>, marks: Vec<Value>, held: Vec<Value>) -> Value {
    let heard = heard.join(" ");
    g.ai.persona.remember(id, text, &heard, &marks);
    let reply = g.run("people_scene", &json!({ "id": id })).unwrap_or(Value::Null);
    let mut v = json!({ "state": "done", "heard": heard, "marks": marks, "reply": reply });
    let mut confirm = held;
    confirm.extend(confirm_items(g, id));
    if !confirm.is_empty() {
        v["confirm"] = Value::Array(confirm);
    }
    v
}

/// Your open words booked in this talk, each with its card: "Do it" stands
/// by it, "Not that" takes it back (section 7, point 3).
pub fn confirm_items(g: &Game, scene: u32) -> Vec<Value> {
    let Some(w) = g.world.as_ref() else { return Vec::new() };
    if w.folk.scenes.iter().find(|s| s.id == scene).is_none_or(|s| s.done) {
        return Vec::new();
    }
    let m = &w.folk.live.persona.minds;
    m.words
        .iter()
        .enumerate()
        .filter(|(k, wd)| {
            wd.state == WordState::Open
                && matches!(wd.source, Source::Talk { scene: s, .. } if s == scene)
                && !g.ai.mind.stood.contains(&(*k as u32))
                // An action on it waits on its own card first.
                && !g.ai.mind.doing.iter().any(|(t, x)| x.1 == Some(*k as u32) && g.ai.persona.holds(*t))
        })
        .map(|(k, wd)| {
            let judged = mp::promise_of(w, k)
                .and_then(|p| w.folk.promises.get(p))
                .map(|p| format!(" The game holds you to it as: {}.", p.kind.words()))
                .unwrap_or_default();
            json!({
                "cmd": "talk_take_back",
                "args": { "id": scene, "word": k },
                "text": format!("He holds you to your word: {}{judged} Do it to stand by it; Not that to take it back.", quoted(&wd.quote)),
            })
        })
        .collect()
}

/// `talk_take_back {id, word, yes}`: "Do it" stands by your word; "Not
/// that" takes it back. Before he acted on it, it's gone from the ledger;
/// after, it is going back on your word. He hears it with your next line.
pub fn take_back(g: &mut Game, args: &Value) -> Reply {
    let id = args.get("id").and_then(Value::as_u64).ok_or("Missing id.")? as u32;
    let word = args.get("word").and_then(Value::as_u64).ok_or("Missing word.")? as u32;
    let yes = args.get("yes").and_then(Value::as_bool).unwrap_or(true);
    let w = g.world.as_mut().ok_or("No world is loaded.")?;
    let wd = w.folk.live.persona.minds.words.get(word as usize).cloned().ok_or("That isn't on the table.")?;
    if !matches!(wd.source, Source::Talk { scene, .. } if scene == id) || wd.state != WordState::Open {
        return Err("That isn't on the table.".into());
    }
    if yes {
        g.ai.mind.stood.insert(word);
        return g.run("people_scene", &json!({ "id": id }));
    }
    let (st, line) = mp::take_back(w, word as usize).ok_or("That isn't on the table.")?;
    let said = match st {
        WordState::WentBack => format!("The coach went back on his word to you: \"{}\".", wd.quote),
        _ => format!("The coach took back what he said: \"{}\". It isn't a promise.", wd.quote),
    };
    if let Some(sc) = w.folk.scenes.iter_mut().find(|s| s.id == id) {
        sc.narrate(match st {
            WordState::WentBack => "You went back on your word to him.".to_string(),
            _ => "You took back what you said: it isn't a promise.".to_string(),
        });
        if let Some(l) = line {
            sc.narrate(folk::plain(&l));
        }
    }
    g.ai.mind.next.entry(id).or_default().push(said);
    g.run("people_scene", &json!({ "id": id }))
}

/// Men thinking again outside a talk (section 8, point 4): reads back the
/// calls that came, then starts one for each man the calendar woke. A call
/// that fails leaves the formulas to answer, from what he had decided.
pub fn wakes(g: &mut Game) {
    let out = std::mem::take(&mut g.ai.mind.wakes);
    for (t, d) in out {
        let v = tickets::poll(g, t);
        if v.get("state").and_then(Value::as_str) == Some("wait") {
            g.ai.mind.wakes.push((t, d));
        }
    }
    if !(g.ai.minds && g.ai.persona_talks && g.ai.usable()) {
        return;
    }
    let Some(w) = g.world.as_ref() else { return };
    let mut by: BTreeMap<u32, Vec<String>> = BTreeMap::new();
    for (d, came) in &w.folk.live.persona.minds.pending {
        by.entry(*d).or_default().push(came.clone());
    }
    for (d, came) in by {
        if g.ai.mind.wakes.iter().any(|x| x.1 == d) {
            continue;
        }
        let Some(w) = g.world.as_ref() else { return };
        let Some(dec) = w.folk.live.persona.minds.decisions.get(d as usize).cloned() else { continue };
        let with = dec.with;
        if !matches!(with, Them::Player(_)) && !afm_engine::world::folk::persona::mind_donor::still(w, with) {
            continue;
        }
        let mut frame = frame_for(w, with, Vec::new());
        let pic = picture_for(w, with, &[]).text(&frame);
        frame.names = vec![pic.clone()];
        let said = super::woken(&w.folk.live.persona.minds, &frame, d, &came);
        let model = model_for(&frame, g.ai.voice().model());
        let req = wake_request_for(MindKind::of(&frame), &pic, &said, &model);
        if let Some(f) = g.ai.browser_fake() {
            f.push(MIND, Ok(afm_ai::fake::body(&wake_stand_in().to_string(), 900, 60)));
        }
        let ticket = g.world.as_mut().map_or(0, |w| w.folk.live.persona.minds.ticket());
        let wk = Wake { decision: d, frame, pic, said, ticket };
        let next = wake_first(wk, req.clone());
        if let Ok(t) = tickets::start(g, req, next, false) {
            g.ai.mind.wakes.push((t, d));
        }
    }
}

struct Wake {
    decision: u32,
    frame: Frame,
    pic: String,
    said: Vec<String>,
    ticket: u64,
}

fn wake_first(wk: Wake, req: Request) -> Next {
    Box::new(move |g, r| {
        let (v, nano) = match reply_of(r) {
            Ok(x) => x,
            Err(_) => return wake_failed(g, wk.decision),
        };
        match first_look(&wk.frame, &wk.pic, &wk.said, true, &req, v, nano) {
            Look::Ready(ready) => wake_land(g, wk, *ready),
            Look::Failed(_) => wake_failed(g, wk.decision),
            Look::Again(again) => Step::Call(
                again,
                Box::new(move |g, r| match reply_of(r) {
                    Ok((v, more)) => match second_look(&wk.frame, &wk.pic, &wk.said, true, v, nano + more) {
                        Outcome::Ready(ready) => wake_land(g, wk, *ready),
                        Outcome::Failed(_) => wake_failed(g, wk.decision),
                    },
                    Err(_) => wake_failed(g, wk.decision),
                }),
            ),
        }
    })
}

/// His call didn't come: the formulas answer, from what he had decided.
fn wake_failed(g: &mut Game, decision: u32) -> Step {
    if let Some(w) = g.world.as_mut() {
        w.folk.live.persona.minds.pending.retain(|p| p.0 != decision);
    }
    Step::Done(json!({ "state": "done" }))
}

/// He thought again: booked under the wake, carried out.
fn wake_land(g: &mut Game, wk: Wake, ready: Ready) -> Step {
    let Some(w) = g.world.as_mut() else { return Step::Done(json!({ "state": "done" })) };
    let m = &mut w.folk.live.persona.minds;
    let source = Source::Wake { day: wk.frame.today, decision: wk.decision };
    let k = ready.book(m, &wk.frame, source, wk.ticket);
    m.pending.retain(|p| p.0 != wk.decision);
    let with = m.turns[k].with;
    if let Some(d) = m.turns[k].decision {
        carry_out(w, with, d);
    }
    Step::Done(json!({ "state": "done" }))
}

/// The browser build's stand-in mind (`AFM_AI_FAKE=1`): a line that says
/// "stay" while a window is near decides to stay; one that says "promise"
/// is your word, quoted whole; one that says "film" in an open career has
/// him do more on his own; anything else decides nothing. It lets the page
/// be checked in the browser with no key.
fn stand_in(frame: &Frame, line: &str) -> Value {
    let low = line.to_lowercase();
    let decision = if low.contains("stay") && frame.moves.contains(&Move::Stay) {
        json!({ "move": "stay", "terms": "", "reason": "the coach asked me straight", "wait": null })
    } else {
        Value::Null
    };
    let word = if low.contains("promise") { json!({ "quote": line, "terms": "" }) } else { Value::Null };
    let more = frame.own_work && low.contains("film");
    // "Promise me you'll work on your upper body", "you'll go to class": he
    // says yes to it.
    let sworn = low.contains("promise")
        && [
            "work on",
            "class",
            "tutor",
            "study hall",
            "summer school",
            "special teams",
            "play through",
            "report to camp",
        ]
        .iter()
        .any(|x| low.contains(x));
    let v = json!({
        "line": if decision.is_null() { "Yes, Coach. I hear you." } else { "Alright, Coach. I'm staying." },
        "note": "He talked straight with me.",
        "decision": decision,
        "coach_word": word,
        "coach_does": null,
        "coach_plan": null, "new_position": null,
        "own_work": more.then_some("more"),
        "work_word": sworn.then_some(line),
        "my_word": null,
        "claims": [],
        "standing": { "trust": "higher", "trust_by": "a little", "mood": "same", "mood_by": "none" },
        "motive": null,
        "came_across": { "heat": "calm", "language": "clean", "aimed_at": "the work", "care": "some", "style": "told" }
    });
    afm_ai::fake::body(&v.to_string(), 900, 60)
}

fn wake_stand_in() -> Value {
    json!({
        "line": "", "note": "I thought it over.", "decision": null, "coach_word": null, "coach_does": null, "coach_plan": null, "new_position": null, "work_word": null, "my_word": null,
        "claims": [], "standing": { "trust": "same", "trust_by": "none", "mood": "same", "mood_by": "none" },
        "motive": null,
        "came_across": { "heat": "calm", "language": "clean", "aimed_at": "the work", "care": "none", "style": "told" }
    })
}

/// Who he is, for tests and the replay: his picture as sent.
pub fn picture_text(w: &World, id: u32) -> String {
    let f = frame(w, id, Vec::new());
    picture(w, id, &[]).text(&f)
}

#[cfg(test)]
#[path = "player_tests.rs"]
mod tests;
