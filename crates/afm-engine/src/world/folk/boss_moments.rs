//! Two meetings with your athletic director that the world used to settle
//! over your head (college pass piece 7, item 2): his offer when he takes
//! the interim tag off, and the first sit-down with a new one. Both are
//! boss meetings played by their picks (`boss::by_picks`), filed for the
//! next morning, and both stop Continue, Next for you and a holiday
//! (`world::yours`).
//!
//! The offer: his terms are on the table (`Career::tag`), you can sign, talk
//! terms (`front_office::your_deal`), or turn the job down. A strong season
//! has more in it; a close call hardly any. Skip it and it's signed as he
//! offered it.
//!
//! A new athletic director didn't hire you: what his predecessor asked of
//! you stands until you two talk about it. A patient one drops the
//! unfinished goals when you ask; an impatient one holds you to them.
//!
//! Sizes are proposed, not confirmed.

use super::boss::{self, GoalKind};
use super::cast::Cast;
use super::scene::{Doc, DocRow, Kind, Scene};
use super::{Team, scene, standing};
use crate::numbers::money_deal;
use crate::world::World;
use crate::world::coach::Contract;
use crate::world::front_office::{market, your_deal};
use crate::world::staff::{deals, interim, roads};
use crate::world::yours::{self, From, Group, Letter, News, Weight};

/// The scene code of his offer to take the interim tag off.
pub const TAG: i64 = 6;
/// The scene code of the first meeting with a new athletic director.
pub const NEW_BOSS: i64 = 7;

const SIGN: u32 = 95;
const MORE: u32 = 96;
const REFUSE: u32 = 97;
const KEEP: u32 = 105;
const FRESH: u32 = 106;
const NEEDS: u32 = 107;
const DONE: u32 = 108;

/// His patience (1-20) from which he starts you afresh, the goals
/// meeting's own line (`boss::ask_time`).
const PATIENT: f64 = 11.0;
/// What the first talk does to his trust: taking the goals as they are,
/// asking an impatient man to drop them, and asking what he needs.
const KEEP_TRUST: f32 = 0.03;
const FRESH_COST: f32 = -0.03;
const NEEDS_TRUST: f32 = 0.01;

/// Whether this boss meeting is one of the two, played by its picks.
pub(crate) fn ours(s: &Scene) -> bool {
    s.kind == Kind::BossMeeting && matches!(s.c, TAG | NEW_BOSS)
}

/// His offer to take the tag off, while it waits for your answer: the
/// terms and how sure he was of you.
pub fn offer(w: &World) -> Option<(Contract, f64)> {
    let k = w.career.as_ref()?;
    k.tag.filter(|_| interim::is_interim(w, k.coach))
}

fn terms(k: &Contract) -> String {
    format!("{} a year through the {} season", money_deal(k.salary), k.through)
}

fn meeting(w: &World, code: i64, title: &str, days: i32) -> Scene {
    let mut s = Scene::new(Kind::BossMeeting, w.today.add(days), title);
    s.c = code;
    s.team = Team::seat(w);
    s.place = "The athletic director's office".into();
    s
}

// ---------------------------------------------------------------------------
// The interim tag
// ---------------------------------------------------------------------------

/// He wants you for good: the offer goes on the table and the meeting on
/// tomorrow's calendar. `keep` is how sure he was.
pub(crate) fn offer_job(w: &mut World, deal: Contract, keep: f64, record: &str) {
    let deal = your_deal::price::written(deal);
    if let Some(k) = w.career.as_mut() {
        k.tag = Some((deal, keep));
    }
    let Some(team) = Team::seat(w) else { return };
    let b = boss::boss(w, team);
    let s = meeting(w, TAG, "The job, for good", 1);
    scene::add(w, s);
    let n =
        News::new(w, key(w), Group::Job, format!("{} offers you the {} job for good{record}", b.link(), team.name(w)))
            .note(format!("{}. He wants your answer in his office tomorrow.", crate::text::upper_first(&terms(&deal))))
            .weight(Weight::Stop);
    yours::tell(w, he_she(n, b.she));
}

/// The key the watcher tells the tag's end under, so it is told once.
pub(crate) fn key(w: &World) -> String {
    format!("job:interim:{}", w.season_of(w.today))
}

fn he_she(mut n: News, she: bool) -> News {
    if she {
        n.note = n.note.replace("He ", "She ").replace("his office", "her office");
    }
    n
}

