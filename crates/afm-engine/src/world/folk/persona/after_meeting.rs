//! After a meeting (group meetings GM4, items 6 to 9 of
//! `docs/design/group-meetings.md`): what a room of your players carries
//! out of the room when the meeting ends, typed or picked.
//!
//! - **Item 6, the lean.** Each man's take on the whole meeting (his stand:
//!   the trust and mood its lines moved) moves his lean toward the portal
//!   the way the five messages do (`takeover::team_effect`). The first
//!   meeting counts in full, any other at the chips' own weight.
//! - **Item 7, everyone who held back** and trusts you comes by your office
//!   over the next three days (`crowd::held`); the rest take it to their
//!   position coach, whose note is in your inbox the next morning.
//! - **Item 8, the word gets out.** Each man's family hears his version,
//!   recruits who talk with your players hear what the room thinks of you,
//!   the beat writer's sources hear the gist when the room felt strongly,
//!   now and then a recording gets out, and a "we win now" raises your
//!   boss's bar once it's public.
//! - **Item 9, the men who weren't there** (`group::away`) hear it from
//!   their closest teammate who was, at half his take.
//!
//! Every size here is Claude's, proposed, not confirmed.

use super::Them;
use super::assistant;
use super::crowd::{self, Overall};
use super::ear::{Act, How, Item};
use super::gameday::group::{self, Away};
use super::makeup;
use super::manner::Manner;
use super::talk::{Said, channels, store};
use crate::calendar::Loudness;
use crate::game::talk::Tone;
use crate::player::Trait;
use crate::same::Same;
use crate::world::coach::Group as Pos;
use crate::world::folk::scene::{self, Kind, Scene};
use crate::world::folk::talks::{Reason, Subject};
use crate::world::folk::{self as folk, Team, case, cast, claims, takeover};
use crate::world::{Stage, World};

/// A man's take past this, either way, moves his lean (`team_effect`'s).
pub const LEAN_PAST: f32 = 0.03;
/// His lean when he warmed to you, when he cooled (`team_effect`'s).
pub const LEAN_WARM: f64 = 0.95;
pub const LEAN_COLD: f64 = 1.08;
/// A line that told the room some of them won't be here: the old coach's
/// men (a tie past `PURGE_TIE`) and the unprofessional ones (past
/// `PURGE_PRO` under the middle) lean x(1.25 + 0.4 x tie) (`team_effect`'s).
pub const PURGE_TIE: f64 = 0.35;
pub const PURGE_PRO: f64 = -0.2;
/// Any meeting after the first counts at the chips' own weight: 0.5 less
/// 0.22 for each of the last four team talks said the same way (`talks.rs`).
pub const LATER: f64 = 0.5;
pub const WORN: f64 = 0.22;
/// A man who wasn't there hears half his closest teammate's take.
pub const SECONDHAND: f32 = 0.5;
/// His family's trust in you moves by this share of his take.
pub const FAMILY: f32 = 0.5;
/// A recruit hears a player's take as a point on the people at this rate,
/// inside one point's range (`case::POINT_RANGE`).
pub const WORD: f32 = 0.3;
/// A recruit visiting within this many days hears his host.
pub const VISIT_DAYS: i32 = 7;
/// A recording gets out of this share of loud meetings.
pub const RECORDED: f64 = 0.05;
/// A public "we win now" on your boss's bar (the chips' +0.25).
pub const WIN_NOW_BAR: f32 = 0.25;
/// The beat writers' trust in you after a meeting the room loved.
pub const PRESS_WARM: f32 = 0.02;
/// A rant: a line said hot with profane language, or volcanic (coach
/// voice's dials).
pub const RANT_HEAT: f32 = 0.7;
pub const RANT_LANGUAGE: f32 = 0.85;
pub const VOLCANIC: f32 = 0.9;
/// A promise said to this many men or more is one to the room.
pub const TO_ROOM: usize = 3;
/// A take's trust share: `team_effect` moves mood 0.6 of trust.
const TRUST_SHARE: f32 = 1.0 / 1.6;
/// The inbox notes from your position coaches (item 7): the id's prefix.
const NOTE_LETTER: u64 = 0xF04D_0000_0000_0000;

