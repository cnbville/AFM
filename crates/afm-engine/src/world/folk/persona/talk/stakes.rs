//! What the talk is to him (Cain 2026-11-15: "give the AI targets"): who
//! you are to him, what rides on this talk for him, what he wants from it
//! (heaviest first), what he can point to, and how he takes it going
//! against him. Before this the voice knew only his name and role, so a
//! coordinator fighting for his job answered like a player asking about
//! his future.
//!
//! Words for the voice only, from where the world holds him (his kind, his
//! job, his deal, the meeting) and his own wants and makeup. No hidden
//! value leaves the engine; the only numbers are ones he'd know himself
//! (his years here, the team's record, the last season of his deal).
//! Every band and word here is Claude's (proposed, not confirmed).

use super::super::Them;
use super::super::makeup::{self, Makeup};
use super::super::wants::{Kind, Want, WantKind};
use crate::world::World;
use crate::world::folk::claims::rooms;
use crate::world::folk::scene::{Kind as SceneKind, Scene};
use crate::world::folk::{self as folk, Team, facts};

/// Where a holdover stands with you, the new head coach.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holdover {
    /// You haven't said yet whether he stays.
    OnTheLine,
    /// You kept him for now; he's coaching for his job.
    Kept,
}

/// How long after you take over a holdover still feels on trial, in days
/// (about through spring ball). Proposed, not confirmed.
pub const HOLDOVER_DAYS: i32 = 240;

/// A coach the last staff left you, and where he stands: None for a man
/// you hired, one you let go, or once the takeover is long past.
pub fn holdover(w: &World, c: usize) -> Option<Holdover> {
    let t = w.folk.takeover.as_ref()?;
    let team = t.team?;
    if Team::seat(w) != Some(team) || makeup::coach_team(w, c) != Some(team) || makeup::your_coach(w) == Some(c) {
        return None;
    }
    if t.started.is_some_and(|d| d.days_to(w.today) > HOLDOVER_DAYS) || t.let_go.contains(&c) {
        return None;
    }
    if t.kept.contains(&c) {
        return Some(Holdover::Kept);
    }
    // A man you interviewed and hired is yours, not a holdover; so is one
    // you recommended to your principal.
    if w.folk.staff.interviewed.iter().any(|x| x.0 == c)
        || w.career.as_ref().is_some_and(|k| k.hs_staff.iter().any(|a| a.hired && a.coach == Some(c)))
    {
        return None;
    }
    // The takeover's meetings about him, or about the whole staff.
    w.folk
        .scenes
        .iter()
        .any(|s| s.kind == SceneKind::Holdover && (s.a == c as u64 || s.a == u64::MAX))
        .then_some(Holdover::OnTheLine)
}

/// How much keeping his job weighs when nothing puts it in question.
pub const STAFF_JOB: f32 = 0.05;

/// How much keeping his job weighs for a coach on your staff, before the
/// wants are summed to 1 (`wanting::raw`): a holdover you haven't decided
/// on thinks of little else. Proposed, not confirmed.
pub fn job_weight(w: &World, c: usize) -> f32 {
    match holdover(w, c) {
        Some(Holdover::OnTheLine) => 0.6,
        Some(Holdover::Kept) => 0.25,
        None if crate::world::staff::deals::of(w, c).is_some_and(|d| d.through <= w.year) => 0.15,
        None => STAFF_JOB,
    }
}

/// A want of his in the second person, as the voice's card puts it.
pub fn you_want(k: WantKind, staff: bool) -> String {
    you_want_as(k, staff, None)
}

