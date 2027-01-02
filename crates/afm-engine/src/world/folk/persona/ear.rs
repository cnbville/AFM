//! The ear's reading and the game's turn (sections 5.1 to 5.4).
//!
//! Two calls a line (agreed 2026-11-14): the ear reads your line, the game
//! decides, the voice answers as him. The ear's `Reading` is everything the
//! game acts on: the acts in your line (a fixed list, because the game must
//! do something with each; what's inside each is open) and the hits (which
//! of his real things your words touched, and how). Every hit names an item
//! on his card (`Item`): a hit that names nothing real counts for nothing.
//! The reading is saved with the talk (`memory::Line`), so a reload plays
//! the same world.
//!
//! The game's `Turn` (5.3) resolves every act and hit: what he says back,
//! his counter and his own asks, the heat, whether he ends the talk. The
//! voice says only what's on it. Lane N4 fills `Resolving`.

use super::Them;
use super::knows::{Told, Topic};
use super::memory::HisLie;
use super::room::Seat;
use super::terms::{Counter, Decision, Offer, Request, Weighed};
use super::wants::{Boil, Heat, Patience, Ran, Want, Willing};
use crate::calendar::Date;
use crate::world::World;
use crate::world::folk::claims::{Stated, Truth};
use crate::world::folk::talk_points::Stance;

/// The kinds of act (5.1), without what's inside: the ear's schema lists
/// these, so its cache holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActKind {
    Question,
    Claim,
    Offer,
    Promise,
    Request,
    Decision,
    Threat,
    Deadline,
    Apology,
    Confide,
    KeepQuiet,
    Invite,
    BringIn,
    AskToLeave,
    Show,
    Answer,
    End,
    /// Your word on his future (the four words of `folk::future`).
    Future,
    /// A change to a promise you made him.
    Amend,
    /// A commitment to someone you answer to: a goal (`folk::commit`).
    Commit,
    /// You tell him something about your own life away from football
    /// (personal talk, item 6).
    Opens,
    /// A hello, "nice to meet you", "how you doing", welcome: the small
    /// talk people open with (personal talk, first meetings).
    Greet,
    /// You won't make him a promise you can't keep (talk arguments item 8).
    Decline,
    /// One of the game's own actions, said in the talk (talk replies item
    /// 13): a project, a focus, a depth chart spot, a move a screen makes.
    /// The game's side reads and runs it (`afm-game`, `persona::actions`);
    /// it never reaches the turn as an `Act`.
    Do,
    /// What you mean to do with the team or with his work, said as a plan,
    /// not a commitment to what he'll get (talk direction item 15).
    Plan,
}

/// What you can show (5.1): only real things.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Show {
    /// Film of him, of your scheme, of a player like him.
    Film,
    /// Numbers: his, your team's, your alumni's.
    Numbers,
    /// The facility.
    Facility,
    /// Your alumni at his spot (`claims::Alumni`).
    Alumni,
}

/// An invitation (5.1), by the calendar's rules.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Invite {
    Visit,
    Dinner,
    /// A meeting with someone.
    Meet(Them),
}

/// How you answer his ask or counter.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Reply {
    Accept,
    Counter(Offer),
    Refuse,
}

