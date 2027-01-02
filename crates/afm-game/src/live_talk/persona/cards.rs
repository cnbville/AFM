//! The ear's card and the voice's card for a talk (lane N4), filled from
//! the world in words and tags only (`card.rs`'s rule: no field for
//! potential, true ratings, hidden numbers or the depth chart).

use afm_engine::same::Same;
use afm_engine::world::World;
use afm_engine::world::folk::persona::ear::{Confirm, Ends, Turn};
use afm_engine::world::folk::persona::negotiate;
use afm_engine::world::folk::persona::room::{Channel, Group, Place, Room, Seat};
use afm_engine::world::folk::persona::talk::{self, Parts, channels, items, store, who};
use afm_engine::world::folk::persona::wants::Boil;
use afm_engine::world::folk::persona::{Them, club, crowd, floor, office};
use afm_engine::world::folk::scene::{Scene, Who};
use afm_engine::world::folk::{self as folk, Team, claims, ties};
use afm_engine::world::infractions::yours as rules_case;
use afm_engine::world::pronoun::{self, Pro};

use super::{EarCard, EarKeys, VoiceCard};
use crate::live_talk::card::{self, Spoken, Tagged, quoted};

/// The most people of his position room and his friends the ear's card
/// lists beyond the room. Proposed, not confirmed.
pub const MAX_NAMED: usize = 10;

/// The most men a staff coach's card lists of the ones he coaches (a
/// coordinator's side runs past forty in college). Proposed, not confirmed.
pub const MAX_COACHED: usize = 60;

/// A coach or a cast man of your own team.
fn staff_of_yours(w: &World, him: Them) -> bool {
    let Some(team) = Team::seat(w) else { return false };
    match him {
        Them::Coach(c) => afm_engine::world::folk::persona::makeup::coach_team(w, c) == Some(team),
        Them::Cast(r, _) => r.team == team,
        _ => false,
    }
}

/// Your roster's men a line names, by full name or last name (a whole
/// word, any case), at most `MAX_NAMED`.
fn named_in_line(w: &World, line: &str) -> Vec<usize> {
    let Some(team) = Team::seat(w) else { return Vec::new() };
    let words: Vec<String> = line
        .split(|c: char| !c.is_alphanumeric() && c != '\'' && c != '-')
        .filter(|x| !x.is_empty())
        .map(|x| x.trim_matches('\'').to_lowercase())
        .collect();
    if words.is_empty() {
        return Vec::new();
    }
    let suffix = |x: &str| matches!(x, "jr" | "jr." | "sr" | "sr." | "ii" | "iii" | "iv" | "v");
    let mut v = Vec::new();
    for i in team.roster(w) {
        let name = w.people[i].name.to_lowercase();
        let parts: Vec<&str> = name.split_whitespace().filter(|x| !suffix(x)).collect();
        let Some(last) = parts.last().map(|x| x.trim_end_matches('.')) else { continue };
        // A last name that is also an everyday word counts only beside his
        // first name ("will", "long", "young").
        let common = matches!(
            last,
            "will" | "may" | "long" | "young" | "little" | "best" | "good" | "early" | "rich" | "new" | "king" | "love"
        );
        let first = parts.first().copied().unwrap_or("");
        let full = words.windows(2).any(|x| x[0] == first && x[1] == last);
        if last.len() >= 3 && (full || (!common && words.iter().any(|x| x == last))) {
            v.push(i);
            if v.len() == MAX_NAMED {
                break;
            }
        }
    }
    v
}

/// A person in words: name, role, class year.
pub fn person(w: &World, who: Them) -> String {
    match who {
        Them::Player(id) => card::person(w, &Who::Player(id)),
        // A candidate in an interview: the job he's up for beside his own
        // (talk direction item 11), so neither card takes him for a man
        // talking about the job he has.
        Them::Coach(c) => match talk::job::role_of(w, c) {
            Some(r) => format!("{}, up for {} on the coach's staff", card::person(w, &Who::Coach(c)), r.name()),
            None => card::person(w, &Who::Coach(c)),
        },
        Them::Cast(r, _) => card::person(w, &Who::Cast(r.token())),
        Them::Drawn(afm_engine::world::folk::persona::wants::Kind::Compliance, _)
            if rules_case::is_investigator(who) =>
        {
            format!("{}, an investigator for {}", channels::name(w, who), rules_case::investigator_body(w, who))
        }
        Them::Drawn(afm_engine::world::folk::persona::wants::Kind::Compliance, _) => {
            format!("{}, director of compliance", channels::name(w, who))
        }
        // Your high school position coach (a teacher kept on your own staff
        // list).
        Them::Drawn(afm_engine::world::folk::persona::wants::Kind::Staff, _) => {
            match afm_engine::world::folk::persona::assistant::role_words(w, who) {
                Some(job) => format!("{}, {job}", channels::name(w, who)),
                None => channels::name(w, who),
            }
        }
        // Someone the coach is seeing (coach life lane CL3): who she is to
        // him, never a role in football.
        Them::Drawn(afm_engine::world::folk::persona::wants::Kind::Partner, _) => {
            use afm_engine::world::folk::dating::{self, Stage};
            match dating::her_of(w, who) {
                Some(x) => {
                    let to = match x.stage {
                        Stage::Met => "who just met the coach",
                        Stage::Asked => "on a first date with the coach",
                        Stage::Dating => "dating the coach",
                        Stage::Together => "the coach's partner",
                    };
                    format!("{}, {to}", x.her.full())
                }
                None => channels::name(w, who),
            }
        }
        _ => channels::name(w, who),
    }
}

/// Who someone in the room is, in words. The man across is a woman or a
/// family by their own words (`pronoun::of`); the other seats are his
/// people, a player's.
fn seat_words(w: &World, who: Them, s: Seat) -> String {
    match s {
        Seat::Across => format!("the {} across from you", pronoun::of(w, who).man()),
        Seat::Decider => "his decider".into(),
        Seat::Family => "his family".into(),
        Seat::Agent => "his agent".into(),
        Seat::HsCoach => "his high school coach".into(),
        Seat::YourStaff => "your staff, brought in".into(),
        Seat::FormerPlayer => "a former player, brought in".into(),
        Seat::Listener => "listening".into(),
    }
}

/// The channel and place in words: the setting changes how he talks. A
/// home is the home of the one across, in their words (`pro`).
pub fn channel_words(c: Channel, pro: Pro) -> String {
    match c {
        Channel::InPerson(p) => format!(
            "in person, {}",
            match p {
                Place::Office => "your office".to_string(),
                Place::Home => format!("{} home", pro.his()),
                Place::Facility => "the facility".into(),
                Place::Field => "the practice field".into(),
                Place::Sideline => "the sideline".into(),
                Place::LockerRoom => "the locker room".into(),
                Place::Out => "out, away from the building".into(),
            }
        ),
        Channel::Phone => "a phone call".into(),
        Channel::Text => "a text message".into(),
        Channel::Video => "a video call".into(),
        Channel::Through(_) => "through someone else".into(),
        Channel::Letter => "a letter".into(),
        Channel::Group(g) => match g {
            Group::Team => "the whole team".into(),
            Group::Position(_) => "his position room".into(),
            Group::Staff => "your staff".into(),
            Group::Council => "the leadership council".into(),
            Group::Family(_) => "his family".into(),
            Group::Parents => "the players' parents".into(),
            Group::Coaches => "the feeder schools' coaches".into(),
        },
    }
}

/// The one across in their own words (a woman, a family), for the cards.
fn across_pro(w: &World, room: &Room) -> Pro {
    talk::across(room).map_or(Pro::HE, |x| pronoun::of(w, x))
}

pub(crate) fn setting(w: &World, s: &Scene, room: &Room) -> String {
    let mut out = format!("{}, {}", s.kind.name(), channel_words(room.channel, across_pro(w, room)));
    out.push_str(&format!(", {}", crate::views::date_text(s.date)));
    if let Some(t) = Team::seat(w) {
        out.push_str(&format!(", {}", format!("{:?}", t.level()).to_lowercase()));
    }
    out
}

/// The setting for the voice's card. The scene's words are the coach's
/// ("Meeting with your boss", "your office"), and the man across read them
/// as his own: a coordinator who came by your office said "come on in and
/// sit down", and your athletic director read that he was meeting his boss
/// (the talks audit, 2026-11-16). On his card they're the coach's, and a
/// home visit is in his own home.
pub(crate) fn voice_setting(w: &World, s: &Scene, room: &Room) -> String {
    // He came to see the coach there: "Yeah, come on in, coach" to "got a
    // minute?" (the talks audit, 2026-11-16).
    let home = format!("{} home", across_pro(w, room).his());
    let out = setting(w, s, room)
        .replace("your office", &format!("the coach's office, where you came to see {}", pronoun::you(w).him()))
        .replace(&home, "your home");
    his_side(&out)
}

/// The coach's things in the scene's words, as the coach's: on his card
/// "your" is his own. Proposed, not confirmed.
pub const COACHS: [(&str, &str); 5] = [
    ("your office", "the coach's office"),
    ("your boss", "the coach's boss"),
    ("your staff", "the coach's staff"),
    ("your case", "the coach's case"),
    ("your hire", "the coach's hire"),
];

/// Words told to the coach, from the side of the man across: a Scene line
/// in the talk so far ("Lowell Biggerstaff comes by your office") read as
/// his own office, and he said "come on in" though he was the one who came
/// (the talks audit, 2026-11-16).
pub(crate) fn his_side(words: &str) -> String {
    COACHS.iter().fold(words.to_string(), |out, (from, to)| {
        out.replace(from, to).replace(&afm_engine::text::upper_first(from), &afm_engine::text::upper_first(to))
    })
}

pub(crate) fn coach(w: &World) -> String {
    let name = folk::scene::your_name(w);
    match Team::seat(w) {
        Some(t) => format!("{name}, {} at {}", talk::stakes::your_role(w), t.name(w)),
        None => name,
    }
}

/// The most lines of the talk a live talk's card carries: in practice the
/// whole talk (talk replies item 11; before this the last six, and a man
/// forgot what you'd agreed four lines back). Proposed, not confirmed.
pub const TALK_LINES: usize = 60;

/// The talk so far, from the scene: typed words where you typed them.
pub(crate) fn so_far(s: &Scene) -> Vec<Spoken> {
    let from = s.lines.len().saturating_sub(TALK_LINES);
    s.lines[from..]
        .iter()
        .map(|l| Spoken {
            who: match l.by {
                0 => "Scene".to_string(),
                1 => "Coach".to_string(),
                _ => folk::plain(&l.name),
            },
            text: folk::plain(l.typed.as_deref().unwrap_or(&l.text)),
        })
        .collect()
}

/// The most words a line can have and be read first as your reply to his
/// last line (talk direction item 25). Proposed, not confirmed.
pub const SHORT_REPLY_WORDS: usize = 4;

/// Whether your line is a few words said right after his: read first as
/// your reply to it (talk direction item 25).
pub(crate) fn short_reply(so_far: &[Spoken], line: &str) -> bool {
    let last = so_far.iter().rev().find(|l| l.who != "Scene");
    let words = line.split_whitespace().filter(|x| x.chars().any(char::is_alphanumeric)).count();
    last.is_some_and(|l| l.who != "Coach") && (1..=SHORT_REPLY_WORDS).contains(&words)
}

