//! Who he is, in words for the voice (section 3.7): his age, where he's
//! from and how he grew up, his personality as behaviour in bands, his
//! mood, his football in words, and his whole history with you
//! (`between`). A parent, a guardian or an agent is played as themselves
//! too (talk arguments item 6, lane WA2): who they are to him, their home
//! and their own makeup, their football. Words only, in
//! bands: no number, rating or hidden trait value leaves the engine. The
//! voice never sees race: his speech comes from his age, schooling,
//! personality and football, never from his background's ethnicity.

use super::super::Them;
use super::super::makeup::{self, Makeup};
use super::super::room::{Channel, Place, Room, Seat};
use crate::attributes::Attr;
use crate::calendar::born;
use crate::player::Trait;
use crate::world::folk::{self as folk, facts};
use crate::world::{Stage, World};

/// The voice's facts about him.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Who {
    pub background: String,
    pub personality: Vec<String>,
    pub mood: String,
    pub football: String,
    /// How he sees his own game (`own_game`): a player's own read.
    pub own_game: Vec<String>,
    /// How he sees his own coaching (`own_coaching`, talk direction lane
    /// TD6): a coach's own read.
    pub own_coaching: Vec<String>,
    pub known_you: String,
    pub swears: bool,
}

/// A band of a 1-20 trait, read as a z score.
const HIGH: f64 = 0.8;

// His fire, as football shows it (talk direction item 22, lane TD10,
// agreed by Cain 2026-12-11): the top band of his competitiveness,
// ambition, temper, ego and work ethic in what each means on a football
// team, one line each, in place of a mild tag ("driven, wants more",
// "hates to lose", "a grinder"). The bands are the ones this page used
// before. The words are Claude's, proposed, not confirmed.

/// Ego in its top band.
pub const EGO_HIGH: &str =
    "proud, with a chip on his shoulder: needs to hear he matters and doesn't take being doubted quietly";
/// Temper in its top band.
pub const TEMPER_HIGH: &str = "hot-headed: carries an edge, takes a slight personally and it shows fast";
/// A player's ambition in its top band.
pub const AMBITION_PLAYER: &str =
    "driven: wants to be great and get to the next level, and goes after a chance the moment he sees one";
/// Anyone else's ambition in its top band.
pub const AMBITION_HIGH: &str = "driven: hungry for the next step up, and goes after a chance the moment he sees one";
/// A player's competitiveness in its top band.
pub const COMPETITOR: &str = "a competitor: hates to lose at anything, a rep, a drill, a game of cards";
/// A player's work ethic in its top band.
pub const GRINDER: &str =
    "a grinder: first in and last out, would rather show it in the weight room than talk about it";