/// One act in your line, with what's inside it, resolved to the game's own
/// people and items by the card's keys.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Act {
    /// A question: what he knows and what he'll say (3.1, 3.2).
    Question {
        topic: Topic,
        about: Option<Them>,
        words: String,
    },
    /// A claim: checked against the world (lanes 3, 9 and 10's fact checks).
    Claim(Stated),
    /// An offer: valued against his best option (11).
    Offer(Offer),
    /// A promise: logged with its terms through P1, his belief decided.
    Promise {
        words: String,
        /// How you'll use him, when your words name a measure.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        terms: Vec<crate::world::folk::usage::Usage>,
    },
    /// A request: whether he'll do it, then the game runs it (8.3).
    Request(Request),
    /// Telling him a decision: run once you confirm (question 4).
    Decision(Decision),
    /// A threat or an ultimatum: weighed by your leverage and his temper.
    Threat {
        ultimatum: bool,
        words: String,
    },
    /// A deadline on an offer.
    Deadline(Date),
    /// An apology: repairs trust by how real it is (you keep the next one).
    Apology {
        for_promise: Option<u32>,
        words: String,
    },
    /// You tell him something private.
    Confide(String),
    /// Asking him to keep quiet.
    KeepQuiet(Option<Them>),
    Invite(Invite),
    /// Bringing someone in, or asking someone to leave (5.6).
    BringIn(Them),
    AskToLeave(Them),
    Show(Show),
    /// Answering his ask.
    Answer(Reply),
    End,
    /// Your word on his future (playtest bug 15, `folk::future`): a role
    /// backed by a strength of his you named (`strength`, a key of
    /// `future::STRENGTHS`, empty for none), or one of the three ways to
    /// tell him to go.
    Future {
        word: crate::world::folk::future::Word,
        #[serde(default, skip_serializing_if = "String::is_empty")]
        strength: String,
    },
    /// A change to a promise you made him (the promises design, sections
    /// 5 and 6).
    Amend(Amend),
    /// A commitment to someone you answer to: a goal he can hold you to
    /// (`folk::commit`).
    Commit(crate::world::folk::commit::Commitment),
    /// You tell him something about your own life away from football:
    /// where you grew up, your family, your own story (personal talk, item
    /// 6), in a few words.
    Opens(String),
    /// A hello or a little small talk before anything else: never a dodge
    /// of his question (personal talk, first meetings).
    Greet,
    /// You won't make him a promise you can't keep (talk arguments item 8):
    /// the kind you won't promise in the promise act's words (`start`,
    /// `role`, `early_chance`...), empty when you named none. The game
    /// judges whether you could have backed it (`talk::honest`).
    Decline(String),
    /// What you mean to do with the team or with his work (the scheme, his
    /// training, a job you want him to take on), in a few words (talk
    /// direction item 15). He keeps it as what you told him and expects
    /// it, but it is never judged as a promise: real players hold a coach
    /// to what he said they'd get, not to his plans.
    Plan(String),
}

/// How a line changes a promise you made him.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AmendHow {
    /// "Forget I said it."
    TakeBack,
    /// A later date.
    Later,
    /// A condition on it.
    Condition,
    /// The real reason it hasn't happened.
    Reason,
    /// Putting it in writing.
    Writing,
}

/// A change to a promise: which one (P1's index; none for the latest open
/// one), how, and what the line named for it.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Amend {
    #[serde(default)]
    pub promise: Option<u32>,
    pub how: AmendHow,
    /// The new date, in the promise reader's words (`midseason`,
    /// `next_season`), empty for none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub by: String,
    /// The condition's kind (lane 9's list), empty for none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub condition: String,
    /// A stat bar you named.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bar: Option<f32>,
}

impl Act {
    pub fn kind(&self) -> ActKind {
        match self {
            Act::Question { .. } => ActKind::Question,
            Act::Claim(_) => ActKind::Claim,
            Act::Offer(_) => ActKind::Offer,
            Act::Promise { .. } => ActKind::Promise,
            Act::Commit(_) => ActKind::Commit,
            Act::Request(_) => ActKind::Request,
            Act::Decision(_) => ActKind::Decision,
            Act::Threat { .. } => ActKind::Threat,
            Act::Deadline(_) => ActKind::Deadline,
            Act::Apology { .. } => ActKind::Apology,
            Act::Confide(_) => ActKind::Confide,
            Act::KeepQuiet(_) => ActKind::KeepQuiet,
            Act::Invite(_) => ActKind::Invite,
            Act::BringIn(_) => ActKind::BringIn,
            Act::AskToLeave(_) => ActKind::AskToLeave,
            Act::Show(_) => ActKind::Show,
            Act::Answer(_) => ActKind::Answer,
            Act::End => ActKind::End,
            Act::Future { .. } => ActKind::Future,
            Act::Amend(_) => ActKind::Amend,
            Act::Opens(_) => ActKind::Opens,
            Act::Greet => ActKind::Greet,
            Act::Decline(_) => ActKind::Decline,
            Act::Plan(_) => ActKind::Plan,
        }
    }
}

