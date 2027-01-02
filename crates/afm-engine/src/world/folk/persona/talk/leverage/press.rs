//! The press's hand (leverage lane LV8, `docs/design/leverage.md`, "The
//! press"): what a reporter on your beat holds in a talk with you, and what
//! you hold over him, read from the world (Cain 2026-12-09: "make the
//! leverage read exhaustive"). Rides on it: his story and his access to you.
//! It takes both of you: he decides what he writes, you decide what he
//! gets.
//!
//! His case is his own record as a reporter (how often his reports hold up),
//! so a fair challenge on his work is one his record backs. His way out is
//! his outlet's reach and his own sources; yours is the other outlets on the
//! beat and shutting him out, which the NFL's media policy takes from you. A
//! break costs him the access you give, and a beat that lives on it. The
//! story's heat and a quiet week are his needs, your record and your seat
//! the others with a say, the postgame podium his deadline. The club's own
//! website's reporter works for you, so nothing else arms him.
//!
//! The press conference reads it (`folk::press`): his hand shows under his
//! question with its reasons, and a no-comment on a story doesn't cool it
//! when he has the story with or without you. The words on his card are his
//! own, in the second person; the reasons under his question are yours.
//! Every size is Claude's (proposed, not confirmed).

use super::{CASE_BAR, Decides, Factor, Frame, HAND_BAR, Hand, Leverage, Part, RECORD_BOTTOM, RECORD_TOP, sum};
use crate::same::Same;
use crate::world::World;
use crate::world::folk::cast::{self, Cast, CastRef, Role as CastRole};
use crate::world::folk::persona::Them;
use crate::world::folk::persona::makeup::Makeup;
use crate::world::folk::scene::{Kind as SceneKind, Scene};
use crate::world::folk::{Team, count_words, facts};

// ---------------------------------------------------------------------------
// Sizes, all proposed, not confirmed (the spec's "The press").

