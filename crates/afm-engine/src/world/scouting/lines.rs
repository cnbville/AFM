//! The words scouts, coaches, analysts and the media use (scouting topics
//! 5, 7, 18; people topic 5's line bank): trait words by level, what a look
//! saw for each attribute, character notes by source, analysts' takes and
//! draft-night lines. Each line is picked by a key from the player and the
//! writer, so the same report reads the same every time it's opened, and
//! two players rarely get the same words.

use crate::attributes::Attr;
use crate::world::season::key_uniform;

/// Picks one of `opts` by a key (stable for the same player and writer).
pub fn pick<'a>(opts: &[&'a str], key: u64, id: u64) -> &'a str {
    if opts.is_empty() {
        return "";
    }
    let k = (key_uniform(key ^ 0x11E5, id) * opts.len() as f64) as usize;
    opts[k.min(opts.len() - 1)]
}

/// A trait's band on the 1-20 scale, 0 to 4.
pub fn trait_band(c: f64) -> usize {
    if c >= 16.0 {
        4
    } else if c >= 12.5 {
        3
    } else if c >= 8.0 {
        2
    } else if c >= 5.0 {
        1
    } else {
        0
    }
}

/// A trait read in words (topic 5): never a number. `centre` is on 1-20.
pub fn trait_word(k: usize, c: f64) -> &'static str {
    let band = trait_band(c);
    const W: [[&str; 5]; 13] = [
        ["won't put the work in", "needs a push", "does what's asked", "a hard worker", "first in, last out"],
        ["tunes coaches out", "hard to coach", "takes coaching", "easy to coach", "a coach's dream"],
        [
            "shies from the fight",
            "competes in spurts",
            "competes",
            "a fierce competitor",
            "hates to lose more than he loves to win",
        ],
        [
            "football is a job to him",
            "questions about his love of it",
            "likes the game",
            "loves the game",
            "lives for football",
        ],
        ["content where he is", "modest goals", "wants to get better", "driven", "wants to be the best ever"],
        ["out the door at the first chance", "loyal to himself first", "loyal", "very loyal", "loyal to a fault"],
        [
            "money barely matters",
            "money isn't his driver",
            "wants to be paid fairly",
            "money matters a lot",
            "follows the money",
        ],
        ["never loses his cool", "even-tempered", "can flare up", "a short fuse", "explodes"],
        ["humble", "quiet confidence", "confident", "a big personality", "it's all about him"],
        ["a follower", "leads by example only", "leads when asked", "a leader", "a leader of men"],
        ["a red flag off the field", "loose habits", "handles himself", "a pro's pro", "a pro's pro from day one"],
        ["struggles with change", "slow to settle", "settles in", "adapts quickly", "fits in anywhere"],
        ["rattled by setbacks", "setbacks linger", "handles setbacks", "bounces back", "unflappable"],
    ];
    W[k.min(12)][band]
}