/// A want in the second person, and in a boss's own terms when he's the
/// coach's boss (his program's or his club's budget, its name), so the card never reads
/// like a list he recites ("the goals I set you and the budget we agreed
/// on", Cain 2026-11-16).
pub fn you_want_as(k: WantKind, staff: bool, boss: Option<Team>) -> String {
    if let Some(team) = boss {
        let house = team.house();
        match k {
            WantKind::Goals => return "the coach meeting the goals you set him".into(),
            WantKind::Money => return format!("a {house} that lives inside its budget"),
            WantKind::Name => {
                return match team {
                    Team::Nfl(_) => {
                        format!("the {house}'s good name: winning the right way, nothing that embarrasses it")
                    }
                    _ => format!("the {house}'s good name: winning the right way, nothing that embarrasses the school"),
                };
            }
            WantKind::Winning => return "winning".into(),
            _ => {}
        }
    }
    match k {
        WantKind::Role => "playing time, a real role".into(),
        WantKind::Money if staff => "your pay".into(),
        WantKind::Money => "the money".into(),
        WantKind::Security if staff => "keeping your job, on a deal that lasts".into(),
        WantKind::Security => "security: a place here that lasts".into(),
        WantKind::Winning => "winning".into(),
        WantKind::Place => "being close to home".into(),
        WantKind::Development => "coaching that gets you to the next level".into(),
        WantKind::Academics => "school and your degree".into(),
        WantKind::Name => "the name: the brand, being seen".into(),
        WantKind::Loyalty => "staying loyal to this place and its people".into(),
        WantKind::Family => "what's best for your family".into(),
        WantKind::Friends => "your friends and teammates".into(),
        WantKind::Fee => "your fee".into(),
        WantKind::Career if staff => "your own career: a bigger job one day, a title, calling plays".into(),
        WantKind::Career => "your own career: the next job, a title".into(),
        WantKind::Scheme => "your scheme and your say in it".into(),
        WantKind::Club => "your club: its value, its cap, your own job".into(),
        WantKind::Goals => "the goals you set him, the budget, the team's name".into(),
        WantKind::Booster(x) => format!("what your money buys: {}", x.short()),
        WantKind::Kids => "your kids' futures".into(),
        WantKind::Draft => "the NFL draft: going as high as you can, and what the scouts hear about you".into(),
        WantKind::Players => "your best players recruited as part of the hire".into(),
        WantKind::Time => "time with the coach: nights together, and plans that hold".into(),
        WantKind::Scholarship => "a scholarship: school paid for, and the word you've earned it".into(),
    }
}

/// A family's want, for their son (talk arguments item 6, lane WA2): his
/// playing time, his degree, him close to home.
pub fn family_wants_as(k: WantKind) -> String {
    match k {
        WantKind::Role => "playing time for him, a real role".into(),
        WantKind::Security => "a place for him that lasts".into(),
        WantKind::Place => "having him close to home".into(),
        WantKind::Development => "coaching that gets him to the next level".into(),
        WantKind::Academics => "school and his degree".into(),
        WantKind::Name => "the name: the brand, him being seen".into(),
        WantKind::Friends => "his friends and teammates".into(),
        WantKind::Draft => "the NFL draft for him: going as high as he can".into(),
        WantKind::Family => "what's best for your family".into(),
        WantKind::Scholarship => "a scholarship for him, so school is paid for".into(),
        k => you_want_as(k, false, None),
    }
}

/// The most wants the card names. Proposed, not confirmed.
pub const MAX_WANTS: usize = 3;