/// His record as a reporter: careful over this share of his reports
/// holding up, the media briefing's own mark (`takeover::media_open`).
/// Proposed, not confirmed.
pub const CAREFUL: f64 = 0.85;
/// He runs with rumors under this share, the briefing's "Half of it holds
/// up". Proposed, not confirmed.
pub const RUMORS: f64 = 0.55;
/// What his record counts in his case, either way. Proposed, not confirmed.
pub const REPORTS_BY: f32 = 1.0;
/// He has been hard on you in print under this lean, kind over `FRIENDLY`
/// (the tell's and the briefing's marks): words on his card only, never
/// his hand. Proposed, not confirmed.
pub const CRITIC: f64 = -0.3;
/// See `CRITIC`. Proposed, not confirmed.
pub const FRIENDLY: f64 = 0.5;
/// A national outlet: the whole country reads him, and your program is one
/// story of many for him. Proposed, not confirmed.
pub const NATIONAL_BY: f32 = 1.0;
/// A beat that lives on your door (the paper's beat writer and columnist,
/// the recruiting site, TV, the high school paper). Proposed, not
/// confirmed.
pub const BEAT_BY: f32 = 0.5;
/// The club's own website: he works for the club, so his hand is weak
/// whatever his record. Proposed, not confirmed.
pub const HOUSE_BY: f32 = 2.5;
/// People inside your building tell him what goes on there (a reporter
/// who leaks). Proposed, not confirmed.
pub const INSIDE_BY: f32 = 0.75;
/// People around the program talk to him. Proposed, not confirmed.
pub const SOURCES_BY: f32 = 0.25;
/// This many other outlets on the beat let you give a story to someone
/// else. Proposed, not confirmed.
pub const OUTLETS_MANY: usize = 3;
/// What those other outlets count. Proposed, not confirmed.
pub const OUTLETS_BY: f32 = 0.5;
/// He's the only one who covers you. Proposed, not confirmed.
pub const ALONE_BY: f32 = 0.5;
/// The NFL's media policy: you meet the press three days a practice week
/// and after every game, so you can't shut him out. Proposed, not
/// confirmed.
pub const LEAGUE_BY: f32 = 0.5;
/// Your open door (`Folk.media_policy` 0): access he could lose. Proposed,
/// not confirmed.
pub const OPEN_BY: f32 = 0.5;
/// The little more "fair to all" gives the paper's beat writer. Proposed,
/// not confirmed.
pub const FAVOURED_BY: f32 = 0.25;
/// Your closed shop: little left for him to lose. Proposed, not confirmed.
pub const CLOSED_BY: f32 = 0.5;
/// The story's heat (`storylines`, 0-100) at which it runs with or without
/// you (the storylines keep every beat of a story this hot). Proposed, not
/// confirmed.
pub const STORY_HOT: f32 = 70.0;
/// The heat at which people want the story and it is on the line.
/// Proposed, not confirmed.
pub const STORY_WARM: f32 = 40.0;
/// The press asks about a story from this heat (`moves::press_stories`).
pub const STORY_ASKED: f32 = 20.0;
/// What a hot story counts. Proposed, not confirmed.
pub const STORY_HOT_BY: f32 = 1.25;
/// What a warm story counts. Proposed, not confirmed.
pub const STORY_WARM_BY: f32 = 0.5;
/// A quiet week: no story about you and no fresh game to write about.
/// Proposed, not confirmed.
pub const QUIET_BY: f32 = 0.25;
/// Your seat hot in public: your boss reads every word he writes. Proposed,
/// not confirmed.
pub const SEAT_BY: f32 = 1.0;
/// People talk about your job after a season that left you in heat, and
/// your boss hasn't put you on the seat (`hot_seat::talked`). Proposed, not
/// confirmed.
pub const TALK_BY: f32 = 0.5;
/// Your record (this season's from `review::MIN_GAMES` games, else yours
/// in the job, at LV1's marks): winning buys you room to shut him out,
/// losing needs good press. Proposed, not confirmed.
pub const YOUR_RECORD_BY: f32 = 0.5;
/// You haven't coached a game here yet: you're still winning the town
/// over. Proposed, not confirmed.
pub const NEW_BY: f32 = 0.25;
/// The postgame podium: he files tonight, and his game story needs your
/// words. Proposed, not confirmed.
pub const DEADLINE_BY: f32 = 0.25;
/// The most reasons the line under his question names. Proposed, not
/// confirmed.
pub const SHOWN: usize = 2;

// ---------------------------------------------------------------------------
// The read.

/// The factors, each with its reason in your words for the press
/// conference, in the same order ("{he}", "{his}" and "{him}" for the
/// reporter, filled by `tell`).
#[derive(Default)]
struct Built {
    f: Vec<Factor>,
    yours: Vec<String>,
}

impl Built {
    fn push(&mut self, part: Part, by: f32, his: impl Into<String>, yours: impl Into<String>) {
        self.f.push(Factor { part, by, words: his.into() });
        self.yours.push(yours.into());
    }
}

/// Whether a read is the press's.
pub fn is(l: &Leverage) -> bool {
    matches!(l.him, Them::Cast(r, _) if r.role == CastRole::Reporter)
}

/// What a reporter on your beat holds in a talk with you. None for someone
/// who isn't a reporter on your team's beat now.
pub fn read(w: &World, s: Option<&Scene>, r: CastRef, term: u16) -> Option<Leverage> {
    build(w, s, r, term).map(|x| x.0)
}