/// A real thing on his card a hit can touch (5.2).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Item {
    /// One of his wants (`wants::WantKind`'s place in his list).
    Want(u8),
    /// A worry: a point on his fact sheet by its key (`claims::Kind::key`).
    Point(String),
    /// His pride.
    Pride,
    /// A promise you made him (P1's index in `Folk.promises`).
    Promise(u32),
    /// A friend or a teammate.
    Friend(u32),
    /// His family.
    Family,
    /// Something he told you before.
    HisWord,
    /// His life away from football, and what he has told you of it
    /// (personal talk): a kind question, you remembering, you opening up.
    Life,
    /// The team as a whole: a line to the room in a group talk (lane N5d),
    /// heard by each man as one of the room.
    Room,
    /// One of the room's groups (`crowd::Bloc`, by its code): a line to the
    /// starters, the defense, the receivers, heard by each man in it as one
    /// of them (group talks, item 1).
    Group(u8),
    /// How you said it (coach voice): your manner's own hit on each man,
    /// never one of his things. It makes no line touch him and "Heard as"
    /// never lists it; it counts in how a line that did touch him went over
    /// (Cain 2026-11-18: "First time meeting, nice to meet you" was heard
    /// as "respected on his pride").
    Manner,
}

/// How your words landed on it (5.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum How {
    Reassured,
    Respected,
    Stung,
    Insulted,
    Doubted,
    Flattered,
    Threatened,
    /// You staked yourself on him, said straight ("you're my guy, you're
    /// going to break records for us"): a commitment he weighs by how much
    /// he believes you (agreed 2026-11-15; `talk::hits::stake_belief`).
    Staked,
    /// A fair challenge: a doubt or a sting on his work, or his job named
    /// as on the line, that his own numbers back (leverage lane LV1,
    /// `talk::leverage::judge`). Set by the game, never by the ear: it costs
    /// no trust, and it hits home.
    Pressed,
    /// Straight with him: a hard truth about your own program or his place
    /// in it, on a want of his, that the world backs (talk arguments item
    /// 8, `talk::honest`). Set by the game, never by the ear: it is the
    /// chip's "be straight", no pull and no trust lost.
    Straight,
    // What a line is for, landing on him (the ear reads a line's purpose,
    // items 4 to 15, `purpose::recast`). Set by the game from the line's
    // purpose, never by the ear: the ear's sting or doubt on a line said
    // to rally, dare, challenge, set the bar, level or tease becomes the
    // purpose's own landing, sized by his makeup (`hits::base`).
    /// A call to something better: a bad past used to fire the room up
    /// ("watching that 2-10 made me sick"), or the outside's doubt turned
    /// into fuel ("nobody thinks we can win six. Good."). A lift.
    Rallied,
    /// A dare ("maybe some of you aren't tough enough; we'll find out"):
    /// a competitor rises to it, a shaky or proud man sinks.
    Dared,
    /// A challenge said with belief ("I know you're better than that, I
    /// expect more"): most players take it well from their head coach.
    Believed,
    /// The bar set ("that's not good enough, not here"): expected from a
    /// head coach and accepted by most.
    Standard,
    /// Honest gloom ("this roster isn't ready, it could be a long year"):
    /// candor earns a little trust, belief dips a little, and a competitor
    /// takes it as a dare.
    Candid,
    /// Banter at his expense ("nice haircut, did your little brother do
    /// it?"): it lands by your bond and his makeup.
    Teased,
}