/// What a look saw in an attribute: a strength, then a worry.
pub fn attr_phrase(a: Attr, good: bool) -> &'static str {
    use Attr::*;
    let (g, b) = match a {
        Speed => ("plays fast; real long speed", "lacks long speed"),
        Acceleration => ("explosive first step", "slow to build up speed"),
        Agility => ("sudden change of direction", "stiff when he has to redirect"),
        Strength => ("strong hands and upper body", "gets jolted by a punch"),
        LowerBody => ("plays with a strong base; legs keep driving", "gets moved too easily"),
        Balance => ("stays on his feet through contact", "on the ground too much"),
        Flexibility => ("bends; loose hips", "tight hips"),
        Jumping => ("a lot of bounce", "plays below the rim"),
        Stamina => ("still going hard in the fourth quarter", "fades late in drives"),
        ArmStrength => ("drives the deep out with ease", "the arm runs out past 40 yards"),
        ShortAccuracy => ("puts the quick game on the numbers", "misses easy throws"),
        MediumAccuracy => ("fits it into tight windows", "late and off target over the middle"),
        DeepAccuracy => ("drops the deep ball in the bucket", "overthrows the vertical shots"),
        Touch => ("feathers it over linebackers", "everything is a fastball"),
        ThrowOnMove => ("accurate rolling out", "loses it off-platform"),
        QuickRelease => ("the ball is out in a blink", "a long wind-up"),
        Footwork => ("clean drops and a reset base", "sloppy feet in the pocket"),
        PocketPresence => ("feels the rush and climbs", "bails on clean pockets"),
        BallHandling => ("sells the fake", "the fakes fool nobody"),
        EyeManipulation => ("moves the safety with his eyes", "stares down his first read"),
        BallSecurity => ("high and tight; never puts it on the ground", "loose with the ball"),
        BallCarrierVision => ("sees the cutback before it opens", "runs into his own blockers"),
        Elusiveness => ("makes the first man miss", "goes down at first contact"),
        LegDrive => ("falls forward every time", "stops his feet on contact"),
        Catching => ("strong, natural hands", "body-catches and drops"),
        ContestedCatch => ("wins the 50-50 ball", "loses the contested catch"),
        BallTracking => ("tracks it over the shoulder", "misjudges the deep ball"),
        BodyControl => ("toe-taps on the sideline", "can't adjust to the ball"),
        RouteRunning => ("sinks his hips at the break", "rounds off his routes"),
        Release => ("beats press at the line", "gets jammed at the line"),
        PassBlocking => ("mirrors the rusher", "beaten around the edge"),
        RunBlocking => ("moves people in the run game", "can't sustain his run blocks"),
        BlockingInSpace => ("climbs to the second level", "whiffs on the move"),
        HandUse => ("violent, accurate hands", "late with the punch"),
        Anchor => ("anchors against the bull rush", "gets walked back into the quarterback"),
        PowerRush => ("converts speed to power", "no power in his rush"),
        FinesseRush => ("a full bag of rush moves", "one move and stuck"),
        BlockShedding => ("sheds blocks to make the tackle", "stays blocked"),
        ManCoverage => ("sticky in man coverage", "grabby and lost in man"),
        ZoneCoverage => ("reads the quarterback in zone", "lost in zone"),
        Press => ("re-routes at the line", "can't get hands on receivers"),
        Disguise => ("hides the coverage until the snap", "shows his hand early"),
        Tackling => ("a sure tackler", "misses tackles in space"),
        Pursuit => ("takes the right angles", "overruns the play"),
        Blitzing => ("times the blitz", "the blitz is always late"),
        Traffic => ("slips through the trash", "gets lost in traffic"),
        KickPower => ("a big leg", "short on the long ones"),
        ShortKickAccuracy => ("automatic inside 40", "shaky on short kicks"),
        LongKickAccuracy => ("accurate from distance", "sprays the long ones"),
        KickTrajectory => ("gets it up fast", "kicks low and gets blocked"),
        KickoffTechnique => ("places kickoffs in the corners", "kickoffs float to the middle"),
        PuntPower => ("booms it", "short punts"),
        PuntPlacement => ("pins it inside the 10", "outkicks his coverage"),
        GetOff => ("quick get-off", "slow to get the kick away"),
        LongSnapping => ("perfect, fast snaps", "the snaps wander"),
        ShotgunSnap => ("clean shotgun snaps", "shotgun snaps sail"),
        FootballIq => ("knows everyone's job", "slow to learn the playbook"),
        PlayRecognition => ("diagnoses plays fast", "fooled by play action"),
        Anticipation => ("plays a step ahead", "always a step late"),
        Decisions => ("makes the right call", "careless with his choices"),
        Composure => ("calm when it matters", "rattled when it matters"),
        Concentration => ("locked in every snap", "lapses late in drives"),
        Discipline => ("plays his gap and his eyes stay clean", "undisciplined: grabs and jumps early"),
        Communication => ("runs the calls at the line", "quiet before the snap"),
        Toughness => ("plays through pain", "comes off the field when it hurts"),
        Motor => ("relentless motor", "takes plays off"),
        Competitiveness => ("wins the one-on-ones", "loses the one-on-ones"),
        Physicality => ("strikes on contact", "avoids contact"),
    };
    if good { g } else { b }
}