/// What a meeting did that gets out (item 8), kept on the meeting
/// (`Open.loud`) as its lines land.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Loud {
    /// A line said hot with profane language, or volcanic.
    pub rant: bool,
    /// A line that told the room some of them won't be here: an ultimatum
    /// to it, or your word that a man's future is elsewhere.
    pub purge: bool,
    /// The lines' manner dials summed (heat, language, aim, care, ask), and
    /// how many lines carried one.
    pub manner: [f32; 5],
    pub lines: u8,
    /// Your hottest line, for a recording.
    pub hottest: String,
    pub heat: f32,
}

impl Loud {
    pub fn is_quiet(&self) -> bool {
        *self == Loud::default()
    }

    /// The meeting's tone: the lines' manner on average.
    pub fn manner(&self) -> Option<Manner> {
        (self.lines > 0).then(|| {
            let n = f32::from(self.lines);
            let m = self.manner;
            Manner { heat: m[0] / n, profane: m[1] / n, aim: m[2] / n, care: m[3] / n, ask: m[4] / n }
        })
    }
}

/// The meetings whose end carries out of the room: your first team
/// meeting, a team talk, a position room, the council. Never a game day's
/// locker room.
pub fn carries(s: &Scene) -> bool {
    matches!(s.kind, Kind::TeamMeeting | Kind::TeamTalk | Kind::PositionRoom | Kind::Council)
}

/// Keeps what one of your lines did that gets out (item 8): a rant, a
/// line that told the room some of them won't be here, its tone.
pub fn line(w: &mut World, scene: u32, said: &Said) {
    let r = &said.reading;
    let purge = r.acts.iter().any(|a| {
        matches!(a, Act::Threat { ultimatum: true, .. })
            || matches!(a, Act::Future { word, .. } if *word != folk::future::Word::Backed)
    }) || r.hits.iter().any(|h| h.how == How::Threatened && matches!(h.item, Item::Room | Item::Group(_)));
    let Some(o) = w.folk.live.persona.open.iter_mut().find(|o| o.scene == scene) else { return };
    let l = &mut o.loud;
    l.purge |= purge;
    if let Some(m) = r.manner {
        l.rant |= (m.heat >= RANT_HEAT && m.profane >= RANT_LANGUAGE) || m.heat >= VOLCANIC;
        for (s, v) in l.manner.iter_mut().zip([m.heat, m.profane, m.aim, m.care, m.ask]) {
            *s += v;
        }
        l.lines = l.lines.saturating_add(1);
        if l.hottest.is_empty() || m.heat > l.heat {
            l.heat = m.heat;
            l.hottest = said.words.clone();
        }
    }
}

// ---------- item 7: everyone who held back ----------

/// When the meeting ends (item 7): everyone who held back, the most
/// bothered first (his mood and what the meeting did to him, `WORRY`'s
/// read), comes by your office if he trusts you (`crowd::held`); the rest
/// take it to their position coach, whose note is in your inbox the next
/// morning. The men coming are the meeting's, for its summary.
pub fn held(w: &mut World, scene: u32) {
    let Some(o) = store::open(w, scene) else { return };
    let take = |x: Them| o.stands.iter().find(|s| s.who == x).map_or(0.0, |s| s.v);
    let mut men: Vec<(Them, f32)> = o
        .held_back
        .iter()
        .map(|&x| {
            let mood = match x {
                Them::Player(id) => folk::person(w, id).map_or(0.0, |i| w.people[i].mood),
                _ => 0.0,
            };
            (x, (-mood).max(0.0) + 5.0 * (-take(x)).max(0.0))
        })
        .collect();
    men.sort_by(|a, b| b.1.same_cmp(&a.1));
    let men: Vec<Them> = men.into_iter().map(|x| x.0).collect();
    if men.is_empty() {
        return;
    }
    let (coming, rest) = crowd::held(w, &men);
    if let Some(o) = w.folk.live.persona.open.iter_mut().find(|o| o.scene == scene) {
        for x in coming {
            if !o.coming.contains(&x) {
                o.coming.push(x);
            }
        }
    }
    coaches(w, scene, &rest);
}

