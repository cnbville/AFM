//! The storyline engine (update 2, lane 1): the catalogue reads whole, every
//! line in the bank belongs to a kind and a beat and names only values the
//! stories fill, every kind can be told from spark to end, and a story you
//! are in plays through your moves to a chapter that pays.

use std::collections::BTreeSet;

use crate::positions::Position;
use crate::world::seat::{Job, You};
use crate::world::stories::TeamKey;
use crate::world::storylines::catalogue::{CATALOGUE, by_key};
use crate::world::storylines::moves::{self, Move};
use crate::world::storylines::{self as sl, Family, K, Part, Phase, Spot, Who, view};
use crate::world::{World, WorldOptions};

const BANK: &str = include_str!("../../../../data/lines/stories/storylines.txt");
const TELL: &str = include_str!("../world/storylines/tell.rs");
const TEAM_FILL: &str = include_str!("../world/stories/mod.rs");

/// The bank's storyline keys, each with its templates.
fn bank() -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    for raw in BANK.lines() {
        let l = raw.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        if let Some(head) = l.strip_prefix('[').and_then(|x| x.strip_suffix(']')) {
            let key = head.split_once('@').map_or(head, |x| x.0).trim().to_string();
            out.push((key, Vec::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push(l.to_string());
        }
    }
    out
}

/// The literal names a source file sets on a fill: `.set("name"`.
fn literal_sets(src: &str) -> BTreeSet<String> {
    let after = |call: &'static str| src.split(call).skip(1).filter_map(|s| s.split_once('"').map(|x| x.0.to_string()));
    after(".set(\"").chain(after(".tag(\"")).collect()
}

#[test]
fn the_catalogue_reads_whole() {
    assert_eq!(CATALOGUE.len(), K::ALL.len());
    assert_eq!(CATALOGUE.len(), 117, "the design names 111 kinds, and update 2's chases six more");
    let mut keys = BTreeSet::new();
    for (k, d) in CATALOGUE.iter().enumerate() {
        assert!(keys.insert(d.key), "{} twice", d.key);
        assert_eq!(by_key(d.key), Some(k as u16));
        assert_eq!(K::ALL[k].def().key, d.key);
        assert!(!d.name.is_empty() && !d.question.is_empty(), "{}", d.key);
        assert!(d.levels != 0 && d.quiet > 0, "{}", d.key);
        assert!(!d.endings.is_empty(), "{} has no ending", d.key);
        for (e, v) in d.endings {
            assert!((-1.0..=1.0).contains(v), "{}.{e}", d.key);
        }
        assert!(!d.real.is_empty(), "{} names no real story it is drawn from", d.key);
    }
    for f in Family::ALL {
        let n = CATALOGUE.iter().filter(|d| d.family == f).count();
        assert!(n >= 3, "{} has {n} kinds", f.name());
    }
}

#[test]
fn every_line_belongs_to_a_kind_and_a_beat() {
    let kinds: BTreeSet<&str> = CATALOGUE.iter().map(|d| d.key).collect();
    let fams: BTreeSet<&str> = Family::ALL.iter().map(|f| f.key()).collect();
    let beats = [
        "seed", "spark", "report", "leak", "quote", "post", "radio", "column", "jab", "move", "denial", "fact", "peak",
        "end", "fizzle", "callback", "memo", "fans", "private", "chapter", "legacy", "fixer",
    ];
    for (key, lines) in bank().iter().filter(|(k, _)| k.starts_with("sl.")) {
        let parts: Vec<&str> = key.split('.').collect();
        assert!(parts.len() >= 3, "{key}: too short");
        let head = parts[1];
        assert!(
            head == "any" || head == "name" || kinds.contains(head) || fams.contains(head),
            "{key}: no kind or family {head}"
        );
        assert!(beats.contains(&parts[2]), "{key}: no beat {}", parts[2]);
        assert!(!lines.is_empty(), "{key} has no lines");
        // An ending's key names one of its kind's endings.
        if parts[2] == "end" && parts.len() > 3 && kinds.contains(head) {
            let d = &CATALOGUE[by_key(head).unwrap() as usize];
            assert!(d.endings.iter().any(|(e, _)| *e == parts[3]), "{key}: {head} has no ending {}", parts[3]);
        }
    }
    // Every kind has its own spark, and an end line for each of its endings.
    let have: BTreeSet<String> = bank().into_iter().map(|x| x.0).collect();
    for d in CATALOGUE.iter() {
        assert!(have.contains(&format!("sl.{}.spark", d.key)), "{} has no spark line", d.key);
        for (e, _) in d.endings {
            assert!(
                have.contains(&format!("sl.{}.end.{e}", d.key))
                    || have.contains(&format!("sl.any.end.{e}"))
                    || have.contains(&format!("sl.{}.end", d.key)),
                "{}.{e} has no end line",
                d.key
            );
        }
    }
    for b in ["spark", "report", "leak", "radio", "column", "jab", "fans", "post", "peak", "end", "fizzle"] {
        assert!(have.contains(&format!("sl.any.{b}")), "no sl.any.{b} to fall back on");
    }
}

#[test]
fn every_line_names_values_the_stories_fill() {
    // What `tell::fill` sets by name, what the team fill sets, and the
    // names it sets from variables (the cast, the counts, the kind's word).
    let mut known = literal_sets(TELL);
    known.extend(literal_sets(TEAM_FILL));
    for k in [
        "lead",
        "lead_last",
        "lead_first",
        "lead_pos",
        "rival",
        "rival_last",
        "rival_first",
        "rival_pos",
        "n",
        "n2",
        "n3",
        "n4",
        "trophy",
        "conf",
        "holder",
        "pos",
        "award",
        "allit_first",
        "allit_last",
    ] {
        known.insert(k.to_string());
    }
    let mut unknown = BTreeSet::new();
    for (key, lines) in bank().iter().filter(|(k, _)| k.starts_with("sl.")) {
        for l in lines {
            assert_eq!(l.matches('{').count(), l.matches('}').count(), "{key}: unbalanced braces in {l}");
            for name in l.split('{').skip(1).filter_map(|s| s.split_once('}').map(|x| x.0)) {
                if !known.contains(name) {
                    unknown.insert(format!("{key}: {{{name}}}"));
                }
            }
        }
    }
    assert!(unknown.is_empty(), "lines name values no story fills, so they are never used: {unknown:?}");
}

/// A tiny world in 2037 with you as an NFL head coach.
fn nfl_world() -> (World, usize) {
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    let t = (0..w.clubs.len())
        .filter(|&t| crate::world::franchise::active_in(&w, t, w.year))
        .max_by_key(|&t| w.clubs[t].roster.len())
        .unwrap();
    let teaching = vec![12.0; crate::world::coach::GROUP_COUNT];
    let you: You = serde_json::from_value(serde_json::json!({
        "name": "Test Coach", "age": 45, "ethnicity": "White", "home_state": 0, "ex_pro": false, "reputation": 60.0,
        "teaching": teaching, "scheme": 12.0, "game_management": 12.0,
        "motivation": 12.0, "discipline": 12.0, "recruiting": 12.0, "network": 12.0, "relationships": 12.0,
        "style": { "risk": 10.0, "freedom": 10.0, "physical": 10.0, "ball_hunting": 10.0, "mould": 10.0 },
        "yours": { "play_calling": 12.0, "adaptation": 12.0, "evaluation": 12.0, "negotiating": 12.0 }
    }))
    .unwrap();
    w.start_career(&you, Job::Nfl(t), 7);
    (w, t)
}

/// A public quarterback battle on your team: the starter against the next
/// man up.
fn qb_battle(w: &mut World, t: usize) -> u32 {
    let mut qbs: Vec<usize> =
        w.clubs[t].roster.iter().copied().filter(|&i| w.people[i].player.position == Position::QB).collect();
    let rest: Vec<usize> = w.clubs[t].roster.iter().copied().filter(|i| !qbs.contains(i)).collect();
    qbs.extend(rest);
    let (a, b) = (w.people[qbs[0]].player.id, w.people[qbs[1]].player.id);
    let team = TeamKey::Nfl(t as u16);
    let spot = Spot::new(K::QbBattle, sl::subj(sl::tcode(team), w.year as u64))
        .team(team)
        .lead(Who::Player(a))
        .rival(Who::Player(b))
        .public();
    sl::notice(w, spot).expect("the battle opens")
}

#[test]
fn a_story_on_your_team_is_yours_and_reads_whole() {
    let (mut w, t) = nfl_world();
    let id = qb_battle(&mut w, t);
    let s = w.storylines.get(id).unwrap().clone();
    assert_eq!(s.you, Some(Part::Decider), "your team's battle is yours to decide");
    assert!(s.public && s.near && s.phase == Phase::Spark);
    assert!(view::mine(&w).iter().any(|x| x.id == id));
    let q = view::question(&w, &s);
    assert!(q.contains("quarterback") && !q.contains('{'), "{q}");
    let spark = s.beats.first().expect("a spark beat");
    assert!(!spark.text.is_empty() && !spark.text.contains('{'), "{}", spark.text);
    // Each move the page offers has its effects read off it: heat first,
    // three at most.
    let opts = view::choices(&mut w, id);
    assert!(opts.len() >= 3, "{} moves", opts.len());
    for o in &opts {
        assert!(!o.chips.is_empty() && o.chips.len() <= 3, "{:?}", o.chips);
        let first = &o.chips[0].0;
        assert!(first.starts_with("heat") || first == "cools it a little" || first == "stays private", "{first}");
    }
    let back = moves::chips(&w, &s, Move::Back);
    assert!(back.iter().any(|c| c.0.contains("starts, said in public")), "{back:?}");
}

#[test]
fn your_move_becomes_a_beat_and_a_good_ending_pays() {
    let (mut w, t) = nfl_world();
    let id = qb_battle(&mut w, t);
    let beats = w.storylines.get(id).unwrap().beats.len();
    let said = view::choose(&mut w, id, Move::Back.code()).expect("the move is open");
    assert!(!said.is_empty());
    let s = w.storylines.get(id).unwrap();
    assert!(s.beats.len() > beats, "your words are a beat");
    assert_eq!(s.moves, 1);
    // Hot, handled well, won by the man you backed.
    {
        let k = w.storylines.idx(id).unwrap();
        let s = &mut w.storylines.open[k];
        s.heat = 80.0;
        s.peak_heat = 80.0;
        s.handled = 0.6;
    }
    let bank0: f32 = w.storylines.credit.bank.iter().sum();
    sl::close(&mut w, id, "won_job", None);
    // The answer itself is a loud beat: the lesson reads the story's peak
    // with it.
    let peak = w.storylines.get(id).unwrap().peak_heat;
    assert!(peak >= 80.0);
    let c = &w.storylines.credit;
    let lesson: f32 = c.bank.iter().sum::<f32>() - bank0;
    let want = (0.25 + 0.75 * peak / 100.0).clamp(0.25, 1.0);
    assert!((lesson - want).abs() < 1e-3, "0.25 + 0.75 x the peak heat in lesson points: {want}, got {lesson}");
    assert_eq!(c.chapters.len(), 1, "a hot story you saw through writes a chapter");
    let ch = &c.chapters[0];
    assert!(!ch.title.is_empty() && !ch.text.is_empty() && !ch.question.is_empty());
    assert!(ch.paid.iter().any(|p| p.0 == "Reputation, of 20" && p.1.starts_with('+')), "{:?}", ch.paid);
    assert!(ch.paid.iter().any(|p| p.0.starts_with("Lesson points into")), "{:?}", ch.paid);
    assert!(ch.left.iter().any(|l| l.0 == "memento"), "a story this hot leaves a keepsake: {:?}", ch.left);
    assert!(ch.left.iter().any(|l| l.0 == "tie"), "the man you saw through it is tied to you: {:?}", ch.left);
    assert!(!ch.beats.is_empty() && ch.beats.windows(2).all(|x| x[0].0 <= x[1].0), "beats oldest first");
    let ended = w.storylines.get(id).unwrap();
    assert_eq!(ended.phase, Phase::Resolved);
    assert!(view::ended_text(ended).is_some_and(|t| !t.is_empty()));
}

#[test]
fn a_bad_ending_costs_and_a_quiet_story_pays_nothing() {
    let (mut w, t) = nfl_world();
    let id = qb_battle(&mut w, t);
    {
        let k = w.storylines.idx(id).unwrap();
        let s = &mut w.storylines.open[k];
        s.heat = 50.0;
        s.peak_heat = 50.0;
        s.handled = -0.6;
    }
    let bank0: f32 = w.storylines.credit.bank.iter().sum();
    sl::close(&mut w, id, "split", None);
    let c = &w.storylines.credit;
    assert_eq!(c.bank.iter().sum::<f32>(), bank0, "no lesson from a story that went badly");
    let ch = c.chapters.last().expect("heat 50 still writes a chapter");
    assert!(ch.paid.iter().any(|p| p.0 == "Reputation, of 20" && p.1.starts_with('\u{2212}')), "{:?}", ch.paid);
    // A second battle the next season that stays cool writes nothing.
    let (mut w, t) = nfl_world();
    let id = qb_battle(&mut w, t);
    {
        let k = w.storylines.idx(id).unwrap();
        let s = &mut w.storylines.open[k];
        s.heat = 12.0;
        s.peak_heat = 12.0;
    }
    sl::close(&mut w, id, "kept_job", None);
    assert!(w.storylines.credit.chapters.is_empty(), "a cool story leaves no chapter");
}

#[test]
fn the_job_read_names_what_a_job_hands_you() {
    let (mut w, t) = nfl_world();
    let id = qb_battle(&mut w, t);
    {
        let k = w.storylines.idx(id).unwrap();
        w.storylines.open[k].heat = 75.0;
    }
    let read = sl::credit::job_read(&mut w, TeamKey::Nfl(t as u16));
    assert!(read.volatility > 0.0, "a hot public story unsettles the job");
    assert!(read.stories.iter().any(|s| s.id == id), "the battle comes with the job");
    assert!(!read.word.is_empty());
}

/// The lines "how it went" opens with: how that one answer landed.
const LANDED: [&str; 6] = [
    "It lands the way you meant it.",
    "It doesn't land well. The clips the next morning say so.",
    "The clips the next morning are split.",
    "The writers fill the space themselves.",
    "Nothing reaches the papers. Inside the building, people noticed.",
    "By morning a writer has it, without your name on it.",
];

/// Ambitions said out loud are each asked in their own terms, with answers
/// about that goal, and how it went says how the answer landed, never just
/// the move's name (minor bug 178: every ambition asked "Can he do what he
/// said he came to do?" and offered "They earned it", then "Praise.").
#[test]
fn an_ambition_is_asked_and_answered_in_its_own_terms() {
    use crate::world::legacy::{self, ambitions};
    let (mut w, _) = nfl_world();
    legacy::hire_check(&mut w);
    let offers = w.legacy.picker.as_ref().map(|p| p.offers.clone()).unwrap_or_default();
    assert!(offers.len() >= 3, "a new job offers ambitions: {}", offers.len());
    for &id in offers.iter().take(3) {
        ambitions::pick(&mut w, id, true).unwrap();
        ambitions::loud(&mut w, id, true).unwrap();
    }
    ambitions::keep(&mut w, false).unwrap();
    let ids: Vec<u32> = w.legacy.ambitions.iter().filter_map(|a| a.story).collect();
    assert_eq!(ids.len(), 3, "each ambition said out loud is a story");
    let mut asked = BTreeSet::new();
    for &id in &ids {
        let s = w.storylines.get(id).unwrap().clone();
        let goal = ambitions::goal(&w, ambitions::of_story(&w, &s).expect("the story knows its ambition"));
        let q = view::question(&w, &s);
        assert!(q.contains(&goal) && !q.contains('{'), "{q} / {goal}");
        asked.insert(q);
        let opts = view::choices(&mut w, id);
        assert!(opts.len() >= 3, "{} answers", opts.len());
        for o in &opts {
            assert!(!o.label.contains("earned it") && !o.label.contains("during the season"), "{}", o.label);
        }
    }
    assert_eq!(asked.len(), 3, "each ambition asks its own question: {asked:?}");
    let opts = view::choices(&mut w, ids[0]);
    let out = view::choose(&mut w, ids[0], opts[0].code).unwrap();
    assert!(LANDED.contains(&out[0].as_str()), "how it went opens with how it landed: {out:?}");
    assert!(out.iter().all(|l| l.len() > 12), "no bare move names: {out:?}");
}

/// Every story about you that the stock answers don't fit gets its own:
/// no "They earned it" to "Has he lost the locker room?" (bug 178).
#[test]
fn stories_about_you_are_answered_in_their_own_terms() {
    let (mut w, t) = nfl_world();
    let team = TeamKey::Nfl(t as u16);
    let you = w.career.as_ref().unwrap().coach as u32;
    let player = w.people[w.clubs[t].roster[0]].player.id;
    let kinds = [
        K::RoomRift,
        K::PublicFeud,
        K::Rebuild,
        K::Graveyard,
        K::BulletinBoard,
        K::OwnerLeash,
        K::SchemeNamed,
        K::DraftVerdict,
        K::CoachFarewell,
        K::QuickExit,
    ];
    let mut opened = 0;
    for (n, kind) in kinds.into_iter().enumerate() {
        // A lead holds three stories at a time: clear yours between kinds.
        w.storylines.open.retain(|x| x.lead() != Some(Who::Coach(you)));
        let mut spot = Spot::new(kind, sl::subj(you as u64, 900 + n as u64)).team(team).lead(Who::Coach(you)).public();
        if kind == K::PublicFeud {
            spot = spot.rival(Who::Player(player));
        }
        let Some(id) = sl::notice(&mut w, spot) else { continue };
        opened += 1;
        let opts = view::choices(&mut w, id);
        assert!(opts.len() >= 3, "{kind:?}: {} answers", opts.len());
        for o in &opts {
            assert!(!o.label.contains("earned it") && !o.label.contains('{'), "{kind:?}: {}", o.label);
            assert!(
                !o.chips.iter().any(|c| c.0.contains("trust +") && c.0.contains("Coach")),
                "{kind:?}: {:?}",
                o.chips
            );
        }
    }
    assert!(opened >= 8, "{opened} of {} opened in the NFL", kinds.len());
}

/// Your coach is he or she as you set it up (bug 178's follow-up, Cain's
/// yes 2026-11-02): the stories, the fans and the records about you say it,
/// and every other coach stays he.
#[test]
fn a_coach_set_up_as_she_is_she_in_the_worlds_words() {
    use crate::world::folk::voice::{self, Facts};
    use crate::world::pronoun::{self, Pro};
    let (mut w, t) = nfl_world();
    assert_eq!(pronoun::you(&w).he(), "he", "a career from before the choice reads as he");
    w.career.as_mut().unwrap().you.she = true;
    let you = w.career.as_ref().unwrap().coach;
    assert_eq!((pronoun::you(&w).he(), pronoun::coach(&w, you).his()), ("she", "her"));
    let other = (0..w.coaches.len()).find(|&c| c != you).unwrap();
    assert_eq!(pronoun::coach(&w, other).he(), "he");
    // A story with you as its lead fills {he} {his} {He} {man} with hers.
    let spot =
        Spot::new(K::RoomRift, sl::subj(you as u64, 990)).team(TeamKey::Nfl(t as u16)).lead(Who::Coach(you as u32));
    let id = sl::notice(&mut w, spot.public()).expect("the story opens");
    let s = w.storylines.get(id).unwrap().clone();
    let f = crate::world::storylines::tell::fill(&w, &s);
    assert_eq!(
        [f.get("he"), f.get("his"), f.get("He"), f.get("man")],
        [Some("she"), Some("her"), Some("She"), Some("woman")]
    );
    // A line naming the head coach's pronouns says hers, with its capital
    // where it opens a sentence; a line said to you with no coach named
    // speaks of you.
    let mut rng = crate::rng::Rng::new(7);
    let mut facts = Facts::new();
    facts.set("coach", "Coach Hale");
    facts.coach(pronoun::coach(&w, you));
    let line = voice::fill("{coach} did {coach_his} job. {coach_he} knows it.", &facts, &mut rng, Pro::HE);
    assert_eq!(line, "Coach Hale did her job. She knows it.");
    assert_eq!(voice::fill("Give {coach_him} time.", &Facts::new(), &mut rng, pronoun::you(&w)), "Give her time.");
    // The world's stored reasons stay its keys; what you read is in your words.
    assert_eq!(Pro::SHE.say("not retained when his contract ran out"), "not retained when her contract ran out");
    assert_eq!(Pro::HE.say("retired for his health"), "retired for his health");
    assert_eq!(pronoun::to_you("fired after his prove-it year"), "fired after your prove-it year");
    // Your coach speaks as she: no line written for a man.
    let sp = voice::Speaker::coach(&w, you);
    assert!(sp.tags.contains(&"she"));
}

/// Developer loop DL8: a guard opens a rise story on his grade alone, and
/// the story names where he came from (his round, how often every club
/// passed on him, his stars, who offered first) and you when he is your
/// find.
#[test]
fn a_late_round_guard_rises_on_his_grade_and_his_story_names_where_he_came_from() {
    use crate::world::ground::finds::Find;
    use crate::world::storylines::detect::rises;
    let (mut w, t) = nfl_world();
    let year = w.year;
    // Every interior lineman on a roster starts six games: an ordinary
    // grade for all, the best in the league for one.
    let guards: Vec<usize> = (0..w.clubs.len())
        .flat_map(|c| w.clubs[c].roster.clone())
        .filter(|&i| w.people[i].player.position == Position::IOL && w.people[i].pro.is_some())
        .collect();
    assert!(guards.len() > 20, "the test world has its guards");
    let star = *w.clubs[t]
        .roster
        .iter()
        .find(|&&i| w.people[i].player.position == Position::IOL && w.people[i].pro.is_some())
        .expect("your club has a guard");
    for &i in &guards {
        let s = w.people[i].pro.as_mut().unwrap().season_mut(year);
        (s.games, s.starts, s.stats.graded) = (6, 6, 360);
        s.stats.grade_sum = if i == star { 60.0 } else { 5.0 + (i % 7) as f64 };
    }
    let prog = (0..w.programs.len()).find(|&j| !w.programs[j].name(w.options.names).is_empty()).unwrap();
    let you = w.career.as_ref().unwrap().coach;
    let id = {
        let p = &mut w.people[star];
        let c = p.pro.as_mut().unwrap();
        c.draft = Some((year - 1, 5, 151, t));
        c.first_year = year - 1;
        p.stars = 2;
        p.walk_on = false;
        p.cal.offers = vec![prog];
        p.cal.early_offers = Vec::new();
        p.player.id
    };
    let date = crate::calendar::Date::ymd(year - 6, 9, 1);
    w.ground.finds.push(Find {
        kid: id,
        name: w.people[star].name.clone(),
        pos: Position::IOL,
        school: 0,
        class_of: year - 5,
        prog: prog as u32,
        date,
        stars: 2,
        offers: 0,
        top: 0,
        pay: 1.0,
        teller: None,
        tipper: None,
        man: None,
        you: you as u32,
        steps: 0,
        blooms: Vec::new(),
        lost: None,
        setback: None,
    });
    let reads = rises::nfl_reads(&w);
    let me = reads.iter().find(|r| r.i == star).expect("a starter has a read");
    assert_eq!(me.rank, 1, "the best grade at his spot ranks first among guards");
    rises::nfl(&mut w);
    let s = w
        .storylines
        .open
        .iter()
        .find(|s| s.kind == K::LateRoundGem.id() && s.lead_player() == Some(id))
        .expect("a fifth-round guard graded best in the league opens a late-round gem")
        .clone();
    let text: Vec<&str> = s.beats.iter().map(|b| b.text.as_str()).collect();
    let all = text.join(" ");
    assert!(all.contains("graded as the best guard in the league"), "{all}");
    assert!(all.contains("in the fifth round, No. 151 overall"), "{all}");
    assert!(all.contains("Every club passed on him at least four times."), "{all}");
    assert!(all.contains("a two-star recruit") && all.contains("was his only offer"), "{all}");
    assert!(all.contains("Test Coach offered him at") && all.contains("before anyone else had"), "{all}");
    let f = crate::world::storylines::tell::fill(&w, &s);
    assert_eq!(f.get("spot_rank"), Some("the best guard in the league"));
    assert_eq!(f.get("passed"), Some("Every club passed on him at least four times."));
    // A second week at the top counts the weeks he has held it.
    rises::nfl(&mut w);
    let s = w.storylines.get(w.storylines.find_id(K::LateRoundGem, id as u64).unwrap()).unwrap();
    assert_eq!(s.nums[3], 2, "two weeks as the league's best guard");
    assert!(s.beats.iter().any(|b| b.text.contains("for two weeks running")));
}

/// Developer loop DL8: the read weighs a blocker on film alone, a passer
/// on his stats, each against the ten best at his own spot.
#[test]
fn every_spot_is_read_against_its_own_best() {
    use crate::world::storylines::detect::rises;
    // (index, id, position, stats, film, film weight)
    let mut cands = Vec::new();
    for k in 0..12u32 {
        cands.push((k as usize, k, Position::IOL, 0.0, 10.0 + k as f64, 1.0));
        cands.push((100 + k as usize, 100 + k, Position::QB, 50.0 + 10.0 * k as f64, 99.0 - k as f64, 0.0));
    }
    let reads = rises::ranked(cands);
    let rank = |id: u32| reads.iter().find(|r| r.id == id).unwrap().rank;
    assert_eq!((rank(11), rank(0)), (1, 12), "the guard with the best film is first among guards");
    assert_eq!((rank(111), rank(100)), (1, 12), "the passer with the best stats is first among passers");
}
