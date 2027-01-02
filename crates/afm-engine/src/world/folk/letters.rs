//! The people's mail (the final build's inbox, 10a-10i): a meeting or a
//! call that comes to you arrives as a letter from the person who would
//! tell you (your boss on the school's letterhead, your communications
//! director's memo about the press conference, a parent's own email), with
//! a link that opens the scene. Scenes you start yourself send nothing.

use super::Team;
use super::cast::{self, CastRef, Role};
use super::scene::{Kind, Scene, Who};
use crate::calendar::{Date, date_text};
use crate::world::World;
use crate::world::desk::{Head, Mail};

/// The inbox's keyword bits (the game crate's `KEYWORDS`).
const JOB: u16 = 1;
const PLAYERS: u16 = 1 << 1;
const RECRUITING: u16 = 1 << 2;
const PORTAL: u16 = 1 << 3;
const INJURIES: u16 = 1 << 4;
const STAFF: u16 = 1 << 8;
const PEOPLE: u16 = 1 << 9;
const MEDIA: u16 = 1 << 10;

/// The team's code the inbox prints colours from.
pub(crate) fn team_code(t: Team) -> u32 {
    match t {
        Team::Nfl(i) => i as u32,
        Team::College(i) => 100_000 + i as u32,
        Team::High(i) => 1_000_000 + i as u32,
        Team::Other(i) => 10_000_000 + i as u32,
    }
}

fn person_of(w: &World, team: Team, role: Role) -> Option<cast::Cast> {
    cast::has(w, team, role).then(|| cast::get(w, CastRef::new(team, role, 0)))
}

/// The id prefix of a letter written for a meeting (`for_scene`): the
/// meeting's id is the rest. Such a letter carries no answers of its own;
/// the meeting is the answer.
pub const SCENE_LETTER: u64 = 0xF01C_0000_0000_0000;

/// Who the man a meeting is about is, in a line: "Junior linebacker, a
/// starter last season." (`coming::him_words`).
fn him(w: &World, s: &Scene) -> Option<String> {
    let i = super::person(w, s.a as u32)?;
    Some(format!("{}.", super::persona::coming::him_words(w, i)))
}

/// Your staff's read of where your offer stands with a recruit, in a line
/// (`offer_read`): "Your staff's read: close, it's between you and Auburn."
fn race(w: &World, s: &Scene) -> Option<String> {
    let i = super::person(w, s.a as u32)?;
    let j = s.b as usize;
    let r = crate::world::front_office::offer_read::read(w, i, j, None, 0.0)?;
    let shown = crate::world::front_office::offer_read::shown(w, i, &r);
    Some(format!("Your staff's read: {}.", crate::text::lower_first(&shown.words)))
}

