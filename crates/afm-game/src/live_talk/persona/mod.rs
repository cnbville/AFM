//! Live talks v3's cards and the ear's JSON (`docs/design/live-talks-persona.md`,
//! sections 3.7, 5 and 14): the game side of the contract whose world side
//! is `afm_engine::world::folk::persona`. Types, trait stubs and fakes only;
//! lane N4 fills them.
//!
//! Two calls a line. The ear gets an `EarCard` (his real items tagged c1,
//! c2..., the people p1, p2..., the measures m1, m2..., and your line) and
//! answers an `EarReply` in tags. `Resolve` turns the tags back into the
//! game's own people and items through `EarKeys`, which never leave the
//! game, giving the engine's `Reading`. The game resolves it into a `Turn`.
//! The voice gets a `VoiceCard` filled from the turn and answers as him;
//! his words pass `filter::check` before they reach the screen.
//!
//! Both cards follow `card.rs`'s rule: a whitelist of words a seat may see,
//! with no field for potential, true ratings, hidden numbers or the depth
//! chart. They reuse `card::Tagged` and `card::Spoken`. A call that fails
//! is `afm_ai::Failure`, and the talk plays on as the fallbacks in
//! `say/mod.rs` already do.

use afm_ai::Failure;
use afm_engine::positions::Position;
use afm_engine::world::folk::persona::Them;
use afm_engine::world::folk::persona::ear::{ActKind, How, Item, Reading};
use afm_engine::world::folk::persona::knows::Topic;
use afm_engine::world::folk::persona::terms::{DealKind, Give, PickIf};
use afm_engine::world::folk::usage::{self, Usage};

use super::card::{Spoken, Tagged};

pub mod actions;
pub mod calls;
pub mod cards;
pub mod ear;
pub mod gameday;
pub mod group;
pub mod staff;
pub mod table;
pub mod talk;
pub mod view;
pub mod voice;

/// What the ear is given: everything as words and tags.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EarCard {
    /// The meeting: what, where, when, at what level, by what channel.
    pub setting: String,
    /// The time of year on his team's calendar and the next dates
    /// (`talk::year::words`).
    pub year: String,
    /// The seasons "this season" and "next season" name today, by year
    /// (`promise::seasons_named`; the bug of 2026-12-12: on 1 January "this
    /// year" is the coming season and "next year" the one after).
    pub seasons: String,
    /// You.
    pub coach: String,
    /// How you talk, as they know you (ear purpose item 2,
    /// `cards::coach_style`).
    pub coach_style: String,
    /// The man across: name, role, class year.
    pub them: String,
    /// How the seasons the talk may argue from stand (`cards::numbers`):
    /// the ear can't know by itself whether 17 points a game is good.
    pub numbers: Vec<String>,
    /// Everyone in the room and why, tagged p1, p2... (the man across is
    /// p1), and anyone else your line may name.
    pub people: Vec<Tagged>,
    /// His real items your words can touch, tagged c1, c2...: his wants,
    /// his worries from the fact sheet, his pride, your promises to him,
    /// his friends, what he told you before. A hit must name one.
    pub items: Vec<Tagged>,
    /// The measures a term can be judged on (`usage::MEASURES`), tagged
    /// m1, m2... (cached with the rules). The ear's term shape is
    /// `EarTerm`, the usage reader's labels (`say::usage_schema`).
    pub measures: Vec<Tagged>,
    /// His ask or counter on the table, in words.
    pub on_table: Vec<String>,
    /// What this talk has settled so far (talk replies item 11).
    pub settled: Vec<String>,
    /// The game's actions that fit each player in the room today, with
    /// their values (talk replies item 13, `actions::card_lines`).
    pub actions: Vec<String>,
    /// The answers this meeting waits on, with their tags
    /// (`actions::call_lines`).
    pub calls: Vec<String>,
    /// They can't be taken back, so a line that leaves it open decides
    /// nothing (`your_call::careful`).
    pub careful: bool,
    pub so_far: Vec<Spoken>,
    /// Your line, quoted (`card::quoted`).
    pub line: String,
}

/// The ear's tags and what they stand for. Never sent.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EarKeys {
    pub people: Vec<(String, Them)>,
    pub items: Vec<(String, Item)>,
    /// A measure's tag and its key in `usage::MEASURES`.
    pub measures: Vec<(String, String)>,
}