/// Everything the voice's card says about what this talk is to him, in
/// order: who the coach is to him, what rides on it, what he wants, what
/// he can point to, how he takes a no.
pub fn stakes(w: &World, s: &Scene, him: Them, wants: &[Want]) -> Vec<String> {
    let kind = makeup::kind(w, him);
    let mut out = Vec::new();
    if let Some(x) = to_you(w, him, kind) {
        out.push(x);
    }
    let hold = match him {
        Them::Coach(c) if kind == Kind::Staff => holdover(w, c),
        // Your high school position coach, held over with the rest.
        _ => super::super::assistant::of(w, him)
            .filter(|a| !a.hired && s.kind == SceneKind::Holdover)
            .map(|_| Holdover::OnTheLine),
    };
    if hold.is_some()
        && let Some(x) = who_is_who(w)
    {
        out.push(x);
    }
    if let Some(x) = this_talk(w, s, him, kind, hold) {
        out.push(x);
    }
    if let Some(x) = college_call(w, s) {
        out.push(x);
    }
    if let Some(x) = family_call(w, s) {
        out.push(x);
    }
    if kind == Kind::Boss && matches!(s.kind, SceneKind::BossMeeting | SceneKind::BossFirst) {
        out.extend(boss_talk(w, s));
    }
    // A high school coach up for a job on your staff talks as a coach after
    // the job (leverage lane LV9).
    let staff = matches!(kind, Kind::Staff | Kind::OtherCoach)
        || matches!(him, Them::Coach(c) if super::super::coaching::interviewing(w, c));
    // What he holds (leverage lane LV1): his record, his hand and how he
    // carries himself go on the card's leverage block.
    let lev = super::leverage::read(w, Some(s), him);
    // A candidate's wants read against the job he's up for (talk direction
    // item 12): what this job gives him, never his job today.
    let job = super::job::of_them(w, him);
    // On his family's call about one change, only the wants it touches:
    // the rest wait until the coach brings them up (`call_about`). Before
    // it the family's heaviest wants sat here whatever the call was about,
    // so a call about a coach leaving turned to the money.
    let about = super::call_about::of(w, s);
    // A player's pay isn't something he wants from a talk with his coach:
    // his people take it to the front office (`own_pay`).
    let quiet = super::super::own_pay::keeps_quiet(w, Some(s), him);
    let boss = (kind == Kind::Boss).then(|| Team::seat(w)).flatten();
    let named: Vec<String> = wants
        .iter()
        .filter(|x| about.is_none_or(|a| a.touches(x.kind)))
        .filter(|x| !(quiet && super::super::own_pay::is_pay(x.kind)))
        .take(MAX_WANTS)
        .map(|x| {
            // Only a coach calls plays: your trainer's career is a bigger
            // job one day.
            let words = match (x.kind, him) {
                (WantKind::Career, Them::Cast(..)) if staff => "your own career: a bigger job one day".to_string(),
                // A man who can't hold out for years wants his job, not a
                // long deal; a candidate who needs it wants the job
                // (leverage lane LV9).
                (WantKind::Security, _)
                    if staff && lev.as_ref().is_some_and(|l| l.hand != super::leverage::Hand::Strong) =>
                {
                    match (lev.as_ref().map(|l| l.frame), &job) {
                        (Some(super::leverage::Frame::After), Some(j)) => format!("landing {}", j.words()),
                        (Some(super::leverage::Frame::After), None) => "landing this job".to_string(),
                        _ => "keeping your job".to_string(),
                    }
                }
                _ if job.is_some() => match job.as_ref().and_then(|j| j.want(w, x.kind)) {
                    Some(x) => x,
                    None => you_want_as(x.kind, staff, None),
                },
                // A family wants things for their son (lane WA2).
                _ if kind == Kind::Family => family_wants_as(x.kind),
                _ => you_want_as(x.kind, staff, boss),
            };
            if x.met { format!("{words} (he's given you that already)") } else { words }
        })
        .collect();
    if !named.is_empty() {
        out.push(format!(
            "What you want from it, most first (raise these when the talk gets there or the coach gives you room; they drive you, never a list to recite): {}",
            named.join("; ")
        ));
    }
    if quiet && let Some(x) = super::super::own_pay::card(w, him) {
        out.push(x);
    }
    let on_trial = hold.is_some() || s.kind == SceneKind::Firing;
    if let (Them::Coach(c), Kind::Staff) = (him, kind) {
        if lev.is_some() {
            // His record, what counts for and against him and how he
            // carries himself are the leverage block's (`Leverage::card`):
            // here, only his deal, or a junior's post (lane LV9).
            out.extend(deal_words(w, c));
            let post = junior_facts(w, c, true);
            if !post.is_empty() {
                out.push(format!("Your post: {}", post.join("; ")));
            }
        } else {
            out.extend(his_case(w, c, on_trial));
            if on_trial {
                out.push(takes_a_no(&makeup::makeup(w, him)));
            }
        }
    }
    out
}