/// Files the letter for a scene that comes to you.
pub(crate) fn for_scene(w: &mut World, s: &Scene) {
    let Some(team) = s.team.or(Team::seat(w)) else { return };
    if w.career.is_none() || w.folk.hush {
        return;
    }
    let nfl = matches!(team, Team::Nfl(_));
    let you = super::scene::your_name(w);
    let to = format!("{you}, Head Coach");
    let org = team.name(w);
    let open = format!("[[s:people_scene?id={}|{}]]", s.id, if s.stops { "Open the meeting" } else { "Open it" });
    let when = if s.date > w.today { format!(" on {}", date_text(s.date)) } else { String::new() };
    // A scene about one player keeps his id in `a` (the portal ask, a
    // parent's call, a rule broken, a second opinion): without it these
    // letters named nobody (the inbox lane).
    let player = s
        .who
        .iter()
        .find_map(|x| match x {
            Who::Player(id) => Some(*id),
            _ => None,
        })
        .or_else(|| {
            matches!(s.kind, Kind::OneOnOne | Kind::Discipline | Kind::SecondOpinion | Kind::ParentCall)
                .then_some(s.a as u32)
                .filter(|&a| a != 0)
        });
    let plink = player.and_then(|id| super::person(w, id)).map(|i| super::player_link(w, i));
    // The staff member who'd write the memo: operations at a college or a
    // club, your coordinator at a high school.
    let ops = || -> (String, String) {
        let r = if nfl { Role::ChiefOfStaff } else { Role::Ops };
        match person_of(w, team, r) {
            Some(c) => (c.name.clone(), c.title.clone()),
            None => ("The football office".to_string(), "Staff".to_string()),
        }
    };
    let (head, from, role, subject, mut body, keys): (Head, String, String, String, Vec<String>, u16) = match s.kind {
        Kind::Press | Kind::PressIntro => {
            let (n, t) = match person_of(w, team, Role::Comms) {
                Some(c) => (c.name.clone(), c.title.clone()),
                None => ops(),
            };
            (
                Head::Memo,
                n,
                t,
                format!("{}{when}", s.title),
                vec![
                    format!("{}{when}. The beat writers will be there; I'll send the likely questions over before you go up.", s.place),
                    "If you'd rather not take it, I'll put out a statement and the coordinators can cover.".into(),
                ],
                MEDIA,
            )
        }
        Kind::BossMeeting | Kind::BossFirst => {
            if s.c == 3 {
                return;
            }
            let b = super::boss::boss(w, team);
            let body = if super::boss_moments::ours(s) {
                super::boss_moments::letter(w, s, &when)
            } else if super::owner_press::ours(s) {
                super::owner_press::letter(w, s, &when)
            } else {
                vec![format!(
                    "Coach, {} I'd like to sit down{when}. {}",
                    match s.c {
                        1 => "we're at the midpoint and",
                        2 => "the season's over and",
                        super::boss::REWARD => "what you did this season deserves more than a handshake and",
                        _ => "before the season gets away from us",
                    },
                    if s.place.is_empty() { "My office.".to_string() } else { format!("{}.", s.place) }
                )]
            };
            (
                if nfl { Head::Club } else { Head::School },
                b.name.clone(),
                b.title.clone(),
                s.title.clone(),
                body,
                JOB,
            )
        }
        Kind::Discipline => {
            let (n, t) = ops();
            let what = match s.b {
                super::arrests::ARREST => "was arrested. He's waiting in your office to hear what happens to him.",
                super::arrests::COURT => "is done in court. What happens with the team is your call.",
                _ => "broke one of your rules. He's waiting to hear from you before practice.",
            };
            (Head::Memo, n, t, s.title.clone(), vec![format!("{} {}", plink.clone().unwrap_or_default(), what)], PLAYERS | PEOPLE)
        }
        Kind::SecondOpinion => {
            let (n, t) = match person_of(w, team, Role::Trainer) {
                Some(c) => (c.name.clone(), c.title.clone()),
                None => ops(),
            };
            (
                Head::Memo,
                n,
                t,
                s.title.clone(),
                vec![format!(
                    "{}'s camp wants an outside specialist to look at {} before we go ahead with our plan. I'd like your call on it.",
                    plink.clone().unwrap_or_else(|| "A player".into()),
                    injury_words(w, team, player),
                )],
                INJURIES | PLAYERS,
            )
        }
        Kind::StarPower => {
            let (n, t) = ops();
            (Head::Memo, n, t, s.title.clone(), vec![format!("{} wants a word with you, and the room knows it.", plink.clone().unwrap_or_else(|| "One of your stars".into()))], PLAYERS | PEOPLE)
        }
        Kind::ParentCall => {
            let name = player.and_then(|id| super::person(w, id)).map(|i| {
                let n = &w.people[i].name;
                let last = n.split_whitespace().rfind(|x| !matches!(*x, "Jr." | "II" | "III" | "IV")).unwrap_or(n);
                format!("The {last} family")
            });
            (
                Head::Email,
                name.unwrap_or_else(|| "A parent".into()),
                "Parent".into(),
                "About our son".into(),
                vec![format!("Coach, do you have a few minutes this week? We'd like to talk about {}.", plink.clone().unwrap_or_else(|| "our son".into()))],
                PLAYERS | PEOPLE,
            )
        }
        Kind::Captains => {
            let (n, t) = ops();
            let text = if s.b == super::captain::taken::ASKS {
                let who = plink.clone().unwrap_or_else(|| "the man whose captaincy you took".into());
                format!("The captains want a word with you after practice about {who}. He's kept his head down since you took his captaincy, and they'd like him to have it back.")
            } else {
                "We've lost a captain, and the players are asking who steps in. One of the leaders wants to see you after practice: let them vote, or name your man.".into()
            };
            (Head::Memo, n, t, s.title.clone(), vec![text], PLAYERS | PEOPLE)
        }
        Kind::Proposal | Kind::StaffLine => {
            // Whoever asks signs it, also before you open it (the letter is
            // written the day it is filed).
            let (n, t) = super::scene::across(w, s)
                .iter()
                .find_map(|x| match x {
                    Who::Coach(c) => {
                        Some((w.coaches[*c].name.clone(), crate::text::upper_first(&super::facts::coach_role(w, *c))))
                    }
                    Who::Cast(t) => super::cast::from_token(w, t).map(|c| (c.name.clone(), crate::text::upper_first(&c.title))),
                    _ => None,
                })
                .unwrap_or_else(ops);
            (Head::Memo, n, t, s.title.clone(), vec!["Got a minute today? Something I want to run by you.".into()], STAFF)
        }
        Kind::JobCall => (
            Head::Email,
            "A search firm".into(),
            "Executive search".into(),
            "A confidential conversation".into(),
            vec!["Coach, I represent a program that would like to talk with you. Discretion is assured. Can you take a call?".into()],
            JOB,
        ),
        Kind::Ritual => {
            let (n, t) = ops();
            (Head::Memo, n, t, s.title.clone(), vec!["The veterans have their plans for the rookies. You'll want to set the limits before they do.".into()], PLAYERS)
        }
        // Your doctor's push (coach life CL1).
        Kind::Family if s.a == super::you::PUSH => (Head::Email, "Your doctor".into(), "Physician".into(), s.title.clone(), vec!["Come see me when you're out of the hospital. We need to talk about the job.".into()], PEOPLE),
        Kind::Family => (Head::Email, "Home".into(), "Family".into(), s.title.clone(), vec!["Call when you get a minute. It's not football.".into()], PEOPLE),
        Kind::OneOnOne if s.stops => {
            let (n, t) = ops();
            // A player asking about his future files under the portal too.
            let keys = if s.title.ends_with("wants to talk about his future") { PLAYERS | PORTAL } else { PLAYERS };
            let mut body = vec![format!("{} asked for time with you{when}.", plink.clone().unwrap_or_else(|| "A player".into()))];
            // Who he is and, on his future, where your staff reads him
            // (screen gaps 12-22, gap 8).
            body.extend(him(w, s));
            if keys & PORTAL != 0 {
                body.extend(super::person(w, s.a as u32).and_then(|i| super::persona::coming::stay_words(w, i)));
            }
            (Head::Memo, n, t, s.title.clone(), body, keys)
        }
        // A recruit's family called (talk facts L6): a message to call back,
        // today when his decision is near and close (the call stops
        // Continue), else within the week (`reach::urgent`).
        Kind::FamilyCall => {
            let (n, t) = ops();
            let about = plink.clone().unwrap_or_else(|| "a recruit".into());
            let caller = s.place.trim_start_matches("A call from ");
            // What they called about and who he is (screen gaps 12-22, gap
            // 8: "Javontay's guardian called" named nothing else).
            let what = super::pitch::family_about_words(w, s).map(|x| format!(" after {x}")).unwrap_or_default();
            let body = if s.stops {
                format!("{caller} called about {about}{what}. He's close to a decision and it's tight, so they want to hear from you today.")
            } else {
                format!("{caller} called about {about}{what} and would like a call back this week.")
            };
            let mut body = vec![body];
            body.extend(him(w, s));
            body.extend(race(w, s));
            (Head::Memo, n, t, s.title.clone(), body, RECRUITING)
        }
        Kind::Parents => {
            let (n, t) = ops();
            (Head::Memo, n, t, s.title.clone(), vec![format!("The parents' meeting is set{when}. {}", s.place)], PEOPLE)
        }
        _ => return,
    };
    body.push(format!("{open}."));
    let id = SCENE_LETTER ^ s.id as u64;
    let (date, minute) = filed_at(w, s);
    let c = w.career.as_mut().expect("career");
    if c.desk.has(id) {
        return;
    }
    let org_line = match team {
        Team::Nfl(_) | Team::Other(_) => "Football operations".to_string(),
        Team::College(_) => "Department of Athletics".to_string(),
        Team::High(_) => "Football office".to_string(),
    };
    c.desk.mails.push(Mail {
        id,
        date,
        minute,
        head,
        org,
        org_line,
        from: from.clone(),
        role,
        to,
        subject,
        body,
        table: Vec::new(),
        attach: Vec::new(),
        sign: from,
        keys,
        about: player.map(|id| (0, id)),
        answers: Vec::new(),
        answered: None,
        answer_by: None,
        read: false,
        saved: false,
        loud: if s.stops { 2 } else { 1 },
        ids: player.into_iter().collect(),
        org_team: Some(team_code(team)),
        why: Vec::new(),
        count: 0,
        if_not: String::new(),
        leads: 0,
        job: None,
    });
    c.desk.mails.sort_by_key(|m| (m.date, m.minute));
}