/// The voice's facts about him: a player from his own stores, a coach
/// from his career and makeup, anyone else from his makeup and his trust
/// in you.
pub fn who(w: &World, him: Them, room: &Room) -> Who {
    let id = match him {
        Them::Player(id) => id,
        Them::Coach(c) if w.coaches.get(c).is_some() => return coach(w, c, him, room),
        Them::Drawn(super::super::wants::Kind::Partner, _) => return partner(w, him, room),
        Them::Kin(id, k) => return kin(w, id, k, him, room),
        Them::Agent(a) if a < w.market.agents.len() => return agent(w, a, him, room),
        _ => return other(w, him, room),
    };
    let Some(i) = folk::person(w, id) else { return Who::default() };
    let p = &w.people[i];
    let age = born::age_or(p.born, w.today, 18);
    let state = w.states.get(p.home_state).map_or("", |s| s.code.as_str());
    let school = w.high_schools.get(p.hs).map(|_| w.school_name(p.hs).to_string()).unwrap_or_default();
    let money = match p.bg.money {
        x if x < 0.25 => "grew up with very little",
        x if x < 0.6 => "grew up in a working family",
        _ => "grew up comfortable",
    };
    let mut background = format!("{age}, from {state}");
    if !school.is_empty() {
        background.push_str(&format!(", went to {school}"));
    }
    background.push_str(&format!("; {money}; {}", facts::class_words(w, i)));
    let me = &p.player.personality;
    let tr = &me.traits;
    let mut personality = Vec::new();
    let mut band = |t: Trait, hi: &str, lo: &str| {
        let z = tr.z(t);
        if z > HIGH && !hi.is_empty() {
            personality.push(hi.to_string());
        } else if z < -HIGH && !lo.is_empty() {
            personality.push(lo.to_string());
        }
    };
    band(Trait::Ego, EGO_HIGH, "humble, doesn't need the credit");
    band(Trait::Temper, TEMPER_HIGH, "even-keeled");
    band(Trait::Professionalism, "a pro: all business", "loose about the details");
    band(Trait::Leadership, "a leader in the room", "");
    band(Trait::Loyalty, "loyal to his people", "out for himself");
    band(Trait::Ambition, AMBITION_PLAYER, "");
    band(Trait::Greed, "minds the money", "");
    band(Trait::Adaptability, "takes change in stride", "slow to warm to change");
    if me.competitiveness >= 15.0 {
        personality.push(COMPETITOR.into());
    }
    if me.work_ethic >= 15.0 {
        personality.push(GRINDER.into());
    }
    let mood = super::today::mood_words(p.mood).to_string();
    let iq = p.player.attributes.get(Attr::FootballIq);
    let years = match p.stage {
        Stage::Pro => p.pro.as_ref().map_or(0, |c| c.seasons.len()) + p.college_seasons as usize,
        _ => p.college_seasons as usize,
    };
    let football = format!(
        "{}; {} in college or the pros",
        match iq {
            x if x >= 70.0 => "knows the game deeply, talks it like a coach",
            x if x >= 45.0 => "knows his job and the scheme",
            _ => "plays on feel more than knowledge",
        },
        match years {
            0 => "no years yet".to_string(),
            1 => "one year".to_string(),
            n => format!("{n} years"),
        }
    );
    let known_you = known(w, him);
    // He swears when that man would, in that setting: never in front of his
    // family or on a letter.
    let family = room.present.iter().any(|x| matches!(x.seat, Seat::Decider | Seat::Family));
    let setting = !matches!(room.channel, Channel::Letter | Channel::InPerson(Place::Home)) && !family;
    // A room you curse in loosens his own (coach voice), but never a kid's
    // with his elders: a high schooler keeps it clean with his coach.
    let loose = age >= 18 && super::super::manner::loosens(w, him);
    let swears = setting && (tr.z(Trait::Temper) > 0.3 || (age >= 21 && tr.z(Trait::Professionalism) < 0.0) || loose);
    let own_game = super::own_game::words(w, him);
    Who { background, personality, mood, football, own_game, own_coaching: Vec::new(), known_you, swears }
}

/// A band of a 1-20 makeup trait (lane N1's scale). Proposed, not
/// confirmed.
const MK_HIGH: f64 = 13.5;
const MK_LOW: f64 = 6.5;

/// His personality as behaviour from his makeup (anyone who isn't a
/// player).
fn makeup_words(m: &Makeup) -> Vec<String> {
    let mut out = Vec::new();
    let mut band = |v: f64, hi: &str, lo: &str| {
        if v >= MK_HIGH && !hi.is_empty() {
            out.push(hi.to_string());
        } else if v <= MK_LOW && !lo.is_empty() {
            out.push(lo.to_string());
        }
    };
    band(m.ego, EGO_HIGH, "humble, doesn't need the credit");
    band(m.temper, TEMPER_HIGH, "even-keeled");
    band(m.professionalism, "a pro: all business", "loose about the details");
    band(m.leadership, "a leader in the room", "");
    band(m.loyalty, "loyal to his people", "out for himself");
    band(m.ambition, AMBITION_HIGH, "content where he is");
    band(m.greed, "minds the money", "");
    band(m.warmth, "warm and open", "guarded");
    band(m.honesty, "straight with people", "says what serves him");
    out
}

/// His whole history with you, second person (`between`): before it the
/// card said "you're new to him, and he is still making up his mind about
/// you" to the player, the wrong way round (the talks audit, 2026-11-16).
fn known(w: &World, him: Them) -> String {
    super::between::words(w, him).join(". ")
}

/// He swears when that man would, in that setting: never in front of a
/// family, at a home or in a letter.
fn swears_here(room: &Room, m: &Makeup) -> bool {
    let family = room.present.iter().any(|x| matches!(x.seat, Seat::Decider | Seat::Family));
    let setting = !matches!(room.channel, Channel::Letter | Channel::InPerson(Place::Home)) && !family;
    setting && (m.temper >= 13.0 || m.professionalism < 9.0)
}

/// The same, leaning on yours (coach voice, section 7): a room you curse in
/// loosens its own language, never in front of a family and never a man
/// whose makeup won't (`manner::loosens`).
fn swears_with(w: &World, him: Them, room: &Room, m: &Makeup) -> bool {
    let family = room.present.iter().any(|x| matches!(x.seat, Seat::Decider | Seat::Family));
    let setting = !matches!(room.channel, Channel::Letter | Channel::InPerson(Place::Home)) && !family;
    swears_here(room, m) || (setting && super::super::manner::loosens(w, him))
}

