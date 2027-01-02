//! Talks replayed on the real model, for a thread with a key: each facet in
//! `AFM_REPLAY` (comma separated; every facet when empty) plays its script,
//! or the lines in `AFM_REPLAY_LINES` (split on `|`), and prints each line
//! with his answer and "Heard as". `AFM_REPLAY_CARDS=1` prints the voice's
//! and the ear's cards too, `AFM_REPLAY_EAR=1` the ear's reading,
//! `AFM_REPLAY_VOICE=sonnet` plays the voice on Sonnet (Haiku when empty) and
//! `AFM_REPLAY_USAGE=1` prints each voice call's tokens (fresh, read from
//! the cache, written to it) and cost, and each talk's totals;
//! `AFM_VOICE_THINK` (low, medium, off) puts that think on every voice call
//! in place of the model's own. `AFM_REPLAY_MIND=1` plays your college
//! players' one-on-ones on their own minds (lane MT2), as the game does;
//! `AFM_REPLAY_MIND_RULES=<file>` sends that file as the mind's rules,
//! `AFM_REPLAY_MIND_MODEL` plays it on that model, `AFM_REPLAY_PICTURE=1`
//! prints his picture and `AFM_REPLAY_PICTURE_EDIT=<file>` changes it by
//! the file's `from => to` lines.
//! Ignored,
//! so CI never runs it:
//! `AFM_AI_KEY="$AFM_LINEBANK_KEY" cargo test --release -p afm-game replay_ -- --ignored --nocapture --test-threads 1`

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use afm_ai::{Failure, Key, Model, Real, Reply, Request};
use afm_engine::world::background::Decider;
use afm_engine::world::folk::cast::{CastRef, Role};
use afm_engine::world::folk::persona::talk::standing;
use afm_engine::world::folk::persona::{Them, office};
use afm_engine::world::folk::scene::{self, Kind, Scene};
use afm_engine::world::folk::{Team, facts, takeover};
use serde_json::{Value, json};

use super::recruit_tests as rt;
use super::tests::{game, ok, talk};
use crate::Game;

/// The candidate's ask in a hiring replay: the scripts' offers ("{a70}",
/// 70% of it) are sized to the man the tiny world draws, as Cain's 2.3 and
/// 2.6 million were to Donte's 3.1.
static ASK: Mutex<f64> = Mutex::new(0.0);

/// A recruit's numbers in the commit replay (recruit negotiation): money a
/// year that leads his list short of his number, and his number.
static NUMS: Mutex<(f64, f64)> = Mutex::new((0.0, 0.0));

fn sized(line: &str) -> String {
    let ask = *ASK.lock().unwrap();
    let mut out = line.to_string();
    for (k, x) in [("{a70}", 0.7), ("{a75}", 0.75), ("{a85}", 0.85), ("{a90}", 0.9), ("{a95}", 0.95)] {
        let n = (ask * x / 10_000.0).round() * 10_000.0;
        out = out.replace(k, &afm_engine::world::folk::persona::terms::money_words(n).replace('$', ""));
    }
    let (mid, commit) = *NUMS.lock().unwrap();
    for (k, n) in [("{mid}", mid), ("{commit}", commit)] {
        out = out.replace(k, &afm_engine::world::folk::persona::terms::money_words(n));
    }
    out
}

/// One call: its label, its card, what came back and, when it answered,
/// the model and its usage.
pub(super) type Call = (String, String, String, Option<(String, afm_ai::Usage)>);

/// The real model, every request and reply kept.
pub(super) struct Kept {
    pub(super) real: Real,
    pub(super) log: Mutex<Vec<Call>>,
}

impl Model for Kept {
    fn call(&self, req: &Request) -> Result<Reply, Failure> {
        let mut req = crate::live_talk::checks::real_voice_tests::think_as_asked(req);
        if req.label == crate::live_talk::mind::MIND {
            // A variant of the mind's rules, tried with no rebuild.
            if let Ok(f) = std::env::var("AFM_REPLAY_MIND_RULES") {
                req.rules = std::fs::read_to_string(f).expect("the rules file");
            }
            if let Ok(m) = std::env::var("AFM_REPLAY_MIND_MODEL") {
                req.think = Some(crate::live_talk::mind::think_for(&m).to_string());
                req.model = m;
            }
            // His picture changed by hand, with no rebuild: each line of the
            // file is `from => to` (`\n` for a new line, `to` may be empty).
            if let Ok(f) = std::env::var("AFM_REPLAY_PICTURE_EDIT")
                && let Some(t) = req.history.first_mut()
            {
                for l in std::fs::read_to_string(f).expect("the edits file").lines() {
                    if let Some((a, b)) = l.split_once(" => ") {
                        t.text = t.text.replace(&a.replace("\\n", "\n"), &b.replace("\\n", "\n"));
                    }
                }
            }
            if std::env::var("AFM_REPLAY_PICTURE").is_ok_and(|v| v == "1")
                && let Some(t) = req.history.first()
            {
                println!("--- his picture ({}) ---\n{}", req.model, t.text);
            }
        }
        let req = &req;
        let r = self.real.call(req);
        let said = match &r {
            Ok(x) => x.text.clone(),
            Err(e) => format!("{e:?}"),
        };
        let used = r.as_ref().ok().map(|x| (req.model.clone(), x.usage));
        self.log.lock().unwrap().push((req.label.clone(), req.user.clone(), said, used));
        r
    }
}