/// One act as the ear reads it.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct EarAct {
    pub act: ActKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub topic: Option<Topic>,
    /// The person it's about, by tag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub about: Option<String>,
    /// Who a request is put to, by tag, when it isn't the man across (ear
    /// audit item 4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub of: Option<String>,
    /// A claim's kind (`claims::truth::CLAIM_KINDS`) and value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub claim: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub value: String,
    /// The want a claim is said to answer, by its item tag (talk arguments
    /// item 1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speaks_to: Option<String>,
    /// An offer's kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deal: Option<DealKind>,
    /// A request, a decision, a show or an invitation, by its name in the
    /// schema.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub what: String,
    /// By when (a promise's date, a goal every year).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub when: String,
    /// A deadline's date, YYYY-MM-DD.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub date: String,
    /// The words of the act, short.
    #[serde(default)]
    pub words: String,
    /// An offer's or a promise's things, and how you'll use him (lane N3).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gives: Vec<EarGive>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub terms: Vec<EarTerm>,
    /// A promise none of the kinds names, on one fact the world keeps
    /// (what "fact", custom promises lane PW2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fact: Option<EarFact>,
}

/// A promise on one fact as the ear reads it (custom promises lane PW2,
/// `parts::heard`): the fact's key, its argument, the mark and number, the
/// seasons it covers, his side, in writing, and what was promised when the
/// world keeps no fact for it.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct EarFact {
    pub key: String,
    pub arg: String,
    /// "is", "at_least" or "at_most".
    pub mark: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<f32>,
    pub times: bool,
    pub seasons: u8,
    /// "clean", "eligible" or "none".
    pub side: String,
    pub written: bool,
    pub missing: String,
}

/// A usage term as the ear reads it: the usage reader's labels
/// (`say::usage_schema`), the measure by its tag (m1...) or its key.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct EarTerm {
    pub measure: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<f32>,
    /// "game", "share" or "none".
    pub per: String,
    pub most: bool,
    pub spot: String,
    pub down: u8,
    pub inside: u8,
    pub far: u8,
    pub package: String,
    pub look: String,
    /// Judged on his whole season (lane N2's season terms): an incentive's,
    /// an NIL clause's or a pick's condition.
    pub season: bool,
}

/// The measure keys the ear may name: the usage measures, then lane N2's
/// season-only keys (stat lines, honors, ranks, starts, wins...).
pub fn measure_keys() -> Vec<&'static str> {
    use afm_engine::world::folk::terms;
    let mut v: Vec<&str> = usage::MEASURES.iter().map(|m| m.key).collect();
    let more = terms::LINES
        .iter()
        .map(|l| l.key)
        .chain(terms::HONORS.iter().map(|h| h.0))
        .chain(terms::RANKS.iter().map(|r| r.0))
        .chain(terms::SEASON_KEYS.iter().map(|k| k.0));
    for k in more {
        if !v.contains(&k) {
            v.push(k);
        }
    }
    v.push("none");
    v
}

impl EarTerm {
    /// The term the game can hold you to for a man at `pos`
    /// (`usage::read`): None when the measure doesn't fit his spot, isn't
    /// one the game keeps, or is the other team's call.
    pub fn usage(&self, pos: Position, keys: &EarKeys) -> Option<Usage> {
        let key = keys.measures.iter().find(|m| m.0 == self.measure).map_or(self.measure.as_str(), |m| m.1.as_str());
        if key == "none" {
            return None;
        }
        if self.season {
            return afm_engine::world::folk::terms::read(Some(pos), key, self.number, self.most);
        }
        if usage::SHOWN.contains(&key) {
            return None;
        }
        let share = match self.per.as_str() {
            "game" => Some(false),
            "share" => Some(true),
            _ => None,
        };
        let pkg = crate::live_talk::say::PACKAGES.iter().find(|x| x.0 == self.package).map_or(0, |x| x.1);
        let look = crate::live_talk::say::LOOKS.iter().find(|x| x.0 == self.look).map_or(0, |x| x.1);
        let spot = if self.spot.is_empty() { "any" } else { self.spot.as_str() };
        usage::read(pos, key, self.number, share, self.most, spot, self.down, self.inside, self.far, pkg, look)
    }
}

/// The things a deal can hold (`terms::Give`), by their keys in the ear's
/// schema.
pub const GIVE_KEYS: [&str; 35] = [
    "scholarship",
    "scholarship_for",
    "money",
    "years",
    "guaranteed",
    "start",
    "role",
    "place",
    "position",
    "no_redshirt",
    "jersey",
    "early_enrol",
    "time_away",
    "tutor",
    "staff_job",
    "council",
    "stay",
    "pick",
    "favour",
    "outside",
    // Lane N5b, negotiating.
    "bonus",
    "incentives",
    "void_years",
    "no_trade",
    "player",
    "their_pick",
    "draft",
    "if_games",
    "if_starts",
    "if_pro_bowl",
    "if_snaps",
    "revenue_share",
    "title",
    "play_calling",
    // Negotiation item 4: "take less and I'll sign you help".
    "help",
];