/// How the seasons a line may argue from stand: your team's, his own when
/// he has another, and the season of the man the talk is about against the
/// other starters at his spot. The listener knows them, so the ear hears a
/// good number as one ("your defense gave up 17 a game" stung a coordinator
/// whose defense was second in the league).
pub fn numbers(w: &World, s: &Scene, him: Option<Them>) -> Vec<String> {
    use afm_engine::world::folk::persona::{makeup, negotiate, review};
    let seat = Team::seat(w);
    let his = match him {
        Some(Them::Coach(c)) => makeup::coach_team(w, c),
        Some(Them::Cast(r, _)) => Some(r.team),
        _ => None,
    };
    let mut out: Vec<String> =
        seat.into_iter().chain(his.filter(|&t| Some(t) != seat)).filter_map(|t| review::standing(w, t)).collect();
    let man = match him {
        Some(Them::Player(id)) => Some(id),
        _ => negotiate::subject(w, negotiate::facet(w, s)),
    };
    if let Some(i) = man.and_then(|id| folk::person(w, id))
        && let Some(place) = review::player_place(w, i)
    {
        out.push(format!("{}, {place}", w.people[i].name));
    }
    out
}

/// The ear's card and its keys, for one line in a scene's talk.
pub fn ear(w: &World, s: &Scene, room: &Room, parts: &Parts, line: &str) -> (EarCard, EarKeys) {
    let mut keys = EarKeys::default();
    let mut c = EarCard {
        setting: setting(w, s, room),
        coach: coach(w),
        so_far: so_far(s),
        line: quoted(line),
        ..EarCard::default()
    };
    let Some(him) = talk::across(room) else { return (c, keys) };
    c.them = person(w, him);
    c.coach_style = coach_style(w, him, "he", "has");
    c.year = talk::year::words(w, him);
    c.numbers = numbers(w, s, Some(him));
    if Team::seat(w).is_some() {
        let (now, next) = folk::promise::seasons_named(w);
        c.seasons = format!(
            "this_season is the {now} season, the one ahead of the coach's team; next_season is the {next} season"
        );
    }
    let add = |c: &mut EarCard, keys: &mut EarKeys, who: Them, why: &str| {
        if keys.people.iter().any(|(_, x)| *x == who) {
            return;
        }
        let tag = format!("p{}", keys.people.len() + 1);
        c.people.push(Tagged { tag: tag.clone(), text: format!("{} ({why})", person(w, who)) });
        keys.people.push((tag, who));
    };
    for p in &room.present {
        add(&mut c, &mut keys, p.who, &seat_words(w, p.who, p.seat));
    }
    // A negotiation's men: the client, the men in a trade, your roster at
    // a prospect's spot (lane N5b).
    let (extra_people, extra_items) = negotiate::card_extras(w, s);
    for (who, why) in extra_people {
        add(&mut c, &mut keys, who, &why);
    }
    // Anyone else the line may name: his friends, then his position room,
    // then your staff.
    if let Them::Player(id) = him {
        let mut named = 0;
        for f in ties::friends(w, id) {
            if named == MAX_NAMED {
                break;
            }
            if folk::person(w, f).is_some() {
                add(&mut c, &mut keys, Them::Player(f), "his friend");
                named += 1;
            }
        }
        if let (Some(i), Some(team)) = (folk::person(w, id), Team::seat(w)) {
            let pos = w.people[i].player.position;
            for j in team.roster(w).into_iter().filter(|&j| j != i && w.people[j].player.position == pos) {
                if named == MAX_NAMED {
                    break;
                }
                add(&mut c, &mut keys, Them::Player(w.people[j].player.id), "in his position room");
                named += 1;
            }
        }
    }
    // Someone in your building (lane N5c): the coach a reference is about,
    // the man a sit-down is about, the hurt men the doctor would talk of.
    for (who, why) in office::sit::named(w, s) {
        add(&mut c, &mut keys, who, why);
    }
    // A coach on your staff: the men he coaches, so a line can name one
    // ("work with Hill on his releases").
    if let Them::Coach(co) = him {
        for pid in folk::talks::coached_by(w, co).into_iter().take(MAX_COACHED) {
            add(&mut c, &mut keys, Them::Player(pid), "a player he coaches");
        }
        // His recruiting, for you or a job with you: the recruits he's
        // working and the ones who signed through him, so he can name them
        // (Cain 2026-11-17: "I'd rather you see him on tape first").
        if afm_engine::world::folk::persona::telling::works_for_you(w, him) {
            for i in afm_engine::world::folk::persona::coaching::named(w, co) {
                add(&mut c, &mut keys, Them::Player(w.people[i].player.id), "a recruit of his");
            }
        }
    }
    // Any man of your roster your line names, for a man on your staff (NIL
    // item 3, Cain 2026-12-12): a coordinator asked about a man on the
    // other side of the ball, or your director of player personnel about
    // anyone, could tag no one, so the deal they know never reached them.
    if staff_of_yours(w, him) {
        for i in named_in_line(w, line) {
            add(&mut c, &mut keys, Them::Player(w.people[i].player.id), "on your roster");
        }
    }
    // One of the older meetings: the players it is about and the men on the
    // sheet in front of you.
    for (who, why) in afm_engine::world::folk::persona::meetings::named(w, s) {
        add(&mut c, &mut keys, who, why);
    }
    // Your staff, never yourself: your own name on the list read to the
    // voice as a third man in the room ("does Coach Buu know?").
    let me = w.career.as_ref().map(|x| x.coach);
    if let Some(team) = Team::seat(w) {
        for (k, co) in w.coaches.iter().enumerate() {
            if Some(k) != me && co.job.is_some_and(|j| Team::from_employer(j.employer) == team) {
                add(&mut c, &mut keys, Them::Coach(k), "your staff");
            }
        }
    }
    // A holdover can name the head coach you replaced.
    if let Them::Coach(co) = him
        && talk::stakes::holdover(w, co).is_some()
        && let Some(o) = w.folk.takeover.as_ref().and_then(|t| t.old_coach)
        && w.coaches.get(o).is_some()
    {
        add(&mut c, &mut keys, Them::Coach(o), "the head coach you replaced");
    }
    // A college staff's call: the player he called about can be named.
    if talk::hs_call::is_call(s.kind) {
        add(&mut c, &mut keys, Them::Player(s.a as u32), "your player, the one he called about");
    }
    let wants = parts.wanting.wants(w, him);
    // A recruit's card and a caller's are their facet's (lane N5a).
    let list = talk::recruit::items(w, s, &wants)
        .or_else(|| talk::hs_call::items(w, s, &wants))
        .unwrap_or_else(|| items::items(w, him, &wants));
    for (k, (item, words)) in list.into_iter().chain(extra_items).enumerate() {
        let tag = format!("c{}", k + 1);
        c.items.push(Tagged { tag: tag.clone(), text: words });
        keys.items.push((tag, item));
    }
    // Interviewing for your staff, his own players can come up (talk
    // replies item 7: "his kids").
    if let Them::Coach(co) = him
        && afm_engine::world::folk::persona::coaching::interviewing(w, co)
    {
        for i in afm_engine::world::folk::persona::coaching::his_players(w, co) {
            add(&mut c, &mut keys, Them::Player(w.people[i].player.id), "a player of his");
        }
    }
    c.on_table = on_table(w, s, him);
    c.settled = settled(w, s);
    // The game's actions that fit each player in the room today (talk
    // replies item 13).
    c.actions = super::actions::card_lines(w, &keys);
    c.calls = super::actions::call_lines(s);
    c.careful = talk::your_call::careful(s);
    (c, keys)
}

/// His ask still on the table: the one he raised on his last line, in
/// his own words for what it means to him. Once the coach has answered a
/// line it is off the table, so an answer to an older ask is never read
/// as a dodge.
fn on_table(w: &World, s: &Scene, him: Them) -> Vec<String> {
    let Some(o) = store::open(w, s.id) else { return Vec::new() };
    let mut out: Vec<String> = o.asking().map(|k| talk::ask_words_of(w, him, k)).into_iter().collect();
    // His question back, his own choice (talk direction lane TD5, item
    // 10): the coach's line is heard as its answer.
    if let Some(b) = o.back() {
        out.push(format!(
            "{} asked the coach back, about {}: \"{}\"",
            channels::name(w, b.who),
            b.about.coach_words(),
            b.words
        ));
    }
    // His counter, until you answer it (talk replies item 3): a yes to it
    // is an answer that accepts.
    if let Some(c) = o.counter.as_ref().filter(|c| !c.asks.is_empty()) {
        out.push(format!("{} counter: {}", pronoun::of(w, him).his(), c.asks.join("; ")));
    }
    out
}

/// What this talk has settled so far (talk replies item 11), for both
/// cards.
fn settled(w: &World, s: &Scene) -> Vec<String> {
    store::open(w, s.id).map(|o| o.settled.clone()).unwrap_or_default()
}