/// A coach: his age, his years in coaching, where he came up, his makeup,
/// his football, and you.
fn coach(w: &World, c: usize, him: Them, room: &Room) -> Who {
    let co = &w.coaches[c];
    let m = makeup::makeup(w, him);
    let age = born::age_or(co.born, w.today, co.age);
    // A year never set (0) isn't when he started: "28, coaching 2025
    // years" (the talks audit, 2026-11-16); nor is a start before he could
    // have coached.
    // His job's first season as the opening counts it (`first_season`,
    // the job's own year when set, else from when he was hired): "59,
    // coaching less than a year" said of a coordinator three seasons in
    // (the talks audit, 2026-11-16).
    let earliest = w.year - (age as i32 - 18).max(0);
    let first = co
        .history
        .iter()
        .map(|s| s.from)
        .chain(co.job.map(|j| j.first_season()))
        .filter(|&y| y > 0)
        .min()
        .unwrap_or(w.year)
        .max(earliest);
    let title = co.came_up.coach_title();
    let a = if title.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" };
    let mut background = match (w.year - first + 1).max(1) {
        1 => format!("{age}, in his first year of coaching; came up as {a} {title}"),
        n => format!("{age}, coaching {n} years; came up as {a} {title}"),
    };
    if co.ex_pro {
        background.push_str("; played in the pros");
    }
    let football = match m.iq {
        x if x >= 14.0 => "a sharp football mind: talks scheme in detail, like a coach",
        x if x >= 9.0 => "knows his side of the ball and talks it like a coach",
        _ => "a grinder more than a schemer, but talks football like a coach",
    }
    .to_string();
    Who {
        background,
        personality: makeup_words(&m),
        mood: String::new(),
        football,
        own_game: Vec::new(),
        // His own coaching (talk direction lane TD6), but not on a
        // reference call, where the talk is about another coach.
        own_coaching: if super::super::office::refs::giving(w, him) {
            Vec::new()
        } else {
            super::own_coaching::words(w, him)
        },
        known_you: known(w, him),
        swears: swears_with(w, him, room, &m),
    }
}

/// Someone you're seeing (coach life lane CL3): her age, where she's
/// from, her work and how you met, her makeup in her own words, how she
/// feels about it in a band, and whether she follows football.
fn partner(w: &World, him: Them, room: &Room) -> Who {
    let Some(x) = crate::world::folk::dating::her_of(w, him) else { return other(w, him, room) };
    let m = x.her.makeup;
    let pro = crate::world::pronoun::of(w, him);
    let personality = makeup_words(&m).iter().map(|p| pro.say(p)).collect();
    let mood = match x.feel {
        f if f >= 0.7 => "happy with how this is going, and it shows",
        f if f >= 0.55 => "glad to be here",
        f if f >= 0.45 => "still making up your mind about this",
        _ => "unsure about this, and a little distant",
    }
    .to_string();
    let football = if x.football {
        "you like football and follow the coach's team"
    } else {
        "not much of a football fan: the coach's job is new to you"
    }
    .to_string();
    Who {
        background: crate::world::folk::dating::background(w, x),
        personality,
        mood,
        football,
        own_game: Vec::new(),
        own_coaching: Vec::new(),
        known_you: known(w, him),
        swears: swears_with(w, him, room, &m),
    }
}