impl How {
    /// The landings a line's purpose sets (`purpose::recast`): the ear
    /// never names them.
    pub const PURPOSED: [How; 6] = [How::Rallied, How::Dared, How::Believed, How::Standard, How::Candid, How::Teased];

    /// Said to lift him (a rally, belief, the bar): warm words wherever
    /// the game asks whether a line was warm, though each man sizes it.
    pub fn lifting(self) -> bool {
        matches!(self, How::Rallied | How::Believed | How::Standard)
    }

    /// A hard word said to lift him: a rally, a dare, belief with a
    /// demand, the bar set, or honest gloom.
    pub fn driving(self) -> bool {
        matches!(self, How::Rallied | How::Dared | How::Believed | How::Standard | How::Candid)
    }
}

/// One hit: which real item, how, and on whom in the room.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Hit {
    pub on: Them,
    pub item: Item,
    pub how: How,
}

/// The ear's reading of one line, resolved and saved.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Reading {
    pub acts: Vec<Act>,
    pub hits: Vec<Hit>,
    /// You dodged his question (5.4): a hit of its own.
    pub dodged: bool,
    /// The line isn't a person talking (section 14): it does nothing.
    pub not_talk: bool,
    /// How you said it (coach voice, section 1): none from a reading saved
    /// before it, or when the ear gave none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub manner: Option<super::manner::Manner>,
    /// The ear read a goodbye in your line, and the game took the end out
    /// to ask you first ("Do you want to continue?"): the line still made
    /// an act, so it is never a greeting (`Turn::greeting`).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub wrapped: bool,
    /// Asks you put to someone else in the room than the man across, by
    /// name ("Gil, find out what his old coach thinks of him", to your
    /// scout in a prospect's interview): who is asked, and what. The game
    /// weighs, runs and answers each on that man (ear audit item 4); one
    /// who isn't in the room is asked nothing.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub asks_of: Vec<(Them, Request)>,
    /// The line is meant to get a laugh (group meetings GM1: a room laughs
    /// or groans, `crowd::sounds`).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub joke: bool,
    /// Where your line takes the talk (talk direction lane TD3, item 1):
    /// what to talk about now, what waits for later, what's closed. Beside
    /// the acts, since "tell me about you before the technical stuff" asks
    /// a question and sets the talk's course at once.
    #[serde(skip_serializing_if = "super::talk::direction::Steer::is_empty")]
    pub steer: super::talk::direction::Steer,
    /// What the line is for (the ear reads a line's purpose, item 1): to
    /// rally, dare, challenge, set the bar, level, own it, console, tease
    /// and the rest. It decides how the line's content lands, man by man
    /// (`purpose::recast`). None from a reading saved before it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub purpose: Option<super::purpose::Purpose>,
}

/// A hit as the game sized it, from how much the item weighs for him and
/// his traits, inside today's caps (section 14, question 1).
#[derive(Clone, Debug, PartialEq)]
pub struct Sized {
    pub hit: Hit,
    /// Trust and mood moved, signed.
    pub trust: f32,
    pub mood: f32,
    /// A repeat that faded (`Folk.talked`).
    pub faded: bool,
}

/// What the game asks you to confirm before it does something real
/// (question 4).
#[derive(Clone, Debug, PartialEq)]
pub enum Confirm {
    Offer(Offer),
    Decision(Decision),
    Request(Request),
    /// An ask put to someone else in the room (`Reading::asks_of`): run on
    /// that man once you confirm.
    RequestOf(Them, Request),
    /// One of the game's own actions said in the talk (talk replies item
    /// 13), run through the screen's own command once you confirm.
    Action(Action),
}