fn build(w: &World, s: Option<&Scene>, r: CastRef, term: u16) -> Option<(Leverage, Vec<String>)> {
    let team = r.team;
    if r.role != CastRole::Reporter
        || Team::seat(w) != Some(team)
        || !cast::has(w, team, CastRole::Reporter)
        || r.slot >= cast::slots(w, team, CastRole::Reporter)
    {
        return None;
    }
    let c = cast::get(w, r);
    if c.term != term {
        return None;
    }
    let info = c.reporter.as_ref()?;
    let mut b = Built::default();
    // His case: his record as a reporter, and how he has covered you.
    if info.accuracy > CAREFUL {
        b.push(Part::Case, REPORTS_BY, "your reports hold up: when you print it, it's true", "{his} reports hold up");
    } else if info.accuracy < RUMORS {
        b.push(
            Part::Case,
            -REPORTS_BY,
            "you've run with rumors, and about half of what you print holds up",
            "{he} runs with rumors",
        );
    }
    if info.lean < CRITIC {
        b.push(Part::Case, 0.0, "you've been hard on him and his team in print", "");
    } else if info.lean > FRIENDLY {
        b.push(Part::Case, 0.0, "you've been kind to his team in print", "");
    }
    let story = hottest(w, team);
    let heat = story.as_ref().map_or(0.0, |x| x.0);
    // The club's own website: he works for the club, so nothing else arms
    // him against you.
    if info.beat == "team reporter" {
        b.push(
            Part::Cost,
            -HOUSE_BY,
            format!("you write for {}: you work for his club, and you don't write against him", info.outlet),
            "{he} works for your club",
        );
        return Some(finish(r, term, heat, b));
    }
    way_out(info, &mut b);
    your_way_out(w, team, &mut b);
    cost(w, r, info, &mut b);
    needs(w, team, story, &mut b);
    say(w, team, &mut b);
    if s.is_some_and(|s| s.kind == SceneKind::Press && s.c == 2) {
        b.push(
            Part::Clock,
            -DEADLINE_BY,
            "you file tonight, and your game story needs his words",
            "{he} files tonight",
        );
    }
    Some(finish(r, term, heat, b))
}

fn finish(r: CastRef, term: u16, heat: f32, b: Built) -> (Leverage, Vec<String>) {
    let case = Hand::of(sum(&b.f, Some(Part::Case)), CASE_BAR);
    let hand = Hand::of(sum(&b.f, None), HAND_BAR);
    let l = Leverage {
        him: Them::Cast(r, term),
        stake: "your story, and your access to him".into(),
        decides: Decides::Both,
        on_the_line: heat >= STORY_WARM,
        case,
        hand,
        factors: b.f,
        frame: Frame::Job,
    };
    (l, b.yours)
}

/// His way out: his outlet's reach, the people inside your building who
/// tell him things, the people around the program who talk to him.
fn way_out(info: &cast::ReporterInfo, b: &mut Built) {
    if info.national {
        b.push(
            Part::WayOut,
            NATIONAL_BY,
            format!(
                "you write for {}: the whole country reads you, and his team is one story of many for you",
                info.outlet
            ),
            "a national audience",
        );
    }
    if info.leaks {
        b.push(
            Part::WayOut,
            INSIDE_BY,
            "people inside his building tell you what goes on there",
            "sources inside your building",
        );
    }
    if !info.sources.is_empty() {
        b.push(
            Part::WayOut,
            SOURCES_BY,
            format!(
                "{} talk to you",
                crate::world::folk::claims::words::list(
                    &info.sources.iter().map(|x| x.to_string()).collect::<Vec<_>>()
                )
            ),
            "{his} own sources",
        );
    }
}

/// Your way out as he can see it: the other outlets on the beat, and the
/// league's media policy that keeps you from shutting him out.
fn your_way_out(w: &World, team: Team, b: &mut Built) {
    let others = (cast::slots(w, team, CastRole::Reporter) as usize).saturating_sub(1);
    if others >= OUTLETS_MANY {
        b.push(
            Part::YourWayOut,
            -OUTLETS_BY,
            format!("{} other outlets cover his team: he can give a story to any of them", count_words(others)),
            format!("{} other outlets cover you", count_words(others)),
        );
    } else if others == 0 {
        b.push(
            Part::YourWayOut,
            ALONE_BY,
            "you're the only one who covers his team: he has nowhere else to tell it",
            "{he}'s the only one who covers you",
        );
    }
    if matches!(team, Team::Nfl(_)) {
        b.push(
            Part::YourWayOut,
            LEAGUE_BY,
            "the league makes him meet you three days a week and after every game: he can't shut you out",
            "the league makes you talk to {him}",
        );
    }
}