/// Who a character note came from, at each level (topic 5).
pub fn note_source(
    kind: super::Kind,
    stage: crate::world::Stage,
    key: u64,
    id: u64,
) -> (&'static str, super::file::Shade) {
    use super::Kind as K;
    use super::file::Shade as S;
    use crate::world::Stage;
    match kind {
        K::School => {
            let opts: [(&str, S); 4] = [
                ("his strength coach", S::True),
                ("the head trainer", S::True),
                ("the equipment manager", S::True),
                ("his position coach", S::Warm),
            ];
            opts[(key_uniform(key ^ 0x50C, id) * 4.0) as usize % 4]
        }
        K::Interview | K::Visit | K::LocalDay => ("our interview", S::True),
        K::Background => ("club security", S::True),
        K::Social => ("his social media", S::True),
        // Whoever coaches him now is who you met at practice or on the phone.
        K::Practice | K::Game | K::Call if matches!(stage, Stage::College | Stage::Declared) => {
            ("his position coach", S::Warm)
        }
        K::Practice | K::Game | K::Call if stage == Stage::Pro => ("his coaches", S::Warm),
        K::Practice | K::Game => ("his high school coach", S::Warm),
        K::Camp => ("our camp coaches", S::True),
        K::Call => {
            let opts: [(&str, S); 3] =
                [("his high school coach", S::Warm), ("his counselor", S::True), ("a teacher", S::True)];
            opts[(key_uniform(key ^ 0xCA11, id) * 3.0) as usize % 3]
        }
        K::JuniorDay | K::Official | K::Unofficial | K::HomeVisit => ("his family", S::Defends),
        K::OldStaff => ("the staff he left", S::Cold),
        K::AllStar => ("the all-star coaches", S::True),
        K::Director | K::Gm | K::CrossCheck | K::Coach if stage == Stage::Pro => ("people around the league", S::True),
        K::Director | K::Gm | K::CrossCheck | K::Coach => ("people at his school", S::True),
        _ => ("his tape", S::True),
    }
}

/// Where a man is in football, for the lines that only fit part of a life:
/// a boy being recruited, a man in a college program (or between it and the
/// draft), a grown pro.
#[derive(Clone, Copy, PartialEq)]
enum Career {
    School,
    College,
    Pro,
}

fn career(stage: crate::world::Stage) -> Career {
    use crate::world::Stage;
    match stage {
        Stage::HighSchool | Stage::PrepSchool => Career::School,
        Stage::Pro => Career::Pro,
        _ => Career::College,
    }
}