/// A screen action said in a talk (talk replies item 13): what it is, the
/// screen's command that runs it and the card's words. The game's side
/// fills it (`afm-game`, `persona::actions`) once the screen's own rule
/// says it can run.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Action {
    /// The catalogue's key ("skill_project", "redshirt"...).
    pub key: String,
    /// The man it's done to or for, a player's id (a coach's index for a
    /// coach's own action).
    pub about: Option<u32>,
    /// What the card says ("Start a release project for Lampkins?").
    pub card: String,
    /// The screen commands it runs, in order, with their arguments.
    pub steps: Vec<(String, serde_json::Value)>,
    /// Said as your word to the man across (you'll do it for him): a
    /// "Not that" leaves him your word to keep (`PromiseKind::Work`).
    pub word: Option<u8>,
}

/// One of his own asks this turn (5.4): built from his wants.
#[derive(Clone, Debug, PartialEq)]
pub struct HisAsk {
    pub why: Want,
    /// A question he asks you ("who's ahead of me at corner?").
    pub question: Option<Topic>,
    /// What he asks for, in words.
    pub asks: Vec<String>,
    /// The same as things the game can do, and how he wants to be used.
    pub gives: Vec<super::terms::Give>,
    pub terms: Vec<crate::world::folk::usage::Usage>,
}

/// How the talk ends this turn, if it does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ends {
    /// You ended it.
    You,
    /// He ended it, or the heat boiled over.
    Him(Option<Boil>),
    /// Its time ran out.
    Time,
}

/// What the voice may say this turn, in words (the voice card's fill).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Say {
    /// Everything the game released: answers, his counter and asks, his
    /// take on a decision, his report on a request.
    pub released: Vec<String>,
    /// His stance on a hard topic (`talk_points::Stance`).
    pub stance: Option<Stance>,
    /// The tell your read caught.
    pub tell: String,
    /// He's holding something back.
    pub holding_back: bool,
    /// When he lies, the voice gets the lie, never the truth.
    pub lie: Option<String>,
    /// What the coach just did, in the man's own terms, for the voice to
    /// react to (a decision on him, what he showed him): never words the
    /// voice says as its own.
    pub heard: Vec<String>,
    /// How he weighs what the line argued and promised, in his terms (talk
    /// arguments item 5): each argument's verdict, how far it moved him and
    /// why, the jab beside it, his take on a promise and what is still open
    /// for him. The voice says it in its own words, never as stock lines.
    pub weighed: Vec<String>,
    /// What he could tell you of his life this turn, his to pick (talk
    /// direction lane TD5, item 9): the game's decisions stay in `released`;
    /// these are kept as told only once he has said them
    /// (`store::tell`), so what he leaves out stays his to tell another day.
    pub could: Vec<Could>,
    /// About how many of them he'd tell at once, by his openness
    /// (`home::how_many`): the voice's guide, and what is kept when the
    /// voice can't say which it used.
    pub most: u8,
    /// The line is on the club's draft picks, and they're his business: he
    /// answers from the picks on his card (`club::books`).
    pub on_picks: bool,
    /// What he knows of the men this line named that he can speak to if it
    /// comes up, never recite (NIL item 3, Cain 2026-12-12): a staff man's
    /// read of a player's deal off his own staff's books.
    pub on_hand: Vec<String>,
}

/// One thing he could tell you of his life (talk direction lane TD5): who
/// would tell it (his mother's life is hers, lane WA2), its kind and its
/// words.
#[derive(Clone, Debug, PartialEq)]
pub struct Could {
    pub who: Them,
    pub key: u16,
    pub words: String,
}

/// What the game made of an argument (talk arguments, items 1 to 5, lane
/// WA1): a fact said for one of his wants, checked against the world and
/// against what he knows, and weighed on that want.
#[derive(Clone, Debug, PartialEq)]
pub struct Argued {
    /// The fact as said.
    pub fact: Stated,
    /// The want it speaks to, by its place in his list.
    pub want: u8,
    pub verdict: Verdict,
    /// How far it moved him, after the line's caps.
    pub moved: Moved,
    /// Its point among the turn's hits, when it can make one.
    pub hit: Option<usize>,
    /// Said to a room of your players: how many men the point reached
    /// (none for a line to one man). "Heard as" says when it reached
    /// nobody (the ear's purpose, item 21).
    pub reached: Option<u16>,
}