/// What the men came about, in their coach's words: for one man ("where
/// he stands") or several ("where they stand").
fn subject_words(s: Subject, one: bool) -> &'static str {
    match (s, one) {
        (Subject::Role, false) => "where they stand",
        (Subject::Role, true) => "where he stands",
        (Subject::Usage, false) => "how they'll be used",
        (Subject::Usage, true) => "how he'll be used",
        (Subject::Money, false) => "their money",
        (Subject::Money, true) => "his money",
        (Subject::Future, false) => "their future here",
        (Subject::Future, true) => "his future here",
        (Subject::Behavior, _) => "the team rules",
        (Subject::Life, _) => "things back home",
        (Subject::Team, _) => "where the team is headed",
        (Subject::Friend, _) => "a teammate who left",
    }
}

/// A position coach, his room, and the men of his who held back, each with
/// what he came about.
type CoachMen = (Them, Pos, Vec<(usize, Subject)>);

/// The men who held back and didn't come to you go to their position
/// coach (item 7): each coach's note, one for his men, is in your inbox
/// the next morning ("Three of my guys came to me after the meeting about
/// where they stand").
fn coaches(w: &mut World, scene: u32, rest: &[Them]) {
    let Some(team) = Team::seat(w) else { return };
    let mut by: Vec<CoachMen> = Vec::new();
    for x in rest {
        let Them::Player(id) = *x else { continue };
        let Some(i) = folk::person(w, id) else { continue };
        let g = Pos::of(w.people[i].player.position);
        let Some(c) = crowd::position_coach(w, team, g) else { continue };
        let about = crowd::held_topic(w, i).subject();
        match by.iter_mut().find(|b| b.0 == c) {
            Some(b) => b.2.push((i, about)),
            None => by.push((c, g, vec![(i, about)])),
        }
    }
    if w.career.is_none() || w.folk.hush {
        return;
    }
    let date = w.today.add(1);
    let you = scene::your_name(w);
    let org = team.name(w);
    for (c, g, men) in by {
        // A coach of the world by his id; your high school position coach by
        // his slot on your staff, from the top of the letter's room for it.
        let tag = match c {
            Them::Coach(c) => c as u64,
            _ => 0xFFFF - assistant::of(w, c).map_or(0, |a| u64::from(a.slot & 0xFF)),
        };
        let id = NOTE_LETTER | (u64::from(scene) << 16) | tag;
        // The subject most of them came about.
        let mut counts: Vec<(Subject, usize)> = Vec::new();
        for &(_, s) in &men {
            match counts.iter_mut().find(|x| x.0 == s) {
                Some(x) => x.1 += 1,
                None => counts.push((s, 1)),
            }
        }
        counts.sort_by_key(|x| std::cmp::Reverse(x.1));
        let n = men.len();
        let about = subject_words(counts[0].0, n == 1);
        // Men who came about different things: the most of them first.
        let about_all = if counts.len() > 1 { format!(", mostly about {about}") } else { format!(" about {about}") };
        let names: Vec<String> = men.iter().map(|&(i, _)| folk::player_link(w, i)).collect();
        let opening = if n == 1 {
            format!("{} came to me after the meeting about {about}.", names[0])
        } else {
            format!(
                "{} of my guys came to me after the meeting{about_all}: {}.",
                crate::text::upper_first(&folk::count_words(n)),
                crate::world::legacy::and_list(&names)
            )
        };
        let coach = channels::name(w, c);
        let role = crate::text::upper_first(&assistant::role_words(w, c).unwrap_or_else(|| g.coach_title().into()));
        let ids: Vec<u32> = men.iter().map(|&(i, _)| w.people[i].player.id).collect();
        let Some(car) = w.career.as_mut() else { return };
        if car.desk.has(id) {
            continue;
        }
        car.desk.mails.push(crate::world::desk::Mail {
            id,
            date,
            minute: 8 * 60 + 5,
            head: crate::world::desk::Head::Memo,
            org: org.clone(),
            org_line: "Football office".into(),
            from: coach.clone(),
            role,
            to: format!("{you}, Head Coach"),
            subject: "My guys after the meeting".into(),
            body: vec![
                opening,
                "They didn't want to bring it up in front of the room. I told them I'd let you know.".into(),
            ],
            table: Vec::new(),
            attach: Vec::new(),
            sign: coach,
            keys: (1 << 1) | (1 << 8),
            about: ids.first().map(|&id| (0, id)),
            answers: Vec::new(),
            answered: None,
            answer_by: None,
            read: false,
            saved: false,
            loud: 1,
            ids,
            org_team: None,
            why: Vec::new(),
            count: 0,
            if_not: String::new(),
            leads: 0,
            job: None,
        });
        car.desk.mails.sort_by_key(|m| (m.date, m.minute));
    }
}

