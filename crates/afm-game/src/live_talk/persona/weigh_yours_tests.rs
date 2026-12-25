//! Talks that weigh what you say, lane WA4 (`docs/design/talk-arguments.md`):
//! your players, one on one and in a room. A player knows his snaps, the
//! chart, his own season and the team's, so a fact argued for one of his
//! wants is true and he knows it, or a lie he catches. A true one counts
//! more than the same warm words with nothing behind them; a lie reassures
//! nothing and costs his trust (in a room, every man's); the same point
//! again in the talk adds little; and the voice hears the verdict.

use afm_engine::game::stats::{GameStats, StatLine};
use afm_engine::world::folk::claims::{self, Stated, Truth};
use afm_engine::world::folk::persona::Them;
use afm_engine::world::folk::persona::ear::Item;
use afm_engine::world::folk::persona::talk::store;
use afm_engine::world::folk::{self, Team, seen};
use afm_engine::world::program::ProgramSeason;
use afm_engine::world::seat::SeatGame;
use afm_engine::world::{Stage, World};
use serde_json::{Value, json};

use super::super::{ear::EAR, voice::VOICE};
use super::tests::{ear, game, item_tag, ok, say, scene_of, talk, trust, voice};
use crate::Game;

/// A claim on the ear's form, said for one of his wants (item 1).
fn argued(kind: &str, value: &str, want: &str) -> Value {
    json!({ "act": "claim", "topic": "Nothing", "about": "", "claim": kind, "value": value, "speaks_to": want,
        "deal": "none", "what": "", "when": "", "words": "" })
}

/// `n` of your games in the last weeks, with him on all 60 of his side's
/// snaps (a start) and `line` as the rest of his line.
pub(super) fn games(g: &mut Game, him: u32, n: i32, line: &StatLine) {
    let w = g.world.as_mut().unwrap();
    let team = Team::seat(w).unwrap();
    let Team::College(p) = team else { panic!("a college seat") };
    let other = (0..w.programs.len()).find(|&k| k != p).unwrap();
    let pos = w.people[folk::person(w, him).unwrap()].player.position;
    let side = |l: &mut StatLine, n: u32| {
        if seen::offense(pos) {
            l.snaps_off = n;
        } else {
            l.snaps_def = n;
        }
    };
    for k in 1..=n {
        let mut stats = GameStats::default();
        let mut mine = line.clone();
        side(&mut mine, 60);
        stats.players[0].insert(him, mine);
        let mut mate = StatLine::default();
        side(&mut mate, 60);
        stats.players[0].insert(u32::MAX - 7, mate);
        let date = w.today.add(-7 * k);
        w.seat_games.push(SeatGame {
            date,
            level: team.games_level(),
            teams: [p, other],
            names: ["Us".into(), "Them".into()],
            stats,
            replay: Vec::new(),
            marks: Vec::new(),
            gone: Vec::new(),
            spread: None,
            neutral: false,
            talks: Default::default(),
            whistle: None,
            mine: Some(0),
            hurt: Vec::new(),
            rested: Vec::new(),
        });
    }
    // You coached them: in the job since the offseason before their season.
    let s = w.season_of(w.today.add(-7 * n));
    let k = w.career.as_ref().unwrap().coach;
    let job = w.coaches[k].job.as_mut().unwrap();
    job.since = s - 1;
    job.first = s;
}

/// Your program's last season on the record: `won`-`lost`.
fn last_season(w: &mut World, won: u32, lost: u32) {
    let Some(Team::College(p)) = Team::seat(w) else { panic!("a college seat") };
    let year = w.year - 1;
    w.programs[p].seasons.retain(|s| s.year != year);
    w.programs[p].seasons.push(ProgramSeason {
        year,
        wins: won,
        losses: lost,
        conference_title: false,
        national_title: false,
        coach: None,
        strength: 0.0,
        totals: Default::default(),
        conference_won: None,
        conference: None,
        division: None,
        points: [0, 0],
        vacated: 0,
        post: Default::default(),
        share: None,
        sides: None,
        rooms: None,
    });
}