/// The body of his letter about the meeting (`letters::for_scene`).
pub(crate) fn letter(w: &World, s: &Scene, when: &str) -> Vec<String> {
    if s.c == NEW_BOSS {
        return vec![
            "Coach, I've taken over as athletic director. I wasn't here when you were hired, and I'd rather hear about the program from you than read about it.".into(),
            format!("Let's sit down{when}, in my office. Bring what you were asked to do this season; we'll settle what still counts."),
        ];
    }
    let mut v =
        vec!["Coach, I've seen enough. I want you to be our head coach, without the word in front of it.".into()];
    if let Some((k, _)) = offer(w) {
        v.push(format!("My offer is {}. Come by{when} and give me your answer.", terms(&k)));
        v.push("If I don't see you, I'll take it you're happy with it, and it's signed as it stands.".into());
    }
    v
}

fn tag_open(w: &World, s: &mut Scene, b: &Cast) {
    let Some((k, _)) = offer(w) else {
        s.narrate("The job has been settled already.");
        s.end();
        return;
    };
    s.narrate(format!("{} has a contract on the desk, and the word \"interim\" isn't on it.", b.link()));
    s.docs.push(terms_doc(w, &k, "What he offers"));
    s.them(&b.name, "You took this team over with nothing promised to you. I've watched how you did it. I want you to have the job. That's my offer.", None);
    tag_picks(s, true);
}

fn terms_doc(w: &World, k: &Contract, title: &str) -> Doc {
    let now = w.career.as_ref().and_then(|c| w.coaches[c.coach].contract);
    let row = |what: &str, was: String, is: String| DocRow { pid: None, cells: vec![what.into(), was, is] };
    let was = |f: &dyn Fn(&Contract) -> String| now.as_ref().map_or_else(|| "None".into(), f);
    Doc {
        title: title.into(),
        note: "Beside the deal you coached this season on.".into(),
        cols: vec!["".into(), "This season".into(), "The offer".into()],
        rows: vec![
            row("Job", "Interim head coach".into(), "Head coach".into()),
            row("Pay a year", was(&|k| money_deal(k.salary)), money_deal(k.salary)),
            row("Through", was(&|k| k.through.to_string()), k.through.to_string()),
        ],
    }
}

fn tag_picks(s: &mut Scene, more: bool) {
    s.pick(
        SIGN,
        "\"I'm in. Where do I sign?\"",
        "Sign",
        "warm",
        "You're the head coach on these terms, and the staff and roster are yours.",
    );
    if more {
        s.pick(
            MORE,
            "\"I want the job. Let's talk about the terms.\"",
            "Talk terms",
            "firm",
            "The whole deal goes on the table: pay, years, buyouts, bonuses, your staff. If it was close for him, there isn't much more in it.",
        );
    }
    s.pick(
        REFUSE,
        "\"Thank you, but I'm not staying.\"",
        "Turn it down",
        "calm",
        "You're out of a job today, and he starts a search. It can't be undone.",
    );
}

/// Signs what he offered: the deal his table opens with, so one signed in
/// his office holds all that one signed at the table does.
fn sign(w: &mut World) -> Option<Contract> {
    let (k, keep) = offer(w)?;
    if !your_deal::home::tag(w, k, keep) {
        return None;
    }
    your_deal::home::sign(w).ok()?;
    Some(k)
}

/// The tag comes off on this deal, the one he offered or the one you talked
/// him to.
pub(crate) fn tag_signed(w: &mut World, k: Contract) {
    let Some(me) = w.career.as_ref().map(|c| c.coach) else { return };
    deals::write(w, me, k);
    if let Some(c) = w.career.as_mut() {
        c.tag = None;
        c.interim = None;
    }
    interim::tag_off(w, me, k.through);
}

/// You don't take the job for good: you're out of it today, and he starts a
/// search.
pub(crate) fn tag_declined(w: &mut World) -> String {
    if let Some(me) = w.career.as_ref().map(|c| c.coach) {
        if let Some(c) = w.career.as_mut() {
            c.tag = None;
        }
        roads::walk_away(w, me, roads::DECLINED);
    }
    "You turned the job down. You're out of work, and the school is looking for its next coach.".into()
}

fn tag_answer(w: &mut World, s: &mut Scene, b: &Cast, code: u32) {
    match code {
        SIGN => {
            let Some(k) = sign(w) else {
                s.end();
                return;
            };
            s.them(&b.name, "Then it's done. Congratulations, Coach. Go tell your team.", None);
            s.outcome.push(format!("You signed: head coach, {}.", terms(&k)));
        }
        MORE => {
            let Some((k, keep)) = offer(w) else {
                s.end();
                return;
            };
            if !your_deal::home::tag(w, k, keep) {
                tag_picks(s, false);
                return;
            }
            s.them(
                &b.name,
                "All right. Take it with you, mark up what you need, and tell me. I'd like it settled this week.",
                None,
            );
            s.outcome.push("His offer is on your table: talk terms, sign it or turn it down under Your career. If you do nothing it's signed as it lies.".into());
        }
        _ => {
            s.them(&b.name, "I'm sorry to hear it. I'd have liked to see what you'd build here.", None);
            let said = tag_declined(w);
            s.outcome.push(said);
        }
    }
    s.end();
}