// ---------- items 6, 8, 9 when the meeting ends ----------

/// One meeting as it goes out of the room: every man who was there with
/// his take, what it did that gets out.
struct Meeting {
    kind: Kind,
    team: Team,
    scene: u32,
    /// Each man who was there (the men who walked out too) and his take.
    takes: Vec<(usize, f32)>,
    loud: Loud,
    walked: usize,
    /// The promises made in it (P1's indexes).
    promised: Vec<u32>,
    /// A position room's group.
    room: Option<Pos>,
}

/// A typed meeting of your players ends (items 6, 8 and 9): the lean, the
/// word, the men who weren't there. Returns the lines for "How it went".
pub fn typed(w: &mut World, scene: u32, s: &Scene) -> Vec<String> {
    let Some(o) = store::open(w, scene).cloned() else { return Vec::new() };
    let Some(team) = s.team.or(Team::seat(w)) else { return Vec::new() };
    let here: Vec<Them> = crowd::listeners(&o.room).collect();
    let mut men: Vec<Them> = here.clone();
    for st in &o.stands {
        if !men.contains(&st.who) {
            men.push(st.who);
        }
    }
    let takes: Vec<(usize, f32)> = men
        .iter()
        .filter_map(|&x| match x {
            Them::Player(id) => {
                folk::person(w, id).map(|i| (i, o.stands.iter().find(|s| s.who == x).map_or(0.0, |s| s.v)))
            }
            _ => None,
        })
        .collect();
    let walked = o.stands.iter().filter(|s| !here.contains(&s.who)).count();
    let m = Meeting {
        kind: s.kind,
        team,
        scene,
        takes,
        loud: o.loud.clone(),
        walked,
        promised: o.promised.clone(),
        room: crowd::position_of(s),
    };
    let weight = weight(w, &m);
    let mut out = Vec::new();
    let away = secondhand(w, &m, &mut out);
    lean(w, &m.takes, m.loud.purge, weight, Why::of(m.kind, false));
    lean(w, &away, m.loud.purge, weight, Why::of(m.kind, true));
    let mut all = m.takes.clone();
    all.extend(away);
    word(w, &m, &all, None, &mut out);
    out
}

/// The five messages, or a team talk's chips (items 8 and 9): the men in
/// the room took it in `team_effect` (`takes`: each man's trust after less
/// before, as a take); the men who weren't there hear it secondhand, and
/// the word gets out. A "we win now" raises your boss's bar once public.
pub fn picked(
    w: &mut World,
    s: &Scene,
    team: Team,
    takes: Vec<(usize, f32)>,
    purge: bool,
    win_now: bool,
) -> Vec<String> {
    let loud = Loud { purge, ..Loud::default() };
    let m = Meeting { kind: s.kind, team, scene: s.id, takes, loud, walked: 0, promised: Vec::new(), room: None };
    let mut out = Vec::new();
    // The takes are the chips' own, already at their weight.
    let away = secondhand(w, &m, &mut out);
    lean(w, &away, purge, 1.0, Why::of(m.kind, true));
    let mut all = m.takes.clone();
    all.extend(away);
    word(w, &m, &all, Some(win_now), &mut out);
    out
}