/// His deal as he knows it: when it runs out, and what you'd owe him if
/// you let him go.
fn deal_words(w: &World, c: usize) -> Option<String> {
    let d = crate::world::staff::deals::of(w, c)?;
    let owed = match crate::world::staff::deals::owed_share(w, c) {
        x if x >= 0.95 => "all of what's left on it",
        x if x >= 0.75 => "most of what's left on it",
        x if x >= 0.45 => "about half of what's left on it",
        _ => "a part of what's left on it",
    };
    Some(format!("Your deal runs through the {} season; if he lets you go, he owes you {owed}", d.through))
}

/// Who's who in a takeover, so the voice never mixes the new head coach up
/// with the man he replaced: the man across the desk took the job, the
/// old head coach is gone.
fn who_is_who(w: &World) -> Option<String> {
    let t = w.folk.takeover.as_ref()?;
    let you = folk::scene::your_name(w);
    let mut out = format!("{you}, the man talking with you, is the new head coach here");
    if let Some(o) = t.old_coach.and_then(|o| w.coaches.get(o)) {
        let gone = o.job.is_none_or(|j| Some(Team::from_employer(j.employer)) != t.team);
        if gone {
            out += &format!(
                ". {} was the head coach before him and is gone: you worked for {}, and now you answer to {you}",
                o.name, o.name
            );
        }
    }
    Some(out)
}

/// Who the coach you're talking with is to him, by name, so the voice
/// never takes him for someone else.
fn to_you(w: &World, him: Them, kind: Kind) -> Option<String> {
    // A candidate in an interview, of any kind (talk direction item 13): the
    // head coach who'd be his boss and decides whether he gets the job.
    if let Some(j) = super::job::of_them(w, him) {
        return Some(j.to_you(w));
    }
    let yours = your_role(w);
    let you = folk::scene::your_name(w);
    Some(match kind {
        Kind::Staff if yours != "head coach" => {
            format!("{you}, the man talking with you, is a coach on the same staff as you, not your boss")
        }
        Kind::Staff => format!(
            "{you}, the man talking with you, is your boss, the {yours}: you work for him, and he decides whether you stay. You talk to him as {} on his staff, not as a player",
            if matches!(him, Them::Coach(_)) || super::super::assistant::of(w, him).is_some() {
                "a coach"
            } else {
                "a member of the support staff"
            }
        ),
        // Only the boss who hired him says so (leverage lane LV5).
        Kind::Boss => super::leverage::boss::to_you(w, him),
        Kind::Player => player_to_you(w, him),
        Kind::Recruit => recruit_to_you(w, him),
        // Where he stands against his other offers, and how he carries
        // himself, are his leverage block's (lane LV3, `leverage::recruit`).
        Kind::Transfer => "You're in the transfer portal, and he's recruiting you to his school".into(),
        Kind::Prospect => "His team may draft or sign you: he's sizing you up, and your future rides on it".into(),
        // Who the coach is to their son, in their words (lane WA2).
        Kind::Family => {
            let son = match him {
                Them::Kin(id, k) => folk::person(w, id).map(|i| (i, Them::Player(id), k)),
                _ => None,
            };
            match son {
                Some((i, kid, k)) => {
                    let n = &w.people[i].name;
                    let to = super::channels::son_word(w, i, k);
                    let what = match makeup::kind(w, kid) {
                        Kind::Recruit => "is recruiting",
                        Kind::Transfer => "is recruiting out of the transfer portal",
                        Kind::Player => "coaches",
                        _ => "coaches or recruits",
                    };
                    format!("He {what} {n}, {to}: you want what's best for him")
                }
                None => "He coaches or recruits your boy: you want what's best for him".into(),
            }
        }
        Kind::HsCoach => "He's a college coach after your players: your kids' futures come first".into(),
        Kind::Circle => "He's a coach after a young man you're close to".into(),
        Kind::Agent => {
            "You represent your client: your job is the best deal for him, and your fee comes from it".into()
        }
        Kind::Gm => "You run another club: any deal has to help your club".into(),
        Kind::OtherCoach => "He's a coach at another program: a peer, not your boss".into(),
        Kind::OtherScout => "You scout for another club: you answer to them, not to him".into(),
        Kind::Booster => "You give money to his program: you want it to buy what you care about".into(),
        Kind::Official => "You're a game official: you answer to the league, not to him".into(),
        Kind::Compliance => "You enforce the rules: you answer to the rules, not to him".into(),
        Kind::Outside => "You're not part of his program: you have your own job to do".into(),
        Kind::Partner => match crate::world::folk::dating::her_of(w, him) {
            Some(x) => crate::world::folk::dating::stakes(x),
            None => "You know the coach away from football, not through it".into(),
        },
    })
}