// ---------------------------------------------------------------------------
// A new athletic director
// ---------------------------------------------------------------------------

/// A new athletic director at the program you run: told, and the first
/// sit-down set for tomorrow.
pub(crate) fn new_boss(w: &mut World, old: &str) {
    let Some(team) = Team::run(w) else { return };
    let b = boss::boss(w, team);
    let s = meeting(w, NEW_BOSS, "Your new athletic director", 1);
    scene::add(w, s);
    let n =
        News::new(w, format!("job:boss:{}", b.name), Group::Job, format!("{} is your new athletic director", b.link()))
            .note(format!("{old} is out. He wants to see you tomorrow about what you were asked to do."))
            .weight(Weight::Stop);
    yours::tell(w, he_she(n, b.she));
}

/// The season his predecessor's open goals are for.
fn open_season(w: &World) -> Option<i32> {
    w.folk.goals.iter().filter(|g| g.met.is_none()).map(|g| g.season).min()
}

fn new_open(w: &World, s: &mut Scene, team: Team, b: &Cast) {
    let level = team.level();
    s.narrate(format!("{} is still unpacking. The last director's pictures are gone from the wall.", b.link()));
    let season = open_season(w);
    let rows: Vec<DocRow> = w
        .folk
        .goals
        .iter()
        .filter(|g| Some(g.season) == season && g.tier == 0)
        .map(|g| DocRow {
            pid: None,
            cells: vec![crate::text::upper_first(&g.kind.words(level)), standing::of(w, team, g.kind, g.season).now],
        })
        .collect();
    let any = !rows.is_empty();
    if let Some(y) = season.filter(|_| any) {
        s.docs.push(Doc {
            title: format!("What you were asked to do in {y}"),
            note: "Set by the last athletic director. It counts until you two say otherwise.".into(),
            cols: vec!["Goal".into(), "Where it stands".into()],
            rows,
        });
        s.them(
            &b.name,
            "I didn't set these, and I didn't hire you. So tell me: do I judge you on this list, or do we start over?",
            None,
        );
        s.pick(
            KEEP,
            "\"Judge me on that list.\"",
            "Stand by it",
            "firm",
            "The goals stay as they are, and he likes that you stand by them.",
        );
        s.pick(
            FRESH,
            "\"I'd like to start fresh with you.\"",
            "Start over",
            "calm",
            "A patient man drops what isn't done yet. An impatient one holds you to it.",
        );
    } else {
        s.them(&b.name, "I didn't hire you, so we both start from zero. We'll set the season's goals this summer. Until then, I'm watching.", None);
        s.pick(DONE, "\"Fair enough. Come by practice any time.\"", "Welcome him", "warm", "Ends the meeting well.");
    }
    s.pick(NEEDS, "\"What do you need to see from me?\"", "Ask", "calm", "He tells you what he cares about most.");
}

/// What he cares about most, from who he is (the goals he draws lean the
/// same way, `boss::draw`).
fn cares(b: &Cast) -> &'static str {
    if b.tight >= 13.0 {
        "Full seats and a budget that holds. Win enough that people buy tickets, and don't surprise me with bills."
    } else if b.ego >= 13.0 {
        "I want people talking about this program. Beat the rival, and win something they hang a banner for."
    } else if b.patience >= PATIENT {
        "Progress I can point to. I'll give it time if the young players get better and the program stays clean."
    } else {
        "Wins, and soon. I wasn't brought in to wait."
    }
}