/// The men who asked to see you about leaving, booked in one go
/// (`recruiting::ask_first`): one man's letter is a meeting's own; two or
/// more are one letter with who they are, when you see each, why as your
/// staff hears it, their read of him and what would keep him, the ones your
/// staff thinks you can keep first. It waits on nothing: each talk is on
/// your calendar and on "Asking for you", where the small ones can go to
/// your position coaches in one press.
pub(crate) fn for_leavers(w: &mut World, booked: &[(usize, u32, Date)]) {
    if w.career.is_none() || w.folk.hush {
        return;
    }
    if let [(_, id, _)] = booked {
        if let Some(s) = w.folk.scenes.iter().find(|s| s.id == *id).cloned() {
            for_scene(w, &s);
        }
        return;
    }
    let Some(&(_, first_scene, _)) = booked.first() else { return };
    let Some(team) = Team::seat(w) else { return };
    let seer = crate::world::stay_seen::Seer::new(w);
    // (can be kept, how likely he is to stay, his row)
    let mut rows: Vec<(bool, u8, Vec<String>)> = Vec::new();
    for &(i, scene, day) in booked {
        let st = seer.read(w, i);
        let lower_list = |v: &[&str]| v.iter().map(|x| crate::text::lower_first(x)).collect::<Vec<_>>().join(", ");
        let dash = || "\u{2013}".to_string();
        let why = st.as_ref().map(|s| lower_list(&s.pushes)).filter(|x| !x.is_empty());
        let read = st.as_ref().map(|s| format!("{} ({})", s.word, crate::text::lower(s.sure)));
        let keep = st.as_ref().and_then(|s| s.keep.first()).map(|k| k.to_string());
        rows.push((
            keep.is_some(),
            st.as_ref().map_or(0, |s| s.rank),
            vec![
                super::player_link(w, i),
                format!("{}.", super::persona::coming::him_words(w, i)),
                format!("[[s:people_scene?id={scene}|{}]]", date_text(day)),
                why.map_or_else(dash, |x| crate::text::upper_first(&x)),
                read.unwrap_or_else(dash),
                keep.unwrap_or_else(|| "Nothing of yours, as your staff reads it".into()),
            ],
        ));
    }
    let n = booked.len();
    let keepable = rows.iter().filter(|r| r.0).count();
    // Best first by what they mean to the team, as they were booked, inside
    // each group and read.
    rows.sort_by_key(|r| (!r.0, std::cmp::Reverse(r.1)));
    let mut table: Vec<Vec<String>> = vec![
        ["Player", "Who he is", "Your talk", "Why, as your staff hears it", "Your staff's read", "What would keep him"]
            .iter()
            .map(|x| x.to_string())
            .collect(),
    ];
    for (group, name) in [(true, "You can still change their minds"), (false, "Nothing of yours would keep them")] {
        let of: Vec<_> = rows.iter().filter(|r| r.0 == group).collect();
        if !of.is_empty() {
            table.push(vec![format!("## {name} \u{b7} {}", of.len())]);
            table.extend(of.into_iter().map(|r| r.2.clone()));
        }
    }
    let (from, role) = match person_of(w, team, Role::Ops) {
        Some(c) => (c.name.clone(), c.title.clone()),
        None => ("The football office".to_string(), "Staff".to_string()),
    };
    let days: Vec<Date> = booked.iter().map(|x| x.2).collect();
    let (a, b) = (days.iter().min().copied().unwrap_or(w.today), days.iter().max().copied().unwrap_or(w.today));
    let when =
        if a == b { format!("on {}", date_text(a)) } else { format!("from {} to {}", date_text(a), date_text(b)) };
    let kept = match keepable {
        0 => "Your staff doesn't see anything of yours that would keep them.".to_string(),
        k if k == n => "Your staff thinks you can still keep every one of them.".to_string(),
        k => format!("Your staff thinks you can still keep {k} of them."),
    };
    let body = vec![
        format!("Coach, {n} players plan to leave and asked to see you first. Their talks are on your calendar {when}, and each man decides the day after his."),
        format!("{kept} The table has who they are, why, and what would keep them."),
        "You don't have to see them all: [[s:asking|Asking for you]] can send the small ones to your position coaches in one press.".into(),
    ];
    let id = crate::world::ground::key(&[0x1EAE, w.today.0 as u64, first_scene as u64]);
    let at = stamp(w);
    let to = format!("{}, Head Coach", super::scene::your_name(w));
    let org = team.name(w);
    let ids = booked.iter().map(|x| w.people[x.0].player.id).collect();
    let Some(c) = w.career.as_mut() else { return };
    if c.desk.has(id) {
        return;
    }
    c.desk.mails.push(Mail {
        id,
        date: at.0,
        minute: at.1,
        head: Head::Memo,
        org,
        org_line: "Department of Athletics".into(),
        from: from.clone(),
        role,
        to,
        subject: format!("{n} players plan to leave"),
        body,
        table,
        attach: Vec::new(),
        sign: from,
        keys: PLAYERS | PORTAL,
        about: None,
        answers: Vec::new(),
        answered: None,
        answer_by: None,
        read: false,
        saved: false,
        loud: 2,
        ids,
        org_team: Some(team_code(team)),
        why: Vec::new(),
        count: n as u32,
        if_not: String::new(),
        leads: 0,
        job: None,
    });
    c.desk.mails.sort_by_key(|m| (m.date, m.minute));
}