/// A note on a trait from what the source saw, in the source's own
/// words, warmed or cooled by how the source runs (topic 5's "insane
/// detail": concrete things that happened). Only what fits the man's
/// stage of life is said.
pub fn trait_note(
    k: usize,
    centre: f64,
    shade: super::file::Shade,
    stage: crate::world::Stage,
    key: u64,
    id: u64,
) -> String {
    use super::file::Shade;
    let at = career(stage);
    let high = centre >= 13.0;
    let low = centre <= 7.5;
    let o: &[&str] = match (k, high, low) {
        // A pro's Sundays are game days.
        (0, true, _) if at == Career::Pro => &[
            "First one in the building at 5:40, last one out of the film room.",
            "Asked for extra reps after practice; the staff had to send him home.",
            "Came back from the summer in the best shape on the team.",
        ],
        (0, true, _) => &[
            "First one in the building at 5:40, last one out of the film room.",
            "Asked for extra reps after practice; the staff had to send him home.",
            "Came back from the summer in the best shape on the team.",
            "Lifts on his own on Sundays when the building is closed.",
        ],
        (0, _, true) => &[
            "Late to two lifts in the fall; cut corners in conditioning.",
            "Came back from the summer 14 pounds heavy.",
            "Coasts through the walk-throughs; the staff push him every day.",
            "Skipped summer workouts more than once.",
        ],
        (1, true, _) => &[
            "Fixes a mistake the next rep after one word from his coach.",
            "Takes notes in meetings and asks the second question.",
            "Changed his stance overnight when the line coach asked.",
        ],
        (1, _, true) => &[
            "Argues with his position coach on the field.",
            "Goes back to his old habits the moment the coach looks away.",
            "Rolled his eyes at a correction in front of the team.",
        ],
        (2, true, _) => &[
            "Wins every drill and wants a rematch when he doesn't.",
            "The one-on-ones get heated when he's in them.",
            "Plays the scout team like it's a playoff game.",
        ],
        (2, _, true) => &["Disappears when a game turns against his team.", "Lets the hard reps go to someone else."],
        (3, true, _) => &[
            "Watches film on the bus and talks football at dinner.",
            "Would play for nothing; he says so and means it.",
        ],
        (3, _, true) => &[
            "Talks about life after football more than about football.",
            "Seems to play because he's good at it, not because he loves it.",
        ],
        (4, true, _) => &[
            "Asked about our depth chart before he asked about our scheme.",
            "Talks about the Hall of Fame, and doesn't sound like he's joking.",
        ],
        (5, true, _) => {
            &["Turned down a bigger offer to stay with his teammates.", "Still close with his youth coach."]
        }
        (5, _, true) if at == Career::Pro => {
            &["Left his last club without a word to the coaches.", "Always looking at the next place."]
        }
        (5, _, true) => &["Left his last school without telling the coaches.", "Always looking at the next place."],
        (6, true, _) if at == Career::Pro => &[
            "Asked about money in the first ten minutes.",
            "His agent brought up money before anyone got to football.",
        ],
        (6, true, _) => &[
            "Asked about NIL money in the first ten minutes.",
            "Has a marketing agent already; the money talk came early.",
        ],
        (7, true, _) => &[
            "Got into it with a teammate at practice; the coaches separated them.",
            "Two unsportsmanlike flags last season.",
            "Shouted at an official after the whistle and was benched for a series.",
        ],
        (7, _, true) => &["Never lost his cool, even when a teammate got hurt on a cheap shot."],
        (8, true, _) if at == Career::Pro => &[
            "Talked about himself for 18 minutes.",
            "Called himself the best player at his position, twice.",
            "Celebrates his own tackles with the team down 20.",
        ],
        (8, true, _) => &[
            "Talked about himself for 18 minutes.",
            "Called himself the best player in the class, twice.",
            "Celebrates his own tackles with the team down 20.",
        ],
        (8, _, true) => &["Gave the credit to his offensive line before anyone asked.", "Quiet, a little guarded."],
        (9, true, _) => &[
            "Teammates say he runs the locker room.",
            "Voted a captain by his teammates, and they follow him.",
            "Pulled the younger players together after a loss.",
        ],
        (9, _, true) => &["Teammates keep their distance.", "Never says a word in the huddle."],
        (10, true, _) => &[
            "Treats the equipment staff with respect; they'd do anything for him.",
            "Never late for a meeting, not once.",
            "Rehabbed his injury ahead of schedule, on his own time.",
        ],
        // Only a college man has campus police.
        (10, _, true) if at != Career::College => &[
            "Missed curfew on a road trip.",
            "Late to meetings; lost his starting spot for a game over it.",
            "The local police know him by name.",
        ],
        (10, _, true) => &[
            "Missed curfew on a road trip.",
            "Late to meetings; lost his starting spot for a game over it.",
            "The campus police know him by name.",
        ],
        (11, true, _) if at == Career::Pro => &["Picked up a new position in a week."],
        (11, true, _) => &["Moved schools and was a captain by fall.", "Picked up a new position in a week."],
        // A high school boy hasn't been away from home yet.
        (11, _, true) if at == Career::School => &["Struggled after his position coach left."],
        (11, _, true) if at == Career::Pro => {
            &["Struggled after his position coach left.", "Homesick his first year in the league."]
        }
        (11, _, true) => &["Struggled after his position coach left.", "Homesick his first year away."],
        (12, true, _) => &[
            "Threw three interceptions and won the game on the next drive.",
            "Lost his starting job, kept his head down and took it back.",
        ],
        (12, _, true) => &["Pouted for a week after losing reps.", "A bad game stays with him for days."],
        _ => &[],
    };
    let line = pick(o, key ^ (k as u64) << 8, id);
    if line.is_empty() {
        return String::new();
    }
    // A source that likes him tells his bad side against its will, and one
    // that doesn't gives him his due the same way.
    let good = high == super::file::trait_good_high(k);
    let leads: &[&str] = match (shade, good) {
        (Shade::Warm, true) => &["He'll tell you: ", "Glowing: ", "Sold hard: "],
        (Shade::Warm, false) => &["Even he says it: ", "After a pause: ", "He likes him, but: "],
        (Shade::Defends, true) => &["The family says: ", "Defended: ", "His mother's word: "],
        (Shade::Defends, false) => &["Even the family says it: ", "They'd rather not say: "],
        (Shade::Cold, true) => &["Even they say it: ", "Grudgingly: "],
        (Shade::Cold, false) => &["Their side: ", "Cool on him: "],
        (Shade::True, _) => &[""],
    };
    let salt = match shade {
        Shade::Defends => 0x3B,
        Shade::Cold => 0x3C,
        _ => 0x3A,
    };
    let lead = pick(leads, key ^ salt, id);
    format!("{lead}{line}")
}