/// One thing in a deal as the ear reads it: its key, the number you said,
/// and the person it's for by tag (a brother's scholarship).
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct EarGive {
    pub give: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub who: Option<String>,
}

impl EarGive {
    /// The game's give, with the person resolved through the keys; None
    /// for a key the schema doesn't hold, or a number it needs and lacks.
    pub fn give(&self, keys: &EarKeys) -> Option<Give> {
        let n = self.number;
        let small = |x: f64| x.round().clamp(0.0, 99.0) as u8;
        let who = self.who.as_ref().and_then(|t| keys.people.iter().find(|p| &p.0 == t)).and_then(|p| match p.1 {
            Them::Player(id) => Some(id),
            _ => None,
        });
        Some(match self.give.as_str() {
            "scholarship" => Give::Scholarship(None),
            "scholarship_for" => Give::Scholarship(Some(who?)),
            "money" => Give::Money(n?.max(0.0)),
            "years" => Give::Years(small(n?).clamp(1, 7)),
            "guaranteed" => Give::Guaranteed(n?.max(0.0)),
            "start" => Give::Role(0),
            "role" => Give::Role(1),
            "place" => Give::Role(2),
            "position" => Give::Position(small(n?)),
            "no_redshirt" => Give::NoRedshirt,
            "jersey" => Give::Jersey(small(n?)),
            "early_enrol" => Give::EarlyEnrol,
            "time_away" => Give::TimeAway,
            "tutor" => Give::Tutor,
            "staff_job" => Give::StaffJob(None),
            "council" => Give::Council,
            "stay" => Give::Stay,
            "pick" => Give::Pick(small(n?).clamp(1, 7)),
            "favour" => Give::Favour,
            "outside" => Give::Outside(n.unwrap_or(0.0).max(0.0)),
            "bonus" => Give::Bonus(n?.max(0.0)),
            "incentives" => Give::Incentives(n?.max(0.0)),
            "void_years" => Give::VoidYears(small(n?).min(4)),
            "no_trade" => Give::NoTrade,
            "player" => Give::Player(who?),
            "their_pick" => Give::TheirPick(small(n?).clamp(1, 7)),
            "draft" => Give::Draft(n?.round() as i32),
            "if_games" => Give::PickIf(PickIf::Games(small(n?))),
            "if_starts" => Give::PickIf(PickIf::Starts(small(n?))),
            "if_pro_bowl" => Give::PickIf(PickIf::ProBowl),
            "if_snaps" => Give::PickIf(PickIf::Snaps(small(n?).clamp(1, 99))),
            "revenue_share" => Give::RevenueShare(n?.max(0.0)),
            "title" => Give::Title,
            "play_calling" => Give::Calling,
            "help" => Give::Help(n.map_or(afm_engine::world::folk::persona::terms::HELP_ANY, small)),
            _ => return None,
        })
    }
}

/// One hit as the ear reads it: an item's tag, how, and on whom (a
/// person's tag; none is the man across).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct EarHit {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<String>,
    pub item: String,
    pub how: How,
}

/// The ear's answer, as its JSON schema shapes it.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct EarReply {
    pub acts: Vec<EarAct>,
    pub hits: Vec<EarHit>,
    pub dodged: bool,
    pub not_talk: bool,
    /// How the coach said it (coach voice, section 1): five words, one a
    /// dial. None from an answer without it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manner: Option<EarManner>,
    /// The line is meant to get a laugh (group meetings GM1). False from
    /// an answer without it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub joke: bool,
    /// Where the line takes the talk (talk direction lane TD3, item 1). None
    /// from an answer without it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub direction: Option<EarDirection>,
    /// What the line is for (the ear reads a line's purpose, item 1): a
    /// key of `purpose::Purpose`, empty from an answer without it.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub purpose: String,
    /// The answer the line gives to what the meeting waits on, its tag and
    /// words (`ear::request_waiting`). Empty for none and in every talk
    /// that waits on nothing.
    /// In a meeting whose answers can't be taken back it names every answer
    /// the line could mean, with a question mark after a tag he only hints
    /// at (`ear::request_careful`: "a1, a4", "a4?").
    #[serde(skip_serializing_if = "String::is_empty")]
    pub meeting_answer: String,
}

/// The ear's read of where the line takes the talk: each a subject's word
/// (`talk::direction::Subject::key`), "none" or empty for none.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct EarDirection {
    pub now: String,
    pub later: Vec<String>,
    pub closed: Vec<String>,
}