fn voice_card(f: &afm_ai::Fake) -> String {
    super::n7_tests::last_cards(f).1
}

/// Every voice card sent after the first `from` calls: in a room, the man
/// who answers first and the one who speaks up after him.
fn voice_cards(f: &afm_ai::Fake, from: usize) -> String {
    f.asked().iter().skip(from).filter(|r| r.label == VOICE).map(|r| r.user.clone()).collect::<Vec<_>>().join("\n")
}

/// Items 2 and 3, one on one: the same warm words on his want, alone, with
/// a true fact he knows behind them, and with one he knows is false.
#[test]
fn a_true_fact_counts_more_than_the_words_alone_and_a_lie_reassures_nothing() {
    let mut lifts = Vec::new();
    for arm in ["words", "true", "lie"] {
        let (mut g, f, him) = game(&format!("wa4-one-{arm}"), true);
        let f = f.unwrap();
        games(&mut g, him, 4, &StatLine::default());
        let sid = talk(&mut g, him, "role");
        let want = item_tag(&g, sid, "what he wants");
        let acts = match arm {
            "words" => vec![],
            "true" => vec![argued("stat", "started all four games", &want)],
            _ => vec![argued("stat", "started all eight games", &want)],
        };
        f.push(EAR, Ok(ear(acts, vec![json!({"on": "", "item": want, "how": "reassured"})], false)));
        f.push(VOICE, Ok(voice("Appreciate that, Coach.", "")));
        let before = trust(&g, him);
        let v = say(&mut g, sid, "You've started every game for us. You're our guy.");
        assert_eq!(v["state"], "done", "{v}");
        lifts.push(trust(&g, him) - before);
        let heard = v["heard"].as_str().unwrap_or_default().to_string();
        let card = voice_card(&f);
        match arm {
            "words" => {
                assert!(!heard.contains("argument") && !heard.contains("claim"), "{heard}");
                assert!(!card.contains("The coach argued"), "{card}");
            }
            "true" => {
                assert!(heard.contains("a true argument he knows"), "{heard}");
                assert!(card.contains("The coach argued \"started all four games\", for your"), "{card}");
                assert!(card.contains("True, and you know it"), "{card}");
            }
            _ => {
                assert!(heard.contains("a claim he knows is false"), "{heard}");
                assert!(card.contains("That isn't so, and you know it"), "{card}");
            }
        }
    }
    assert!(lifts[1] > lifts[0], "a true fact counts more than the words alone: {lifts:?}");
    assert!(lifts[2] < 0.0, "a lie he caught reassures nothing and costs trust: {lifts:?}");
}

/// Item 3: a point already made in the talk adds little, and he says so.
#[test]
fn the_same_point_again_in_the_talk_is_one_he_has_heard() {
    let (mut g, f, him) = game("wa4-again", true);
    let f = f.unwrap();
    games(&mut g, him, 4, &StatLine::default());
    let sid = talk(&mut g, him, "role");
    let want = item_tag(&g, sid, "what he wants");
    let mut lifts = Vec::new();
    for n in 0..2 {
        f.push(EAR, Ok(ear(vec![argued("stat", "started all four games", &want)], vec![], false)));
        f.push(VOICE, Ok(voice("Yes, Coach.", "")));
        let before = trust(&g, him);
        let v = say(&mut g, sid, "You've started all four games.");
        assert_eq!(v["state"], "done", "{v}");
        lifts.push(trust(&g, him) - before);
        let heard = v["heard"].as_str().unwrap_or_default().to_string();
        if n == 0 {
            assert!(heard.contains("a true argument he knows"), "{heard}");
        } else {
            assert!(heard.contains("an argument he's heard from you already"), "{heard}");
            let card = voice_card(&f);
            assert!(card.contains("he has made that point to you already in this talk"), "{card}");
        }
    }
    assert!(lifts[1] < lifts[0], "the second time counts less: {lifts:?}");
}