/// Each man's take on a meeting the chips said (`team_effect`): his trust
/// after less before, with the mood it moved (0.6 of it).
pub fn takes(w: &World, before: &[(usize, f32)]) -> Vec<(usize, f32)> {
    before.iter().map(|&(i, t)| (i, (w.people[i].trust - t) / TRUST_SHARE)).collect()
}

/// The chips' own weight for a meeting (item 6): the first team meeting
/// in full; any other 0.5 less 0.22 for each of the last four team talks
/// said the same way (its tone, the nearest of the chips' four to the
/// lines' manner). A team meeting's tone is kept as the chips keep theirs.
fn weight(w: &mut World, m: &Meeting) -> f64 {
    if m.kind == Kind::TeamMeeting {
        return 1.0;
    }
    let Some(mn) = m.loud.manner() else { return LATER };
    let tone = [Tone::Calm, Tone::Warm, Tone::Firm, Tone::Fiery]
        .into_iter()
        .map(|t| {
            let o = Manner::of_tone(t);
            (t, (o.heat - mn.heat).same_powi(2) + (o.care - mn.care).same_powi(2) + (o.ask - mn.ask).same_powi(2))
        })
        .min_by(|a, b| a.1.same_cmp(&b.1))
        .map_or(Tone::Calm, |x| x.0);
    let t = match tone {
        Tone::Calm => 0u8,
        Tone::Warm => 1,
        Tone::Firm => 2,
        Tone::Fiery => 3,
    };
    let worn = w.folk.mine_tones.iter().rev().take(4).filter(|&&x| x == t).count();
    if m.kind == Kind::TeamTalk {
        w.folk.mine_tones.push(t);
        if w.folk.mine_tones.len() > 8 {
            w.folk.mine_tones.remove(0);
        }
    }
    LATER * (1.0 - WORN * worn as f64)
}

/// Why a man's lean moved, for its history.
#[derive(Clone, Copy)]
enum Why {
    First,
    Team,
    Room,
    Heard,
}

impl Why {
    fn of(k: Kind, secondhand: bool) -> Why {
        match k {
            _ if secondhand => Why::Heard,
            Kind::TeamMeeting => Why::First,
            Kind::TeamTalk => Why::Team,
            _ => Why::Room,
        }
    }

    fn words(self, warm: bool, purge: bool) -> &'static str {
        match (self, purge, warm) {
            (Why::First, true, _) => "the new coach told him to find out if he wants this",
            (_, true, _) => "the coach told the room some of them won't be here",
            (Why::First, _, true) => "liked what the new coach told the team",
            (Why::First, _, false) => "didn't like what the new coach told the team",
            (Why::Team, _, true) => "liked what the coach told the team",
            (Why::Team, _, false) => "didn't like what the coach told the team",
            (Why::Room, _, true) => "liked what the coach told his room",
            (Why::Room, _, false) => "didn't like what the coach told his room",
            (Why::Heard, _, true) => "heard from a teammate that the coach's meeting went well",
            (Why::Heard, _, false) => "heard from a teammate how the coach's meeting went",
        }
    }
}