/// How the coach's line landed with him, in his own terms (talk replies
/// item 1: "you believe him on the starting job; it eases you"): the
/// strongest hit each way on what it touched, then how it sat with him.
/// Before this the voice never knew, and a line the game read as a miss
/// got a warm thank-you.
/// How the line landed with `me`, who speaks for `him` when they differ
/// (a parent hears what lands on their son too, in their words: "his
/// playing time", lane WA2).
fn landed(w: &World, me: Them, him: Them, t: &Turn, wants: &[afm_engine::world::folk::persona::wants::Want]) -> String {
    use afm_engine::world::folk::persona::ear::{How, Item, Landing, Sized};
    let son = me != him;
    // Told to the one across about the coach: he, him and his are your
    // coach's, and the one across's own things are "your" (one who speaks
    // for him keeps them his: they are his son's, lane WA2).
    let c = pronoun::you(w);
    let theirs = format!("{} ", pronoun::of(w, him).his());
    let size = |h: &Sized| h.trust + h.mood;
    // A fair challenge (`How::Pressed`) and a straight answer
    // (`How::Straight`, talk arguments lane WA3) count however small their
    // weight.
    let his = |h: &&Sized| {
        (h.hit.on == me || h.hit.on == him)
            && h.hit.item != Item::Manner
            && (size(h).abs() > 0.005 || matches!(h.hit.how, How::Pressed | How::Straight))
    };
    let yours = |x: String, of: &str| if son { x } else { x.replace(of, "your ") };
    let what = |item: &Item| -> String {
        match item {
            Item::Want(k) => talk::want_at(wants, *k)
                .map(|x| yours(items::want_words(x.kind).split(':').next().unwrap_or("").to_string(), "his "))
                .unwrap_or_default(),
            Item::Pride if son => format!("{}pride", theirs),
            Item::Pride => "your pride".into(),
            Item::Family => "your family".into(),
            Item::HisWord => format!("what you told {}", c.him()),
            Item::Room => "the team".into(),
            Item::Promise(_) => format!("{} promise ({})", c.his(), items::short(w, him, item)),
            _ => yours(items::short(w, him, item), &theirs),
        }
    };
    let say = |h: &Sized| -> String {
        let x = what(&h.hit.item);
        let on = if x.is_empty() { String::new() } else { format!(" on {x}") };
        let good = size(h) > 0.0;
        match h.hit.how {
            How::Reassured => format!("{} reassure{} you{on}", c.he(), c.s()),
            How::Respected => format!("you feel respected{on}"),
            How::Flattered => format!("it flatters you{on}"),
            How::Staked if good => format!("you believe {}{on}", c.him()),
            How::Staked => format!("you don't quite buy it{on}"),
            How::Stung => format!("it stings{on}"),
            How::Insulted => format!("it insults you{on}"),
            How::Doubted => format!("{} doubt{} you{on}", c.he(), c.s()),
            How::Threatened => format!("it feels like a threat{on}"),
            How::Pressed => format!("{} presses you{on}, and your own numbers back {}", c.he(), c.him()),
            How::Straight => format!("{} level{} with you{on}", c.he(), c.s()),
            // What the line was for (`purpose::recast`).
            How::Rallied if good => format!("{} fire{} you up{on}", c.he(), c.s()),
            How::Rallied => format!(
                "{} tr{} to fire you up{on}, and it leaves you flat",
                c.he(),
                if c.s().is_empty() { "y" } else { "ies" }
            ),
            How::Dared if good => format!("{} dare{} you{on}, and you want to prove it", c.he(), c.s()),
            How::Dared => format!("{} dare{} you{on}, and it shakes you", c.he(), c.s()),
            How::Believed if good => format!("{} believe{} in you and want{} more{on}", c.he(), c.s(), c.s()),
            How::Believed => format!("{} want{} more from you{on}, and it weighs on you", c.he(), c.s()),
            How::Standard if good => format!("{} set{} the bar{on}, and you take it", c.he(), c.s()),
            How::Standard => format!("{} set{} the bar{on}, and you feel the heat", c.he(), c.s()),
            How::Candid if good => format!("{} level{} with you{on}, and you respect the honesty", c.he(), c.s()),
            How::Candid => format!("{} level{} with you{on}, and it sobers you", c.he(), c.s()),
            How::Teased if good => format!("{} tease{} you{on}, and it's funny", c.he(), c.s()),
            How::Teased => format!("{} tease{} you{on}, and you don't find it funny", c.he(), c.s()),
        }
    };
    let mut parts: Vec<String> = Vec::new();
    // What the line was for, as he heard it (the ear reads a line's
    // purpose, item 20): a fact of the talk, never an order.
    if let Some(p) = t.purpose.filter(|p| p.heard().is_some()) {
        parts.push(p.for_voice().to_string());
    }
    let hits: Vec<&Sized> = t.hits.iter().filter(his).collect();
    let pressed = |h: &&&Sized| h.hit.how == How::Pressed;
    if let Some(h) = hits.iter().filter(|h| size(h) > 0.0 && !pressed(h)).max_by(|a, b| size(a).same_cmp(&size(b))) {
        parts.push(say(h));
    }
    if let Some(h) = hits.iter().find(pressed) {
        parts.push(say(h));
    }
    if let Some(h) = hits.iter().find(|h| h.hit.how == How::Straight) {
        parts.push(say(h));
    }
    if let Some(h) = hits.iter().filter(|h| size(h) < 0.0 && !pressed(h)).min_by(|a, b| size(a).same_cmp(&size(b))) {
        parts.push(say(h));
    }
    if t.dodged {
        parts.push(format!("{} didn't answer what you asked", c.he()));
    }
    // Sized by what it means to him (talk direction item 8, lane TD4): big
    // news his way, or a blow, reads bigger than small talk that landed.
    // Before, one scale held small talk and life-changing news alike.
    let big = t.felt.as_ref().filter(|f| f.who == me && f.age() == 0 && f.now >= talk::feel::FELT_BIG);
    let big_good = big.is_some_and(|f| f.feeling.good());
    let big_bad = big.is_some_and(|f| !f.feeling.good());
    let sat = match t.landing {
        Landing::Untouched => "",
        Landing::Landed if big_good => "it means a lot to you",
        Landing::Little if big_good => "it eases you",
        Landing::Cost if big_bad => "it doesn't sit well with you",
        Landing::Missed if big_bad => "it hits you hard",
        Landing::Landed => "it eases you",
        Landing::Little => "it helps a little",
        Landing::Nothing => "it doesn't move you",
        Landing::Cost => "it sits a little wrong with you",
        Landing::Missed => "it doesn't sit well with you at all",
        Landing::Spent => "you've heard his pitch for today",
        Landing::Unbacked => "nothing he has backs that up, and you can tell",
        Landing::Covered => "you've heard as much from his school already, so it adds nothing new for you",
        Landing::Home => "he's right about it, and you know it: you can't argue the numbers, so you own them",
    };
    if !sat.is_empty() {
        parts.push(c.say(sat));
    }
    parts.join("; ")
}

/// How he feels about what the coach said (talk direction item 8, lane
/// TD4), in his own terms: "That caught you off guard, and you're really
/// glad: it's about the offensive coordinator job. You let it show". On
/// the next line it's "still" there, then a little of it; gone after three
/// lines. Empty in small talk, in a room, and for anyone but the one who
/// feels it. `me` answers for `him` when they differ (a parent).
fn felt(w: &World, me: Them, him: Them, t: &Turn) -> String {
    use afm_engine::world::folk::persona::ear::Item;
    use afm_engine::world::folk::persona::talk::feel::{self, About};
    use afm_engine::world::folk::persona::wants::WantKind as K;
    let Some(f) = t.felt.as_ref().filter(|f| f.who == me && f.now > 0.0) else { return String::new() };
    let c = pronoun::you(w);
    let son = me != him;
    let his = pronoun::of(w, him);
    // His own things are "your"; on a parent's card the son's are his.
    let own = |x: String| if son { x.replace("your ", &format!("{} ", his.his())) } else { x };
    let about = match &f.about {
        // An interview's job (talk direction TD2): "the offensive
        // coordinator job".
        About::Want(K::Career) if talk::job::of_them(w, him).is_some() => {
            talk::job::of_them(w, him).map(|j| j.words()).unwrap_or_default()
        }
        About::Want(k) => own(match k {
            K::Role => "your role".into(),
            K::Money => "your pay".into(),
            K::Security => "your place: a spot or a job that lasts".into(),
            K::Winning => "winning".into(),
            K::Place => "being close to home".into(),
            K::Development => "getting better".into(),
            K::Academics => "your classes and your degree".into(),
            K::Name => "the team's name".into(),
            K::Loyalty => "your loyalty to this team".into(),
            K::Family => "your family".into(),
            K::Friends => "your friends on the team".into(),
            K::Fee => "your fee".into(),
            K::Career => "your own next step".into(),
            K::Scheme => "your say in the scheme".into(),
            K::Club => "your club's plans".into(),
            K::Goals => format!("your goals for {}", c.him()),
            K::Booster(_) => "what your money buys".into(),
            K::Kids => "your kids' futures".into(),
            K::Draft => "the draft".into(),
            K::Players => "your players coming with you".into(),
            K::Time => format!("time with {}", c.him()),
            K::Scholarship => "a scholarship: your school paid for".into(),
        }),
        About::Item(Item::Pride) if son => format!("how {} sees {}", c.he(), his.him()),
        About::Item(Item::Pride) => format!("how {} sees you", c.he()),
        About::Item(Item::Family) => "your family".into(),
        About::Item(Item::Life) => own("your life away from football".into()),
        // What he told you, or a question of his you left unanswered.
        About::Item(Item::HisWord) => "being heard".into(),
        About::Item(Item::Promise(_)) if son => format!("{} promise to your family", c.his()),
        About::Item(Item::Promise(_)) => format!("{} promise to you", c.his()),
        About::Item(x) => items::short(w, him, x),
    };
    let age = f.age();
    let band = if f.now >= feel::FELT_BIG {
        2
    } else if f.now >= feel::FELT_CLEAR {
        1
    } else {
        0
    };
    let first: String = if age > 0 {
        if f.now >= feel::FELT_CLEAR { felt_still(f.feeling) } else { felt_trace(f.feeling) }.to_string()
    } else {
        let phrase = felt_phrase(f.feeling, band);
        if f.surprise >= 0.6 && band > 0 {
            format!("That caught you off guard, and {phrase}")
        } else if f.surprise >= 0.3 && band > 0 {
            format!("You didn't quite see that coming, and {phrase}")
        } else {
            phrase.to_string()
        }
    };
    let shows = if f.shows >= 0.75 {
        "You let it show"
    } else if f.shows >= 0.5 {
        "It shows, your way"
    } else {
        "You keep most of it to yourself: only a little shows"
    };
    let why = if about.is_empty() { String::new() } else { format!(": it's about {about}") };
    afm_engine::text::upper_first(&format!("{first}{why}. {shows}"))
}

/// A feeling as it comes, by its size: 2 big, 1 clear, 0 slight.
fn felt_phrase(f: talk::feel::Emotion, band: u8) -> &'static str {
    use talk::feel::Emotion::*;
    match (f, band) {
        (Glad, 2) => "you're really glad",
        (Glad, 1) => "you're glad",
        (Glad, _) => "it pleases you a little",
        (Proud, 2) => "it makes you proud",
        (Proud, 1) => "it makes you feel good about yourself",
        (Proud, _) => "it pleases you a little",
        (Touched, 2) => "it moves you",
        (Touched, 1) => "it touches you",
        (Touched, _) => "it's nice to hear",
        (Relieved, 2) => "it's a weight off you",
        (Relieved, 1) => "you're relieved",
        (Relieved, _) => "it eases your mind a little",
        (Hurt, 2) => "it really hurts",
        (Hurt, 1) => "it hurts",
        (Hurt, _) => "it smarts a little",
        (Angry, 2) => "it makes you angry",
        (Angry, 1) => "it gets your back up",
        (Angry, _) => "it rubs you the wrong way",
        (LetDown, 2) => "it's a real blow",
        (LetDown, 1) => "you're disappointed",
        (LetDown, _) => "you're a little let down",
        (Shaken, 2) => "it shakes you",
        (Shaken, 1) => "it unsettles you",
        (Shaken, _) => "it gives you pause",
    }
}

/// A feeling a line later, still clear.
fn felt_still(f: talk::feel::Emotion) -> &'static str {
    use talk::feel::Emotion::*;
    match f {
        Glad => "you're still glad",
        Proud => "you still feel good about it",
        Touched => "it's still with you",
        Relieved => "you're still relieved",
        Hurt => "it still hurts",
        Angry => "you're still angry",
        LetDown => "you're still disappointed",
        Shaken => "you're still shaken",
    }
}

/// What's left of a feeling as it fades.
fn felt_trace(f: talk::feel::Emotion) -> &'static str {
    use talk::feel::Emotion::*;
    match f {
        Glad => "a little of the gladness is still with you",
        Proud => "a little of the pride is still with you",
        Touched => "a little of it is still with you",
        Relieved => "a little of the relief is still with you",
        Hurt => "it still smarts a little",
        Angry => "a little of the anger is still with you",
        LetDown => "a little of the disappointment is still with you",
        Shaken => "it still unsettles you a little",
    }
}

/// A released line in the words of the one who answers: one that starts
/// with "He" or "His" is about them (the card's rule), so it says "She" of
/// a woman. Any other line names whoever it is about and stays as written.
pub(crate) fn about_them(pro: Pro, line: &str) -> String {
    let first = line.split(|c: char| !c.is_alphabetic() && c != '\'').next().unwrap_or("");
    if matches!(first, "He" | "His" | "He's" | "He'd" | "He'll") { pro.say(line) } else { line.to_string() }
}