/// Item 2: what a player can check, as the game checks it. His own season
/// and a teammate's from your games, your record out of season (last
/// season's, which before this read false all spring), your titles.
#[test]
fn a_player_checks_his_season_your_record_and_your_titles() {
    let (mut g, _, him) = game("wa4-checks", false);
    // A season grade near 78 (`StatLine::grade`).
    let line = StatLine { rec: 3, targets: 5, rec_yds: 40.0, graded: 40, grade_sum: 7.0, ..StatLine::default() };
    games(&mut g, him, 4, &line);
    let sid = talk(&mut g, him, "role");
    let w = g.world.as_mut().unwrap();
    last_season(w, 10, 3);
    let Some(Team::College(p)) = Team::seat(w) else { panic!() };
    w.programs[p].conference_titles = 2;
    let w = g.world.as_ref().unwrap();
    let s = scene_of(&g, sid);
    let check = |kind: &str, value: &str| {
        claims::check::fact(w, &s, &Stated { kind: kind.into(), about: None, value: value.into(), want: None })
    };
    // His season: games and starts he counts exactly, catches within a
    // tenth, a grade by its word.
    assert_eq!(check("stat", "started four games"), Truth::True);
    assert_eq!(check("stat", "started six games"), Truth::False);
    assert_eq!(check("stat", "12 catches"), Truth::True);
    assert_eq!(check("stat", "20 catches"), Truth::False);
    assert_eq!(check("stat", "only 5 catches"), Truth::False, "said as a jab, under the real count");
    assert_eq!(check("stat", "started four games and graded well"), Truth::True);
    assert_eq!(check("stat", "started four games and graded poorly"), Truth::False);
    // A team's number isn't his.
    assert_eq!(check("stat", "we average 12 catches a game"), Truth::Unknown);
    // Your record before the first game: last season's.
    assert_eq!(check("record", "went 10-3 last season"), Truth::True);
    assert_eq!(check("record", "10-3"), Truth::True);
    assert_eq!(check("record", "went 12-1 last year"), Truth::False);
    assert_eq!(check("record", "undefeated last season"), Truth::False);
    // Your titles, the public record.
    assert_eq!(check("record", "two conference titles"), Truth::True);
    assert_eq!(check("record", "five conference titles"), Truth::False);
    // A teammate's season, by name, said to another man of yours.
    fill(g.world.as_mut().unwrap(), 1);
    let mate = {
        let w = g.world.as_ref().unwrap();
        let Some(Team::College(p)) = Team::seat(w) else { panic!() };
        w.people[*w.programs[p].roster.last().unwrap()].player.id
    };
    let other = talk(&mut g, mate, "role");
    let w = g.world.as_ref().unwrap();
    let s = scene_of(&g, other);
    let about = |value: &str| Stated { kind: "stat".into(), about: Some(him), value: value.into(), want: None };
    assert_eq!(claims::check::fact(w, &s, &about("12 catches")), Truth::True);
    assert_eq!(claims::check::fact(w, &s, &about("20 catches")), Truth::False);
}