/// A family note (topic 5): the parents at games and online, who decides.
/// A grown pro keeps where he came from; how his parents ran his recruiting
/// and who decided for him are a boy's, not his.
pub fn family_notes(w: &crate::world::World, p: &crate::world::Person, key: u64) -> Vec<String> {
    use crate::world::background::{Bloodline, Decider, ParentStyle};
    let id = p.player.id as u64;
    let f = &p.family;
    let at = career(p.stage);
    let mut v = Vec::new();
    v.push(format!("Home: {}.", f.structure.phrase()));
    if at != Career::Pro {
        let school = at == Career::School;
        v.push(
            match f.parent_style {
                ParentStyle::LoudAtGames => pick(
                    &[
                        "His father yells at the officials every game.",
                        "A parent was asked to leave the stands last season.",
                        "The loudest voice in the bleachers is his dad's.",
                    ],
                    key ^ 0xFA1,
                    id,
                ),
                ParentStyle::SocialMedia if school => pick(
                    &[
                        "His mother runs his Instagram and posts every offer.",
                        "A parent tags every college coach in his highlights.",
                        "The family's social media is all about his recruitment.",
                    ],
                    key ^ 0xFA2,
                    id,
                ),
                ParentStyle::SocialMedia => pick(
                    &["A parent posts about every game he plays.", "The family's social media follows his every snap."],
                    key ^ 0xFA2,
                    id,
                ),
                ParentStyle::CalmPrivate if school => pick(
                    &[
                        "A calm, private family; they let the coaches coach.",
                        "Quiet parents who sit at the 30 every Friday.",
                    ],
                    key ^ 0xFA3,
                    id,
                ),
                ParentStyle::CalmPrivate => pick(
                    &["A calm, private family; they let the coaches coach.", "Quiet parents who make every home game."],
                    key ^ 0xFA3,
                    id,
                ),
                ParentStyle::Absent => pick(
                    &["His parents aren't around his football.", "Nobody from home comes to his games."],
                    key ^ 0xFA4,
                    id,
                ),
            }
            .to_string(),
        );
        v.push(
            match f.decider {
                Decider::Himself => "He makes his own decisions.",
                Decider::Parent => "A parent makes the call on everything.",
                Decider::Grandparent => "His grandmother has the final word.",
                Decider::Handler if school => "A cousin handles everything; get to him first.",
                Decider::Handler => "A cousin handles everything for him.",
            }
            .to_string(),
        );
    }
    // A famous name (GR42) is the first thing anyone says about him.
    let famous = w.following.name_of(p.player.id);
    if let Some(n) = famous {
        v.push(n.line());
    }
    if f.bloodline == Bloodline::NflPlayer {
        if famous.is_none_or(|n| n.nephew) {
            v.push("His father played in the NFL.".to_string());
        }
    } else if f.bloodline == Bloodline::CollegePlayer {
        v.push("His father played college football.".to_string());
    }
    v
}