/// An argument's verdict, as he can see it (talk arguments item 2). A false
/// fact he can't check yet reads `Trust`: he can't tell it from a true one,
/// and it is judged on the day he can see it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// True, and he knows it: it counts in full.
    Known,
    /// He can't check it yet: it counts by his trust in you.
    Trust,
    /// True, but your case already holds that point: nothing new.
    Made,
    /// False, and he knows it: a lie he caught, and it counts nothing.
    Caught,
}

/// How far an argument moved him (talk arguments item 5), on the landing
/// read's yardstick (`recruit::LANDED_SHARE` of your best point now).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Moved {
    #[default]
    Nothing,
    Some,
    ALot,
}

/// How a line went over with the man across, as "Heard as" says it (the
/// landing read, item 8 of the ear audit, agreed by Cain 2026-11-17):
/// worked out by the game in `turn`, before the line lands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Landing {
    /// The line touched nothing of his (a task, news about someone else,
    /// a goodbye): no landing words.
    #[default]
    Untouched,
    /// It cleared his upper bar; a recruit's point moved your case at
    /// least half of what your best point could right now.
    Landed,
    /// It moved him the right way, short of the bar.
    Little,
    /// It touched something of his and moved nothing (a repeat that
    /// faded, a point a better one already covers).
    Nothing,
    /// It moved him the wrong way, short of the lower bar.
    Cost,
    /// It went past his lower bar; a recruit's line cost his trust past
    /// the bar or cost your case.
    Missed,
    /// A recruit: the talk's exchanges for your points are spent.
    Spent,
    /// A recruit: nothing of yours backs what the line named.
    Unbacked,
    /// A recruit: a fresh point your case already holds as well or better
    /// (a stronger point in its group, or a case as full as it gets), so it
    /// adds nothing. Before, "it didn't move him" left the voice to guess
    /// why, and it made up a reason (Cain 2026-11-22: "I'm a junior, so the
    /// freshman talk doesn't fit me").
    Covered,
    /// A fair challenge his own numbers back (`How::Pressed`): he can't
    /// argue it, so he owns it (leverage lane LV1). Before, a fair question
    /// to a coordinator whose defense gave up 38 a game read "it didn't
    /// land" (Cain 2026-12-09).
    Home,
}

impl Landing {
    /// The plain words, `object` for "him" (a recruit's family can be
    /// "her" or "them"). Empty when the line touched nothing of his.
    pub fn words(self, object: &str) -> String {
        match self {
            Landing::Untouched => String::new(),
            Landing::Landed => "it landed".into(),
            Landing::Little => "it helped a little".into(),
            Landing::Nothing => format!("it didn't move {object}"),
            Landing::Cost => "it cost you a little".into(),
            Landing::Missed => "it didn't land".into(),
            Landing::Spent => "you've made your case for today".into(),
            Landing::Unbacked => "nothing of yours backs that up".into(),
            Landing::Covered => format!("your case already gave {object} that"),
            Landing::Home => "it hit home".into(),
        }
    }

    /// The tell your read catches (`talks::read_tell`'s sign): it shows
    /// only past one of his bars.
    pub fn sign(self) -> i32 {
        match self {
            Landing::Landed => 1,
            Landing::Missed => -1,
            _ => 0,
        }
    }
}