/// The ear's five words on the coach's manner (`persona::manner`'s
/// `HEAT`, `LANGUAGE`, `AIM`, `CARE` and `SAY`).
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct EarManner {
    pub heat: String,
    pub language: String,
    pub aim: String,
    pub care: String,
    pub say: String,
}

/// What the voice is given (3.7): who he is as behaviour, where, and what
/// the game released this turn. Words only.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VoiceCard {
    /// The meeting, the place and the channel (the setting changes how he
    /// talks).
    pub setting: String,
    /// The time of year on his team's calendar and the next dates
    /// (`talk::year::words`): out of season there is no game to see
    /// anything in.
    pub year: String,
    pub coach: String,
    /// Him: name, role, class year.
    pub them: String,
    /// Whom he answers for when he isn't the man across (talk arguments
    /// item 6, lane WA2): "Andreas Jones, your son, whom the coach is
    /// recruiting" on his mother's card. Empty when he speaks for himself.
    pub speaks_for: String,
    /// The one who answers in their own words (`pronoun::of`): the card's
    /// lines about them say "she" of a woman, so its rules do too.
    pub pro: afm_engine::world::pronoun::Pro,
    /// Your coach's words (`pronoun::you`): the card's lines about the
    /// coach.
    pub coach_pro: afm_engine::world::pronoun::Pro,
    /// His age, schooling and where he's from, his family's money.
    pub background: String,
    /// His personality as behaviour, in bands ("proud, needs to hear he
    /// matters", "hot-headed", "a pro").
    pub personality: Vec<String>,
    /// His mood, in words.
    pub mood: String,
    /// His football: his Football IQ in words and his years in the game
    /// (section 9).
    pub football: String,
    /// How he sees his own game (`talk::own_game`, talk audit 2026-11-27):
    /// what he knows he does well and what he knows he doesn't. A coach's
    /// word about his play is judged by it.
    pub own_game: Vec<String>,
    /// How a coach sees his own coaching (`talk::own_coaching`, talk
    /// direction lane TD6): his best and his least, the weak spot he names
    /// when asked, what the job he's up for would be new to him in. Your
    /// word about his coaching is judged by it.
    pub own_coaching: Vec<String>,
    /// How long he's known you, and how it's gone.
    pub known_you: String,
    /// Where he stands (`talk::standing`): the facts of his own situation he
    /// knows without being told (eligibility, the draft, his deal, his job).
    pub standing: Vec<String>,
    /// What the talk is to him (`talk::stakes`): who you are to him, what
    /// rides on it, what he wants from it, what he can point to.
    pub stakes: Vec<String>,
    /// His hand in this talk (`talk::leverage`, leverage lane LV1): what
    /// rides on it and who decides, his record against the bar, what he has
    /// going for him and against him, and how a man with that hand carries
    /// himself. Empty for a kind the read doesn't cover yet.
    pub leverage: Vec<String>,
    /// Who leads this talk and the power between you (`talk::lead`, talk
    /// direction lane TD1): who asked for it, his part of it, and how a
    /// man with that much power speaks. Empty for a room or a meeting the
    /// read doesn't cover.
    pub lead: Vec<String>,
    /// Where the coach has taken the talk (`talk::direction`, talk direction
    /// lane TD3, item 2): the subject now, what waits, what's closed.
    pub direction: Vec<String>,
    /// The respect he carries toward you as the head coach
    /// (`talk::leverage::respect_words`, Cain 2026-12-10): natural and
    /// organic, cold only when the relationship has gone bad.
    pub respect: String,
    /// Who else is in the room and how they sit.
    pub room: Vec<String>,
    /// He'd swear, in this setting.
    pub swears: bool,
    /// A hard topic (a death in his family, an arrest): voiced with care.
    pub care: bool,
    /// The people and teams of this talk he may name, beside everyone else
    /// on his card.
    pub may_name: Vec<Tagged>,
    /// What the game released this turn (`ear::Say::released`).
    pub released: Vec<String>,
    /// What he could tell of his life this turn, his to pick from (talk
    /// direction lane TD5, `ear::Say::could`), numbered from 1 on the card.
    pub could: Vec<String>,
    /// About how many of them he'd tell at once (`ear::Say::most`).
    pub could_most: u8,
    /// What a staff man knows of the players the line named, off his own
    /// staff's books (NIL item 3, `ear::Say::on_hand`): his to speak to
    /// when it bears on the line, never to recite.
    pub on_hand: Vec<String>,
    /// Your NFL club's draft picks as he knows them (`club::books`): what it
    /// holds, where the rest went, the ways back open today. Empty for
    /// anyone whose business they aren't.
    pub club_picks: Vec<String>,
    /// This line is on those picks (`ear::Say::on_picks`).
    pub on_picks: bool,
    /// He works for a pro club, never a "program".
    pub pro_club: bool,
    /// This line ends the talk on its time (`cards::ending`): his answer,
    /// then his goodbye. Empty while the talk goes on.
    pub ending: String,
    /// What the coach just did, for him to react to (`ear::Say::heard`).
    pub heard: Vec<String>,
    /// His stance on a hard topic, in words.
    pub stance: String,
    /// The tell your read caught.
    pub tell: String,
    /// The line asked him something (`ear::Say::question`): he answers it,
    /// straight.
    pub question: bool,
    /// Everything he knows that a question could be about (`brief::of`, Cain
    /// 2027-01-02): his answers and his picks come from it.
    pub brief: Vec<String>,
    /// His counter and his own asks, in words.
    pub asks: Vec<String>,
    /// Who asks them this line when it isn't him (his parents doing the
    /// talking): they ask for him.
    pub asked_by: String,
    /// His asks from earlier lines of this talk: never asked again.
    pub asked_before: Vec<String>,
    /// His last line raised an ask, which he may press once on this one.
    pub pressing: bool,
    /// How hot it is, in words, and what he does about it.
    pub heat: String,
    /// How he took the coach's manner on this line (coach voice, section 7):
    /// he answers in kind.
    pub manner: String,
    /// How the coach comes across to him, by what he has seen and heard
    /// (coach voice, section 2): the words for the coach's read.
    pub coach_read: String,
    /// His colour notebook (`memory::Colour`): details he said before.
    pub notebook: Vec<String>,
    /// His life away from football (personal talk, `home.rs`): the surface
    /// he'd share with anyone, and anything deeper he has told you.
    pub life: Vec<String>,
    /// What he has told you about his life before.
    pub told_coach: Vec<String>,
    /// What you have told him about your own life.
    pub coach_told: Vec<String>,
    /// What he knows of your life from your profile.
    pub coach_life: Vec<String>,
    /// How the line landed with him, in his terms (talk replies item 1).
    pub landed: String,
    /// How he feels about what the coach said, while it lasts (talk
    /// direction item 8, lane TD4): the feeling, what it's about, how much
    /// it surprised him and how much of it shows.
    pub felt: String,
    /// How he weighs what the line argued and promised (talk arguments
    /// item 5): each verdict with its reason, the jab beside it and what is
    /// still open for him, for the voice to say in its own words.
    pub weighed: Vec<String>,
    /// His own way of talking (talk replies item 8, `persona::speech`).
    pub habits: Vec<String>,
    /// How his own lines so far began: no reusing one (item 8).
    pub openers: Vec<String>,
    /// What this talk has settled so far (item 11).
    pub settled: Vec<String>,
    pub so_far: Vec<Spoken>,
    /// Your line, quoted.
    pub line: String,
}

