//! Your pros' agents calling back (lane N4's owed answers, this facet's
//! part): a contract offer you made your own man in a one-on-one, or one
//! an agent took to his client, is weighed again on its day by the desk's
//! market. A yes is a call you answer (sign or pass); anything else is
//! his counter, made on the desk, on a call that needs nothing from you.

use super::super::ear::Turn;
use super::super::memory::Ready;
use super::super::terms::{DealKind, Weighed};
use super::{BACK, END, PASS, SIGN, agent_of, contract, pay_cut};
use crate::world::World;
use crate::world::folk::scene::{self, Kind, Scene, Who};
use crate::world::folk::{self as folk};

/// Days a call back's deal waits on your answer before it lapses.
pub const READY_DAYS: i32 = 14;

/// The day's call backs, for your seat.
pub(crate) fn day(w: &mut World) {
    let today = w.today;
    let m = &mut w.folk.live.persona;
    if m.ready.is_empty() {
        return;
    }
    // A yes you never answered lapses; its call is over.
    let scenes = &w.folk.scenes;
    m.ready.retain(|r| {
        r.scene == 0 || r.by.days_to(today) < READY_DAYS && scenes.iter().any(|s| s.id == r.scene && !s.done)
    });
    let (due, rest): (Vec<Ready>, Vec<Ready>) =
        std::mem::take(&mut m.ready).into_iter().partition(|r| r.scene == 0 && r.by <= today);
    m.ready = rest;
    for r in due {
        call_back(w, r);
    }
    sign_for_you(w);
}

/// Barred for a stretch: your front office signs the deals he said yes to and
/// passes on his counters, so nothing lapses while you're out.
fn sign_for_you(w: &mut World) {
    if !crate::world::infractions::sitting::stretch(w) {
        return;
    }
    let open: Vec<u32> = w.folk.live.persona.ready.iter().filter(|r| r.scene != 0).map(|r| r.scene).collect();
    for id in open {
        let Some(s) = w.folk.scenes.iter().find(|s| s.id == id && !s.done && s.kind == Kind::Negotiation) else {
            continue;
        };
        let mut s = s.clone();
        let yes = s.picks.iter().any(|p| p.code == SIGN && p.mv == "Sign it");
        super::answer(w, &mut s, if yes { SIGN } else { PASS });
        let how = if yes { "signed it" } else { "passed on his number" };
        let said = format!("Your front office {how} while you're suspended.");
        s.handed = Some("your front office".into());
        s.outcome.push(said.clone());
        let title = s.title.clone();
        scene::close_for_you(w, s);
        crate::world::front_office::tell(w, w.today, format!("{title}: {said}"), false);
    }
}

fn call_back(w: &mut World, mut r: Ready) {
    let Some(i) = folk::person(w, r.player) else { return };
    let name = w.people[i].name.clone();
    let agent = agent_of(w, i);
    let who = agent.map_or_else(|| name.clone(), |a| w.market.agents[a].name.clone());
    let (wd, _) = contract::weigh(w, i, &r.offer);
    let cut = r.offer.kind == DealKind::PayCut;
    let mut s = Scene::new(Kind::Negotiation, w.today, format!("{who} calls back about {name}"));
    s.a = r.player as u64;
    s.b = BACK;
    s.c = agent.map_or(-1, |a| a as i64);
    s.place = "On the phone".into();
    s.who = vec![Who::Player(r.player)];
    s.opened = true;
    s.narrate(format!("{who} calls back about {name}."));
    let mut t = Turn::default();
    let mut notes = Vec::new();
    let yes = wd == Weighed::Yes;
    let lines = contract::words(w, i, &r.offer, &mut t, &mut notes);
    if !yes {
        // His counter goes on the desk as a typed offer's would.
        contract::counter_on_desk(w, i, &r.offer);
    }
    // His number for a pay cut has no page on the desk: it's yours to take
    // on this call.
    let his = match &wd {
        Weighed::Counter(c) if cut => Some(pay_cut::at_his_number(&r.offer, c)),
        _ => None,
    };
    for l in lines.iter().chain(notes.iter()) {
        s.narrate(folk::plain(l));
    }
    w.folk.live.persona.his_lies.extend(t.lies);
    if yes || his.is_some() {
        let take = if his.is_some() { "Take his number" } else { "Sign it" };
        s.pick(SIGN, "\"Let's get it done.\"", take, "warm", "It's signed through your front office.");
        s.pick(PASS, "\"Let me think about it.\"", "Pass for now", "calm", "Nothing is signed.");
        let id = scene::add(w, s);
        r.scene = id;
        if let Some(o) = his {
            r.offer = o;
        }
        w.folk.live.persona.ready.push(r);
    } else {
        s.stops = false;
        s.pick(
            END,
            "\"I'll get back to you.\"",
            "End the call",
            "calm",
            if cut { "His deal stays as it is." } else { "His ask is on your desk." },
        );
        scene::add(w, s);
    }
}