/// Item 6: each man's take, at the meeting's weight, moves his lean toward
/// the portal the way the five messages do. Only college players with a
/// lean, each with its reason in his lean's history.
fn lean(w: &mut World, takes: &[(usize, f32)], purge: bool, weight: f64, why: Why) {
    let old = w.folk.takeover.as_ref().and_then(|t| t.old_coach);
    let today = w.today;
    for &(i, v) in takes {
        let p = &w.people[i];
        if p.stage != Stage::College || p.cal.lean <= 0.0 {
            continue;
        }
        let tie = takeover::tie_to_old(w, i, old) as f64;
        let pro = (p.player.personality.traits.get(Trait::Professionalism) - 10.0) / 10.0;
        let v = v * weight as f32;
        let (f, warm, hard) = if purge && (tie > PURGE_TIE || pro < PURGE_PRO) {
            (1.25 + 0.4 * tie, false, true)
        } else if v > LEAN_PAST {
            (LEAN_WARM, true, false)
        } else if v < -LEAN_PAST {
            (LEAN_COLD, false, false)
        } else {
            continue;
        };
        let p = &mut w.people[i];
        p.cal.lean *= f;
        p.cal.lean_events.push((today, why.words(warm, hard), f));
    }
}

/// The dated reason a man's mood moved, named for the meeting.
fn reason(k: Kind) -> Reason {
    match k {
        Kind::TeamMeeting => Reason::FirstMeeting,
        Kind::TeamTalk => Reason::TeamTalk,
        Kind::PositionRoom => Reason::PositionRoom,
        Kind::Council => Reason::Leaders,
        _ => Reason::Talk,
    }
}

/// Item 9: each man on the team who wasn't in the room (`group::away`)
/// hears it from his closest teammate who was (`crowd::closeness`), at half
/// that man's take and in its direction: his trust and mood move as a
/// room line's would. A position room's men only; the council's none.
/// Returns their takes, for the lean and the word.
fn secondhand(w: &mut World, m: &Meeting, out: &mut Vec<String>) -> Vec<(usize, f32)> {
    if m.kind == Kind::Council {
        return Vec::new();
    }
    let away: Vec<(usize, Away)> = group::away_men(w, m.team)
        .into_iter()
        .filter(|&(i, _)| m.room.is_none_or(|g| Pos::of(w.people[i].player.position) == g))
        .collect();
    if away.is_empty() {
        return Vec::new();
    }
    let why = reason(m.kind);
    let mut heard = Vec::new();
    for &(i, _) in &away {
        let Some(&(_, v)) = m
            .takes
            .iter()
            .filter(|t| t.1 != 0.0 && t.0 != i)
            .max_by(|a, b| crowd::closeness(w, i, a.0).same_cmp(&crowd::closeness(w, i, b.0)))
        else {
            continue;
        };
        let take = SECONDHAND * v;
        let dt = take * TRUST_SHARE;
        let id = w.people[i].player.id;
        if makeup::coached_by_you(w, i) {
            let won = crate::world::ten::trust_won(w, dt);
            let p = &mut w.people[i];
            p.trust = (p.trust + won).clamp(0.0, 1.0);
        }
        if (0.6 * dt).abs() >= 0.005 {
            folk::talks::room_mood(w, id, why, 0.6 * dt);
        } else {
            let p = &mut w.people[i];
            p.mood = (p.mood + 0.6 * dt).clamp(-1.0, 1.0);
        }
        heard.push((i, take));
    }
    let n = away.len();
    let mut kinds: Vec<(String, usize)> = Vec::new();
    for (_, a) in &away {
        let k = match a {
            Away::Portal => "in the portal".to_string(),
            Away::Rehab => "in rehab away from the building".to_string(),
            Away::OtherSport(s) => format!("at {s} practice"),
            Away::Skipped => "skipping the voluntary program".to_string(),
        };
        match kinds.iter_mut().find(|x| x.0 == k) {
            Some(x) => x.1 += 1,
            None => kinds.push((k, 1)),
        }
    }
    let why: Vec<String> = kinds.into_iter().map(|(k, c)| format!("{} {k}", folk::count_words(c))).collect();
    out.push(if n == 1 {
        format!("One man wasn't there ({}). He'll hear it from a teammate.", why.join(", ").replacen("one ", "", 1))
    } else {
        format!(
            "{} men weren't there ({}). They'll hear it from teammates.",
            crate::text::upper_first(&folk::count_words(n)),
            crate::world::legacy::and_list(&why)
        )
    });
    heard
}