pub(super) fn wait(g: &mut Game, ticket: u64) -> Value {
    let t = Instant::now();
    loop {
        let v = ok(g, "ai_poll", json!({ "ticket": ticket }));
        if v["state"] != "wait" || t.elapsed() > Duration::from_secs(120) {
            return v;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// A real room for a team talk: `n` more men on your roster, a position
/// group each in turn, a third of them starting, two captains (one a side).
pub(super) fn fill_room(w: &mut afm_engine::world::World, n: usize) {
    use afm_engine::player::PlayingTime;
    use afm_engine::positions::Position;
    use afm_engine::world::Stage;
    let p = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    let spots = [
        Position::QB,
        Position::RB,
        Position::WR,
        Position::TE,
        Position::OT,
        Position::IOL,
        Position::IOL,
        Position::EDGE,
        Position::DT,
        Position::LB,
        Position::CB,
        Position::S,
    ];
    let v: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(n).collect();
    // Their seasons here were under the man you replaced, as a real
    // roster's are (group meetings GM3: the spokesman's own story).
    let old = w.folk.takeover.as_ref().and_then(|t| t.old_coach);
    for (k, &i) in v.iter().enumerate() {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(p);
        q.class_of = year - 1 + (k % 4) as i32;
        q.college_seasons = (3 - (k % 4)) as u32;
        let seasons = q.college_seasons as i32;
        q.college_staff = (0..seasons).map(|s| (year - seasons + s, p, old, None)).collect();
        q.last_role = Some(if k % 3 == 0 { PlayingTime::Starter } else { PlayingTime::Backup });
        q.player.position = spots[k % spots.len()];
        q.trust = 0.5;
        w.programs[p].roster.push(i);
    }
    w.programs[p].captains = vec![v[0], v[7]];
}

/// The scripts: what a coach would really say, in order.
fn script(facet: &str) -> &'static str {
    match facet {
        // Cain's sit-down with his general manager (2027-01-02), word for
        // word: a club with no picks in the next draft.
        "gm_picks" => {
            "Okay, now let's talk how we're going to get picks back.|No they don't, if anything they come from losing or trading|We have nothing, we have 0, picks in 2026. That's unacceptable|Who has our first and what did we get for it?|So what would you do first?"
        }
        "ad_goals" => {
            "Good to meet you. What are you looking for from us this year?|I plan on using local recruiting to find unique body compositions, we'll churn out draft pick after draft pick. We're gonna go to a bowl game next year|We're gonna sign a top-6 class in the conference|What do you need from me on the budget side?|Sounds good. Anything else before I go?"
        }
        "ad" => {
            "Thanks for making time. How do you think we're doing so far?|I think the young guys are coming along. I'd like a bigger recruiting budget though.|What would it take for you to sign off on that?|Fair enough. We'll beat our rival this year, you can write that down.|Thanks, I'll let you get back to it."
        }
        "booster" => {
            "Appreciate you coming by. How's the family?|I wanted to say thanks for everything you do for this program.|We're going to beat our rival this year.|What would you like to see from us this season?|Alright, I'll see you at the game Saturday."
        }
        "booster_hires" => {
            "Good to meet you. Anybody you'd want me to look at for the staff?|What's his name?|Why him?|How much did you give the program this year?|Thanks, I'll be in touch."
        }
        "player" => {
            "How are you doing, really?|I know you want more snaps. Tell me what you think you need to work on.|You'll get your shot, but you have to earn it in practice.|Anything going on at home I should know about?|Good talk. My door's always open."
        }
        // Your lead (talk direction TD3): no football today, and his own
        // business waits for the floor.
        "mom" => {
            "No football today. How's your mom doing?|That's good to hear. How's school going?|Anything you want to ask me?"
        }
        // Cain 2026-12-25: a third-round pick after his second season,
        // sent out of the office, answered with the new deal he wanted.
        "door" => {
            "You had a good year. I'm proud of how you handled yourself.|I want you to come back even stronger in the spring.|Good, close the door behind you.|One more thing. Are you happy with your deal?"
        }
        "family" => {
            "How's your family doing?|How's your mom?|Where are you from originally?|I grew up in a small town too. My dad worked at the mill.|Do you have any brothers or sisters?|What do you do on your off days?|Do you have any brothers or sisters?|Good talk, see you at practice."
        }
        // Cain's first meeting (2026-11-17): called in about money, the
        // coach says hello first.
        "meet" => {
            "First time meeting, nice to meet you.|How are you settling in?|Where are you from?|Tell me about your family.|Alright. Let's talk about your NIL.|Good talk, see you at practice."
        }
        "team" => {
            "Listen up. Last week wasn't good enough and you all know it.|We go back to basics this week: tackling, ball security, effort.|Any questions?|Alright, let's go to work."
        }
        // Cain's first team meeting at South Carolina (2026-12-10, group
        // meetings GM1).
        "first_meeting" => {
            "Good to see everyone, welcome back. How is everyone feeling?|Our record the last few years is fucking disgusting. I believe we're gonna turn that the fuck around.|Any questions for me?"
        }
        // A position room with its coach at the board (group meetings GM5):
        // lines to the room, a question to the coach, then the floor. In
        // `position_won` the same coach has come round to you.
        "position_room" | "position_won" => {
            "Alright, D-line. I've watched your tape from last year, and you got pushed around in the run game.|That changes this spring. We're going to be the most physical front in this conference.|Coach, what did you see from this group last year?|Any questions for me?|Alright. Let's go to work."
        }
        "staff" => {
            "Got a minute? How do you feel about your guys right now?|What's the biggest thing holding the unit back?|I want you to spend more time with the young corners this week.|How's your family settling in?|Thanks, good work this week."
        }
        "doctor" => {
            "How are the guys holding up physically?|Anyone I should be worried about for Saturday?|Can we get the banged-up guys some extra treatment this week?|Thanks, keep me posted."
        }
        "recruit_home" => {
            "Thanks for having me in your home. How's his year going?|We see him as a big part of what we're building. What matters most to you in this decision?|He'll get every chance to compete for a starting job as a freshman.|What questions do you have for me?|I appreciate your time tonight."
        }
        // Cain's call (2026-11-22): a senior quarterback with no offers,
        // called by an SEC school that hasn't offered him.
        "evelyn" => {
            "Your athleticism is great but your accuracy is lacking. How confident are you that we'll be able to fix that toghether ?|You don't see your accuracy as a problem ?"
        }
        // Cain's first call to Emmanuel Wright (2026-12-13), an in-state
        // quarterback the old staff never offered: the new head coach
        // leads, word for word.
        "wright" => {
            "Hi, as the new coach of the gamecocks, i immediately looked at the players in state and was confused how the old staff hadn't offered you yet, that's a wrong i expect to right. How are you ?|At QB, you'd face SEC talent every single week and i'm heavily considering to play you as a true freshman. Ofcourse you'd still have to proof yourself but when you go our school, it'll not be to redshirt."
        }
        "recruit_call" => {
            "Hey, it's Coach. How was your game Friday?|We loved your film. What are you looking for in a school?|We'd love to get you on campus for a visit.|Who else is recruiting you hardest right now?|Alright, talk soon."
        }
        // Cain's three lines to Andreas Jones's call, word for word (talk
        // arguments, 2026-12-06). `andreas_fbs` is the same call with two
        // more FBS offers, so line 2 is a lie he catches.
        // Fuad Hoover's mother's call (Cain 2026-12-20), word for word:
        // a high school junior, after Coach Hall left your staff.
        "fuad" => {
            "We'll be running a west-coast system, so he'll get plenty of responsibility, the o-line coach is still here.|The same as it should, he'd be a good prospect but if he plays is ultimately up to him. All i can promise you is that whoever performs plays, if he impresses in camps he'll play.|Could you be a bit more specific ?|He started in high school, he hasn't played for us yet. And it'd be hard to say anything more specific if he's not at our school yetr|It's gone be a test between him and Cameron Glover"
        }
        "andreas" | "andreas_fbs" => {
            "I say, quality determines if you play, not age. If you play well camp, you will get a chance|Sounds to me like you're lacking trust that Andreas is ready. I'm promising you a far shot, but you're unranked, i'm the only FBS school that's promising him a spot. I want him at our school but i'm not going to make promises i can't keep|If you rather have your son play for an FCS team instead of an FBS team where's he promised a real change. That's fine by me"
        }
        // Cain's two lines to Myshawn Brown's father, who called about
        // Coach Hall leaving the staff, word for word (2026-12-20).
        "coach_left" => {
            "Grit, the squad went 2-10 but i saw a drive and willingness. And when you see that grit, you just know this is a town and a city worth fighting for|I'm changing the schemes into becoming the most physical sides of the ball. Offense will morph into a pro-style west-coast and defense will run a 4-3, man zone press."
        }
        // You are the high school coach: the college coach called you.
        "hs_call" => {
            "Hey Coach, good to hear from you. He'll qualify, his grades are fine.|He's a great kid. Shows up early, takes coaching, never a problem.|What's your staff thinking about him?|Thanks for calling, let me know if you need anything else."
        }
        "senior" => {
            "What's on your mind?|Honestly, I think you're a lottery pick.|What are you hearing from the scouts?|What do you want to get done before the draft?|I'll make some calls for you. Proud of you."
        }
        // Cain's talk with his DT (2026-11-16): told he's the first pick at
        // DT, he still asked whether he had a real role.
        "dt" => {
            "How are you feeling about where you're at right now?|How does being a captain sound?|You're already my first pick at DT, but i need more pressures from you. I need you to make the QB uncomfortable, scare the fuck out of him|Good. Keep that up and we'll be fine."
        }
        // The same DT in your fifth year with him: a promise you kept, a
        // talk he remembers, a ruling (Cain 2026-11-16: "it should always
        // check it's relation with me when speaking to me").
        "veteran" => {
            "How are you feeling about where you're at right now?|Remember what we talked about last time?|I need the same from you this year: lead that D-line."
        }
        "oc" => {
            "I've watched the tape from last season. The offense wasn't good enough.|So convince me to let you stay OC.|Why did the run game fall apart late in the year?|What would you change with this group?|I'm letting you go. I appreciate what you did here."
        }
        // A player called into your office about a rule break (talk
        // direction TD1: in Cain's discipline meeting Pinkney spoke first).
        "pinkney" => {
            "Sit down. You know why you're here?|Walk me through Friday night.|That's not good enough. You're running at 6 every morning this week, and you sit the first quarter Saturday.|Anything else you want to tell me?"
        }
        // Cain's holdover defensive coordinator (2026-12-09, leverage lane
        // LV1), word for word: two seasons, 9-16, 38 points a game given up,
        // his deal ending. "Any coach in this position should offer their
        // first born to stay or at least give me a damn good reason."
        "mcneil" => {
            "How do you justify your 9-16 record ? or the fact that you gave up fucking 38 points a game.|that's too vague, i think you're underestimating how bad 38 points per game is|I'm not judging the room, i'm judging you, the DC"
        }
        // A promise in your own words that is slipping (custom promises
        // lane PW5): his card carries what you said, not "your word".
        "word" => {
            "How are you feeling about where you're at right now?|What's on your mind?|I know what I told you. Where do you think things stand?|I still mean it, but you have to win the job in practice this week."
        }
        // Cain's five talks (2026-11-19, talk replies lane A): what each
        // should now get right.
        // A promise that his place wouldn't change, then "you'll be the
        // last": the promise breaks on the spot and he raises it (item 6).
        "sanders" => {
            "Hey kid, how's the family ?|I'll be straight, you haven't progressed as i expected. I've been watching the practice film and it's all decent, but there is nothing popping out to me. I still have trust in you but you'll be the last on the depth chart|since you're athletic numbers are sub-par. You needs to make huge strides as a pocket passer. To start we need your arm strength to improve ASAP|Your arm has to be rated 70, at least if you want a future here"
        }
        // Promises made in this talk stay this talk's (item 5), and he takes
        // them by how much he believes you (item 2).
        "lampkins" => {
            "How are you feeling about where you're at?|I'm not writing you off, but someone with elite hands like yours but not the fastest can be incredibly elite at slot position. So here is my thinking, i want you to be our starting slot, we'll move you from z and x so we can get burners there instead. You'll be the most consistent slot in college|You'll start on slot|You'll see in the winter workouts, you're going to be a star with us"
        }
        // He names his number (item 4) and a yes to it is your offer on his
        // terms (item 3).
        "donte" => {
            "Thanks for coming in. Tell me what you'd do with our offense.|Dynamic West Coast, we moved our best receiver from an outside guy to the slot, he has the most secure hands in college, we put him on a focus to improve his release speed. If you were to sign i'll find you a 6'2+ burner who runs at least a < 4.45|Let me know where your minds at|How does {a70} sound ?|Okay give me a ball-park|How does {a85} sound ?|Okay, {a95} and you're my coordinator. Deal?"
        }
        "donte_yes" => {
            "Thanks for coming in. What would it take to get you here?|How does {a70} sound ?|Okay give me a ball-park|Alright, you've got it. Your number works for me."
        }
        // Cain's interview with Malcolm Finley (2026-12-10, talk direction
        // TD2), word for word: Kentucky's receivers coach, up for
        // offensive coordinator.
        "finley" => {
            "Hey thanks for meeting me this late, as a new HC i'm trying to get the staff put together quick. Tell me a bit about you before we move on to the the technical stuff|I watched your film, and i'm curious. What do you feel like your weakest point is ?|I think you're misunderstanding it, you're not here to talk about a receiver job buddy. I'm thinking of you as our next OC, depending on this talk|I'm not here to feed you what i want, i want to know what YOU want"
        }
        // A high school coach in an interview wants his players recruited as
        // part of the hire and names them (item 7); a yes counts (item 3).
        "merez" => {
            "Thanks for coming in. What are you looking for in this job?|Depends on your family, i see south carolina as a rebuild. A dynasty, i'm planning on being here a long time and winning championships. And South carolina is not a bad place to celebrate winning in hahaha|They'll get free scholarships if that's what you mean|Considere it done|which of the kids do you feel will imrpove our roster?"
        }
        // Talk replies lane B (items 13-15): what you say you'll do runs
        // after one confirm; his number comes down round by round; the read
        // of what he's after sharpens.
        "lampkins_work" => {
            "How are you feeling about where you're at?|I'm putting you on a release project this winter|And i want a focus on your route breaks this week|We'll move you to slot, you'll be our starting slot"
        }
        // A walk-on told he's on scholarship, then a project (walk-on gap
        // W1: the game's actions on your word, on his own mind).
        "walk_on_work" => {
            "How are you feeling about where you're at?|You've earned it. I'm putting you on scholarship, starting this term.|And I'm starting you on a release project this winter"
        }
        "donte_haggle" => {
            "Thanks for coming in. What would it take to get you here?|Okay give me a ball-park|How does {a75} sound ?|I can go to {a85}|{a90}, that's as far as I can go right now|Alright, {a95}. Deal?"
        }
        // A coach of yours asked about his own coaching (talk direction TD6):
        // his weak spot, his best, then a jab at it.
        // Recruit negotiation (2026-12-19): an offer ahead of his other
        // school short of his number, the ask to commit, what it would
        // take, then his number; each offer confirmed.
        "commit_work" => {
            "We'd love to have you here. We're offering you a scholarship and {mid} a year in NIL.|Would you commit to us today?|What would it take for you to commit?|Okay. We'll make it {commit} a year.|Great, thank you."
        }
        "own_coaching" => {
            "Got a minute? Be honest with me: what's the one thing you need to get better at as a coach?|And what are you best at?|What would your players say about you?|Thanks, good talk."
        }
        _ => "Hello.|How are you?",
    }
}

/// Opens the facet's talk: (the game, the talk's id).
fn open(facet: &str) -> Option<(Game, u32)> {
    let cast = |g: &mut Game, role: Role| -> Option<u32> {
        let r = {
            let w = g.world.as_mut().unwrap();
            let team = Team::seat(w).unwrap();
            office::cast_them(w, CastRef::new(team, role, 0))
        };
        let Them::Cast(r, _) = r else { return None };
        let v = ok(g, "people_sitdown", json!({ "cast": r.token() }));
        v["id"].as_u64().map(|x| x as u32)
    };
    match facet {
        "gm_picks" => {
            let (mut g, _, t, _) = super::super::calls::tests::game("replay-gm-picks", false);
            let w = g.world.as_mut().unwrap();
            super::super::calls::tests::no_picks(w, t);
            let mut s = Scene::new(Kind::Gm, w.today, "Sitting down with the general manager");
            s.team = Team::seat(w);
            s.stops = false;
            s.place = "His office".into();
            let sid = scene::add(w, s);
            ok(&mut g, "people_scene", json!({ "id": sid }));
            Some((g, sid))
        }
        "ad_goals" => {
            let (mut g, _, _) = game("replay-ad-goals", true);
            let w = g.world.as_mut().unwrap();
            let mut s = Scene::new(Kind::BossFirst, w.today, "Meeting the athletic director");
            s.team = Team::seat(w);
            s.stops = false;
            s.place = "His office".into();
            let sid = scene::add(w, s);
            ok(&mut g, "people_scene", json!({ "id": sid }));
            Some((g, sid))
        }
        "ad" | "booster" | "doctor" => {
            let (mut g, _, _) = game(&format!("replay-{facet}"), true);
            let role = match facet {
                "ad" => Role::AthleticDirector,
                "booster" => Role::Booster,
                _ => Role::Trainer,
            };
            let id = cast(&mut g, role)?;
            Some((g, id))
        }
        // A booster who wants a say in hires (Cain 2026-12-16): he names his
        // man, and his own giving, from his card.
        "booster_hires" => {
            use afm_engine::world::folk::cast::{self, Want};
            let (mut g, _, _) = game("replay-booster-hires", true);
            let r = {
                let w = g.world.as_mut().unwrap();
                let team = Team::seat(w).unwrap();
                (0..cast::slots(w, team, Role::Booster))
                    .map(|k| CastRef::new(team, Role::Booster, k))
                    .find(|r| cast::get(w, *r).booster.is_some_and(|b| b.wants.contains(&Want::SayInHires)))?
            };
            let v = ok(&mut g, "people_sitdown", json!({ "cast": r.token() }));
            Some((g, v["id"].as_u64()? as u32))
        }
        "player" => {
            let (mut g, _, him) = game("replay-player", true);
            let id = talk(&mut g, him, "role");
            Some((g, id))
        }
        // A backup who wants more snaps, called in: no football today.
        "mom" => {
            let (mut g, _, him) = game("replay-mom", true);
            let id = talk(&mut g, him, "life");
            Some((g, id))
        }
        // Personal talk (2026-11-17): a check-in about his life.
        "family" => {
            let (mut g, _, him) = game("replay-family", true);
            let id = talk(&mut g, him, "a check-in");
            Some((g, id))
        }
        "door" => {
            use afm_engine::world::pro::money;
            let (mut g, _, t, him) = super::super::calls::tests::game("replay-door", true);
            let w = g.world.as_mut().unwrap();
            let year = w.year;
            let i = afm_engine::world::folk::person(w, him).unwrap();
            let q = &mut w.people[i];
            q.player.personality.traits.set(afm_engine::player::Trait::Greed, 18.0);
            let c = q.pro.as_mut().unwrap();
            c.accrued = 2;
            c.contract = Some(money::build(t, money::Kind::Rookie, year - 1, &money::Terms::flat(4, 1.2e6)));
            let id = talk(&mut g, him, "role");
            Some((g, id))
        }
        "meet" => {
            let (mut g, _, him) = game("replay-meet", true);
            let id = talk(&mut g, him, "money");
            Some((g, id))
        }
        "team" => {
            let (mut g, _, _) = game("replay-team", true);
            fill_room(g.world.as_mut().unwrap(), 44);
            let sid = ok(&mut g, "people_team_talk", json!({}))["scene"].as_u64().unwrap() as u32;
            ok(&mut g, "people_scene", json!({ "id": sid }));
            Some((g, sid))
        }
        // The defensive line's room with its coach at the board (GM5).
        "position_room" => {
            let (mut g, _, _) = game("replay-position", true);
            fill_room(g.world.as_mut().unwrap(), 44);
            let g4 = afm_engine::world::coach::Group::DL as u64;
            let sid = ok(&mut g, "people_position_meet", json!({ "group": g4 }))["scene"].as_u64().unwrap() as u32;
            ok(&mut g, "people_scene", json!({ "id": sid }));
            Some((g, sid))
        }
        // The same room once its coach, a holdover who came up under the man
        // you replaced, has come round to you (GM5): he backs your lines in
        // front of his players.
        "position_won" => {
            use afm_engine::world::coach::Group as Pos;
            let (mut g, _, _) = game("replay-position-won", true);
            fill_room(g.world.as_mut().unwrap(), 44);
            let w = g.world.as_mut().unwrap();
            if let Some(team) = Team::seat(w)
                && let Some(Them::Coach(c)) = afm_engine::world::folk::persona::crowd::position_coach(w, team, Pos::DL)
            {
                w.folk.mine.set_trust(afm_engine::world::folk::coach_key(c), 0.6);
            }
            let sid = ok(&mut g, "people_position_meet", json!({ "group": Pos::DL as u64 }))["scene"].as_u64().unwrap()
                as u32;
            ok(&mut g, "people_scene", json!({ "id": sid }));
            Some((g, sid))
        }
        // The first team meeting the takeover books (group meetings GM1).
        "first_meeting" => {
            let (mut g, _, _) = game("replay-first", true);
            fill_room(g.world.as_mut().unwrap(), 44);
            let w = g.world.as_mut().unwrap();
            let sid = match w.folk.scenes.iter().find(|s| s.kind == Kind::TeamMeeting && !s.done) {
                Some(s) => s.id,
                None => {
                    let mut s = Scene::new(Kind::TeamMeeting, w.today, "Your first team meeting");
                    s.team = Team::seat(w);
                    scene::add(w, s)
                }
            };
            ok(&mut g, "people_scene", json!({ "id": sid }));
            Some((g, sid))
        }
        "staff" | "own_coaching" => {
            let (mut g, _, _) = game(&format!("replay-{facet}"), true);
            let c = {
                let w = g.world.as_ref().unwrap();
                let team = Team::seat(w).unwrap();
                (0..w.coaches.len()).find(|&k| {
                    w.coaches[k].job.is_some_and(|j| Team::from_employer(j.employer) == team)
                        && afm_engine::world::folk::persona::makeup::your_coach(w) != Some(k)
                })?
            };
            let v = ok(&mut g, "people_sitdown", json!({ "coach": c }));
            Some((g, v["id"].as_u64()? as u32))
        }
        "recruit_home" => {
            let (g, _, sid, ..) = rt::recruit_talk("replay-home", Kind::HomeVisit, Decider::Parent);
            Some((g, sid))
        }
        "recruit_call" => {
            let (g, _, sid, ..) = rt::recruit_talk("replay-call", Kind::RecruitCall, Decider::Himself);
            Some((g, sid))
        }
        "commit_work" => {
            let (mut w, mine) = super::offer_flow_tests::world();
            let (i, n) = *super::offer_flow_tests::candidates(&mut w, mine, None).first()?;
            let mid = ((n.lead + n.commit) / 2.0 / 5_000.0).round() * 5_000.0;
            *NUMS.lock().unwrap() = (mid.max(n.lead), n.commit);
            println!(
                "  [setup] {} ({:?} decides): leads at {:.0}, commits at {:.0}",
                w.people[i].name,
                w.people[i].family().decider,
                n.lead,
                n.commit
            );
            let (g, _, sid) = super::offer_flow_tests::talk_with(w, mine, i, Kind::RecruitCall, "replay-commit");
            Some((g, sid))
        }
        "evelyn" | "wright" => {
            let (g, sid) = rt::unoffered_qb("replay-evelyn");
            Some((g, sid))
        }
        "fuad" => {
            let (g, sid, ..) = rt::fuad("replay-fuad");
            Some((g, sid))
        }
        "andreas" | "andreas_fbs" => {
            let (g, _, sid, ..) = rt::andreas(&format!("replay-{facet}"), facet == "andreas_fbs");
            Some((g, sid))
        }
        "coach_left" => {
            let (g, _, sid, _) = super::call_about_tests::coach_left("replay-coach-left");
            Some((g, sid))
        }
        "hs_call" => {
            let (g, _, sid, _) = rt::college_call("replay-hs", 2.5);
            Some((g, sid))
        }
        "senior" => {
            // A starter whose college career ends this year (Cain
            // 2026-11-16: Ryan Wyatt, no eligibility left, asked about the
            // transfer window and for a role).
            let (mut g, _, him) = game("replay-senior", true);
            {
                let w = g.world.as_mut().unwrap();
                let i = afm_engine::world::folk::person(w, him).unwrap();
                let year = w.year;
                let p = &mut w.people[i];
                p.class_of = year - 4;
                p.college_seasons = 4;
                p.last_role = Some(afm_engine::player::PlayingTime::Starter);
                if standing::seasons_after(w, i) > 0 {
                    w.people[i].class_of -= 1;
                    w.people[i].college_seasons += 1;
                }
                println!(
                    "  [setup] today {:?}, road {:?}, standing: {}",
                    w.today,
                    standing::road(w, i),
                    standing::words(w, Them::Player(him)).join(" | ")
                );
            }
            let id = talk(&mut g, him, "future");
            Some((g, id))
        }
        "dt" => {
            // A backup last season, in the offseason: nothing this season
            // shows him his place yet.
            let (mut g, _, him) = game("replay-dt", true);
            {
                let w = g.world.as_mut().unwrap();
                let i = afm_engine::world::folk::person(w, him).unwrap();
                w.people[i].last_role = Some(afm_engine::player::PlayingTime::Backup);
                println!("  [setup] standing: {}", standing::words(w, Them::Player(him)).join(" | "));
                println!(
                    "  [setup] you and the coach: {}",
                    afm_engine::world::folk::persona::talk::between::words(w, Them::Player(him)).join(" | ")
                );
            }
            let id = talk(&mut g, him, "role");
            Some((g, id))
        }
        "veteran" => {
            // Your fifth year: the seasons are yours, a starting job you
            // promised and kept, the last talk word for word, a curfew
            // ruling, and he trusts you.
            let (mut g, _, him) = game("replay-veteran", true);
            {
                use afm_engine::world::folk::rules::{Response, RuleKind, Ruling};
                use afm_engine::world::folk::scene::{Said, Who};
                use afm_engine::world::folk::talks::{Promise, PromiseKind, PromiseTo};
                let w = g.world.as_mut().unwrap();
                let today = w.today;
                let me = w.career.as_ref().unwrap().coach;
                w.folk.mine.since = Some(today.add(-4 * 365 - 30));
                if let Some(Team::College(p)) = Team::seat(w) {
                    let year = w.year;
                    for x in w.programs[p].seasons.iter_mut().filter(|x| x.year >= year - 4) {
                        x.coach = Some(me);
                    }
                }
                let i = afm_engine::world::folk::person(w, him).unwrap();
                w.people[i].trust = 0.8;
                w.people[i].last_role = Some(afm_engine::player::PlayingTime::Starter);
                let mut pr = Promise::blank(PromiseTo::Player(him), PromiseKind::Start);
                pr.made = today.add(-300);
                pr.due = today.add(-200);
                pr.kept = Some(true);
                w.folk.promises.push(pr);
                let mut s = Scene::new(Kind::OneOnOne, today.add(-40), "A talk");
                s.who = vec![Who::Player(him)];
                s.lines = vec![
                    Said {
                        by: 1,
                        text: "I need you to be a leader in that room this year.".into(),
                        ..Default::default()
                    },
                    Said { by: 2, text: "I hear you, Coach. I'll do it.".into(), ..Default::default() },
                ];
                s.done = true;
                scene::add(w, s);
                w.folk.rules.rulings.push(Ruling {
                    date: today.add(-200),
                    id: him,
                    kind: RuleKind::Curfew,
                    response: Response::Running,
                    star: false,
                    held: 0,
                    captain: 0,
                });
                println!(
                    "  [setup] you and the coach: {}",
                    afm_engine::world::folk::persona::talk::between::words(w, Them::Player(him)).join(" | ")
                );
            }
            let id = talk(&mut g, him, "role");
            Some((g, id))
        }
        "oc" => {
            // Cain's holdover coordinator meeting (2026-11-16): the bar for
            // a direct, coherent talk.
            let (mut g, _, _) = game("replay-oc", true);
            let w = g.world.as_mut().unwrap();
            let team = Team::seat(w).unwrap();
            let me = w.career.as_ref().unwrap().coach;
            let staff: Vec<usize> = facts::assistants(w, team).into_iter().map(|x| x.0).filter(|&c| c != me).collect();
            let oc = staff
                .iter()
                .copied()
                .find(|&c| {
                    w.coaches[c].job.is_some_and(|j| j.role == afm_engine::world::coach::Role::OffensiveCoordinator)
                })
                .or_else(|| staff.first().copied())?;
            let old = (0..w.coaches.len()).find(|&k| k != me && k != oc && w.coaches[k].job.is_none()).unwrap_or(0);
            let today = w.today;
            let t = w.folk.takeover.get_or_insert_with(takeover::Takeover::default);
            t.team = Some(team);
            t.started = Some(today);
            t.old_coach = Some(old);
            t.kept.clear();
            t.let_go.clear();
            w.folk.staff.interviewed.retain(|x| x.0 != oc);
            let mut s = Scene::new(Kind::Holdover, today, "Meeting the offensive coordinator");
            s.a = oc as u64;
            s.stops = false;
            s.place = "Your office".into();
            let sid = scene::add(w, s);
            ok(&mut g, "people_scene", json!({ "id": sid }));
            Some((g, sid))
        }
        "pinkney" => {
            let (mut g, _, him) = game("replay-pinkney", true);
            let id = super::lead_tests::rule_break(&mut g, him);
            if let Some(s) = g.world.as_ref().unwrap().folk.scenes.iter().find(|s| s.id == id) {
                for l in &s.held {
                    println!("  [held for his first answer] {}", l.text);
                }
            }
            Some((g, id))
        }
        "mcneil" => {
            let (mut g, _, _) = game("replay-mcneil", true);
            let (_, sid) = super::leverage_tests::mcneil(&mut g, (4, 8), 456)?;
            ok(&mut g, "people_scene", json!({ "id": sid }));
            Some((g, sid))
        }
        "sanders" | "lampkins" | "lampkins_work" | "walk_on_work" => {
            use afm_engine::world::folk::talks::{Promise, PromiseKind, PromiseTo};
            let (mut g, _, him) = game(&format!("replay-{facet}"), true);
            {
                let w = g.world.as_mut().unwrap();
                let i = afm_engine::world::folk::person(w, him).unwrap();
                let today = w.today;
                let p = &mut w.people[i];
                if *facet == *"sanders" {
                    p.player.position = afm_engine::positions::Position::QB;
                    p.trust = 0.4;
                    // Earlier: his place wouldn't change, due next winter.
                    let mut pr = Promise::blank(PromiseTo::Player(him), PromiseKind::Place(2));
                    pr.made = today.add(-60);
                    pr.due = today.add(300);
                    pr.belief = 0.5;
                    w.folk.promises.push(pr);
                } else {
                    p.player.position = afm_engine::positions::Position::WR;
                    p.walk_on = *facet == *"walk_on_work";
                }
                println!(
                    "  [setup] you and the coach: {}",
                    afm_engine::world::folk::persona::talk::between::words(w, Them::Player(him)).join(" | ")
                );
            }
            let id = talk(&mut g, him, "role");
            Some((g, id))
        }
        "word" => {
            // A backup you told "You'll start this season" two months ago,
            // due in ten days.
            let (mut g, _, him) = game("replay-word", true);
            {
                use afm_engine::world::folk::parts::{self, Ctx, Draft, catalogue::Fact};
                use afm_engine::world::folk::talks::PromiseTo;
                let w = g.world.as_mut().unwrap();
                let i = afm_engine::world::folk::person(w, him).unwrap();
                w.people[i].last_role = Some(afm_engine::player::PlayingTime::Backup);
                let c = Ctx { to: PromiseTo::Player(him), family: false };
                let d =
                    Draft { fact: Fact::Starts.code(), words: "You'll start this season.".into(), ..Draft::default() };
                let k = parts::make(w, &c, &d).ok()?;
                let today = w.today;
                w.folk.promises[k].made = today.add(-60);
                w.folk.promises[k].due = today.add(10);
                w.folk.promises[k].belief = 0.6;
                println!("  [setup] your word: {}", w.folk.promises[k].words());
            }
            let id = talk(&mut g, him, "role");
            Some((g, id))
        }
        "finley" => {
            // A receivers coach at another college, up for offensive
            // coordinator (the chair open), as Finley was.
            use afm_engine::world::coach::{Group, Role as CoachRole};
            use afm_engine::world::folk::persona::{makeup, talk::job};
            use afm_engine::world::folk::{hiring, staffing};
            let (mut g, _, _) = game("replay-finley", true);
            let w = g.world.as_mut().unwrap();
            let team = Team::seat(w).unwrap();
            if let Team::College(p) = team {
                w.programs[p].oc = None;
            }
            let oc = CoachRole::OffensiveCoordinator;
            if !staffing::openings(w).contains(&oc) {
                return None;
            }
            let college = |c: usize| matches!(makeup::coach_team(w, c), Some(t @ Team::College(_)) if t != team);
            let at = |c: usize, r: CoachRole| w.coaches[c].job.is_some_and(|j| j.role == r);
            let c = (0..w.coaches.len())
                .find(|&c| college(c) && at(c, CoachRole::PositionCoach(Group::Receivers)))
                .or_else(|| {
                    (0..w.coaches.len()).find(|&c| {
                        college(c)
                            && w.coaches[c]
                                .job
                                .is_some_and(|j| matches!(j.role, CoachRole::PositionCoach(x) if x.offense()))
                    })
                })?;
            *ASK.lock().unwrap() = hiring::ask(w, c, oc);
            let id = staffing::start_interview(w, c, oc).ok()?;
            println!(
                "  [setup] {} ({:?} at {:?}), interviewing for {oc:?}; the job read: {:?}",
                w.coaches[c].name,
                w.coaches[c].job.map(|j| j.role),
                makeup::coach_team(w, c),
                job::of(w, c)
            );
            ok(&mut g, "people_scene", json!({ "id": id }));
            Some((g, id))
        }
        "donte" | "donte_yes" | "donte_haggle" | "merez" => {
            // A coordinator at another school, or a high school head coach
            // (with players of his when the world has one).
            let (mut g, _, _) = game(&format!("replay-{facet}"), true);
            {
                // The coordinator's chair open, as it was for Donte.
                let w = g.world.as_mut().unwrap();
                if let Some(Team::College(p)) = Team::seat(w) {
                    w.programs[p].oc = None;
                }
                let hs = (0..w.coaches.len())
                    .filter(|&c| {
                        matches!(afm_engine::world::folk::persona::makeup::coach_team(w, c), Some(Team::High(_)))
                    })
                    .count();
                println!(
                    "  [setup] openings {:?}; high school coaches {hs}",
                    afm_engine::world::folk::staffing::openings(w)
                );
            }
            let (c, role) = {
                let w = g.world.as_ref().unwrap();
                let team = Team::seat(w).unwrap();
                let theirs = |c: usize| {
                    let t = afm_engine::world::folk::persona::makeup::coach_team(w, c);
                    t.is_some() && t != Some(team)
                };
                let open = afm_engine::world::folk::staffing::openings(w);
                let oc = afm_engine::world::coach::Role::OffensiveCoordinator;
                let role = if open.contains(&oc) { oc } else { *open.first()? };
                if *facet == *"merez" {
                    let hs = |c: usize| {
                        matches!(afm_engine::world::folk::persona::makeup::coach_team(w, c), Some(Team::High(_)))
                    };
                    let roster = |c: usize| {
                        afm_engine::world::folk::persona::makeup::coach_team(w, c).map_or(0, |t| t.roster(w).len())
                    };
                    let with_kids = (0..w.coaches.len())
                        .find(|&c| hs(c) && !afm_engine::world::folk::persona::coaching::his_players(w, c).is_empty());
                    (
                        with_kids
                            .or_else(|| (0..w.coaches.len()).find(|&c| hs(c) && roster(c) >= 2))
                            .or_else(|| (0..w.coaches.len()).find(|&c| hs(c)))?,
                        role,
                    )
                } else {
                    let oc = (0..w.coaches.len()).find(|&c| {
                        theirs(c)
                            && w.coaches[c]
                                .job
                                .is_some_and(|j| j.role == afm_engine::world::coach::Role::OffensiveCoordinator)
                    });
                    (oc.or_else(|| (0..w.coaches.len()).find(|&c| theirs(c)))?, role)
                }
            };
            let w = g.world.as_mut().unwrap();
            // A high school coach's best players, starred so he has some to
            // sell (the tiny world's are mostly unstarred).
            if let Some(t @ Team::High(h)) = afm_engine::world::folk::persona::makeup::coach_team(w, c) {
                // The tiny world's schools can be empty: two of its high
                // schoolers play for him.
                if t.roster(w).len() < 2 {
                    let kids: Vec<usize> = (0..w.people.len())
                        .filter(|&i| w.people[i].stage == afm_engine::world::Stage::HighSchool)
                        .take(2)
                        .collect();
                    w.high_schools[h].roster.extend(kids);
                }
                for (k, i) in t.roster(w).into_iter().take(2).enumerate() {
                    w.people[i].stars = 3 - k as u8;
                }
            }
            *ASK.lock().unwrap() = afm_engine::world::folk::hiring::ask(w, c, role);
            println!(
                "  [setup] {} ({:?}), interviewing for {role:?}; ask {:.0}; his players: {}",
                w.coaches[c].name,
                afm_engine::world::folk::persona::makeup::coach_team(w, c),
                *ASK.lock().unwrap(),
                afm_engine::world::folk::persona::coaching::his_players(w, c).len()
            );
            let id = afm_engine::world::folk::staffing::start_interview(w, c, role).ok()?;
            ok(&mut g, "people_scene", json!({ "id": id }));
            Some((g, id))
        }
        _ => None,
    }
}

/// What the page shows beside the talk before a word: what's at stake,
/// what he's after and the ideas (talk direction TD2).
fn print_side(v: &Value) {
    for s in v["talk"]["left"].as_array().cloned().unwrap_or_default() {
        let label = s["label"].as_str().unwrap_or_default();
        if label == "What's at stake" || label.starts_with("What ") && label.ends_with(" after") {
            println!("  [{label}] {}", s["paras"]);
        }
    }
    if let Some(ideas) = v["talk"]["ideas"].as_array() {
        println!("  [ideas] {}", ideas.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" / "));
    }
}

const FACETS: &[&str] = &[
    "gm_picks",
    "meet",
    "door",
    "ad_goals",
    "ad",
    "booster",
    "booster_hires",
    "player",
    "family",
    "dt",
    "veteran",
    "senior",
    "oc",
    "mcneil",
    "pinkney",
    "team",
    "first_meeting",
    "position_room",
    "position_won",
    "staff",
    "doctor",
    "recruit_home",
    "recruit_call",
    "evelyn",
    "wright",
    "andreas",
    "andreas_fbs",
    "fuad",
    "coach_left",
    "hs_call",
    "sanders",
    "lampkins",
    "donte",
    "donte_yes",
    "merez",
    "finley",
    "mom",
    "lampkins_work",
    "walk_on_work",
    "donte_haggle",
    "word",
    "own_coaching",
    "commit_work",
];

#[test]
#[ignore = "calls the real API; run alone with AFM_AI_KEY set"]
fn replay_talks_on_the_real_model() {
    let raw = std::env::var("AFM_AI_KEY").unwrap_or_default();
    if raw.trim().is_empty() {
        println!("skipped: AFM_AI_KEY is empty");
        return;
    }
    let real = Real::new(Key::parse(&raw).expect("an Anthropic key"))
        .with_timeout(Duration::from_secs(60))
        .with_proxy_from_env();
    let kept = Arc::new(Kept { real, log: Mutex::new(Vec::new()) });
    let only = std::env::var("AFM_REPLAY").unwrap_or_default();
    let cards = std::env::var("AFM_REPLAY_CARDS").is_ok_and(|v| v == "1");
    let ears = std::env::var("AFM_REPLAY_EAR").is_ok_and(|v| v == "1");
    let given = std::env::var("AFM_REPLAY_LINES").ok();
    let voice = std::env::var("AFM_REPLAY_VOICE").unwrap_or_default();
    let usage = std::env::var("AFM_REPLAY_USAGE").is_ok_and(|v| v == "1");
    for facet in FACETS {
        if !only.is_empty() && !only.split(',').any(|x| x == *facet) {
            continue;
        }
        let Some((mut g, id)) = open(facet) else {
            println!("\n===== {facet}: could not open");
            continue;
        };
        g.ai.use_real_for_tests(kept.clone());
        g.ai.minds = std::env::var("AFM_REPLAY_MIND").is_ok_and(|v| v == "1");
        if !voice.is_empty() {
            ok(&mut g, "ai_voice_set", json!({ "voice": voice }));
        }
        let first = kept.log.lock().unwrap().len();
        let v = ok(&mut g, "people_scene", json!({ "id": id }));
        println!("\n===== {facet}: {}", v["title"].as_str().unwrap_or_default());
        if let Some(lines) = v["lines"].as_array() {
            for l in lines {
                println!(
                    "  [opening] {}: {}",
                    l["who"].as_str().unwrap_or_default(),
                    l["text"].as_str().unwrap_or_default()
                );
            }
        }
        print_side(&v);
        let mut seen = v["lines"].as_array().map_or(0, Vec::len);
        let mut lines = given.clone().unwrap_or_else(|| script(facet).to_string());
        if *facet == "gm_picks" {
            // The draft Cain's club had no picks in is the world's next one.
            let w = g.world.as_ref().unwrap();
            let next = if w.today < w.dates.draft[0].date { w.year } else { w.year + 1 };
            lines = lines.replace("2026", &next.to_string());
        }
        for line in lines.split('|').map(sized) {
            let line = line.as_str();
            let before = kept.log.lock().unwrap().len();
            let r = g.call("people_say", &json!({ "id": id, "text": line }));
            let Ok(r) = r else {
                println!("COACH: {line}\n  (refused: {})", r.err().unwrap_or_default());
                break;
            };
            let Some(t) = r["ticket"].as_u64() else {
                println!("COACH: {line}\n  (no ticket: {r})");
                break;
            };
            let v = wait(&mut g, t);
            println!("\nCOACH: {line}");
            println!("  HEARD AS: {}", v["heard"].as_str().unwrap_or_default());
            let lines = v["reply"]["lines"].as_array().cloned().unwrap_or_default();
            for l in lines.iter().skip(seen) {
                let who = l["who"].as_str().unwrap_or_default();
                let text = l["text"].as_str().unwrap_or_default();
                if text != line {
                    println!("  {who}: {text}");
                }
            }
            seen = lines.len();
            if let Some(n) = v["notes"].as_array() {
                for x in n {
                    println!("  NOTE: {x}");
                }
            }
            if let Some(c) = v["confirm"].as_array() {
                for x in c {
                    println!("  CONFIRM: {}", x["text"].as_str().unwrap_or_default());
                }
                // Lane B: the actions said are confirmed, and what the
                // screens did is printed.
                if facet.ends_with("_work") {
                    for x in c {
                        let Ok(r) = g.call("talk_confirm", &x["args"]) else { continue };
                        let lines = r["lines"].as_array().cloned().unwrap_or_default();
                        for l in lines.iter().skip(seen) {
                            println!("  CONFIRMED: {}", l["text"].as_str().unwrap_or_default());
                        }
                        seen = lines.len();
                    }
                }
            }
            let left = g.call("people_scene", &json!({ "id": id })).ok();
            if let Some(after) = left.as_ref().and_then(|v| v["talk"]["left"].as_array().cloned()) {
                for s in after.iter().filter(|s| s["label"] == "What he's after") {
                    println!("  AFTER: {}", s["paras"]);
                }
            }
            if let Some(ideas) = left.as_ref().and_then(|v| v["talk"]["ideas"].as_array().cloned()) {
                println!("  IDEAS: {}", ideas.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(" / "));
            }
            // A room: where its men stand after the meeting so far (GM1).
            if let Some(room) = left.as_ref().and_then(|v| v["talk"]["room"].as_array().cloned()) {
                let mut tags: Vec<(String, usize)> = Vec::new();
                for r in room.iter().skip(1) {
                    let t = r["tag"].as_str().unwrap_or_default().to_string();
                    match tags.iter_mut().find(|x| x.0 == t) {
                        Some(x) => x.1 += 1,
                        None => tags.push((t, 1)),
                    }
                }
                let tags: Vec<String> = tags.iter().map(|(t, n)| format!("{t} {n}")).collect();
                println!("  ROOM: {} ({})", room[0]["tag"].as_str().unwrap_or_default(), tags.join(", "));
                // What the men show (GM3), counted: still men show nothing.
                let mut signs: Vec<(String, usize)> = Vec::new();
                for r in room.iter().skip(1) {
                    let Some(t) = r["sign"].as_str() else { continue };
                    let t = if t.starts_with("Traded a look") {
                        "Traded a look"
                    } else if t.starts_with("Watching ") {
                        "Watching the captain"
                    } else {
                        t
                    };
                    match signs.iter_mut().find(|x| x.0 == t) {
                        Some(x) => x.1 += 1,
                        None => signs.push((t.to_string(), 1)),
                    }
                }
                let signs: Vec<String> = signs.iter().map(|(t, n)| format!("{t} {n}")).collect();
                println!("  SIGNS: {}", signs.join(", "));
            }
            let log = kept.log.lock().unwrap();
            for (label, user, said, used) in &log[before..] {
                if cards {
                    println!("--- {label} card ---\n{user}");
                }
                if usage
                    && label == super::super::voice::VOICE
                    && let Some((m, u)) = used
                {
                    let cost = afm_ai::Price::of(m).map_or(0, |p| p.cost(u));
                    println!(
                        "  USAGE {m}: fresh {}, cache read {}, cache write {}, output {}, ${:.5}",
                        u.input,
                        u.cache_read,
                        u.cache_write(),
                        u.output,
                        cost as f64 / 1e9
                    );
                }
                if ears || label != "ear" {
                    println!("  [{label}] {said}");
                }
            }
            if v["state"] != "done" {
                println!("  STATE: {v}");
            }
            // The scene says when the talk is over (the poll's answer has
            // no "ended": before 2026-12-11 a call that ended went on to a
            // refused line).
            if v["reply"]["done"].as_bool() == Some(true) {
                println!("  (the talk ended)");
                break;
            }
        }
        if usage {
            let log = kept.log.lock().unwrap();
            let mut n = 0;
            let (mut fresh, mut read, mut write, mut out, mut nano) = (0, 0, 0, 0, 0);
            for (label, _, _, used) in &log[first..] {
                let Some((m, u)) = used.as_ref().filter(|_| label == super::super::voice::VOICE) else { continue };
                n += 1;
                fresh += u.input;
                read += u.cache_read;
                write += u.cache_write();
                out += u.output;
                nano += afm_ai::Price::of(m).map_or(0, |p| p.cost(u));
            }
            println!(
                "  VOICE TOTAL {n} calls: fresh {fresh}, cache read {read}, cache write {write}, output {out}, ${:.4} (${:.5} a call)",
                nano as f64 / 1e9,
                nano as f64 / 1e9 / f64::from(n.max(1))
            );
        }
        // How a room's meeting went, however it ended (GM1): wrapped up
        // here when the script didn't end it.
        let room = g.world.as_ref().and_then(|w| w.folk.scenes.iter().find(|s| s.id == id).cloned());
        if let Some(s) = room.filter(afm_engine::world::folk::persona::gameday::group::is_group) {
            if !s.done {
                let _ = g.call("talk_wrap", &json!({ "id": id }));
            }
            let s = g.world.as_ref().and_then(|w| w.folk.scenes.iter().find(|s| s.id == id).cloned());
            for l in s.map(|s| s.outcome).unwrap_or_default() {
                println!("  HOW IT WENT: {}", afm_engine::world::folk::plain(&l));
            }
        }
    }
}