/// The game's turn (5.3).
#[derive(Clone, Debug, Default)]
pub struct Turn {
    /// A recruit told you what would get him to commit (recruit
    /// negotiation, item 5): the talk keeps the count.
    pub path_told: bool,
    /// Your offer led a recruit's list this line (item 6).
    pub led: bool,
    /// Season review points a coach gave this turn (`talk::review_page`):
    /// the talk keeps the count, so a push gives the next ones.
    pub reviewed: u8,
    /// One answer per question, in order.
    pub told: Vec<Told>,
    /// Who told you what he wants this line (a question on his wants
    /// answered, not deflected or lied about): a recruit's file takes it
    /// as the chips' "tell me what you're looking for" does.
    pub wants_told: Vec<Them>,
    /// Each claim and what checking it found.
    pub claims: Vec<(Stated, Truth)>,
    /// The claims he knew were false as you said them, by their place in
    /// `claims`: lies he caught on the spot, whatever want they argued for
    /// ("Heard as" says so even for a fact said for no want of his).
    pub caught: Vec<usize>,
    /// The claims he can't check himself, by their place in `claims`: each
    /// rests on his trust in you, and a false one is a lie he finds out
    /// about later (talk arguments lane WA5: a call you got from another
    /// school, said to your boss).
    pub unseen: Vec<usize>,
    /// Each offer and how he took it.
    pub weighed: Vec<(Offer, Weighed)>,
    /// Promises logged this turn (P1's indexes).
    pub promised: Vec<u32>,
    /// Promises the game can't hold you to, each with why in words for
    /// "Heard as" (custom promises lane PW2: "the game doesn't keep his
    /// jersey number"). Each stays a talking point.
    pub unheld: Vec<String>,
    /// Each request and his answer, and what ran.
    pub asked: Vec<(Request, Willing, Option<Ran>)>,
    /// Each ask put to someone else in the room, and that man's answer
    /// (`Reading::asks_of`).
    pub asked_of: Vec<(Them, Request, Willing)>,
    /// His own counter beyond an offer's.
    pub counter: Option<Counter>,
    pub his_asks: Vec<HisAsk>,
    pub hits: Vec<Sized>,
    /// What waits on your confirm.
    pub confirm: Vec<Confirm>,
    /// A day your line puts on a recruit's offer, once you confirm it
    /// (exploding offers).
    pub dated: Option<super::talk::dates::Dated>,
    /// Lies he told this turn, for his store.
    pub lies: Vec<HisLie>,
    /// Who answers: the man across, or someone who speaks for him.
    pub speaker: Option<(Them, Seat)>,
    pub heat: Heat,
    pub patience: Patience,
    pub ends: Option<Ends>,
    /// Minutes the line took.
    pub minutes: f32,
    pub say: Say,
    /// Your word on his future, decided (`folk::future::plan`).
    pub future: Vec<crate::world::folk::future::Plan>,
    /// Promises your line changes: (P1's index, the answer it is, a stat
    /// bar you named), made real through `talks::rework`.
    pub reworked: Vec<(u32, crate::world::folk::talks::PAct, Option<f32>)>,
    /// You didn't answer the question his last line asked (5.4).
    pub dodged: bool,
    /// Your line pushed your own business past the lead of a man who leads
    /// the talk and holds more of the power (talk direction lane TD1, item
    /// 4): a little trust, once a talk (`lead::PAST_LEAD`).
    pub past_lead: bool,
    /// He said his first words, held while you led the talk in, on this
    /// line (talk direction lane TD1, `Scene::held`).
    pub held: bool,
    /// The talk's direction after this line (talk direction lane TD3, item
    /// 2): the store keeps it, the card says it.
    pub direction: super::talk::direction::Kept,
    /// Where this line took the talk, as the ear read it ("Heard as").
    pub steered: super::talk::direction::Steer,
    /// The first line only said hello before his question: no act and
    /// nothing of anyone's touched. His question waits for the next line
    /// (`store::Open::greeted`).
    pub greeting: bool,
    /// You closed the talk with a goodbye (`Reading::wrapped`): he answers
    /// it with his own and opens nothing new, whether or not you then
    /// carry on.
    pub closing: bool,
    /// Each commitment and how he took it (`folk::commit`).
    pub committed: Vec<(crate::world::folk::commit::Commitment, crate::world::folk::commit::Took)>,
    /// How each man in the room took your manner (coach voice), sized.
    pub manner: Vec<(Them, super::manner::Took)>,
    /// Something personal landed this line (item 8).
    pub personal: bool,
    /// He went short on his troubles, asked too soon.
    pub closed: bool,
    /// A line to a room (`crowd`): who answered and how, who answers after,
    /// who held back, who walked out.
    pub crowd: Option<super::crowd::Turned>,
    /// Your staff's notes under his line, never his words (a recruit firm
    /// with another school: what might unsettle him).
    pub notes: Vec<String>,
    /// The stat points made in a money talk and what his season says of
    /// each (negotiation item 3a), kept in `apply`.
    pub points: Vec<super::negotiate::points::Read>,
    /// The true points made to a recruit about his film or his place
    /// (negotiation item 7), kept in `apply`.
    pub recruit_points: Vec<super::negotiate::points::RecruitPoint>,
    /// How the line went over with the man across ("Heard as").
    pub landing: Landing,
    /// Your line answered his counter (taken up, turned down or met with a
    /// counter of yours): it is off the table (talk replies item 3).
    pub answered: bool,
    /// Open promises of yours this line went back on (P1's indexes), broken
    /// in `apply` with the promise layer's cost (talk replies item 6).
    pub broken: Vec<u32>,
    /// Open plans you told him that this line changes, by their place in
    /// `Folk.plans`: he heard it from you, so `apply` costs half
    /// (`plans::changed`).
    pub changed: Vec<u32>,
    /// What this line settled, for the talk's settled list (talk replies
    /// item 11): "agreed: ...", "promised: ...", "refused: ...", "open: ...".
    pub settled: Vec<String>,
    /// Each argument the line made and what the game made of it (talk
    /// arguments, lane WA1; a recruit's talks).
    pub argued: Vec<Argued>,
    /// A promise to a recruit this line makes, in words: the recruiting
    /// desk makes it in `apply`, after "Heard as" is read (talk arguments,
    /// fixed along the way 2).
    pub pledged: Vec<String>,
    /// Honesty that costs you (talk arguments item 8, `talk::honest`): each
    /// kind the line was straight in, and who it lifts (each once a kind a
    /// year), made real in `apply`.
    pub honest: Vec<super::talk::honest::Straight>,
    /// How the one who answers feels about what you just said (talk
    /// direction item 8, lane TD4): this line's feeling, or one an earlier
    /// line left that is still the stronger (`talk::feel::felt`).
    pub felt: Option<super::talk::feel::Felt>,
    /// Each plan this line told him, in its own words (talk direction item
    /// 15): kept on the talk's settled list as what you told him, never a
    /// promise ("Heard as" says so).
    pub planned: Vec<String>,
    /// Each promise this line made him, in words with its season and its
    /// condition, as it will be logged (the bug of 2026-12-12): "Heard as"
    /// names it.
    pub promised_words: Vec<String>,
    /// Each promise this line said again, in words: one he holds from you
    /// already, so nothing new is made ("Heard as": "a promise you've
    /// already made"; Hayden Sowder II's transfer call, 2026-12-12).
    pub repeated: Vec<String>,
    /// Your yes (true) or no (false) to what he asked for on his last line
    /// when no counter or room question was on the table (talk direction
    /// item 25): "Heard as" names it.
    pub replied: Option<bool>,
    /// What the line was for (the ear reads a line's purpose, item 20):
    /// "Heard as" and the voice say it.
    pub purpose: Option<super::purpose::Purpose>,
}

/// The game's side of a line (lane N4).
pub trait Resolving {
    /// Resolves every act and hit of one line, without changing the world.
    fn turn(&self, w: &World, room: &super::room::Room, reading: &Reading) -> Turn;
    /// Makes the turn real: stores, trust, promises, the actions you
    /// confirmed.
    fn apply(&self, w: &mut World, turn: &Turn);
}