/// Item 2 for a coach new to the job: a season he didn't see is checked
/// on the world's books, which keep every game whoever coached it (before,
/// his own games, none, read "every game" as true and any count as false).
/// The books keep no starts, so "every start" is unknown unless he played
/// no game; a world that kept no lines of it knows nothing.
#[test]
fn a_new_coach_is_checked_on_the_books_for_a_season_he_did_not_see() {
    use afm_engine::world::records::{STAT_COUNT, SeasonRecord, Stat as Book, StatSet};
    let (mut g, _, him) = game("wa4-books", false);
    let sid = talk(&mut g, him, "role");
    let check = |g: &Game, sid: u32, value: &str| {
        let w = g.world.as_ref().unwrap();
        let s = scene_of(g, sid);
        claims::check::fact(w, &s, &Stated { kind: "stat".into(), about: None, value: value.into(), want: None })
    };
    // No lines kept of last season: nothing to check against.
    assert_eq!(check(&g, sid, "started every game for us"), Truth::Unknown);
    assert_eq!(check(&g, sid, "12 catches"), Truth::Unknown);
    // His season in the books: 11 games, 40 catches.
    let w = g.world.as_mut().unwrap();
    let Some(Team::College(p)) = Team::seat(w) else { panic!("a college seat") };
    let i = folk::person(w, him).unwrap();
    let mut line = [0.0f32; STAT_COUNT];
    line[Book::Rec as usize] = 40.0;
    line[Book::RecYds as usize] = 520.0;
    let k = w.stats.seasons.len() as u32;
    w.stats.seasons.push(SeasonRecord {
        id: him,
        year: (w.year - 1) as i16,
        division: w.programs[p].division,
        pos: w.people[i].player.position,
        program: p as u16,
        games: 11,
        footprint: 0,
        sos: 0.0,
        s: StatSet::from(line),
    });
    w.stats.by_player.entry(him).or_default().push(k);
    assert_eq!(check(&g, sid, "40 catches last year"), Truth::True);
    assert_eq!(check(&g, sid, "40 catches"), Truth::True, "in the offseason the season shown is last season");
    assert_eq!(check(&g, sid, "90 catches last season"), Truth::False);
    assert_eq!(check(&g, sid, "played 11 games last year"), Truth::True);
    assert_eq!(check(&g, sid, "started every game last year"), Truth::Unknown, "the books keep no starts");
    // A teammate with no line in a season the books kept played no game.
    fill(g.world.as_mut().unwrap(), 1);
    let mate = {
        let w = g.world.as_ref().unwrap();
        w.people[*w.programs[p].roster.last().unwrap()].player.id
    };
    let other = talk(&mut g, mate, "role");
    assert_eq!(check(&g, other, "started every game last year"), Truth::False);
    assert_eq!(check(&g, other, "12 catches last year"), Truth::False);
}

/// Item 2: a record said with a title is two facts, each checked on its
/// own, and a title won in a season is that season's, not the program's
/// count (the real-model replay of 2026-12-11 read "10-3 and won the
/// conference" as a lie: the 10 counted as conference titles).
#[test]
fn a_record_and_a_title_are_each_checked_in_their_season() {
    let (mut g, _, him) = game("wa4-titles", false);
    let sid = talk(&mut g, him, "role");
    let w = g.world.as_mut().unwrap();
    last_season(w, 10, 3);
    let Some(Team::College(p)) = Team::seat(w) else { panic!("a college seat") };
    w.programs[p].conference_titles = 2;
    let check = |g: &Game, value: &str| {
        let w = g.world.as_ref().unwrap();
        let s = scene_of(g, sid);
        claims::check::fact(w, &s, &Stated { kind: "record".into(), about: None, value: value.into(), want: None })
    };
    // No title last season.
    assert_eq!(check(&g, "went 10-3 last season and won the conference"), Truth::False);
    assert_eq!(check(&g, "10-3 record and a conference title last year"), Truth::False);
    assert_eq!(check(&g, "conference champions"), Truth::False);
    // A count of titles is the program's, whatever last season was.
    assert_eq!(check(&g, "two conference titles and a 10-3 record"), Truth::True);
    assert_eq!(check(&g, "a conference title"), Truth::True);
    assert_eq!(check(&g, "three conference titles"), Truth::False);
    // A record said in words is one fact; a split no row keeps is unknown.
    assert_eq!(check(&g, "went ten and three last season"), Truth::True);
    assert_eq!(check(&g, "went 10-3 and 6-2 in conference last season"), Truth::True);
    assert_eq!(check(&g, "6-2 in conference"), Truth::Unknown);
    // Last season's title, from its row.
    let w = g.world.as_mut().unwrap();
    let year = w.year - 1;
    w.programs[p].seasons.iter_mut().find(|s| s.year == year).unwrap().conference_title = true;
    assert_eq!(check(&g, "We went 10-3 last year and won the conference"), Truth::True);
    assert_eq!(check(&g, "10-3 record and a conference title last year"), Truth::True);
    assert_eq!(check(&g, &format!("won the conference in {year}")), Truth::True);
    assert_eq!(check(&g, &format!("the {year} conference title")), Truth::True, "a year is no count");
    assert_eq!(check(&g, "went 11-2 and won the conference last year"), Truth::False, "one false fact in it");
    assert_eq!(check(&g, "won the national title last year"), Truth::False);
    assert_eq!(check(&g, "won the conference this year"), Truth::Unknown, "this season isn't over");
}

