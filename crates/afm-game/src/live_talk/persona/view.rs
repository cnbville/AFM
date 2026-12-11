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

use afm_engine::text::upper_first;
use afm_engine::world::World;
use afm_engine::world::folk::persona::crowd;
use afm_engine::world::folk::persona::gameday::group;
use afm_engine::world::folk::persona::negotiate::Played;
use afm_engine::world::folk::persona::room::{Channel, Group};
use afm_engine::world::folk::persona::talk::{across, stakes};
use afm_engine::world::folk::persona::wants::Kind;
use afm_engine::world::folk::persona::{Them, after, makeup};
use afm_engine::world::folk::{self as folk, claims, talk_points as tp, ties};
use serde_json::{Value, json};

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
        let ideas = match him {
            Them::Player(pid) => {
                let mut v = want_idea(&read).into_iter().collect::<Vec<_>>();
                v.extend(ideas(w, pid));
                v.truncate(MAX_IDEAS);
                v
            }
            _ => ideas_for(w, s, him, &read),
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
    // Your last line read as a goodbye: the page asks whether to wrap up.
    if g.ai.persona.wrap_asked(s.id) && !s.done {
        t["wrap_ask"] = json!(true);
    }
    // What waits on your say-so stays on the page until you answer it.
    let pending = g.ai.persona.pending(s.id);
    if !pending.is_empty() {
        t["confirm"] = json!(pending);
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

/// A point's name inside a sentence: "His slump" reads "his slump", a
/// name keeps its capital.
fn inline(name: &str) -> String {
    let leads = ["His ", "The ", "Your ", "A ", "Losing ", "Winning ", "Missing ", "Wanting ", "Coming "];
    if leads.iter().any(|l| name.starts_with(l)) {
        return afm_engine::text::lower_first(name);
    }
    name.to_string()
}

/// What you could say, from what you know. Fixed order: your word to him,
/// what is on his mind, a friend, his family.
pub fn ideas(w: &World, pid: u32) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let Some(i) = folk::person(w, pid) else { return out };
    // Your promises to him: a broken one first, then the open ones.
    if let Some(to) = Them::Player(pid).promise_to() {
        let mine = || w.folk.promises.iter().filter(move |p| p.to == to);
        for p in mine().filter(|p| p.kept == Some(false)).take(1) {
            out.push(format!("I let you down on {}. I own that.", folk::plain(&p.kind.words())));
        }
        for p in mine().filter(|p| p.kept.is_none()).take(2) {
            out.push(format!("About my word to you: {}. I haven't forgotten it.", folk::plain(&p.kind.words())));
        }
    }
    let sheet = claims::player(w, i);
    for p in tp::chips(&sheet) {
        if matches!(p.kind, claims::Kind::PromiseOpen | claims::Kind::PromiseBroken) {
            continue;
        }
        let name = folk::plain(&tp::chip_name(p));
        out.push(format!("Where's your head on {}?", inline(&name)));
    }
    if let Some(j) = ties::friends(w, pid).into_iter().find_map(|f| folk::person(w, f)) {
        let name = w.people[j].name.split_whitespace().next().unwrap_or("").to_string();
        if !name.is_empty() {
            out.push(format!("How is {name} doing? You two are close."));
        }
    }
    out.push("How are things at home?".into());
    out.truncate(MAX_IDEAS);
    out
}

/// An idea from the top of your read of what he's after: a way into it,
/// never his number.
fn want_idea(read: &after::After) -> Option<String> {
    let first = read.lines.first()?;
    if first.starts_with("You've given him") {
        return None;
    }
    Some(if read.sure == "An early read" {
        "What matters most to you in all this?".into()
    } else {
        format!("Talk to me about {}. What would that look like for you?", first)
    })
}

/// Ideas for anyone who isn't a player of yours (talk replies item 14):
/// your word to him, his counter on the table, the top of your read of
/// what he's after, and what someone in his seat is worth asking.
pub fn ideas_for(w: &World, s: &afm_engine::world::folk::scene::Scene, him: Them, read: &after::After) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    if let Some(to) = him.promise_to() {
        for p in w.folk.promises.iter().filter(|p| p.to == to && p.kept.is_none()).take(1) {
            out.push(format!("About my word to you: {}. I haven't forgotten it.", folk::plain(&p.kind.words())));
        }
    }
    if afm_engine::world::folk::persona::talk::store::open(w, s.id).is_some_and(|o| o.counter.is_some()) {
        out.push("Meet me partway on that number and we have a deal.".into());
    }
    out.extend(want_idea(read));
    let seat: &[&str] = match makeup::kind(w, him) {
        Kind::Staff => &["How is your room coming along?", "Who in your room is ready for more?"],
        Kind::HsCoach => {
            &["Who are the kids in your program I should know about?", "What do your kids need from a staff like mine?"]
        }
        Kind::Family => &["What do you want for him here?", "What worries you about this for him?"],
        Kind::Agent => &["Where does your client need to be?", "What matters to him besides the money?"],
        Kind::Boss => &["What do you need from me this year?", "Where do you see the program in two years?"],
        Kind::Booster => {
            &["What would you like to see your support build?", "What would make you proud of this program?"]
        }
        Kind::Gm => &["What are you looking to do this year?", "Which of your men would you move?"],
        Kind::Recruit | Kind::Transfer => {
            &["What are you looking for in a school?", "Who are you leaning toward, and why?"]
        }
        Kind::OtherCoach => &["What would you need to take this job?", "How would you run your room here?"],
        Kind::Partner => &["Tell me about where you grew up.", "What do you do on a day off?"],
        _ => &[],
    };
    out.extend(seat.iter().map(|x| x.to_string()));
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
        .map(|tm| takeover::captains_of(w, tm).into_iter().map(|i| Them::Player(w.people[i].player.id)).collect())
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
        if let Them::Coach(c) = p.who {
            line.push(upper_first(&afm_engine::world::folk::facts::coach_role(w, c)));
            if crowd::tied_to_old(w, c)
                && let Some(o) = &old_name
            {
                line.push(format!("Came up under {o}"));
            }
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