/// Item 8: the word gets out. Each man's family hears his version, the
/// recruits who talk with your players hear what the room thinks of you,
/// and at a full team meeting the press hears the gist when the room felt
/// strongly (`press`). `win_now`: the chips' "we win now" (a typed
/// meeting reads its promises).
fn word(w: &mut World, m: &Meeting, all: &[(usize, f32)], win_now: Option<bool>, out: &mut Vec<String>) {
    families(w, all);
    recruits(w, m.team, all);
    if matches!(m.kind, Kind::TeamMeeting | Kind::TeamTalk) {
        press(w, m, win_now, out);
    }
}

/// Each man's family hears his version the same day: their trust in you
/// moves by half his take. College and high school players.
fn families(w: &mut World, all: &[(usize, f32)]) {
    for &(i, v) in all {
        let p = &w.people[i];
        if v.abs() <= crowd::MOVED || !matches!(p.stage, Stage::College | Stage::HighSchool) {
            continue;
        }
        let kin = Them::Kin(p.player.id, 0);
        let now = makeup::trust(w, kin) as f32;
        w.folk.mine.set_trust(makeup::key(kin), (now + FAMILY * v).clamp(0.0, 1.0));
    }
}

/// A recruit who talks with your players hears what the room thinks of
/// you: one from a player's own high school hears that player, one whose
/// brother plays for you or who visits within a week hears the room. It is
/// a point on the people in his case with your school (`case::Case::add`,
/// each group at its best point, so a sour word bites where nobody has
/// sold him on the people yet).
fn recruits(w: &mut World, team: Team, all: &[(usize, f32)]) {
    let Team::College(prog) = team else { return };
    if all.is_empty() {
        return;
    }
    let mean = all.iter().map(|t| t.1).sum::<f32>() / all.len() as f32;
    let homes: Vec<(usize, f32)> =
        all.iter().filter(|t| t.1.abs() > crowd::MOVED).map(|&(i, v)| (w.people[i].hs, v)).collect();
    let today = w.today;
    let mut heard: Vec<(usize, f32)> = Vec::new();
    for (k, p) in w.people.iter().enumerate() {
        if p.stage != Stage::HighSchool || !p.cal.offers.contains(&prog) {
            continue;
        }
        let home = homes.iter().filter(|h| h.0 == p.hs).map(|h| h.1).max_by(|a, b| a.abs().same_cmp(&b.abs()));
        let host = p.cal.visits.iter().any(|v| v.0 == prog && today.days_to(v.1).abs() <= VISIT_DAYS);
        let word = home.or((p.family.older_brother_at == Some(prog) || host).then_some(mean));
        if let Some(v) = word.filter(|v| v.abs() > crowd::MOVED) {
            heard.push((k, v));
        }
    }
    for (k, v) in heard {
        let lean = (WORD * v).clamp(case::POINT_RANGE.0, case::POINT_RANGE.1);
        case::case_mut(w, k, prog).add(claims::Group::People, lean, 1.0, today);
    }
}

/// Whether a promise said in the meeting is a "we win now": the team's
/// season (its wins, the postseason, a title) judged on the season it
/// reads now (this one, or the coming one once the regular season is over).
fn wins_now(w: &World, k: u32) -> bool {
    use crate::world::folk::parts::{About, catalogue};
    let Some(p) = w.folk.promises.get(k as usize) else { return false };
    let this = catalogue::season_year(w, 0);
    p.shape.as_ref().is_some_and(|s| {
        s.parts.iter().any(|x| x.fact == catalogue::Fact::Season && x.about == About::Team && x.year <= this)
    })
}