/// A memo from the football office, one of `kind` a day: `loud` 3 keeps
/// its own row in a calm inbox.
pub(crate) fn memo(
    w: &mut World,
    kind: u64,
    subject: &str,
    body: Vec<String>,
    table: Vec<Vec<String>>,
    ids: Vec<u32>,
    loud: u8,
) {
    if w.career.is_none() || w.folk.hush {
        return;
    }
    let Some(team) = Team::seat(w) else { return };
    let (from, role) = person_of(w, team, Role::Ops)
        .map_or_else(|| ("The football office".to_string(), "Staff".to_string()), |c| (c.name, c.title));
    let id = crate::world::ground::key(&[kind, w.today.0 as u64]);
    let at = stamp(w);
    let to = format!("{}, Head Coach", super::scene::your_name(w));
    let org = team.name(w);
    let Some(c) = w.career.as_mut() else { return };
    if c.desk.has(id) {
        return;
    }
    c.desk.mails.push(Mail {
        id,
        date: at.0,
        minute: at.1,
        head: Head::Memo,
        org,
        org_line: "Department of Athletics".into(),
        from: from.clone(),
        role,
        to,
        subject: subject.to_string(),
        body,
        table,
        attach: Vec::new(),
        sign: from,
        keys: PLAYERS,
        about: None,
        answers: Vec::new(),
        answered: None,
        answer_by: None,
        read: false,
        saved: false,
        loud,
        ids,
        org_team: Some(team_code(team)),
        why: Vec::new(),
        count: 1,
        if_not: String::new(),
        leads: 0,
        job: None,
    });
    c.desk.mails.sort_by_key(|m| (m.date, m.minute));
}