/// What a break costs him: the access you give, and a beat that lives on
/// it.
fn cost(w: &World, r: CastRef, info: &cast::ReporterInfo, b: &mut Built) {
    if w.folk.media_chosen {
        match w.folk.media_policy {
            0 => b.push(
                Part::Cost,
                -OPEN_BY,
                "he opened his practices to you and returns your calls: that's access you could lose",
                "your open door",
            ),
            1 => b.push(
                Part::Cost,
                CLOSED_BY,
                "his practices are closed and nothing is off the record: there's little left for him to take from you",
                "your closed shop leaves {him} little to lose",
            ),
            _ if r.slot == 0 => b.push(
                Part::Cost,
                -FAVOURED_BY,
                "he gives you a little more than the rest of the beat: you could lose that",
                "the little more you give {him}",
            ),
            _ => {}
        }
    }
    if !info.national && lives_on_access(info.beat) {
        b.push(
            Part::Needs,
            -BEAT_BY,
            "his team is your beat: you need his door open every day",
            "your team is {his} beat",
        );
    }
}

/// A beat that lives on the team's access, not on opinions and callers (the
/// radio shows) or the whole country (the national desks).
fn lives_on_access(beat: &str) -> bool {
    matches!(
        beat,
        "beat writer" | "columnist" | "recruiting insider" | "TV sports anchor" | "sports editor" | "regional writer"
    )
}

/// The hottest public story you're in about your team, as the press asks
/// about them (`moves::press_stories`): its heat and its question.
fn hottest(w: &World, team: Team) -> Option<(f32, String)> {
    let key = crate::world::storylines::team_key(team);
    w.storylines
        .open
        .iter()
        .filter(|s| s.public && s.phase.open() && s.you.is_some() && s.heat >= STORY_ASKED && s.about(key))
        .max_by(|a, b| a.heat.same_cmp(&b.heat).then(b.id.cmp(&a.id)))
        .map(|s| (s.heat, crate::world::storylines::tell::question_inside(w, s)))
}

/// His needs: the story. A hot one runs with or without you; a quiet week
/// with no story and no game leaves him needing something to write.
fn needs(w: &World, team: Team, story: Option<(f32, String)>, b: &mut Built) {
    match story {
        Some((heat, q)) if heat >= STORY_HOT => b.push(
            Part::Needs,
            STORY_HOT_BY,
            format!("the story everyone is on ({q}) runs with or without him"),
            "a story everyone wants",
        ),
        Some((heat, q)) if heat >= STORY_WARM => {
            b.push(Part::Needs, STORY_WARM_BY, format!("people want the story ({q})"), "a story that's running")
        }
        Some(_) => {}
        None if facts::fresh_game(w, team).is_none() => b.push(
            Part::Needs,
            -QUIET_BY,
            "it's a quiet week: you need him to give you something to write",
            "a quiet week",
        ),
        None => {}
    }
}

/// Others with a say: his boss through his hot seat, the fans through his
/// record.
fn say(w: &World, team: Team, b: &mut Built) {
    let Some(you) = w.career.as_ref().map(|k| k.coach) else { return };
    if crate::world::staff::hot_seat::on(w, you) {
        b.push(Part::Say, SEAT_BY, "his seat is hot, and his boss reads every word you write", "your seat is hot");
    } else if crate::world::staff::hot_seat::talked(w, you) {
        b.push(
            Part::Say,
            TALK_BY,
            "people are asking about his job after last season, and his boss reads what you write",
            "people talk about your job",
        );
    }
    let (now_w, now_l) = facts::coach_record(w, team, you);
    let co = &w.coaches[you];
    let (wn, l, when) = if now_w + now_l >= crate::world::folk::persona::review::MIN_GAMES {
        (now_w, now_l, "this season")
    } else {
        (co.wins, co.losses, "since he came")
    };
    if wn + l == 0 {
        if now_w + now_l == 0 {
            b.push(
                Part::Say,
                NEW_BY,
                "he hasn't coached a game here yet: he's still winning the town over",
                "you're new here",
            );
        }
        return;
    }
    if wn + l < crate::world::folk::persona::review::MIN_GAMES {
        return;
    }
    let share = wn as f32 / (wn + l) as f32;
    if share >= RECORD_TOP {
        b.push(
            Part::Say,
            -YOUR_RECORD_BY,
            format!("he's {wn}-{l} {when}: winning buys him room to shut you out"),
            format!("you're {wn}-{l}"),
        );
    } else if share <= RECORD_BOTTOM {
        b.push(
            Part::Say,
            YOUR_RECORD_BY,
            format!("he's {wn}-{l} {when}: the fans want answers, and he needs good press"),
            format!("you're {wn}-{l}"),
        );
    }
}