/// The openings of his own lines so far in this talk (talk replies item
/// 8): the voice starts no line the same way again. Proposed, not
/// confirmed.
pub const OPENERS: usize = 6;

fn openers(s: &Scene) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for l in s.lines.iter().filter(|l| l.by > 1) {
        let text = folk::plain(&l.text);
        let head: String = text.split([',', '.', '!', '?', ';', ':', '\u{2014}']).next().unwrap_or("").to_string();
        let words: Vec<&str> = head.split_whitespace().take(4).collect();
        if words.is_empty() {
            continue;
        }
        let o = words.join(" ");
        if !out.contains(&o) {
            out.push(o);
        }
    }
    let from = out.len().saturating_sub(OPENERS);
    out.split_off(from)
}

/// His way of talking (talk replies item 8), and what he calls you on
/// this line: nothing when one of his last two lines called you something
/// (talk direction item 5: at most one line in three, never two running).
/// On a line that answers your ask or order, football's "yes sir" at his
/// own rate, never two lines running (talk direction item 21, lane TD10):
/// it takes the place of the rest the line two back would have given.
fn habits(w: &World, s: &Scene, me: Them, t: &Turn) -> Vec<String> {
    use afm_engine::world::folk::persona::speech;
    let you = folk::scene::your_name(w);
    let mut out = speech::habits(w, me, &you);
    let name = channels::name(w, me);
    let last: Vec<&str> =
        s.lines.iter().rev().filter(|l| l.by > 1 && l.name == name).take(2).map(|l| l.text.as_str()).collect();
    let ordered = !t.asked.is_empty() || t.confirm.iter().any(|c| matches!(c, Confirm::Decision(_)));
    if ordered && speech::yes_sir(w, me, s.id, s.lines.len(), speech::addressed(&last[..last.len().min(1)], &you)) {
        speech::say_yes_sir(&mut out, pronoun::you(w).she);
    } else if speech::addressed(&last, &you) {
        speech::rest(&mut out);
    }
    out
}

/// The voice's card from the game's turn.
pub fn voice(w: &World, s: &Scene, room: &Room, parts: &Parts, t: &Turn, line: &str, keys: &EarKeys) -> VoiceCard {
    let Some(him) = answering(room, t) else { return VoiceCard::default() };
    // Whoever answers this line when it isn't him gets a card of their own
    // (talk arguments item 6, lane WA2): his parent, a guardian or his
    // agent, with their own makeup, wants, stake, standing and history
    // with you, and whom they speak for. Before this the line was played
    // from his own card with "speak as his family" on top.
    let me = t.speaker.filter(|(x, _)| *x != him && !crowd::plays(room)).map_or(him, |x| x.0);
    let speaks_for =
        if me == him { String::new() } else { channels::speaks_for(w, me, him).unwrap_or_else(|| person(w, him)) };
    let who::Who { background, personality, mood, football, own_game, own_coaching, known_you, swears } =
        who::who(w, me, room);
    let (say, asks) = talk::say_of(t);
    // The game writes its lines about the one who answers as "he" and the
    // card tells the voice a line that starts with "He" is about them: a
    // woman's card says "she" in both (Cain 2026-12-11), and the coach's
    // own lines are the coach's. On the card of one who speaks for him the
    // game's lines this turn stay his, her son's or her client's (lane
    // WA2), and a family's own life is told to them ("You raised Andreas",
    // "he" their son), so neither is turned.
    let pro = pronoun::of(w, me);
    let coach_pro = pronoun::you(w);
    let said = if me == him { pro } else { Pro::HE };
    let own_pro = if matches!(me, Them::Kin(..)) { Pro::HE } else { pro };
    let theirs = |p: Pro, v: Vec<String>| -> Vec<String> { v.into_iter().map(|x| p.say(&x)).collect() };
    let asks = theirs(said, asks);
    // His wants, which the ear's want tags index (`landed`).
    let wants_all = parts.wanting.wants(w, him);
    let care = match him {
        Them::Player(id) => folk::person(w, id).is_some_and(|i| {
            let sheet = claims::player(w, i);
            [claims::Kind::Death, claims::Kind::SickParent, claims::Kind::Arrest, claims::Kind::Divorce]
                .iter()
                .any(|k| sheet.get(*k).is_some())
        }),
        _ => false,
    };
    // Heat against his own point (lane N1): a hothead is hot sooner. The
    // talk's temper is the caller's on his family's call (lane WA2).
    let lead = if crowd::plays(room) { him } else { talk::leads(room).unwrap_or(him) };
    let heat = match (t.heat.0 / parts.feel.point(w, lead).max(0.01), t.ends) {
        (_, Some(Ends::Him(Some(Boil::WalksOut)))) => "past your point: you walk out".to_string(),
        (h, _) if h >= 1.0 => "past your point".into(),
        (h, _) if h >= 0.6 => "getting hot".into(),
        (h, _) if h >= 0.3 => "a little heated".into(),
        _ => "calm".into(),
    };
    // What the talk is to him: who you are to him, what rides on it, what
    // he wants from it (Cain 2026-11-15: "give the AI targets").
    // In front of the team or a room he answers for them: his own wants stay
    // off the card (the talks audit, 2026-11-16: the team's spokesman asked
    // for a real role, his own want on the card beside the line that said
    // never).
    // A man who speaks up for himself in a room (group talks, items 5 and
    // 7) keeps his own wants and history; one who answers for the room
    // doesn't.
    let own = t.crowd.as_ref().is_some_and(|c| c.own);
    let group = matches!(room.channel, Channel::Group(_)) && !own;
    let mut wants = if group { Vec::new() } else { parts.wanting.wants(w, me) };
    // A family's call about a change at the school (a coach gone) stays on
    // it: no money from their stock wants unless money is in play.
    if afm_engine::world::folk::reach::money_off_the_call(w, s) {
        wants.retain(|x| x.kind != afm_engine::world::folk::persona::wants::WantKind::Money);
    }
    // His history with you stays on his card in front of the room (group
    // meetings GM3, item 5): a leader answering for the room keeps his own
    // story beside the room's (`between::words` holds the team's history
    // with you, `between::room`, and his own: his years here, the staffs
    // he played for, the man you replaced). Before it the card carried the
    // room's history alone, and every spokesman spoke as nobody in
    // particular ("We've heard promises from this building before").
    // His club's draft picks, for the people whose business they are (Cain
    // 2027-01-02), never in front of a room.
    let picks = club::minds_picks(w, me).filter(|_| !group).map(|t| club::books(w, t)).unwrap_or_default();
    let mut stakes = talk::stakes::stakes(w, s, me, &wants);
    // His hand (leverage lane LV1). In front of the room he answers for the
    // group, so no hand of his own.
    // When his family answers this line (a recruit's parents at home or
    // on the call), the hand on the card is theirs (lane LV4).
    let holder = t.speaker.filter(|(x, _)| matches!(x, Them::Kin(..)) && !crowd::plays(room)).map_or(him, |(x, _)| x);
    let leverage = if group {
        Vec::new()
    } else {
        talk::leverage::read(w, Some(s), holder)
            .map(|l| l.card(&afm_engine::world::folk::persona::makeup::makeup(w, holder)))
            .unwrap_or_default()
    };
    // Who leads and the power between you (talk direction lane TD1): the
    // one who answers, in the coach's own pronouns.
    let lead = if group {
        Vec::new()
    } else {
        talk::lead::read(w, s, room, holder)
            .map(|l| l.card().iter().map(|x| pronoun::you(w).say(x)).collect())
            .unwrap_or_default()
    };
    // Where the coach has taken the talk (talk direction lane TD3, item 2),
    // in the coach's own pronouns.
    let direction: Vec<String> =
        if group { Vec::new() } else { t.direction.card(pro_club(w)).iter().map(|x| pronoun::you(w).say(x)).collect() };
    if group {
        stakes.push(
            "You're answering in front of the room, for the group: what the room feels and will do, never your own role, snaps, money or contract"
                .into(),
        );
        stakes.push(
            "Your own story (your years here, the coaches you've played for, what's between you and the coach) colors how you speak for them: you speak as yourself, a man the room knows, never as nobody in particular"
                .into(),
        );
    } else if own {
        stakes.push(
            "You're speaking for yourself in front of the room: your teammates hear every word, so you say it the way you'd say it with them listening"
                .into(),
        );
    }
    // The man who stands up to ask the room's question (group meetings GM2,
    // item 1): he asks it for the men who share it, his own way.
    if group && let Some(a) = t.crowd.as_ref().and_then(|c| c.asked.as_ref()).filter(|a| a.who == him) {
        stakes.push(format!(
            "You stand up to ask the coach the question below for {}: ask it once, as a question, in your own words ({}); it's theirs as much as yours",
            a.for_whom, a.tone
        ));
    }
    // On a card of someone who speaks for him, he is "the one you speak
    // for" (lane WA2).
    let room_words: Vec<String> = room
        .present
        .iter()
        .filter(|p| p.who != me)
        .map(|p| {
            if p.who == him {
                format!("{} (the one you speak for)", person(w, p.who))
            } else {
                format!("{} ({})", person(w, p.who), seat_words(w, p.who, p.seat))
            }
        })
        .collect();
    // His asks from earlier lines of this talk, never asked again; the one
    // his last line raised he may press once (the talks audit, 2026-11-16:
    // a coordinator asked where he stood on four lines of five).
    let open = store::open(w, s.id);
    let on_table = open.and_then(|o| o.asking());
    // In a room the question on the table is the room's (group meetings
    // GM2): the man who stood up to ask it on the last line, for the men
    // who share it.
    // Only a player hears it as the room's: the staff along the wall
    // doesn't ask the floor's questions.
    let room_q =
        open.and_then(floor::on_table).filter(|_| crowd::plays(room) && crowd::listeners(room).any(|x| x == him));
    // Taken up by the coach (the ear heard no dodge), the ask on the table
    // is answered, and asked again it's the same question (the talks
    // audit, 2026-11-16: "You're already my first pick at DT", then "do I
    // have a real role on this D-line or not?"). Dodged, only the man who
    // asked it may press it.
    let pressing = on_table.is_some() && t.dodged && room_q.is_none_or(|q| q.who == him);
    let asked_before: Vec<String> = match open.filter(|_| crowd::plays(room)) {
        // In a room the questions asked so far are the room's, each its own
        // man's (GM2): before this every ask in the meeting came back as the
        // answering man's own ("he asks about his development").
        Some(o) => o
            .room_asks
            .iter()
            .filter(|a| !(pressing && room_q.is_some_and(|q| q.who == a.who && q.line == a.line)))
            .map(|a| {
                if a.who == him {
                    said.say(&a.words)
                } else {
                    format!("{} asked {}", channels::name(w, a.who), floor::question(&a.words))
                }
            })
            .collect(),
        None => open
            .map(|o| {
                o.raised
                    .iter()
                    .filter(|k| !pressing || Some(**k) != on_table)
                    .map(|k| said.say(&talk::ask_words_of(w, him, *k)))
                    .collect()
            })
            .unwrap_or_default(),
    };
    let mut heard: Vec<String> = say.heard.iter().map(|x| coach_pro.say(x)).collect();
    let answered_room = t.crowd.as_ref().and_then(|c| c.answered.as_ref());
    match room_q {
        // The coach's line answered the room's question: the man who asked
        // it takes the answer; any other man answers it as one who wanted to
        // know, or as one it wasn't for.
        Some(q) if answered_room.is_some() => {
            let asker = channels::name(w, q.who);
            let reached = answered_room.is_some_and(|a| a.men.contains(&him));
            let note = if q.who == him {
                "He answered the question you asked for your teammates on your last line: take his answer, doubt it, or ask about what he just said, and don't ask it again".to_string()
            } else if reached && answered_room.is_some_and(|a| a.whole) && !q.men.contains(&him) {
                format!(
                    "Answering {asker}, he spoke for the whole staff, your own coach too: react to it as a man who wanted to know about his coach, and don't ask about him again"
                )
            } else if reached {
                format!(
                    "He answered the question {asker} asked, one you share: react to his answer as one of the men who wanted to know, and don't ask it again"
                )
            } else {
                format!(
                    "He answered the question {asker} asked for the room; it wasn't yours, and you don't ask it again"
                )
            };
            heard.push(coach_pro.say(&note));
        }
        Some(_) => {}
        None => {
            // His question back (talk direction lane TD5, item 10): the
            // coach's line was heard as its answer.
            if let Some(b) = open.and_then(|o| o.back()).filter(|b| b.who == me && !t.dodged && on_table.is_none()) {
                heard.push(coach_pro.say(&format!(
                    "He answered what you asked him back, about {}: take it in the way this man would, and don't ask it again",
                    b.about.coach_words()
                )));
            }
            if on_table.is_some() && !pressing {
                heard.push(coach_pro.say(
                    "He answered the question you asked him on your last line: take his answer, doubt it, or ask about what he just said, and don't ask your question again",
                ));
            }
        }
    }
    let mut released: Vec<String> = say.released.iter().map(|x| about_them(said, x)).collect();
    // Said for the room, the room's answer is "we": "They'll do it" on the
    // scene, "we'll do it" from the man who answers for them (the talks
    // audit, 2026-11-16: "Yes sir, we'll do it. He'll do it.").
    if group {
        for r in released.iter_mut() {
            if let Some(rest) = r.strip_prefix("They") {
                *r = format!("We{rest}");
            }
        }
    }
    VoiceCard {
        setting: voice_setting(w, s, room),
        year: talk::year::words(w, me),
        coach: coach(w),
        them: person(w, me),
        speaks_for,
        pro,
        coach_pro,
        background,
        personality,
        mood,
        football,
        // In front of the room he answers for the group, not about his own
        // game.
        own_game: if group { Vec::new() } else { own_game },
        own_coaching: if group { Vec::new() } else { own_coaching },
        known_you,
        // His own standing stays in front of the room (GM3, item 5): it
        // colors how he speaks for the group, and the guard keeps his own
        // asks off it.
        standing: {
            let mut v = talk::standing::spoken(w, me, him);
            if group && !v.is_empty() {
                v.push(
                    "In front of the room this only colors how you speak for them: you never raise your own role, snaps, money, contract or future"
                        .into(),
                );
            }
            v
        },
        stakes,
        leverage,
        lead,
        direction,
        respect: talk::leverage::respect_words(w, holder),
        room: room_words,
        swears,
        care,
        // Each with who he is: the coordinator named two of your coaches as
        // his players ("get Jace and Travis more reps", the talks audit,
        // 2026-11-16). The room as a whole has no name.
        may_name: keys
            .people
            .iter()
            .filter(|(_, x)| channels::name(w, *x) != "He" && crowd::Bloc::of(*x).is_none())
            .map(|(tag, x)| Tagged { tag: tag.clone(), text: person(w, *x) })
            .chain(Team::seat(w).map(|t| Tagged { tag: "team".into(), text: t.name(w) }))
            // A booster's own men: the coach he pushes for a hire and the
            // kid he wants a look for (Cain 2026-12-16: asked "What's his
            // name", the booster had none he could say).
            .chain(booster_men(w, me))
            // The clubs and men in the story of your club's picks.
            .chain(club_names(w, &picks))
            .collect(),
        released,
        // His life, his to pick from (talk direction lane TD5): never in
        // front of the room, and only the one who answers tells his own.
        could: if group {
            Vec::new()
        } else {
            say.could.iter().filter(|x| x.who == me).map(|x| about_them(said, &x.words)).collect()
        },
        could_most: say.most,
        // What he has on the men the line named, never in front of a room
        // of players.
        on_hand: if group && claims::check::roster::room_of_yours(s) { Vec::new() } else { say.on_hand.clone() },
        club_picks: picks.lines,
        on_picks: say.on_picks,
        pro_club: pro_club(w),
        ending: ending(room, t).into(),
        heard,
        stance: say.stance.map(|x| x.key().replace('_', " ")).unwrap_or_default(),
        tell: say.tell,
        question: say.question,
        brief: if group && claims::check::roster::room_of_yours(s) {
            afm_engine::world::folk::persona::brief::in_front_of_players(w)
        } else {
            afm_engine::world::folk::persona::brief::of(w, parts.knows, Some(s), me)
        },
        asks,
        asked_by: if me == him { String::new() } else { person(w, me) },
        asked_before,
        pressing,
        heat,
        manner: manner_words(w, room, t, me),
        coach_read: coach_read(w, me),
        notebook: store::notebook(w, me),
        // His life away from football (personal talk): what he'd share
        // with anyone, never in front of the room. A parent's is their own
        // (lane WA2).
        life: if group { Vec::new() } else { theirs(own_pro, life_words(w, me)) },
        told_coach: if group { Vec::new() } else { theirs(own_pro, shared_words(w, me, false)) },
        coach_told: if group {
            Vec::new()
        } else {
            shared_words(w, me, true).iter().map(|x| coach_pro.say(x)).collect()
        },
        coach_life: if group { Vec::new() } else { afm_engine::world::folk::persona::home::your_life(w) },
        landed: if group { String::new() } else { landed(w, me, him, t, &wants_all) },
        // How he feels about what you said, while it lasts (talk direction
        // lane TD4). In front of the room he answers for the group.
        felt: if group { String::new() } else { felt(w, me, him, t) },
        // In a room of your players the room's verdict (talk arguments
        // lane WA4), whoever answers for it; any other room's stays off.
        weighed: if group && !claims::check::roster::room_of_yours(s) { Vec::new() } else { say.weighed.clone() },
        habits: habits(w, s, me, t),
        openers: openers(s),
        settled: settled(w, s),
        so_far: so_far(s),
        line: quoted(line),
    }
}