/// The ear (lane N4). The real one runs through `tickets.rs` beside the
/// game; no call runs inside a command.
pub trait Ear {
    fn read(&self, card: &EarCard) -> Result<EarReply, Failure>;
}

/// Tags back to the game's people and items (lane N4). A tag the card
/// didn't hold drops the act or the hit (section 14: no invented facts).
pub trait Resolve {
    fn resolve(&self, reply: &EarReply, keys: &EarKeys) -> Reading;
}

/// The voice (lane N4): his reply, before `filter::check`.
pub trait Voice {
    fn say(&self, card: &VoiceCard) -> Result<String, Failure>;
}

/// A fake ear: hands back its reply, or fails.
#[derive(Clone, Debug, Default)]
pub struct FakeEar(pub Option<EarReply>);

impl Ear for FakeEar {
    fn read(&self, _: &EarCard) -> Result<EarReply, Failure> {
        self.0.clone().ok_or(Failure::NoKey)
    }
}

/// A fake resolver: hands back its reading.
#[derive(Clone, Debug, Default)]
pub struct FakeResolve(pub Reading);

impl Resolve for FakeResolve {
    fn resolve(&self, _: &EarReply, _: &EarKeys) -> Reading {
        self.0.clone()
    }
}

/// A fake voice: hands back its line, or fails.
#[derive(Clone, Debug, Default)]
pub struct FakeVoice(pub Option<String>);

impl Voice for FakeVoice {
    fn say(&self, _: &VoiceCard) -> Result<String, Failure> {
        self.0.clone().ok_or(Failure::NoKey)
    }
}

#[cfg(test)]
mod tests;