/// An analyst's take on a pick (topic 18), in the desk's own voice.
pub fn pick_take(good: bool, reach: bool, key: u64, id: u64) -> &'static str {
    if reach {
        pick(
            &[
                "A reach. I had him two rounds later.",
                "They fell in love with the traits. Bold.",
                "I don't see it. He'll have to prove me wrong.",
                "That's a lot of pick for a project.",
            ],
            key,
            id,
        )
    } else if good {
        pick(
            &[
                "Value. He shouldn't have been there.",
                "A steal at this spot.",
                "Exactly the player they needed, and the best one left.",
                "Day-one starter. Love it.",
                "Great fit for what they run.",
            ],
            key,
            id,
        )
    } else {
        pick(
            &[
                "Fair value. Solid player.",
                "Right about where I had him.",
                "Fills a need. Fine pick.",
                "No complaints here.",
            ],
            key,
            id,
        )
    }
}

/// A class grade the morning after (topic 18).
pub fn class_grade(score: f64) -> &'static str {
    if score >= 2.0 {
        "A"
    } else if score >= 1.2 {
        "A-"
    } else if score >= 0.6 {
        "B+"
    } else if score >= 0.1 {
        "B"
    } else if score >= -0.4 {
        "B-"
    } else if score >= -0.9 {
        "C+"
    } else if score >= -1.5 {
        "C"
    } else {
        "D"
    }
}

/// One reader's own read of a player, for what he says in the room
/// (bug 18): his range, his looks, the tier it lands in, how the player
/// fits what we run, and where the room stands.
pub struct Voice<'a> {
    pub name: &'a str,
    /// His read of the player now, low and high.
    pub read: (u8, u8),
    /// The room's centre.
    pub room: f64,
    pub looks: usize,
    /// The tier his read lands in ("an NFL starter").
    pub tier: &'a str,
    /// His read of what our system asks at the spot against the rest of
    /// his read: above zero fits.
    pub fit: Option<f64>,
    /// He reads the numbers, not the tape.
    pub numbers: bool,
}

/// What a reader says in the room, built from his own read: where he
/// stands against the room, how sure his looks make him, the tier, the fit.
pub fn voice(v: &Voice, key: u64, id: u64) -> String {
    let (lo, hi) = v.read;
    let n = v.name;
    let gap = (lo as f64 + hi as f64) / 2.0 - v.room;
    let width = hi.saturating_sub(lo);
    let mut out = if gap >= 3.0 {
        pick(
            &[
                "I'm higher on {n} than the room. I have him {lo}-{hi}.",
                "I'll go higher than all of you on {n}: {lo}-{hi}.",
            ],
            key,
            id,
        )
    } else if gap <= -3.0 {
        pick(
            &[
                "I'm lower on {n} than the room. I have him {lo}-{hi}.",
                "I can't get as high as you on {n}. {lo}-{hi} for me.",
            ],
            key,
            id,
        )
    } else {
        pick(&["I'm with the room on {n}, {lo}-{hi}.", "{n} is {lo}-{hi} for me, about where you all are."], key, id)
    }
    .replace("{n}", n)
    .replace("{lo}", &lo.to_string())
    .replace("{hi}", &hi.to_string());
    let looks = v.looks;
    out.push(' ');
    out.push_str(&if v.numbers {
        "That's what his numbers say, not the tape.".to_string()
    } else if looks >= 6 && width <= 6 {
        format!("I've seen him {looks} times and I'm sure of it.")
    } else if width >= 12 {
        format!("On {looks} {} I can't pin him down yet.", crate::world::folk::noun(looks, "look"))
    } else {
        format!("That's on {looks} looks.")
    });
    out.push(' ');
    let tier = v.tier;
    let tier = crate::text::upper_first(tier);
    out.push_str(&format!("{tier} for me."));
    match v.fit {
        Some(f) if f >= 3.0 => out.push_str(" He fits what we run."),
        Some(f) if f <= -3.0 => out.push_str(" He isn't built for what we run."),
        _ => {}
    }
    out
}