/// Whether yours is a pro team, which its people call the club, never the
/// program.
fn pro_club(w: &World) -> bool {
    Team::seat(w).is_some_and(|t| t.house() == "club")
}

/// The clubs and men the picks on his card name (`club::books`).
fn club_names(w: &World, b: &club::Books) -> Vec<Tagged> {
    b.names
        .iter()
        .filter_map(|n| match *n {
            club::Named::Club(t) => Some(Tagged { tag: format!("club_{t}"), text: Team::Nfl(t).name(w) }),
            club::Named::Man(id) => {
                Some(Tagged { tag: format!("man_{id}"), text: w.people[folk::person(w, id)?].name.clone() })
            }
        })
        .collect()
}

/// The men a booster's card lets him name: his coach and his kid, each
/// with who he is.
fn booster_men(w: &World, me: Them) -> Vec<Tagged> {
    let Them::Cast(r, _) = me else { return Vec::new() };
    let c = afm_engine::world::folk::cast::get(w, r);
    let (coach, kid) = afm_engine::world::folk::backers::his_people(w, &c);
    let mut v = Vec::new();
    if let Some(k) = coach {
        v.push(Tagged { tag: "his_coach".into(), text: card::person(w, &Who::Coach(k)) });
    }
    if let Some(i) = kid {
        v.push(Tagged { tag: "his_kid".into(), text: card::person(w, &Who::Player(w.people[i].player.id)) });
    }
    v
}

/// How his line closes a talk whose time is up (`Ends::Time`): his answer,
/// then his goodbye, the way a call or a sit-down really ends. On his card
/// only, never the scene's own words, and on a line of its own, the last
/// before the talk: kept in the list of what he says this turn, a call's
/// goodbye came last behind a visit's yes and the voice left it off (the
/// real-model replays, 2026-12-11: "Friday the 4th works for me, so put me
/// down for it.", and the next line found the call over).
pub fn ending(room: &Room, t: &Turn) -> &'static str {
    // The coach closed the talk, or closed it and stays a moment (he was
    // asked whether to go on): he takes his leave and opens nothing new.
    if t.closing || matches!(t.ends, Some(Ends::You)) {
        return match room.channel {
            Channel::Text => "the coach just signed off: sign off too in a few words, and bring up nothing",
            _ => {
                "the coach just closed the talk: answer that in a few words and say goodbye, in your own words; ask nothing, and bring up nothing you hadn't raised"
            }
        };
    }
    if !matches!(t.ends, Some(Ends::Time)) {
        return "";
    }
    // The real-model replays, 2026-12-11: told that the call ends here, he
    // said goodbye but once said so ("this is the last call for now"); told
    // only to wrap it up, he answered and left the goodbye off two times in
    // three. He knows it ends, says goodbye, and doesn't say why.
    match room.channel {
        Channel::Phone | Channel::Through(_) => {
            "the call is over after this line: answer what the coach just said, then say goodbye the way you'd hang up a call, as your last words, in your own words; ask nothing new, and don't say the call is ending, just end it"
        }
        Channel::Text => "this is your last text for now: answer, then sign off, and don't say why",
        _ => {
            "the talk is over after this line: answer what the coach just said, then say goodbye as your last words, in your own words; ask nothing new, and don't say the talk is ending, just end it"
        }
    }
}

/// His life's surface, in the card's words (personal talk, item 1): what
/// the world stores about his home and the small things drawn for him. His
/// deeper layers reach the voice only through what the game released.
fn life_words(w: &World, him: Them) -> Vec<String> {
    use afm_engine::world::folk::persona::home::{self, Layer};
    home::bits(w, him).into_iter().filter(|b| b.layer == Layer::Surface).map(|b| b.words).collect()
}

/// What he told you about his life (`yours` false), or you him.
fn shared_words(w: &World, him: Them, yours: bool) -> Vec<String> {
    store::shared(w, him).into_iter().filter(|(y, _)| *y == yours).map(|(_, x)| x).collect()
}

/// How he took your manner on this line (coach voice, section 7), for him
/// to answer in kind.
/// In a room he answers from his whole take on the line (the ear's
/// purpose, item 22): a delivery he liked inside a line that stung him is
/// left off, so the voice doesn't cheer what his badge shows stung him.
fn manner_words(w: &World, room: &Room, t: &Turn, him: Them) -> String {
    let family = afm_engine::world::folk::persona::manner::setting(w, room).family;
    let Some(took) = t.manner.iter().find(|x| x.0 == him).map(|x| x.1.as_) else { return String::new() };
    if crowd::plays(room) && !crowd::manner_agrees(&t.hits, him, took.how()) {
        return String::new();
    }
    took.voice(family).to_string()
}