/// Who your coach is to a player of his, by where the player is on his
/// road (`standing::road`): a man whose college career is over has played
/// his last game for him, and what the coach tells NFL scouts is what's
/// left between them.
fn player_to_you(w: &World, him: Them) -> String {
    use super::standing::Road;
    let road = match him {
        Them::Player(id) => folk::person(w, id).map(|i| super::standing::road(w, i)),
        _ => None,
    };
    match road {
        Some(Road::DraftBound) => "He's your college coach. You've played your last game for him: what's left between you is the draft, and what he tells NFL scouts about you matters".into(),
        Some(Road::LastSeason) => "He's your coach in your last college season: he decides your role, and what he tells NFL scouts about you matters".into(),
        Some(Road::Deciding) => "He's your coach: you play for him and he decides your role, and you're weighing whether to stay or go to the draft".into(),
        _ => "He's your coach: you play for him, and he decides your role".into(),
    }
}

/// Who the coach recruiting him is to a recruit, by where he stands: still
/// open, committed to this school, committed or signed somewhere else. The
/// card said "you haven't decided where you'll play" to a recruit already
/// committed to you (the audit of 2026-11-16).
fn recruit_to_you(w: &World, him: Them) -> String {
    let p = match him {
        Them::Player(id) => folk::person(w, id).map(|i| &w.people[i]),
        _ => None,
    };
    let ours = w.seat_college();
    let signed = p.and_then(|p| p.cal.signed.as_ref().map(|s| s.program));
    let commit = p.and_then(|p| p.cal.commit.map(|c| c.0));
    match (signed, commit) {
        (Some(s), _) if Some(s) == ours => {
            "You've signed with his school: he's your coach now, and he's getting you ready to come in".into()
        }
        (Some(s), _) => format!("You've signed with {}: he coaches at another school", w.program_name(s)),
        (None, Some(c)) if Some(c) == ours => {
            "You're committed to his school, though you haven't signed yet: he wants to keep you".into()
        }
        (None, Some(c)) => format!(
            "You're committed to {}, though you haven't signed: he's trying to change your mind",
            w.program_name(c)
        ),
        // Where he stands against his other offers, and how he carries
        // himself, are his leverage block's (lane LV3, `leverage::recruit`).
        _ => "He's recruiting you: you haven't decided where you'll play".into(),
    }
}

/// Your own job, in words: head coach unless you're an assistant.
pub fn your_role(w: &World) -> String {
    makeup::your_coach(w)
        .and_then(|c| w.coaches.get(c))
        .and_then(|c| c.job)
        .map_or_else(|| "head coach".to_string(), |j| j.role.name().to_string())
}

/// What rides on this meeting for him, by the meeting and his standing.
fn this_talk(w: &World, s: &Scene, him: Them, kind: Kind, hold: Option<Holdover>) -> Option<String> {
    let about_him = s.a == u64::MAX || matches!(him, Them::Coach(c) if s.a == c as u64);
    Some(match (s.kind, kind, hold) {
        (SceneKind::Holdover, Kind::Staff, Some(Holdover::OnTheLine)) if about_him => {
            // How he makes his case is his hand's (`leverage::Leverage::stance`).
            "This meeting is about your job. He's the new head coach, and he's deciding whether to keep you or bring in his own man. You want to keep your job".into()
        }
        (_, Kind::Staff, Some(Holdover::OnTheLine)) => {
            "Your job is on the line: he's the new head coach and hasn't said yet whether you stay. You want to keep it".into()
        }
        (_, Kind::Staff, Some(Holdover::Kept)) => {
            "He kept you on from the last staff for now, but you know you're coaching for your job this spring".into()
        }
        (SceneKind::Firing, Kind::Staff, _) => {
            "He called you in with the door closed, and you can tell it may be about your job. You want to keep it".into()
        }
        // The job he's up for, by name (talk direction item 11).
        (SceneKind::Interview, _, _) => super::job::of_them(w, him).map_or_else(
            || "You're interviewing for a job on his staff: you want to show him you're the right man, if the job is right for you".into(),
            |j| j.stake(),
        ),
        (SceneKind::StaffMeeting | SceneKind::Proposal, Kind::Staff, _) => {
            "You came in to argue for something you believe in, and you want him to say yes".into()
        }
        (SceneKind::Captains, Kind::Player, _) => {
            "You came to him for the room: the team is a captain short. You want to know if the players vote a new one or he names his man".into()
        }
        (SceneKind::Reference, _, _) => {
            "He's asking you about a coach you know: you tell what you know, as fairly as you would".into()
        }
        (SceneKind::JobInterview, _, _) => {
            "He's interviewing for your head coaching job: you want the right man for your program".into()
        }
        _ => return None,
    })
}