/// At a full team meeting, the press (item 8). The beat writer's sources
/// hear the gist when the room felt strongly (most of it one way, or
/// split): a room that loved it is a good word in the papers and a press
/// that warms to you; a room that soured or split is a story ("Has he lost
/// the locker room?"). A loud meeting (a rant, a line that told the room
/// some won't be here, a walkout, a promise to the room, a split) is now
/// and then recorded, and your words are out. A "we win now" raises your
/// boss's bar once either is public.
fn press(w: &mut World, m: &Meeting, win_now: Option<bool>, out: &mut Vec<String>) {
    let all: Vec<f32> = m.takes.iter().map(|t| t.1).collect();
    let read = Overall::of(&all);
    let strongly = matches!(read, Overall::Lands | Overall::Good | Overall::Bad | Overall::Misses | Overall::Split(_));
    let mut to: Vec<folk::talks::PromiseTo> = Vec::new();
    for &k in &m.promised {
        if let Some(p) = w.folk.promises.get(k as usize)
            && !to.contains(&p.to)
        {
            to.push(p.to);
        }
    }
    let to_room = to.len() >= TO_ROOM;
    let win_now = win_now.unwrap_or_else(|| m.promised.iter().any(|&k| wins_now(w, k)));
    let loud = m.loud.rant || m.loud.purge || m.walked > 0 || to_room || matches!(read, Overall::Split(_)) || win_now;
    let recorded = loud && folk::roll(w, 0x6A4D ^ u64::from(m.scene), w.today.0 as u64) < RECORDED;
    let coach = format!("Coach {}", scene::your_last(w));
    let meeting = if m.kind == Kind::TeamMeeting { "first team meeting" } else { "team meeting" };
    // The beat writer who has it: your team's first, else the local
    // paper's.
    let reporters = cast::all(w, m.team, cast::Role::Reporter);
    let by = reporters.first().map_or_else(
        || "The local paper".to_string(),
        |r| format!("{}{}", r.name, r.reporter.as_ref().map_or(String::new(), |x| format!(" ({})", x.outlet))),
    );
    let d = w.today;
    if strongly {
        let (text, line) = match read {
            Overall::Lands | Overall::Good => (
                format!("{by}: players came out of {coach}'s {meeting} fired up, and several posted about it."),
                "The players' word is out, and the beat writers have it: the meeting went over.",
            ),
            Overall::Split(_) => (
                format!("{by}: sources say {coach}'s {meeting} split the locker room."),
                "The players' word is out: the beat writers hear the meeting split the room.",
            ),
            _ => (
                format!("{by}: sources say {coach}'s {meeting} didn't go over with the players."),
                "The players' word is out: the beat writers hear the meeting didn't go over.",
            ),
        };
        folk::post_mine(w, d, Loudness::Medium, false, "media: report", &text);
        out.push(line.to_string());
        match read {
            Overall::Lands | Overall::Good => {
                for c in &reporters {
                    w.folk.mine.nudge(c.key(), PRESS_WARM);
                }
            }
            _ => {
                use crate::world::storylines::{K, detect, team_key};
                let t = team_key(m.team);
                if let Some(c) = detect::head(w, t) {
                    let s = detect::coach_spot(w, K::RoomRift, c, t).fact(text.clone(), 2.0);
                    detect::tell(w, s);
                }
            }
        }
    }
    if recorded {
        let words = folk::plain(&m.loud.hottest);
        let text = if words.is_empty() {
            format!("A recording of {coach}'s {meeting} got out.")
        } else {
            format!("A recording of {coach}'s {meeting} got out. On it: \"{words}\"")
        };
        folk::post_mine(w, d, Loudness::Big, false, "media: report", &text);
        if let Some(mn) = m.loud.manner() {
            super::manner::public(w, mn);
        }
        for &k in &m.promised {
            if let Some(p) = w.folk.promises.get_mut(k as usize) {
                p.public = true;
            }
        }
        out.push("Someone recorded the meeting, and it's out: your own words are in the papers.".into());
    }
    if win_now && (strongly || recorded) {
        w.folk.mine.expectation = (w.folk.mine.expectation + WIN_NOW_BAR).min(1.0);
        out.push("Your promise to win now is public. Your boss's bar for this season went up with it.".into());
    }
}