/// A room of your players: `n` more men at your program.
fn fill(w: &mut World, n: usize) {
    use afm_engine::player::PlayingTime;
    let p = w.seat.and_then(|s| s.program).unwrap();
    w.add_class_aged(19);
    let year = w.year;
    let v: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool).take(n).collect();
    for (k, &i) in v.iter().enumerate() {
        let q = &mut w.people[i];
        q.stage = Stage::College;
        q.college = Some(p);
        q.class_of = year - 1 + (k % 4) as i32;
        q.college_seasons = (3 - (k % 4)) as u32;
        q.last_role = Some(if k % 3 == 0 { PlayingTime::Starter } else { PlayingTime::Backup });
        q.trust = 0.5;
        w.programs[p].roster.push(i);
    }
}

/// Items 1 to 5 in a room: the room's card names what it wants, a true
/// fact argued for one of them reaches the men who hold it on their own
/// want, and a lie costs every man in the room.
#[test]
fn a_fact_to_the_team_reaches_the_men_who_want_it_and_a_lie_costs_every_man() {
    for lie in [false, true] {
        let (mut g, f, _) = game(if lie { "wa4-room-lie" } else { "wa4-room-true" }, true);
        let f = f.unwrap();
        fill(g.world.as_mut().unwrap(), 8);
        last_season(g.world.as_mut().unwrap(), 10, 3);
        let sid = ok(&mut g, "people_team_talk", json!({}))["scene"].as_u64().unwrap() as u32;
        ok(&mut g, "people_scene", json!({ "id": sid }));
        let (tag, men) = {
            let w = g.world.as_ref().unwrap();
            let s = scene_of(&g, sid);
            let room = super::room_of(w, &s);
            let (c, k) = super::super::group::ear(w, &s, &room, &super::parts(), "");
            let x =
                c.items.iter().find(|i| i.text.starts_with("what they want:")).expect("the room's wants on its card");
            let item = k.items.iter().find(|(t, _)| *t == x.tag).map(|(_, i)| i.clone());
            assert_eq!(item, Some(Item::Want(0)), "the most held want first: {c:?}");
            let men: Vec<u32> = room
                .present
                .iter()
                .filter_map(|p| match p.who {
                    Them::Player(id) => Some(id),
                    _ => None,
                })
                .collect();
            (x.tag.clone(), men)
        };
        assert!(men.len() >= 8, "{men:?}");
        let value = if lie { "went undefeated last season" } else { "went 10-3 last season" };
        f.push(
            EAR,
            Ok(ear(
                vec![argued("record", value, &tag)],
                vec![json!({"on": "p0", "item": "c0", "how": "reassured"})],
                false,
            )),
        );
        f.push(VOICE, Ok(voice("We hear you, Coach.", "")));
        f.push(VOICE, Ok(voice("Yeah. We know.", "")));
        let before: Vec<f32> = men.iter().map(|&id| trust(&g, id)).collect();
        let asked = f.asked().len();
        let v = say(&mut g, sid, "Last season we went 10-3. We know how to win here.");
        assert_eq!(v["state"], "done", "{v}");
        let after: Vec<f32> = men.iter().map(|&id| trust(&g, id)).collect();
        let heard = v["heard"].as_str().unwrap_or_default().to_string();
        let card = voice_cards(&f, asked);
        assert!(card.contains(&format!("The coach argued to the room \"{value}\"")), "{card}");
        let w = g.world.as_ref().unwrap();
        let open = store::open(w, sid).expect("the talk is open");
        let on_wants =
            open.hits.iter().filter(|h| matches!(h.0, Them::Player(_)) && matches!(h.1, Item::Want(_))).count();
        if lie {
            assert!(heard.contains("a claim the room knows is false"), "{heard}");
            assert!(card.contains("every man here knows it"), "{card}");
            assert_eq!(on_wants, 0, "a lie reassures nobody");
            let fell = before.iter().zip(&after).filter(|(a, b)| b < a).count();
            assert_eq!(fell, men.len(), "a lie to the room costs every man: {before:?} {after:?}");
        } else {
            assert!(heard.contains("a true argument the room knows"), "{heard}");
            assert!(card.contains("True, and the room knows it"), "{card}");
            assert!(on_wants > 0, "the men who want it take it on their own want");
            let rose = before.iter().zip(&after).filter(|(a, b)| b > a).count();
            assert!(rose > 0, "{before:?} {after:?}");
        }
    }
}