/// Why a college coach called the high school coach (`talk::hs_call`): he
/// called, about a player he's recruiting, to learn what the tape can't
/// tell him. Before this the caller's card said only "a peer", and he
/// answered your questions about your own player as if he coached him (the
/// talks audit, 2026-11-16).
fn college_call(w: &World, s: &Scene) -> Option<String> {
    if !super::hs_call::is_call(s.kind) {
        return None;
    }
    let you = folk::scene::your_name(w);
    let kid = folk::person(w, s.a as u32).map(|i| w.people[i].name.clone()).unwrap_or_else(|| "his player".into());
    let what = match s.c {
        1 => "his grades and whether he'll qualify",
        2 => "his character: how he is off the field, how he takes coaching",
        _ => "what he's like beyond the film",
    };
    Some(format!(
        "You called {you}, the high school coach, about his player {kid}, whom your school is recruiting. You want the truth about {what}, and a high school coach who'll steer the kid your way. {you} coaches {kid}: he knows him, you don't yet"
    ))
}

/// Why his side called the coach (talk arguments, fixed along the way 1):
/// the change at the coach's school they heard about. Before this the card
/// never said, and the call opened on "we need some answers" about nothing.
fn family_call(w: &World, s: &Scene) -> Option<String> {
    let what = folk::pitch::family_change(w, s)?;
    // The call stays on its subject (`call_about`): what the change means
    // for him. Anything else waits for the coach to bring it up.
    Some(format!(
        "Your side called the coach, about {what}. You want to hear from him where that leaves you before you decide anything. That is what this call is about: you keep to it and what it means for him, and anything else waits until the coach brings it up or asks what else is on your mind"
    ))
}

/// What rides on a meeting with your boss, for him (Cain 2026-11-16: the
/// athletic director asked the coach what he'd be judged on, in the meeting
/// where he sets it): the meeting he called and the goals on the table, in
/// his own terms. The goals meeting: he sets the goals for the season and
/// the coach is judged on them at the review; the coach may argue one down
/// or take on more, and what the coach commits to, he writes down.
fn boss_talk(w: &World, s: &Scene) -> Vec<String> {
    let Some(team) = s.team.or(Team::seat(w)) else { return Vec::new() };
    let level = team.level();
    let you = folk::scene::your_name(w);
    let goals_of = |season: i32| -> Vec<String> {
        w.folk
            .goals
            .iter()
            .filter(|g| g.season == season)
            .map(|g| {
                let words = folk::commit::goal_words(w, g.kind, level);
                if g.talk && g.deal == 1 {
                    format!("{words} (his own bar: he took it on)")
                } else {
                    folk::bar_goals::said(g.tier, words, "you'd reward it, and you don't demand it")
                }
            })
            .collect()
    };
    let mut out = Vec::new();
    match s.c {
        // The season's goals meeting (and your first meeting).
        0 => {
            let season = folk::boss::goal_season(w, team);
            out.push(format!(
                "This is your goals meeting with {you}: you set his goals for the {season} season, the sheet in front of you both, and at the season's review you judge him on them. You lead with them and why you want each, then you listen and react the way a boss does: a result he commits to that you can judge, you take and write down; one you doubt, you say why, once; his plans for getting there are his job, so you react to them and don't make him prove every sentence"
            ));
            let g = goals_of(season);
            if !g.is_empty() {
                out.push(format!("Your goals for {season}: {}", g.join("; ")));
            }
            // What he commits to is weighed by the game, which tells the
            // voice when there's nothing to measure (`commit::words`); a
            // standing order to ask for a measure made the boss demand one
            // after every line (the talks audit, 2026-11-16).
            out.push(format!(
                "{you} may argue a goal down (he asks for time) or take on more; when he does, the card tells you what you did with it"
            ));
        }
        1 => {
            let season = w.dates.season;
            let g = goals_of(season);
            out.push(format!(
                "This is the midseason check-in: you look at where the season stands against the goals you set{}",
                if g.is_empty() { String::new() } else { format!(" ({})", g.join("; ")) }
            ));
        }
        2 => out.push(format!(
            "This is the season review: you judge {you} on the goals you set for {}, the sheet in front of you both",
            s.b
        )),
        3 => out.push(format!("{you} asked for this meeting: hear what he wants, then decide")),
        folk::owner_press::CODE => out.extend(folk::owner_press::stakes(w, s, &you)),
        _ => {}
    }
    out
}