/// How you come across to him (coach voice, section 2): by what he has
/// seen of you, or only by your reputation while that's thin.
fn coach_read(w: &World, him: Them) -> String {
    use afm_engine::world::folk::persona::manner;
    let Some(s) = manner::seen_of(w, him) else { return String::new() };
    if s.weight < 1.0 {
        return String::new();
    }
    let words = manner::words_for(&s.manner, None);
    let c = pronoun::you(w);
    if s.own < 2.0 {
        format!("you know {} mostly by reputation, as {words}", c.him())
    } else {
        format!("from what you've seen and heard of {}, {words}", c.him())
    }
}

/// How the coach talks, as the people across know it (ear purpose item 2):
/// his manner's words and what they mean, by reputation while what they
/// have seen of him is thin, then by what they have seen and heard. A
/// fact on the card, no guidance. Empty with no read and no reputation.
pub(crate) fn coach_style(w: &World, him: Them, who: &str, has: &str) -> String {
    use afm_engine::world::folk::persona::manner::{self, Prototype};
    let about = |p: Prototype| p.about().replace("Tells.", "tells more than asks.").to_lowercase();
    let seen = manner::seen_of(w, him).filter(|s| s.weight >= 1.0);
    let (first, words, own) = match seen {
        Some(s) => {
            let (a, _) = manner::prototypes(&s.manner, None);
            (a, manner::words_for(&s.manner, None), s.own)
        }
        None => match manner::start_pick(w) {
            Some(p) => (p, manner::words_for(&p.center(), None), 0.0),
            None => return String::new(),
        },
    };
    let how = format!("talks as {words} ({})", about(first).trim_end_matches('.'));
    if own < 2.0 {
        format!("known by reputation: {how}")
    } else {
        format!("from what {who} {has} seen and heard of the coach: {how}")
    }
}

impl EarCard {
    /// The ear's text: the card, the talk so far and your line.
    pub fn text(&self, today: &str) -> String {
        let mut out = String::from("<card>\n");
        out.push_str(&format!("Setting: {}.\nToday: {today}.\n", self.setting));
        if !self.year.is_empty() {
            out.push_str(&format!("Time of year: {}.\n", self.year));
        }
        if !self.seasons.is_empty() {
            out.push_str(&format!("Seasons: {}.\n", self.seasons));
        }
        out.push_str(&format!("Coach: {}.\n", self.coach));
        if !self.coach_style.is_empty() {
            out.push_str(&format!("How the coach talks: {}.\n", self.coach_style));
        }
        if !self.them.is_empty() {
            out.push_str(&format!("Across from the coach: {}.\n", self.them));
        }
        if !self.numbers.is_empty() {
            out.push_str(&format!(
                "The numbers as they stand, which the listener knows: {}.\n",
                self.numbers.join(". ")
            ));
        }
        out.push_str("People (tag: who):\n");
        for p in &self.people {
            out.push_str(&format!("- {}: {}\n", p.tag, p.text));
        }
        out.push_str("His items (tag: what):\n");
        for i in &self.items {
            out.push_str(&format!("- {}: {}\n", i.tag, i.text));
        }
        if !self.measures.is_empty() {
            out.push_str("Measures:\n");
            for m in &self.measures {
                out.push_str(&format!("- {}: {}\n", m.tag, m.text));
            }
        }
        if !self.on_table.is_empty() {
            out.push_str(&format!("On the table: {}.\n", self.on_table.join("; ")));
        }
        if !self.settled.is_empty() {
            out.push_str("Settled so far in this talk:\n");
            for x in &self.settled {
                out.push_str(&format!("- {x}\n"));
            }
        }
        if !self.actions.is_empty() {
            out.push_str("Actions that fit each player today (tag: action (values)):\n");
            for x in &self.actions {
                out.push_str(&format!("- {x}\n"));
            }
        }
        if !self.calls.is_empty() {
            out.push_str(
                "The answers this meeting waits on from the coach (meeting_answer is the one his line gives):\n",
            );
            for x in &self.calls {
                out.push_str(&format!("- {x}\n"));
            }
        }
        // A few words right after his line are a reply to it (talk
        // direction item 25): "everyone" answered her ask, never praise.
        if short_reply(&self.so_far, &self.line) {
            out.push_str("The coach's line is short and comes right after the listener's: read it first as the coach's reply to that line (SHORT REPLIES).\n");
        }
        out.push_str("</card>\n<talk_so_far>\n");
        for l in &self.so_far {
            out.push_str(&format!("{}: {}\n", l.who, quoted(&l.text)));
        }
        out.push_str(&format!("</talk_so_far>\n<coach_line>{}</coach_line>", self.line));
        out
    }
}

impl VoiceCard {
    /// The voice's text: who he is, the talk so far, what the game released
    /// this turn and your line (`text_and_cuts`).
    pub fn text(&self) -> String {
        self.text_and_cuts().0
    }

    /// The voice's text and where it is cut for the cache (cache the live
    /// talk card, 2026-12-16). One card in three parts: first what stays
    /// the same from line to line (who he is, his football, his hand, the
    /// room), cached; then the talk so far a line to a block, cached at its
    /// last line, so the next line reads all of it from the cache and adds
    /// only what was said since; then this turn's parts (his history with
    /// you and what the talk is to him, which a promise or a deal changes,
    /// how you come across to him, his mood, the heat, how your line
    /// landed, what was settled and what the game decided he says), sent
    /// fresh, and your line after the card. Before this the turn's parts
    /// came before the talk so far, so nothing past the rules could be
    /// cached.
    pub fn text_and_cuts(&self) -> (String, Vec<afm_ai::Cut>) {
        use afm_ai::Cut;
        // One card, the talk so far inside it between the two parts.
        let mut out = String::from("<card>\n");
        out.push_str(&self.steady());
        out.push_str("<talk_so_far>\n");
        let mut cuts = vec![Cut { at: out.len(), cache: true }];
        for (k, l) in self.so_far.iter().enumerate() {
            let text = if l.who == "Scene" { his_side(&l.text) } else { l.text.clone() };
            out.push_str(&format!("{}: {}\n", l.who, quoted(&text)));
            cuts.push(Cut { at: out.len(), cache: k + 1 == self.so_far.len() });
        }
        out.push_str("</talk_so_far>\n");
        out.push_str(&self.turn());
        out.push_str(&format!("</card>\n<coach_line>{}</coach_line>", self.line));
        (out, cuts)
    }

    /// The parts of his card that stay the same from line to line of a
    /// talk: cached.
    fn steady(&self) -> String {
        let mut out = String::new();
        let c = self.coach_pro;
        put_line(&mut out, "Setting", &self.setting);
        put_line(&mut out, "Time of year (the team's calendar: talk in it)", &self.year);
        put_line(&mut out, "Coach", &self.coach);
        put_line(&mut out, "You are", &self.them);
        // Speaking for someone else (lane WA2): whom, so "he" is never
        // taken for the one who speaks.
        put_line(&mut out, "You speak for", &self.speaks_for);
        // A woman's card says so, so the voice speaks as her and the coach's
        // "ma'am" fits (Cain 2026-12-11).
        if self.pro.she {
            put_line(&mut out, "You are a woman", "the game's lines about you say she and her");
        }
        // The coach set up as a woman: she and her, ma'am (Cain 2026-12-11).
        if self.coach_pro.she {
            put_line(&mut out, "The coach is a woman", "say she and her about her, and ma'am where you would say sir");
        }
        put_line(&mut out, "Background", &self.background);
        put_line(&mut out, "Who you are", &self.personality.join("; "));
        put_line(&mut out, "Your football", &self.football);
        put_line(
            &mut out,
            "Your own game, as you see it (true, and you know all of it already; when the coach says something about how you play, judge it by this and answer as this man would, never as a number)",
            &self.own_game.join("; "),
        );
        put_line(
            &mut out,
            "Your own coaching, as you see it (true, and you know all of it already; when the coach asks about your coaching, your strengths or a weakness, or says something about how you coach, answer from this as this man would, never as a number)",
            &self.own_coaching.join("; "),
        );
        put_line(&mut out, "Where you stand (true, and you know all of it already)", &self.standing.join(". "));
        if !self.leverage.is_empty() {
            out.push_str(
                "Your leverage (true, and you know all of it already: carry yourself by it, never say it as a list):\n",
            );
            for x in &self.leverage {
                out.push_str(&format!("~ {}.\n", x.trim().trim_end_matches('.')));
            }
        }
        if !self.lead.is_empty() {
            out.push_str("Who leads this talk (how you carry yourself in it):\n");
            for x in &self.lead {
                out.push_str(&format!("~ {}.\n", x.trim().trim_end_matches('.')));
            }
        }
        if !self.club_picks.is_empty() {
            out.push_str(
                "Your club's draft picks, off the league's books today (true, and you know all of it already: when the picks, trades or the draft come up, answer from this by year, club and name, a fact or two at a time, never as a list, and never a pick, a trade or a way that isn't here):\n",
            );
            for x in &self.club_picks {
                out.push_str(&format!("~ {}.\n", x.trim().trim_end_matches('.')));
            }
        }
        if self.pro_club {
            put_line(
                &mut out,
                "Your team",
                "an NFL club: say the club, the team or the organization, never \"program\" or \"school\" for it",
            );
        }
        put_line(&mut out, "Respect", &self.respect);
        put_line(&mut out, "Also in the room", &self.room.join("; "));
        // Respect keeps a curse off him (Cain 2026-12-10), unless the
        // relationship has worn down.
        let at_him = self.respect.is_empty() || self.respect.starts_with("The relationship has turned nasty");
        put_line(
            &mut out,
            "Language",
            &match (self.swears, at_him) {
                (true, true) => "you may swear, as you would here".to_string(),
                (true, false) => format!("you may swear, as you would here, but never at {}", c.him()),
                (false, _) => "no swearing here".to_string(),
            },
        );
        if self.care {
            put_line(
                &mut out,
                "Care",
                "something hard is going on in your life: if it comes up, speak of it with care",
            );
        }
        let names: Vec<String> = self.may_name.iter().map(|t| t.text.clone()).collect();
        put_line(
            &mut out,
            "The people and teams of this talk (name these and anyone else on your card, nobody who isn't on it)",
            &names.join("; "),
        );
        if !self.brief.is_empty() {
            out.push_str(
                "What you know (true today, and you know all of it already; what a man in your place knows and thinks. Whatever the coach asks, the answer is here or in the rest of your card, and so are your own picks, by name with the reason. Take what answers the question, never read it out as a list, and add no number that isn't here. In a part headed with a man's name or as your own business, \"he\" is that man):\n",
            );
            for x in &self.brief {
                if x.starts_with('[') {
                    out.push_str(&format!("{x}\n"));
                } else {
                    out.push_str(&format!("~ {}.\n", x.trim().trim_end_matches('.')));
                }
            }
        }
        put_line(&mut out, "What you know of the coach's own life", &self.coach_life.join("; "));
        // The scene's words are the coach's ("Lowell Biggerstaff comes by
        // your office"): the man across took them as his own and said
        // "come on in" (the talks audit, 2026-11-16).
        out.push_str(
            "In the talk so far, Scene lines are told to the coach: there \"you\" and \"your\" mean the coach.\n",
        );
        out
    }