/// A member of his family on their own card (talk arguments item 6, lane
/// WA2): who they are to him, the home they keep, how they show up around
/// his football, their makeup (drawn from their own key, `makeup::kin`)
/// and their history with you. Before this a parent's line was played
/// from the kid's own card with "speak as his family" on top. The money is
/// a band of the household's, never a figure.
fn kin(w: &World, id: u32, k: u8, him: Them, room: &Room) -> Who {
    use crate::world::background::{Bloodline, Decider, FamilyStructure as F, ParentStyle};
    let Some(i) = folk::person(w, id) else { return other(w, him, room) };
    let p = &w.people[i];
    let fam = &p.family;
    let kid = p.name.split_whitespace().next().unwrap_or("him");
    let m = makeup::makeup(w, him);
    let handler = k == 0 && fam.decider == Decider::Handler;
    let mut parts: Vec<String> = Vec::new();
    parts.push(if handler {
        format!("a trainer close to {kid}'s family, not his parent: you've worked with him for years")
    } else if k == 0 && fam.decider == Decider::Grandparent && fam.structure != F::Grandparents {
        // His grandmother decides though his parents raise him.
        format!("his parents raised {kid}, and the family leans on you as his grandmother")
    } else {
        match fam.structure {
            F::TwoParents => format!("you raised {kid} together, the two of you"),
            F::SingleParent => format!("you raised {kid} on your own"),
            F::Grandparents => format!("you've raised {kid} since he was small"),
            F::Foster => format!("you took {kid} in when he was in foster care"),
        }
    });
    if let Some(h) = w.high_schools.get(p.hs) {
        let state = w.states.get(h.state).map_or("", |s| facts::state_name(&s.code));
        parts.push(format!("from {}, {state}", h.town));
    }
    if !handler {
        parts.push(
            match p.bg.money {
                x if x < 0.25 => "money is tight at home",
                x if x < 0.6 => "a working family",
                _ => "comfortable at home",
            }
            .into(),
        );
    }
    let style = match fam.parent_style {
        ParentStyle::CalmPrivate => "calm and private about his football",
        ParentStyle::LoudAtGames => "loud in the stands at his games",
        ParentStyle::SocialMedia => "you follow his recruitment online and post about it",
        ParentStyle::Absent => "not often around his football",
    };
    if !handler {
        parts.push(style.into());
    }
    let say = match (k, fam.decider) {
        (0, Decider::Himself) | (1.., _) => format!("{kid} makes his own football decisions: you have your say"),
        (0, _) => format!("you have the last word on {kid}'s football decisions"),
    };
    parts.push(say);
    // Football runs in the family: a parent who played talks the game.
    let played = match fam.bloodline {
        Bloodline::NflPlayer => Some("his father played in the NFL"),
        Bloodline::CollegePlayer => Some("his father played college football"),
        Bloodline::None => None,
    };
    if let Some(x) = played {
        parts.push(format!("football runs in the family: {x}"));
    }
    let football = if handler {
        "you train him: you know his technique and his body, and you talk football like a trainer"
    } else if played.is_some() {
        "you know the game from the inside and talk it plainly, though you leave the scheme to the coaches"
    } else {
        "a parent's eye: you know his games, his offers and the schools better than the scheme"
    }
    .to_string();
    // Their makeup in their own words: "proud, needs to hear she matters"
    // of his mother (`pronoun::of`).
    let pro = crate::world::pronoun::of(w, him);
    Who {
        background: parts.join("; "),
        personality: makeup_words(&m).iter().map(|p| pro.say(p)).collect(),
        mood: String::new(),
        football,
        own_game: Vec::new(),
        own_coaching: Vec::new(),
        known_you: known(w, him),
        swears: swears_with(w, him, room, &m),
    }
}

/// An agent on his own card (lane WA2): his agency and its size, his
/// clients, his makeup and his history with you.
fn agent(w: &World, a: usize, him: Them, room: &Room) -> Who {
    let ag = &w.market.agents[a];
    let m = makeup::makeup(w, him);
    let size = match ag.size {
        3.. => "one of the big agencies",
        2 => "a mid-size agency",
        _ => "your own small shop",
    };
    let clients = match crate::world::pro::market::clients(w)[a] {
        0 => "no other clients right now".to_string(),
        1 => "one client".to_string(),
        n => format!("{n} clients"),
    };
    let pro = crate::world::pronoun::of(w, him);
    Who {
        background: format!("an agent with {} ({size}); you represent {clients}", ag.agency),
        personality: makeup_words(&m).iter().map(|p| pro.say(p)).collect(),
        mood: String::new(),
        football: "you know the market and the business better than the X's and O's".into(),
        own_game: Vec::new(),
        own_coaching: Vec::new(),
        known_you: known(w, him),
        swears: swears_with(w, him, room, &m),
    }
}

/// Anyone else: his makeup and you (his card's name and role say the
/// rest).
fn other(w: &World, him: Them, room: &Room) -> Who {
    let m = makeup::makeup(w, him);
    // In their own words: "proud, needs to hear she matters" (Cain
    // 2026-12-11).
    let pro = crate::world::pronoun::of(w, him);
    // A booster knows his own giving and the men his wants name (Cain
    // 2026-12-16): before this his card held none of it, so he couldn't
    // say what he gives or whom he means.
    let background = match him {
        Them::Cast(r, _) => folk::backers::his_own(w, &folk::cast::get(w, r)).join("; "),
        // Your high school position coach: what he teaches and coaches.
        _ => super::super::assistant::of(w, him).map(|a| super::super::assistant::background(w, a)).unwrap_or_default(),
    };
    Who {
        background,
        personality: makeup_words(&m).iter().map(|p| pro.say(p)).collect(),
        known_you: known(w, him),
        swears: swears_with(w, him, room, &m),
        ..Who::default()
    }
}