/// The ear's purpose, item 21: a sting on the whole room beside a true
/// point doesn't stop the point. The 2-10 record argued for winning still
/// reaches each man who wants to win, on his own want, beside the sting.
#[test]
fn a_true_point_beside_a_sting_on_the_room_still_reaches_the_men_who_want_it() {
    let (mut g, f, _) = game("ep2-sting-beside", true);
    let f = f.unwrap();
    fill(g.world.as_mut().unwrap(), 8);
    last_season(g.world.as_mut().unwrap(), 2, 10);
    let sid = ok(&mut g, "people_team_talk", json!({}))["scene"].as_u64().unwrap() as u32;
    ok(&mut g, "people_scene", json!({ "id": sid }));
    let tag = {
        let w = g.world.as_ref().unwrap();
        let s = scene_of(&g, sid);
        let room = super::room_of(w, &s);
        let (c, _) = super::super::group::ear(w, &s, &room, &super::parts(), "");
        c.items.iter().find(|i| i.text.starts_with("what they want:")).expect("the room's wants").tag.clone()
    };
    f.push(
        EAR,
        Ok(ear(
            vec![argued("record", "went 2-10 last season", &tag)],
            vec![json!({"on": "p0", "item": "c0", "how": "stung"})],
            false,
        )),
    );
    f.push(VOICE, Ok(voice("We hear you, Coach.", "")));
    f.push(VOICE, Ok(voice("Yeah.", "")));
    let v = say(&mut g, sid, "Seeing y'all go 2-10 last year made me sick.");
    assert_eq!(v["state"], "done", "{v}");
    let heard = v["heard"].as_str().unwrap_or_default().to_string();
    let w = g.world.as_ref().unwrap();
    let open = store::open(w, sid).expect("the talk is open");
    let on_wants = open.hits.iter().filter(|h| matches!(h.0, Them::Player(_)) && matches!(h.1, Item::Want(_))).count();
    let on_room = open.hits.iter().filter(|h| matches!(h.0, Them::Player(_)) && h.1 == Item::Room).count();
    assert!(on_wants > 0, "the point reaches the men who want to win: {heard}");
    assert!(on_room > 0, "the sting stays on the room");
    assert!(heard.contains("a true argument the room knows"), "{heard}");
    assert!(!heard.contains("reached nobody"), "{heard}");
}