    /// This turn's parts of his card: everything that moves from line to
    /// line, after the talk so far.
    fn turn(&self) -> String {
        let mut out = String::new();
        let (c, p) = (self.coach_pro, self.pro);
        // Whom a speaker answers for, by his name alone (lane WA2): the
        // game's lines this turn are about him.
        let for_him = self.speaks_for.split(',').next().unwrap_or("").trim().to_string();
        put_line(
            &mut out,
            &format!(
                "You and the coach (true, and you know all of it already: this is all the history you have with {}, so never invent more)",
                c.him()
            ),
            &self.known_you,
        );
        put_line(&mut out, "What this talk is to you", &self.stakes.join(". "));
        put_line(&mut out, "Your mood", &self.mood);
        if !self.direction.is_empty() {
            out.push_str("Where the coach is taking the talk (answer inside it):\n");
            for x in &self.direction {
                out.push_str(&format!("~ {}.\n", x.trim().trim_end_matches('.')));
            }
        }
        // How you come across to him grows as he sees more of you, so it
        // moves from line to line.
        put_line(&mut out, "How the coach comes across to you", &self.coach_read);
        put_line(&mut out, "Heat", &self.heat);
        put_line(&mut out, "How you took the coach's manner on this line (answer in kind)", &self.manner);
        put_line(&mut out, "Your stance on the hard topic", &self.stance);
        put_line(&mut out, "How you come across", &self.tell);
        put_line(
            &mut out,
            "How the coach's line landed with you (let your answer show it, never say it)",
            &self.landed,
        );
        put_line(
            &mut out,
            "How you feel right now (let it come through your way, as much as it shows, never name it)",
            &self.felt,
        );
        if !self.weighed.is_empty() {
            // Talk arguments item 5: the verdict and its reason, never a
            // stock line ("Words are cheap, Coach. I've heard promises
            // before" came back from a handed line, 2026-12-06).
            // On the card of one who speaks for him, the coach's facts are
            // about him (lane WA2).
            let facts = if for_him.is_empty() {
                format!("\"{}\" and \"{}\" in the coach's facts are you", p.he(), p.his())
            } else {
                format!("\"he\" and \"his\" in the coach's facts are {for_him}")
            };
            out.push_str(&format!("How you weigh what the coach just argued and promised (the game's verdict, true to the facts: answer what {} actually said in your own words, never as a list or these words; here {facts}, and what is still open is what you want to hear about next):\n", c.he()));
            for x in &self.weighed {
                out.push_str(&format!("~ {x}\n"));
            }
        }
        if !self.habits.is_empty() {
            out.push_str("Your way of talking (habits to play, never lines to copy):\n");
            for h in &self.habits {
                out.push_str(&format!("~ {h}\n"));
            }
        }
        if !self.settled.is_empty() {
            out.push_str("Settled so far in this talk (you remember all of it; here \"you\" is you):\n");
            for x in &self.settled {
                out.push_str(&format!("~ {x}\n"));
            }
        }
        if !self.heard.is_empty() {
            out.push_str("What the coach just did (react to it first, in your own words):\n");
            for h in &self.heard {
                out.push_str(&format!("- {h}\n"));
            }
        }
        // "He won't do that" came back as "but he won't do that, not for
        // anybody", said by the doctor himself (the talks audit,
        // 2026-11-16).
        let he = if !for_him.is_empty() {
            format!(
                "a line that starts with \"He\" or \"His\" is about {for_him}; one that starts with \"You\" is about you"
            )
        } else if self.asked_by.is_empty() {
            format!(
                "a line that starts with \"{}\" or \"{}\" is about you: say it as yourself (\"{} won't do that\" is \"I won't do that\")",
                p.he_cap(),
                p.his_cap(),
                p.he_cap()
            )
        } else {
            format!("a line that starts with \"{}\" or \"{}\" is about {}", p.he_cap(), p.his_cap(), self.them)
        };
        if self.on_picks {
            out.push_str(&format!(
                "The coach is on the club's draft picks: answer what {} said from \"Your club's draft picks\" on your card. Own what is gone in plain words, and when {} wants picks back, name the ways that are open and the one you'd start with. Never say it gets worked out later, and never promise picks that aren't there.\n",
                c.he(),
                c.he()
            ));
        }
        if !self.on_hand.is_empty() {
            // Off his own staff's books (NIL item 3, Cain 2026-12-12): a
            // coordinator asked about a man knows what the man is paid.
            out.push_str(&format!(
                "What you know and think of the players the coach named (true, and you know all of it already: answer what {} asks about them from this, in your own words, never as a list, and never invent a figure that isn't here):\n",
                c.he()
            ));
            for x in &self.on_hand {
                out.push_str(&format!("~ {}.\n", x.trim().trim_end_matches('.')));
            }
        }
        if self.question {
            out.push_str(&format!(
                "The coach asked you something: answer it straight, in your first sentence, from what is below and from What you know. When {0} asks who, give names; when {0} asks what you think or what you'd do, give your own pick by name with your reason; when it isn't settled, give your best read and say it is one. Never that you don't know, won't guess or would rather not say.\n",
                c.he()
            ));
            out.push_str(&format!("What the game decided this turn (a yes, a no, a number or a condition here stands: say it; of the facts, say the ones that answer the coach first; {he}):\n"));
        } else {
            out.push_str(&format!("What the game decided you say this turn (say all of it, add nothing; {he}):\n"));
        }
        if self.released.is_empty() {
            out.push_str(if self.question {
                "- nothing more than your answer, from What you know\n"
            } else {
                "- nothing beyond a natural answer to the coach's words\n"
            });
        }
        for r in &self.released {
            out.push_str(&format!("- {r}\n"));
        }
        if !self.could.is_empty() {
            // His to pick from (talk direction lane TD5, item 9): "say all
            // of it" put three children's names and ages in one breath.
            let n = usize::from(self.could_most.max(1)).min(self.could.len());
            let about = if n == 1 { "one of them".to_string() } else { format!("about {n} of them") };
            out.push_str(&format!(
                "What you could share about your own life (yours to pick from, not a list to get through; {he}): tell what fits the moment and what the coach asked, {about} at most for a man like you, even when he asks broadly; what you leave out stays yours to tell another day. Put the numbers of the ones you tell in shared:\n"
            ));
            for (k, c) in self.could.iter().enumerate() {
                out.push_str(&format!("{}. {c}\n", k + 1));
            }
        }
        if !self.asks.is_empty() && !for_him.is_empty() {
            // Speaking for him, they ask for him in their own words (lane
            // WA2).
            out.push_str(&format!(
                "Questions you put to the coach for {for_him}, after answering the coach's line, as a natural follow-on to it, in your own words (here \"he\" and \"his\" are {for_him}):\n"
            ));
        } else if !self.asks.is_empty() && self.asked_by.is_empty() {
            out.push_str(&format!(
                "What you ask the coach yourself, after you answer the coach's line, as a natural follow-on to it (here \"{0}\" is you and \"you\" is the coach: \"{0} asks about {1} own next step\" is your own next step):\n",
                p.he(),
                p.his()
            ));
        } else if !self.asks.is_empty() {
            // His parents answer this line: they ask for him, in their own
            // words (the talks audit, 2026-11-16: "he's going to want to
            // hear what your plan is... then ask him").
            let him = self.them.split(',').next().unwrap_or(&self.them);
            let by = &self.asked_by;
            out.push_str(&format!(
                "Questions {by} put to the coach for {him}, after answering the coach's line, as a natural follow-on to it, in {by}'s own words (here \"he\" and \"his\" are {him}):\n"
            ));
        }
        for a in &self.asks {
            // Asked for him, the ask is its subject alone ("about his
            // money"): "he asks about his money" came back word for word.
            let a = if self.asked_by.is_empty() { a.as_str() } else { a.strip_prefix("he asks ").unwrap_or(a) };
            out.push_str(&format!("- {a}\n"));
        }
        if !self.asked_before.is_empty() {
            // "Let it show in how you sound" came back as "but I'd still like
            // a straight answer on where I stand" on every line (the talks
            // audit, 2026-11-16).
            // Asked for him on the card of one who speaks for him (lane WA2).
            let he = if for_him.is_empty() { format!("\"{}\" is you", p.he()) } else { format!("\"he\" is {for_him}") };
            out.push_str(&format!("Already asked earlier in this talk (here {he}): never ask these again or bring them back up in other words (\"I'd still like an answer on that\" is asking again). If the coach answered, react to that and move on; if {} didn't, you've let it go for this talk: answer what {} says now:\n", c.he(), c.he()));
            for a in &self.asked_before {
                out.push_str(&format!("- {a}\n"));
            }
        }
        // What he could share this turn is his pick from the list above
        // (talk direction lane TD5): the same facts again under "share it
        // when it comes up" had him tell all four on the real model when the
        // list said one.
        let life: Vec<&String> = self.life.iter().filter(|l| !self.could.contains(l)).collect();
        if !life.is_empty() && !self.could.is_empty() {
            out.push_str(&format!("The rest of your life away from football (true, and yours, so you know it: a line that starts with \"{}\" or \"{}\" is about you; you don't tell it this turn, and never invent a name, a job or a family member):\n", p.he_cap(), p.his_cap()));
            for l in life {
                out.push_str(&format!("- {l}\n"));
            }
        } else if !self.life.is_empty() && self.could.is_empty() {
            out.push_str(&format!("Your life away from football (true, and yours: a line that starts with \"{}\" or \"{}\" is about you; share it when it comes up, never anything deeper than what this turn's list gives, and never invent a name, a job or a family member):\n", p.he_cap(), p.his_cap()));
            for l in &self.life {
                out.push_str(&format!("- {l}\n"));
            }
        }
        if !self.told_coach.is_empty() {
            out.push_str(&format!(
                "What you've told the coach about your life before ({} may bring it back up):\n",
                c.he()
            ));
            for l in &self.told_coach {
                out.push_str(&format!("- {l}\n"));
            }
        }
        if !self.coach_told.is_empty() {
            out.push_str(&format!("What the coach has told you about {} own life:\n", c.his()));
            for l in &self.coach_told {
                out.push_str(&format!("- {l}\n"));
            }
        }
        if !self.notebook.is_empty() {
            out.push_str("Details you've mentioned before (stay the same person):\n");
            for n in &self.notebook {
                out.push_str(&format!("- {n}\n"));
            }
        }
        // Last before the talk: with the list of what he's already asked
        // above, a coordinator still said "I'd still like a straight answer
        // on where I stand" on three lines running (the talks audit,
        // 2026-11-16).
        if !self.openers.is_empty() {
            let o: Vec<String> = self.openers.iter().map(|x| format!("\"{x}\"")).collect();
            out.push_str(&format!("Your lines so far began: {}. Start this one some other way.\n", o.join(", ")));
        }
        if !self.asked_before.is_empty() {
            out.push_str("This turn: what you already asked earlier in this talk stays let go. Don't ask it, hint at it or say you're still waiting on it; answer what the coach just said.\n");
        }
        // The very last before the talk: under what the game decided he
        // says, the goodbye was read and left off ("Mornings are better,
        // before I head to the weight room. Just text me first so I know
        // it's you." closed a call in the real-model replay, 2026-12-11).
        if !self.ending.is_empty() {
            out.push_str(&format!(
                "This line ends the talk, so these are your last words in it: {}.\n",
                self.ending.trim().trim_end_matches('.')
            ));
        }
        out
    }
}

fn put_line(out: &mut String, k: &str, v: &str) {
    let v = v.trim().trim_end_matches('.');
    if !v.is_empty() {
        out.push_str(&format!("{k}: {v}.\n"));
    }
}