fn new_answer(w: &mut World, s: &mut Scene, team: Team, b: &Cast, code: u32) {
    let level = team.level();
    match code {
        KEEP => {
            w.folk.mine.nudge(b.key(), KEEP_TRUST);
            s.them(&b.name, "Good. Then nothing changes, and I know what kind of coach I've got.", None);
            s.outcome.push("The goals stand as they were set.".into());
        }
        FRESH if b.patience >= PATIENT => {
            let Some(season) = open_season(w) else {
                s.end();
                return;
            };
            let was = boss::expected(w, season);
            let undone: Vec<GoalKind> = w
                .folk
                .goals
                .iter()
                .filter(|g| g.season == season && g.tier == 0 && g.met.is_none())
                .filter(|g| !boss::goal_met(w, team, g.kind, season))
                .map(|g| g.kind)
                .collect();
            w.folk.goals.retain(|g| !(g.season == season && g.tier == 0 && undone.contains(&g.kind)));
            boss::goals_moved(w, season, &was);
            s.them(&b.name, "Fine. What the last man wanted went with him. You and I set our own list.", None);
            let now = boss::moves_said(w, season, level);
            s.outcome.push(match undone.is_empty() {
                true => {
                    "He starts you fresh. Everything on the list was done already, so it stays to your credit.".into()
                }
                false => format!("He starts you fresh: {now}."),
            });
        }
        FRESH => {
            w.folk.mine.nudge(b.key(), FRESH_COST);
            s.them(
                &b.name,
                "You agreed to that list. A new name on this door doesn't change what you signed up for.",
                None,
            );
            s.outcome.push("He keeps the goals as they were set, and noted that you asked.".into());
        }
        NEEDS => {
            w.folk.mine.nudge(b.key(), NEEDS_TRUST);
            s.them(&b.name, cares(b), None);
            s.outcome.push("You asked what he needs to see.".into());
            // The question about the list, or the goodbye, is still open.
            let list = open_season(w).is_some_and(|y| !boss::expected(w, y).is_empty());
            if list {
                s.pick(
                    KEEP,
                    "\"Then judge me on the list I was given.\"",
                    "Stand by it",
                    "firm",
                    "The goals stay as they are, and he likes that you stand by them.",
                );
                s.pick(
                    FRESH,
                    "\"Then let's start fresh.\"",
                    "Start over",
                    "calm",
                    "A patient man drops what isn't done yet. An impatient one holds you to it.",
                );
            } else {
                s.pick(DONE, "\"Thank you. You'll see it.\"", "Leave it there", "warm", "Ends the meeting well.");
            }
            return;
        }
        _ => {
            w.folk.mine.nudge(b.key(), NEEDS_TRUST);
            s.them(&b.name, "I will. Good to meet you, Coach.", None);
            s.outcome.push("You met your new athletic director.".into());
        }
    }
    s.end();
}

// ---------------------------------------------------------------------------
// The boss meeting's doors
// ---------------------------------------------------------------------------

pub(crate) fn open(w: &World, s: &mut Scene, team: Team, b: &Cast) {
    match s.c {
        TAG => tag_open(w, s, b),
        _ => new_open(w, s, team, b),
    }
}

pub(crate) fn answer(w: &mut World, s: &mut Scene, team: Team, b: &Cast, code: u32) {
    match s.c {
        TAG => tag_answer(w, s, b, code),
        _ => new_answer(w, s, team, b, code),
    }
}

/// You didn't come. The offer: it's signed as it stands. A new boss: the
/// list stands, and he remembers it.
pub(crate) fn hand(w: &mut World, s: &mut Scene, b: &Cast) {
    if s.c == NEW_BOSS {
        w.folk.mine.nudge(b.key(), -0.06);
        s.handed = Some("nobody: you sent word you couldn't make it".into());
        s.outcome.push(format!("You skipped the first meeting with {}. The goals you were given stand.", b.name));
        return;
    }
    let Some(k) = sign(w) else { return };
    let agent = your_deal::agent::working(w).map(|a| a.name.clone());
    s.handed =
        Some(agent.map_or("nobody: it was signed as it stood".into(), |a| format!("{a}, your agent, who signed it")));
    s.outcome.push(format!("The offer was signed as it stood: head coach, {}.", terms(&k)));
    let n = News::new(w, key(w), Group::Job, "The interim tag is off: the offer is signed")
        .note(format!("{}.", crate::text::upper_first(&terms(&k))))
        .weight(Weight::Letter)
        .letter(Letter {
            from: From::Boss,
            subject: "You're our head coach".into(),
            body: vec![
                format!("We missed each other, so the deal went through as I offered it: {}.", terms(&k)),
                "The interim tag is off as of today. Congratulations, Coach.".into(),
            ],
        });
    yours::tell(w, n);
}

/// The world moved your deal with no talk about it: a letter with the old
/// terms beside the new.
pub(crate) fn deal_moved(w: &mut World, c: usize, old: Contract) {
    let Some(new) = w.coaches[c].contract.filter(|_| market::is_you(w, c)) else { return };
    if new.through == old.through && (new.salary - old.salary).abs() < 1.0 {
        return;
    }
    let raise = new.salary > old.salary + 1.0;
    let pay = if raise {
        format!("Your pay goes from {} to {} a year.", money_deal(old.salary), money_deal(new.salary))
    } else {
        format!("Your pay stays at {} a year.", money_deal(new.salary))
    };
    let n = News::new(w, format!("job:deal:{}", new.through), Group::Job, format!("Your deal now runs through {}", new.through))
        .note(format!("It ran through {}. {pay}", old.through))
        .weight(Weight::Letter)
        .letter(Letter {
            from: From::Boss,
            subject: if raise { "Your new deal" } else { "Your deal is extended" }.into(),
            body: vec![
                format!("Coach, your deal ran through {}. It now runs through {}.", old.through, new.through),
                pay.clone(),
                if raise {
                    "You earned it this season.".into()
                } else {
                    "I don't want anyone asking how long you'll be here. The money is the same, and next season has to be better.".into()
                },
            ],
        });
    yours::tell(w, n);
}