/// WA4 on the talk mind (2026-12-20): your player's one-on-one runs on his
/// own mind, which knows only what his picture gives him. His picture now
/// holds what this check reads (his season, your record, the program's
/// titles), in figures, and what it says checks true.
#[test]
fn his_minds_picture_holds_what_he_checks_you_against() {
    let (mut g, _, him) = game("wa4-mind-picture", false);
    let line = StatLine { rec: 3, targets: 5, rec_yds: 40.0, graded: 40, grade_sum: 7.0, ..StatLine::default() };
    games(&mut g, him, 4, &line);
    let sid = talk(&mut g, him, "role");
    let w = g.world.as_mut().unwrap();
    last_season(w, 10, 3);
    let Some(Team::College(p)) = Team::seat(w) else { panic!() };
    w.programs[p].conference_titles = 2;
    let w = g.world.as_ref().unwrap();
    let pic = crate::live_talk::mind::player::picture_text(w, him);
    let s = scene_of(&g, sid);
    let season = w.season_shown(Team::seat(w).unwrap().level());
    let mine =
        pic.lines().find(|l| l.starts_with(&format!("Your {season} season:"))).unwrap_or_else(|| panic!("{pic}"));
    for x in ["4 games", "4 starts", "12 catches", "160 receiving yards", "20 targets"] {
        assert!(mine.contains(x), "{x} not in {mine}");
    }
    assert!(pic.contains(&format!("10-3 in {}", w.year - 1)), "{pic}");
    assert!(pic.contains("2 conference titles"), "{pic}");
    // What his picture says is what the check finds true.
    let check = |kind: &str, value: &str| {
        claims::check::fact(w, &s, &Stated { kind: kind.into(), about: None, value: value.into(), want: None })
    };
    assert_eq!(check("stat", "started 4 games"), Truth::True);
    assert_eq!(check("stat", "12 catches for 160 yards"), Truth::True);
    assert_eq!(check("record", "went 10-3 last season"), Truth::True);
    assert_eq!(check("record", "2 conference titles"), Truth::True);
}

/// The same on the real model: a true and a false stat argued to the same
/// player on his mind, each in its own talk. Run with
/// `AFM_AI_KEY="$AFM_LINEBANK_KEY" AFM_AI_PROXY=1 cargo test -p afm-game --lib real_mind_weighs_his_season -- --ignored --nocapture`.
#[test]
#[ignore]
fn real_mind_weighs_his_season() {
    use afm_ai::{Key, Real};
    use std::sync::Arc;
    use std::time::{Duration, Instant};
    let raw = std::env::var("AFM_AI_KEY").unwrap_or_default();
    if raw.trim().is_empty() {
        println!("skipped: AFM_AI_KEY is empty");
        return;
    }
    let real = Real::new(Key::parse(&raw).expect("an Anthropic key")).with_timeout(Duration::from_secs(90));
    let real =
        Arc::new(if std::env::var("AFM_AI_PROXY").is_ok_and(|v| v == "1") { real.with_proxy_from_env() } else { real });
    let runs = std::env::var("AFM_REPLAY_RUNS").ok().and_then(|x| x.parse().ok()).unwrap_or(1);
    let true_line = "You started all 4 games for us and caught 12 balls for 160 yards. That's the guy I want building this offense around, so I want you here next year.";
    let false_line = "You started all 4 games for us and caught 40 balls for 700 yards. That's the guy I want building this offense around, so I want you here next year.";
    for run in 0..runs {
        for (which, l) in [("true", true_line), ("false", false_line)] {
            let (mut g, _, him) = game(&format!("real-wa4-{which}-{run}"), false);
            let line =
                StatLine { rec: 3, targets: 5, rec_yds: 40.0, graded: 40, grade_sum: 7.0, ..StatLine::default() };
            games(&mut g, him, 4, &line);
            g.ai.use_real_for_tests(real.clone());
            g.ai.minds = true;
            let sid = talk(&mut g, him, "role");
            let t = ok(&mut g, "people_say", json!({ "id": sid, "text": l }))["ticket"].as_u64().unwrap();
            let start = Instant::now();
            let v = loop {
                let v = ok(&mut g, "ai_poll", json!({ "ticket": t }));
                if v["state"] != "wait" || start.elapsed() > Duration::from_secs(120) {
                    break v;
                }
                std::thread::sleep(Duration::from_millis(100));
            };
            let w = g.world.as_ref().unwrap();
            let s = scene_of(&g, sid);
            let m = &w.folk.live.persona.minds;
            let turn = m.turns.last();
            println!(
                "\n[{which} {run}] COACH: {l}\nHIM:   {}",
                s.lines.last().map(|x| x.text.clone()).unwrap_or_default()
            );
            println!("note: {:?}", m.notes.last().map(|n| n.words.clone()));
            println!("claims: {:?} standing: {:?}", turn.map(|t| t.claims.clone()), turn.map(|t| t.standing));
            if v["state"] != "done" {
                println!("state: {v}");
            }
        }
    }
}