// ---------------------------------------------------------------------------
// What the read drives.

/// How a reporter carries himself, by his hand, coloured by his makeup
/// (never what his hand is). Asked of a press read by `Leverage::stance`.
pub fn stance(l: &Leverage, m: &Makeup) -> String {
    let base = match l.hand {
        Hand::Strong => {
            "You hold the cards, and you know it: you have this story with or without him. You ask straight and specifically, and when he dodges you follow up once; a no-comment goes in your story as it is. You don't need his goodwill, but you don't burn it for nothing"
        }
        Hand::Even => {
            "It cuts both ways: you need his words, and he needs a fair story. You ask straight, take a real answer for what it is, and follow up once when he dodges"
        }
        Hand::Weak => {
            "You need his door open more than he needs you, and you know it. You ask what you have to ask, but you pick your spots, take a no-comment without a fight and don't burn the access you live on"
        }
    };
    let colour = if m.temper >= 14.0 {
        "A hard question can come out sharp, but it stays a question, never a fight"
    } else if m.ambition >= 14.0 {
        "You want to be the one who breaks it, and it shows in how you push"
    } else if m.warmth >= 14.0 {
        "You keep it friendly, even on a hard one"
    } else {
        ""
    };
    if colour.is_empty() { base.to_string() } else { format!("{base}. {colour}") }
}

/// Under a reporter's question at the press conference: where he stands
/// with you when it isn't even, with the reasons that count most, in your
/// words. None for an even hand or someone with no read.
pub fn tell(w: &World, s: &Scene, c: &Cast) -> Option<String> {
    let (l, yours) = build(w, Some(s), c.r, c.term)?;
    let (he, his, him) = if c.she { ("she", "her", "her") } else { ("he", "his", "him") };
    let strong = match l.hand {
        Hand::Strong => true,
        Hand::Weak => false,
        Hand::Even => return None,
    };
    let mut why: Vec<(f32, &str)> = l
        .factors
        .iter()
        .zip(&yours)
        .filter(|(f, y)| !y.is_empty() && if strong { f.by > 0.0 } else { f.by < 0.0 })
        .map(|(f, y)| (f.by.abs(), y.as_str()))
        .collect();
    why.sort_by(|a, b| b.0.same_cmp(&a.0));
    let why: Vec<String> = why
        .into_iter()
        .take(SHOWN)
        .map(|x| x.1.replace("{he}", he).replace("{his}", his).replace("{him}", him))
        .collect();
    let lead = if strong {
        format!("{} holds the cards here", crate::text::upper_first(he))
    } else {
        format!("{} needs you more than you need {him}", crate::text::upper_first(he))
    };
    Some(if why.is_empty() { format!("{lead}.") } else { format!("{lead}: {}.", why.join(", ")) })
}

/// Whether the reporter has the story with or without you: his hand is
/// strong, so a no-comment doesn't cool it (`moves::press_answer`).
pub fn has_it_anyway(w: &World, s: &Scene, c: &Cast) -> bool {
    hand_of(w, s, c) == Hand::Strong
}

/// The hand a reporter holds with you now (even for one with no read).
pub fn hand_of(w: &World, s: &Scene, c: &Cast) -> Hand {
    read(w, Some(s), c.r, c.term).map_or(Hand::Even, |l| l.hand)
}