/// A player's answer in the interview room that names what is true of him
/// (talk facts item 24): the trouble in his story by what it was, and his
/// family as the scouting file has it (who raised him, a father who
/// played, a brother at a school). None when the topic has nothing true to
/// name, and the caller says the plain answer. Band 0 is a poor answer, 1 an
/// ordinary one, 2 a strong one.
pub fn room_answer(
    topic: &str,
    band: u8,
    key: u64,
    id: u64,
    incident: Option<&crate::world::folk::claims::rooms::Incident>,
    home: Option<&crate::world::folk::claims::rooms::Home>,
) -> Option<String> {
    use crate::world::background::{Bloodline, FamilyStructure as F};
    match topic {
        "incident" => {
            let i = incident?;
            let (kind, age) = (i.kind.as_str(), i.age);
            let opts: [String; 2] = match band.min(2) {
                2 => [
                    format!(
                        "\"I was {age} and I made a bad choice: {kind}. I let my team down, and here's what I changed.\""
                    ),
                    format!(
                        "\"I won't make excuses about {kind}. I talked to my coach the next morning and I've owned it since.\""
                    ),
                ],
                1 => [
                    format!("\"It was {kind}. It got bigger than it was, but I know how it looks.\""),
                    format!("\"It was {kind}. I know how it looks, and I handle things differently now.\""),
                ],
                _ => [
                    format!("\"It was {kind}. I'd rather not go through it again.\""),
                    format!("He said he didn't want to talk about {kind}."),
                ],
            };
            let k = (key_uniform(key ^ 0x1BC1, id) * 2.0) as usize;
            Some(opts[k.min(1)].clone())
        }
        "family" => {
            let h = home?;
            // Parents who are not around his football can't have been at
            // every game, or be coming to the draft: he says what is true.
            let away = h.parents_absent && matches!(h.structure, F::TwoParents | F::SingleParent);
            let opts: [&str; 2] = match (h.structure, band.min(2)) {
                (_, 2) if away => [
                    "\"I've had to do a lot of this on my own. That's why I'm ready for it.\"",
                    "\"Football is what I've had. I want to make something of it.\"",
                ],
                (_, 1) if away => [
                    "\"My parents aren't around football much. I've handled most of this myself.\"",
                    "\"I've been handling this on my own, and I'm fine with it.\"",
                ],
                (_, 0) if away => [
                    "He said he'd rather not get into his family, and looked at his agent.",
                    "He kept it short and looked at his agent.",
                ],
                (F::TwoParents, 2) => [
                    "\"My parents were at every game I can remember. Everything I do is for them.\"",
                    "\"Both my parents worked so I could play. I want to give that back.\"",
                ],
                (F::SingleParent, 2) => [
                    "\"One parent raised me and never missed a game. Everything I do is for them.\"",
                    "\"It was just the two of us. They worked so I could play, and I want to give that back.\"",
                ],
                (F::Grandparents, 2) => [
                    "\"My grandparents raised me. Everything I do is for them.\"",
                    "\"My grandparents gave up a lot so I could play. I want to give that back.\"",
                ],
                (F::Foster, 2) => [
                    "\"I came up in foster care, and football gave me a family. I want to give back to the people who stuck with me.\"",
                    "\"I moved around a lot in foster care. Football is the one thing that stayed.\"",
                ],
                (F::TwoParents, 1) => [
                    "\"It's me and my parents. They're coming to the draft.\"",
                    "\"My parents are my team. They'll be there.\"",
                ],
                (F::SingleParent, 1) => [
                    "\"It's me and the parent who raised me. They're coming to the draft.\"",
                    "\"It's been the two of us. They'll be there.\"",
                ],
                (F::Grandparents, 1) => [
                    "\"It's me and my grandparents. They're coming to the draft.\"",
                    "\"My grandparents will be there. They raised me.\"",
                ],
                (F::Foster, 1) => [
                    "\"I came up in foster care. A few people from then are coming.\"",
                    "\"I was in foster care. I'm still working out who to bring.\"",
                ],
                (F::TwoParents, _) => [
                    "\"My parents have a lot of opinions about this. I'm handling it.\"",
                    "He kept it short and looked at his agent.",
                ],
                (F::SingleParent, _) => [
                    "\"The parent who raised me has a lot of opinions about this. I'm handling it.\"",
                    "He kept it short and looked at his agent.",
                ],
                (F::Grandparents, _) => [
                    "\"My grandparents want a lot from me now. I'm handling it.\"",
                    "He kept it short and looked at his agent.",
                ],
                (F::Foster, _) => [
                    "He said he'd rather not get into his family, and looked at his agent.",
                    "He kept it short and looked at his agent.",
                ],
            };
            let k = (key_uniform(key ^ 0x1BC2, id) * 2.0) as usize;
            let base = opts[k.min(1)].to_string();
            // What the file says about his family's football, in his own
            // words, on an ordinary or strong answer.
            // An answer that says it was only the two of them can't add a
            // brother.
            let alone = ["two of us", "me and my", "me and the parent"].iter().any(|x| base.contains(x));
            let extra = if band == 0 || !base.ends_with('"') || away {
                None
            } else if h.bloodline == Bloodline::NflPlayer {
                Some("My dad played in the league, so I grew up around this.".to_string())
            } else if let Some((school, follows)) = h.brother.as_ref().filter(|_| !alone) {
                Some(if *follows {
                    format!("My brother plays at {school}, and I want to follow him.")
                } else {
                    format!("My brother plays at {school}, but I want to make my own name.")
                })
            } else if h.bloodline == Bloodline::CollegePlayer {
                Some("My dad played in college, so I grew up around this.".to_string())
            } else {
                None
            };
            Some(match extra {
                Some(x) => format!("{} {x}\"", &base[..base.len() - 1]),
                None => base,
            })
        }
        _ => None,
    }
}