/// "Heard as" (question 2): what your line did, and which of his things it
/// touched only when you already know them; otherwise only whether it
/// landed.
pub fn heard(w: &World, room: &Room, t: &Turn) -> String {
    let Some(him) = answering(room, t) else { return String::new() };
    // Said of the one who answers, in their own words: "a claim she knows
    // is false", "you didn't answer her question" (Cain 2026-12-11); his
    // mother when she answers for him (lane WA2).
    let me = t.speaker.filter(|(x, _)| *x != him && !crowd::plays(room)).map_or(him, |x| x.0);
    let pro = pronoun::of(w, me);
    let mut parts: Vec<String> = Vec::new();
    // What the line was for (the ear reads a line's purpose, item 20):
    // "a rally", "a dare", "a tease" ahead of how it went over.
    if let Some(p) = t.purpose.and_then(|p| p.heard()) {
        parts.push(p.into());
    }
    if !t.told.is_empty() {
        parts.push(if t.told.len() == 1 { "a question".into() } else { format!("{} questions", t.told.len()) });
    }
    // A recruit's promise is made by the recruiting desk after this is
    // read (talk arguments, fixed along the way 2).
    // Named with its season and condition as it is logged (the bug of
    // 2026-12-12: "a starter next year if you progress" showed as a bare
    // promise beside "a plan, not a promise").
    if !t.promised_words.is_empty() {
        parts.push(format!("a promise: {}", t.promised_words.join(" and ")));
    } else if !t.promised.is_empty() || !t.pledged.is_empty() {
        parts.push("a promise".into());
    }
    // A promise said again, one he holds from you already: nothing new is
    // made (Hayden Sowder II's transfer call, 2026-12-12: it dropped out
    // and the line read as "a question" alone).
    if !t.repeated.is_empty() {
        parts.push(format!("a promise you've already made: {}", t.repeated.join(" and ")));
    }
    // Honesty that costs you (talk arguments lane WA3): a promise you
    // wouldn't make because you couldn't back it, a hard truth the world
    // backs on a part of his choice.
    for x in &t.honest {
        use afm_engine::world::folk::persona::talk::honest::Kind as Honest;
        parts.push(match x.kind {
            Honest::Refusal => format!("a promise you won't make ({})", x.what),
            _ => format!("straight talk on {}", afm_engine::text::lower(x.group.name())),
        });
    }
    // A promise the game can't hold you to, with why (custom promises lane
    // PW2): it stays a talking point.
    for why in &t.unheld {
        parts.push(format!("a promise the game can't hold you to ({why})"));
    }
    // Each argument by its verdict (talk arguments item 5); a fact said for
    // no want of his is a claim. A room of your players weighs it as one
    // (lane WA4).
    let yours = matches!(room.channel, Channel::Group(Group::Team | Group::Position(_) | Group::Council));
    for a in &t.argued {
        use afm_engine::world::folk::persona::ear::Verdict;
        // A true point that reached no man in the room (none holds the
        // want, or each was stung on it) says so (the ear's purpose, item
        // 21).
        if yours && a.reached == Some(0) && matches!(a.verdict, Verdict::Known | Verdict::Made) {
            parts.push("a true argument that reached nobody in the room".into());
            continue;
        }
        parts.push(pro.say(match (a.verdict, yours) {
            (Verdict::Known, false) => "a true argument he knows",
            (Verdict::Known, true) => "a true argument the room knows",
            (Verdict::Trust, _) => "an argument resting on your word",
            (Verdict::Made, false) => "an argument he's heard from you already",
            (Verdict::Made, true) => "an argument the room has heard from you already",
            (Verdict::Caught, false) => "a claim he knows is false",
            (Verdict::Caught, true) => "a claim the room knows is false",
        }));
    }
    // A fact said for no want: a lie he caught as you said it reads as one
    // all the same (the real-model replays, 2026-12-11: a false "only FBS
    // school" read the same as a true one); the rest are claims.
    let loose = t.claims.len().saturating_sub(t.argued.len());
    let argued_caught =
        t.argued.iter().filter(|a| a.verdict == afm_engine::world::folk::persona::ear::Verdict::Caught).count();
    let caught = t.caught.len().saturating_sub(argued_caught).min(loose);
    if caught > 0 {
        parts.push(pro.say(if yours { "a claim the room knows is false" } else { "a claim he knows is false" }));
    }
    if loose > caught {
        parts.push("a claim".into());
    }
    // A day on it is said with it (exploding offers).
    use afm_engine::world::folk::persona::talk::dates::Dated;
    if !t.weighed.is_empty() && !matches!(t.dated, Some(Dated::Set(..))) {
        parts.push("an offer".into());
    }
    if let Some(d) = &t.dated {
        parts.push(pro.say(&d.heard()));
    }
    // A plan is what you told him, never a promise (talk direction item 15).
    // Beside a promise in the same line it is the plan around it ("second
    // back this year" before "a starter next year").
    // A recruit's promise is the desk's (`pledged`), one said again is
    // `repeated`: each is the line's promise as much as yours to a player
    // (Cain's South Carolina call, 2026-12-13: "a promise; ...; a plan, not
    // a promise" on one line to a recruit).
    let promise =
        !t.promised.is_empty() || !t.promised_words.is_empty() || !t.pledged.is_empty() || !t.repeated.is_empty();
    if !t.planned.is_empty() {
        parts.push(if promise { "a plan" } else { "a plan, not a promise" }.into());
    }
    if !t.asked.is_empty() {
        parts.push("a request".into());
    }
    // Your yes or no to what he asked on his last line (talk direction
    // item 25: "everyone" to her ask on who sits practice).
    if let Some(yes) = t.replied {
        parts.push(format!("your {} to {} ask", if yes { "yes" } else { "no" }, pro.his()));
    }
    // An ask put to someone else in the room, by his name (ear audit item
    // 4): "a request to Gil Foster".
    for (doer, _, _) in &t.asked_of {
        parts.push(format!("a request to {}", folk::plain(&channels::name(w, *doer))));
    }
    if t.confirm.iter().any(|c| matches!(c, Confirm::Decision(_))) {
        parts.push("a decision".into());
    }
    // A commitment: what he did with it (wrote it down, already had it,
    // asked for something he can measure).
    for (_, took) in &t.committed {
        parts.push(pro.say(took.heard()));
    }
    // Your own business before he was done with his, in a talk he leads
    // holding more of the power (talk direction lane TD1).
    if t.past_lead {
        parts.push(format!("you pushed past {} lead", pro.his()));
    }
    // Where your line took the talk (talk direction lane TD3, item 1).
    if let Some(x) = t.steered.heard(pro_club(w)) {
        parts.push(pro.say(&x));
    }
    if t.dodged {
        parts.push(format!("you didn't answer {} question", pro.his()));
    }
    // A room is read by its groups, once (group talks, item 8): never "on
    // the team" for each way it hit.
    if crowd::plays(room) {
        parts.push(crowd::read(w, room, &t.hits).heard);
        return parts.join("; ");
    }
    // The dodge's own hit is said above, not as a doubt on his word.
    let dodge = |h: &afm_engine::world::folk::persona::ear::Sized| {
        t.dodged
            && h.hit.item == afm_engine::world::folk::persona::ear::Item::HisWord
            && h.hit.how == afm_engine::world::folk::persona::ear::How::Doubted
    };
    // How you said it is not one of his things: his answer shows how he
    // took it, and it counts in how the line went over ("respected on his
    // pride" stood under "First time meeting, nice to meet you", Cain
    // 2026-11-18).
    let manner = |h: &afm_engine::world::folk::persona::ear::Sized| {
        h.hit.item == afm_engine::world::folk::persona::ear::Item::Manner
    };
    // At most one hit each way, the strongest, by what it touched once you
    // know that; a hit on something he hasn't shown you is left to how the
    // line landed (talk replies item 10: "Heard as" ran to six parts, half
    // of them "reassured" with nothing after it).
    let size = |h: &&afm_engine::world::folk::persona::ear::Sized| h.trust + h.mood;
    // An argument's own point is said above, by its verdict.
    let argued = |k: usize| t.argued.iter().any(|a| a.hit == Some(k));
    // A fair challenge (leverage lane LV1) is said however little it
    // weighs on his mood, beside the worst other hit.
    let pressed = |h: &afm_engine::world::folk::persona::ear::Sized| {
        h.hit.how == afm_engine::world::folk::persona::ear::How::Pressed
    };
    let hits: Vec<_> = t
        .hits
        .iter()
        .enumerate()
        .filter(|(k, _)| !argued(*k))
        .map(|(_, h)| h)
        .filter(|h| h.hit.on == him && ((h.trust + h.mood).abs() > 0.005 || pressed(h)) && !dodge(h) && !manner(h))
        .filter(|h| items::known(w, him, &h.hit.item) && !items::short(w, him, &h.hit.item).is_empty())
        .collect();
    let best = hits.iter().filter(|h| size(h) > 0.0 && !pressed(h)).max_by(|a, b| size(a).same_cmp(&size(b)));
    let fair = hits.iter().find(|h| pressed(h));
    let worst = hits.iter().filter(|h| size(h) < 0.0 && !pressed(h)).min_by(|a, b| size(a).same_cmp(&size(b)));
    for h in best.into_iter().chain(fair).chain(worst) {
        // A challenge his own numbers back (leverage lane LV1).
        use afm_engine::world::folk::persona::ear::How;
        let how = match h.hit.how {
            How::Pressed => "a fair challenge".to_string(),
            // What the line was for, landing on him (item 20).
            How::Rallied => "fired up".into(),
            How::Dared => "dared".into(),
            How::Believed => "challenged with belief".into(),
            How::Standard => "held to the bar".into(),
            How::Candid => "leveled with".into(),
            How::Teased => "teased".into(),
            x => format!("{x:?}").to_lowercase(),
        };
        parts.push(format!("{how} on {}", items::short(w, him, &h.hit.item)));
    }
    // How it went over, as the game read it (`Turn.landing`: a recruit's
    // line on your case, anyone else's on his own bars); nothing when the
    // line touched nothing of his ("Heard as a request.").
    let landed = t.landing.words(channels::object(w, him));
    if !landed.is_empty() {
        parts.push(landed);
    }
    parts.join("; ")
}

/// The second man's card once the first man has spoken (group meetings
/// GM1; Cain's first meeting: "TreVaughn said it first, and I'm saying it
/// too" from a man agreeing with the coach after TreVaughn doubted him):
/// the talk so far with the first man's own words in it, and the first man
/// among the people he may name. Which way the first man leaned is in his
/// words; the game adds no label of its own (on the real model, 2026-12-10,
/// the room's read called a captain's "Nobody in here is arguing that,
/// Coach" a push back).
pub fn hears_first(w: &World, id: u32, vc: &mut VoiceCard, first: Them) {
    let Some(s) = w.folk.scenes.iter().find(|s| s.id == id) else { return };
    vc.so_far = so_far(s);
    let him = person(w, first);
    if !vc.may_name.iter().any(|t| t.text == him) {
        vc.may_name.push(Tagged { tag: "first".into(), text: him });
    }
}

/// The man who answers a line: the man across, or in a room the man the
/// game picked to answer it (group talks, item 5).
pub fn answering(room: &Room, t: &Turn) -> Option<Them> {
    if crowd::plays(room) { t.speaker.map(|x| x.0).or_else(|| talk::across(room)) } else { talk::across(room) }
}