/// What a coach of yours can point to, as facts he holds about himself
/// (`Topic::Job`, released when you ask about his job): his years here,
/// the team since he came, his unit's year, that he knows the players when
/// he's a holdover, and his deal.
pub fn case_facts(w: &World, c: usize) -> Vec<String> {
    let mut out = Vec::new();
    let role = facts::coach_role(w, c);
    if let Some(u) = rooms::unit(w, c) {
        out.push(match u.years {
            0 => format!("he is the {role} here, hired after the last season: he hasn't coached a game here yet"),
            1 => format!("he has been the {role} here one season"),
            n => format!("he has been the {role} here {n} seasons"),
        });
        if let Some(r) = u.record_words() {
            out.push(format!("the team is {r} since he took the job"));
        }
        if let Some(y) = u.year_words() {
            out.push(crate::text::lower_first(y.trim_end_matches('.')));
        }
    }
    if holdover(w, c).is_some() {
        out.push("he knows these players and the recruits".into());
    }
    if let Some(d) = crate::world::staff::deals::of(w, c) {
        out.push(format!("his deal runs through the {} season", d.through));
    }
    out.extend(junior_facts(w, c, false));
    out
}

/// A junior's post as he can point to it: how long he has held it, and
/// that it is year to year at the pay it carries. Nothing for a coach in a
/// full-time job.
fn junior_facts(w: &World, c: usize, you: bool) -> Vec<String> {
    let Some(j) = w.coaches.get(c).filter(|x| x.job.is_none()).and_then(|x| x.junior_now()) else {
        return Vec::new();
    };
    let (subject, own) = if you { ("you've been", "your") } else { ("he has been", "his") };
    let post = j.post.name();
    let post = format!("{} {post}", if post.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" });
    let mut out = vec![match w.year - j.since {
        0 => format!("{subject} {post} with the {} since this season began", j.group.name()),
        1 => format!("{subject} {post} with the {} for a season", j.group.name()),
        n => format!("{subject} {post} with the {} for {n} seasons", j.group.name()),
    }];
    if let Some(pay) = crate::world::folk::staffing::junior_salary(w, c) {
        out.push(format!("{own} post is year to year and pays {} a year", crate::numbers::money_said(pay)));
    }
    out
}

/// What a coach of yours can point to: his years here, the team's record
/// since he took the job, his unit's year, and his deal.
fn his_case(w: &World, c: usize, on_trial: bool) -> Vec<String> {
    let mut out = Vec::new();
    let role = facts::coach_role(w, c);
    if let Some(u) = rooms::unit(w, c) {
        let mut case = match u.years {
            0 => format!(
                "What you can point to: you're the {role} here, hired after the last season, so you haven't coached a game here yet and its results aren't yours"
            ),
            1 => format!("What you can point to: you've been the {role} here one season"),
            n => format!("What you can point to: you've been the {role} here {n} seasons"),
        };
        if let Some(r) = u.record_words() {
            case += &format!("; the team is {r} since you took the job");
        }
        if let Some(y) = u.year_words() {
            case += &format!("; {}", crate::text::lower_first(y.trim_end_matches('.')));
        }
        if on_trial {
            case += "; you know these players and the recruits";
        }
        out.push(case);
    }
    out.extend(deal_words(w, c));
    let post = junior_facts(w, c, true);
    if !post.is_empty() {
        out.push(format!("What you can point to: {}", post.join("; ")));
    }
    out
}

/// How he fights for it and how he takes it going against him, from his
/// makeup. A man whose job is on the line argues for it with reasons
/// before anything else (Cain 2026-11-16: "I do want to have those people
/// fight with reasoning more than deflecting"): his record, why it went
/// the way it did, what he'd change. He gives up only once it's final.
fn takes_a_no(m: &Makeup) -> String {
    // When he raises it: a coordinator in a sit-down about his unit asked
    // where he stood on every line, whatever the coach said (the talks
    // audit, 2026-11-16).
    let fight = "When he raises your job or your work, you fight for it with reasons: what you can point to, why it went the way it did, and what you'd change with this group. Answer his charges one by one; don't deflect and don't give up while it's still open. When he's on something else, you're on it with him";
    let then = if m.temper >= 14.0 {
        "If he makes it final, you take it hard, and he hears it, though you stay a pro about it"
    } else if m.ego >= 14.0 {
        "You won't beg, but you argue on your record; if he makes it final, you tell him he's making a mistake"
    } else if m.loyalty >= 13.0 {
        "You argue through your players and recruits, what they need and what you've built with them; if he makes it final, you ask about them before yourself"
    } else {
        "If he makes it final, you keep your dignity and ask what comes next: your deal, your players"
    };
    format!("{fight}. {then}")
}

/// What the talk is about from your side, for the talk page: only what a
/// coach in your seat would know of his situation (his standing with you,
/// the meeting, his deal, the portal, the draft), never a want by name or
/// a hidden number. Empty when there is nothing past an ordinary talk.
pub fn situation(w: &World, s: &Scene, him: Them) -> Vec<String> {
    let mut out = Vec::new();
    match him {
        Them::Coach(c) if makeup::kind(w, him) == Kind::Staff => {
            match (holdover(w, c), s.kind) {
                (Some(Holdover::OnTheLine), _) => out.push(
                    "He's a holdover from the last staff, and his job is on the line: you haven't said yet whether he stays."
                        .to_string(),
                ),
                (Some(Holdover::Kept), _) => {
                    out.push("You kept him from the last staff for now; he's coaching for his job.".to_string())
                }
                (None, SceneKind::Firing) => out.push("You called him in about his job.".to_string()),
                _ => {}
            }
            if let Some(d) = crate::world::staff::deals::of(w, c)
                && d.through <= w.year
            {
                out.push("His deal ends after this season.".to_string());
            }
        }
        Them::Player(id) => {
            use super::standing::{self, Road};
            let Some(i) = folk::person(w, id) else { return out };
            let p = &w.people[i];
            // Where he is on his road, the way his coach knows it: a man
            // in his last season isn't weighing the draft, it's next.
            let road = standing::road(w, i);
            if p.cal.portal.is_some() && !road.college_ends() {
                out.push("He's in the transfer portal.".to_string());
            }
            match road {
                Road::DraftBound if p.stage == crate::world::Stage::Declared => {
                    out.push("He's declared for the draft.".to_string())
                }
                Road::DraftBound => {
                    out.push("His college career is over: no eligibility left, and the draft is next.".to_string())
                }
                Road::LastSeason => out
                    .push("This is his last college season: no eligibility after it, and the draft is next.".to_string()),
                Road::Deciding => out.push(
                    "He's eligible for the next draft and can declare by the deadline, so where he'd go is likely on his mind."
                        .to_string(),
                ),
                Road::Returning => {
                    out.push("He's back for another season: the deadline to declare has passed.".to_string())
                }
                _ => {}
            }
        }
        _ => {}
    }
    out
}