/// A player's answer in an interview (SK15), in his own voice: band 0 is a
/// poor answer, 1 an ordinary one, 2 a strong one.
pub fn interview_answer(topic: &str, band: u8, key: u64, id: u64) -> String {
    let opts: &[&str] = match (topic, band.min(2)) {
        ("whiteboard", 2) => &[
            "He drew it back clean, then asked what the backside tackle does against a stunt.",
            "He had the protection and the hot answer before you finished the diagram.",
        ],
        ("whiteboard", 1) => &[
            "He got the base of it, and needed a nudge on the adjustment.",
            "He followed it, slowly, and wrote it down to keep it.",
        ],
        ("whiteboard", _) => &[
            "He nodded through it, and lost the thread when you changed the front.",
            "He couldn't draw it back. He said they ran it simpler at school.",
        ],
        ("worst_tape", 2) => &[
            "\"That's on me. I peeked in the backfield and he ran right past me. I fixed it the next week.\"",
            "\"I hate that play. Here's what I saw, and here's what I should have seen.\"",
        ],
        ("worst_tape", 1) => &[
            "\"Yeah, that one's bad. The call was late, but I should've been there.\"",
            "\"Not my best day. We had a lot going on that week.\"",
        ],
        ("worst_tape", _) => &[
            "\"The safety was supposed to be over the top. That's not my fault.\"",
            "He went quiet, then said the coaches never told him the check.",
        ],
        ("incident", 2) => &[
            "\"I was wrong. I made a bad choice and I let my team down. Here's what I changed.\"",
            "\"I won't make excuses. I talked to my coach the next morning and I've been clean since.\"",
        ],
        ("incident", 1) => &[
            "\"It got blown up bigger than it was, but I know how it looks.\"",
            "\"I was in the wrong place. I don't go out like that anymore.\"",
        ],
        ("incident", _) => {
            &["\"Everybody was doing it. I'm the one who got caught.\"", "He said he didn't want to talk about it."]
        }
        ("family", 2) => &[
            "\"My mom worked two jobs so I could play. Everything I do is for her and my little brothers.\"",
            "\"My dad coached me in peewee. He still calls after every game.\"",
        ],
        ("family", 1) => &[
            "\"It's me, my mom and my grandma. They're coming to the draft.\"",
            "\"We moved around a lot. My uncle kept me on track.\"",
        ],
        ("family", _) => {
            &["\"Some of them want a lot from me now. I'm handling it.\"", "He kept it short and looked at his agent."]
        }
        ("football", 2) => &[
            "\"I'd play for free. I'm in the building before the coaches.\"",
            "\"I want to be the best ever at my spot. I watch film on the bus.\"",
        ],
        ("football", 1) => &[
            "\"I love it. It's my way to take care of my family.\"",
            "\"I want to play a long time and get a second contract.\"",
        ],
        _ => &["\"It's a job. I'm good at it, so I do it.\"", "\"I want to get paid. After that, we'll see.\""],
    };
    pick(opts, key, id).to_string()
}