/// The moment a letter written in this step is filed, on your local clock:
/// with the morning's post at the earliest, else as it is written (a man who
/// asks for you at night doesn't write that morning).
fn stamp(w: &World) -> (Date, u16) {
    let morning = (w.today, 7 * 60 + 20);
    let now = w.local(super::scene::step_now(w));
    morning.max((now.date, now.minute))
}

/// When a scene's letter is filed, on your local clock: with the morning's
/// post (7:20 to 8:09 AM, spread by the scene's number), or as the scene is
/// made when that comes later in the day, except the postgame
/// press conference's memo, which the communications office sends as the
/// final whistle blows, a quarter hour before the podium. Written in the
/// morning it sat on the desk twelve hours before kickoff (sanity check
/// seed 402); a game that ends after midnight files it on the next day.
fn filed_at(w: &World, s: &Scene) -> (Date, u16) {
    let morning = stamp(w).max((w.today, 7 * 60 + 20 + (s.id % 50) as u16));
    if !super::press::postgame(s) {
        return morning;
    }
    match w.seat_game_window(s.date) {
        Some((_, whistle)) => {
            let at = w.local(whistle);
            (at.date, at.minute)
        }
        None => morning,
    }
}

/// The takeover's first two weeks as the welcome letter's table: every
/// meeting with its day, a link to it and where it is (header row first).
/// Empty when there is no takeover on file.
pub fn takeover_schedule(w: &World) -> Vec<Vec<String>> {
    let Some(t) = &w.folk.takeover else { return Vec::new() };
    let mut rows: Vec<Vec<String>> = vec![vec!["Day".into(), "Meeting".into(), "Where".into()]];
    for id in &t.scenes {
        if let Some(s) = w.folk.scenes.iter().find(|s| s.id == *id) {
            rows.push(vec![date_text(s.date), format!("[[s:people_scene?id={}|{}]]", s.id, s.title), s.place.clone()]);
        }
    }
    if rows.len() == 1 { Vec::new() } else { rows }
}

/// A second opinion's injury as the trainer puts it in his memo: the
/// part and the medical staff's estimate of his time out (`doctor::chart`,
/// `estimate`), so the memo names what the ruling is about.
fn injury_words(w: &World, team: Team, player: Option<u32>) -> String {
    use super::persona::office::doctor;
    let Some((id, i)) = player.and_then(|id| super::person(w, id).map(|i| (id, i))) else {
        return "the injury".into();
    };
    let c = doctor::chart(w, i);
    if !c.hurt() {
        return "the injury".into();
    }
    let est = doctor::estimate(w, team, id, c.days);
    let what = c.kind.map_or("the injury".to_string(), |k| format!("his {}", k.name()));
    format!("{what} (our doctors have him out {})", crate::game::sim::out_for(est as i32))
}
