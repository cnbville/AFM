//! The search reads what your staff knows, never a true rating.

use afm_engine::attributes::Attr;
use afm_engine::world::scouting::readers::Staff;
use afm_engine::world::scouting::services;
use afm_engine::world::{Stage, World};
use serde_json::json;

use super::fields::{self, Ctx, Seat, Sure, Val};
use super::{query, staff};
use crate::Game;
use crate::views::{self, TeamRef};

/// The public marks that come from a kid's body and athletic tools the way
/// a meet, a stopwatch or a scale gives them: they may move when his tools
/// move (his weight carries his strength).
const PUBLIC_MARKS: [&str; 17] = [
    "t40", "t10", "tsh", "t3c", "tvj", "tbj", "tbp", "m100", "m200", "hurdles", "shot", "hoops", "wrestle", "sport",
    "wt_v", "wt", "signs",
];

fn college_world(name: &str) -> (Game, std::path::PathBuf) {
    let dir = std::env::temp_dir().join(format!("afm-find-{name}-{}", std::process::id()));
    let mut g = Game::new(dir.clone());
    g.call("build_world", &json!({ "seed": 11, "history_years": 1, "scale": 0.03, "engine_from": 2026 })).unwrap();
    let job = g.call("jobs", &json!({ "level": "college" })).unwrap()["jobs"][0]["ref"].clone();
    g.call(
        "start_career",
        &json!({ "name": "Test Coach", "age": 41, "background": "college_assistant", "job": job, "seed": 9 }),
    )
    .unwrap();
    (g, dir)
}

fn values(w: &World, j: usize, i: usize, catalog: &[fields::Group]) -> Vec<(String, Val, bool)> {
    staff::forget();
    let mut ctx = Ctx::new(w, Seat::College(j), Staff::Program(j), Sure::Any, false);
    ctx.reads = staff::reads(w, Staff::Program(j), &[w.people[i].player.id]);
    ctx.ranks = fields::Ranks::of_class(w, w.people[i].class_of);
    catalog.iter().flat_map(|g| g.fields.iter()).map(|f| (f.k.clone(), fields::value(&ctx, i, &f.k), f.staff)).collect()
}

#[test]
fn a_kid_your_staff_has_not_seen_reads_not_seen() {
    let (mut g, dir) = college_world("unseen");
    let w = g.world.as_ref().unwrap();
    let Some(TeamRef::College(j)) = views::mine(w) else { panic!("a college seat") };
    // A high school kid nobody on your staff has looked at.
    let i = (0..w.people.len())
        .find(|&i| {
            let p = &w.people[i];
            p.stage == Stage::HighSchool && p.stars >= 2 && !staff::has_file(w, Staff::Program(j), p.player.id)
        })
        .expect("an unseen ranked kid");
    let catalog = fields::catalog(Seat::College(j), w);
    let before = values(w, j, i, &catalog);
    for (k, v, staff) in &before {
        // (None: a tendency his position doesn't have.)
        if *staff {
            assert!(matches!(v, Val::Unseen | Val::None), "{k} reads your staff's file, and there is none: {v:?}");
        }
    }
    // Make him a different player underneath: every attribute 25 higher.
    let w = g.world.as_mut().unwrap();
    for a in Attr::ALL {
        let v = w.people[i].player.attributes.get(a);
        w.people[i].player.attributes.set(a, (v + 25.0).min(99.0));
    }
    let w = g.world.as_ref().unwrap();
    let after = values(w, j, i, &catalog);
    let moved: Vec<String> = before
        .iter()
        .zip(&after)
        .filter(|((k, a, _), (_, b, _))| !PUBLIC_MARKS.contains(&k.as_str()) && a != b)
        .map(|((k, a, _), (_, b, _))| format!("{k}: {a:?} to {b:?}"))
        .collect();
    assert!(moved.is_empty(), "moved with his true ratings: {moved:?}");
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_seen_kid_reads_his_file() {
    let (g, dir) = college_world("seen");
    let w = g.world.as_ref().unwrap();
    let Some(TeamRef::College(j)) = views::mine(w) else { panic!("a college seat") };
    let st = Staff::Program(j);
    let Some(i) = (0..w.people.len()).find(|&i| {
        let p = &w.people[i];
        p.stage == Stage::HighSchool && staff::has_file(w, st, p.player.id)
    }) else {
        // A world with no files yet has nothing to check here.
        let _ = std::fs::remove_dir_all(dir);
        return;
    };
    let id = w.people[i].player.id;
    let (_, _, file) = afm_engine::world::scouting::readers::read(w, st, id).expect("his file");
    staff::forget();
    let mut ctx = Ctx::new(w, Seat::College(j), st, Sure::Any, false);
    ctx.reads = staff::reads(w, st, &[id]);
    for a in Attr::ALL {
        let k = format!("attr:{}", a.key());
        let f = &file.attrs[a.index()];
        match fields::value(&ctx, i, &k) {
            Val::N(x) => assert_eq!(x, f.centre.round().clamp(1.0, 99.0), "{k} is the file's read"),
            Val::Unseen => assert!(!f.seen, "{k} unseen while the file has it"),
            v => panic!("{k}: {v:?}"),
        }
    }
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn and_or_groups_read_as_written() {
    let (g, dir) = college_world("andor");
    let w = g.world.as_ref().unwrap();
    let Some(TeamRef::College(j)) = views::mine(w) else { panic!("a college seat") };
    let catalog = fields::catalog(Seat::College(j), w);
    let q = query::Query::parse(
        &json!([
            { "k": "cstars", "op": "ge", "v": 4 },
            { "k": "state", "op": "is", "v": "TX", "or": true },
            { "k": "miles", "op": "le", "v": 300 },
        ]),
        &catalog,
    );
    assert_eq!(q.words(), "(Composite stars at least 4 or State is TX) and Miles from campus at most 300");
    let ctx = Ctx::new(w, Seat::College(j), Staff::Program(j), Sure::Any, false);
    for (i, p) in w.people.iter().enumerate().filter(|(_, p)| p.stage == Stage::HighSchool).take(3000) {
        let code = w.states.get(p.home_state).map_or("", |s| s.code.as_str());
        let want = (p.stars >= 4 || code == "TX") && ctx.miles(i).round() <= 300.0;
        assert_eq!(q.pass(&ctx, i), want, "{} {code} {}", p.stars, ctx.miles(i));
    }

    // A school filter matches the whole name (R5): "Michigan" never finds a
    // kid whose only offer is from Michigan State.
    let names: Vec<&str> = (0..w.programs.len()).map(|k| w.program_name(k)).collect();
    let short = names
        .iter()
        .copied()
        .find(|n| names.iter().any(|m| m.starts_with(&format!("{n} "))))
        .expect("a program named inside another's name");
    let pool: Vec<usize> = (0..w.people.len())
        .filter(|&i| w.people[i].stage == Stage::HighSchool && !views::offers_of(&w.people[i]).is_empty())
        .collect();
    for typed in [short.to_string(), short.to_uppercase(), format!("  {short} ")] {
        let q =
            query::Query::parse(&json!([{ "k": "offer_from", "op": "is", "v": typed }]), &catalog).settled(&ctx, &pool);
        let mut longer = 0;
        for &i in &pool {
            let offers = views::offers_of(&w.people[i]);
            let want = offers.iter().any(|&c| w.program_name(c) == short);
            longer += usize::from(!want && offers.iter().any(|&c| w.program_name(c).starts_with(&format!("{short} "))));
            assert_eq!(
                q.pass(&ctx, i),
                want,
                "{typed:?}: {:?}",
                offers.iter().map(|&c| w.program_name(c)).collect::<Vec<_>>()
            );
        }
        println!("{short}: {longer} kids with only a longer name's offer left out");
    }
    // Part of a name (no program's whole name) still finds the names whose
    // words start with it.
    let part: String = short.split_whitespace().next().unwrap_or(short).chars().take(4).collect();
    let whole = names.iter().any(|n| n.eq_ignore_ascii_case(&part));
    let q = query::Query::parse(&json!([{ "k": "offer_from", "op": "is", "v": part }]), &catalog).settled(&ctx, &pool);
    for &i in pool.iter().filter(|_| !whole) {
        let lines: Vec<String> =
            views::offers_of(&w.people[i]).iter().map(|&c| w.program_name(c).to_lowercase()).collect();
        let want = lines.iter().any(|l| l.split_whitespace().any(|w| w.starts_with(&part.to_lowercase())));
        assert_eq!(q.pass(&ctx, i), want, "{part:?}: {lines:?}");
    }
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_saved_search_tells_each_player_once() {
    let (mut g, dir) = college_world("saved");
    // Everyone your staff knows: more than any cap would keep (R1).
    let page = g.call("find_recruits", &json!({ "filters": [] })).unwrap();
    g.call("find_save", &json!({ "name": "Everyone", "spec": page["spec"] })).unwrap();
    let w = g.world.as_mut().unwrap();
    let k = w.career.as_ref().unwrap().desk.watches.len() - 1;
    let all = w.career.as_ref().unwrap().desk.watches[k].seen.clone();
    assert_eq!(all.len() as u64, page["count"].as_u64().unwrap(), "every match counts as told, none cut");
    assert!(all.windows(2).all(|p| p[0] < p[1]), "kept sorted");
    // As if a third of them were new since the last look.
    let new: Vec<u32> = all.iter().copied().step_by(3).collect();
    w.career.as_mut().unwrap().desk.watches[k].seen.retain(|id| !new.contains(id));
    let mails = |w: &World| {
        w.career
            .as_ref()
            .unwrap()
            .desk
            .mails
            .iter()
            .filter(|m| m.subject.starts_with("Your search \"Everyone\""))
            .count()
    };
    let today = w.today;
    // The last services update before today.
    let u = (today.year() - 1..=today.year())
        .flat_map(services::update_days)
        .map(|u| u.0)
        .filter(|&d| d < today.add(-1))
        .max()
        .expect("an update before today");
    // The update's own day hasn't run while it is today: no look yet (R4).
    w.today = u;
    super::saved::after_days(w, u.add(-1));
    assert_eq!(mails(w), 0, "today's trigger waits for the day to run");
    // Once it has run, one mail names exactly the new ones.
    w.today = today;
    super::saved::after_days(w, u.add(-1));
    assert_eq!(mails(w), 1);
    let x = &w.career.as_ref().unwrap().desk.watches[k];
    assert_eq!(x.fresh, new, "the new ones, each once");
    assert_eq!(x.seen, all, "told: today's matches");
    // The same days again (a step that re-reads them): nothing new, no mail.
    super::saved::after_days(w, u.add(-1));
    assert_eq!(mails(w), 1, "a player already told is never told again");
    let _ = std::fs::remove_dir_all(dir);
}

/// The position menu takes a spot or a group (minor bug 250).
#[test]
fn position_choices() {
    use afm_engine::positions::Position as P;
    assert_eq!(fields::positions("S"), Some(vec![P::S]));
    assert_eq!(fields::positions("OL"), Some(vec![P::OT, P::IOL]));
    assert_eq!(fields::positions("DL"), Some(vec![P::EDGE, P::DT]));
    assert_eq!(fields::positions("DB"), Some(vec![P::CB, P::S]));
    assert_eq!(fields::positions("Specialists"), Some(vec![P::K, P::P, P::LS]));
    assert_eq!(fields::positions("Defense").map(|v| v.len()), Some(5));
    assert_eq!(fields::positions("Offense").map(|v| v.len()), Some(6));
    assert_eq!(fields::positions("ALL"), None);
    for c in fields::POS_CHOICES {
        assert!(fields::positions(c).is_some(), "{c}");
    }
}

/// A high schooler's schedule strength is his opponents' (minor bug 362):
/// his last varsity season's school that year, in rating points against
/// the average high school team, never his school's size class or state.
/// (This test world plays its last high school season on the stand-in, so
/// its kids have no varsity lines: they read their school's last season.)
#[test]
fn a_high_schoolers_schedule_strength_is_his_opponents() {
    use afm_engine::world::hs_year::{HS_STAT_COUNT, HsLine};
    let (mut g, dir) = college_world("sos");
    let w = g.world.as_ref().unwrap();
    let Some(TeamRef::College(j)) = views::mine(w) else { panic!("a college seat") };
    let shown = |v: Option<f32>| v.map_or(Val::None, |v| Val::N((v as f64 * 10.0).round() / 10.0));
    let ctx = Ctx::new(w, Seat::College(j), Staff::Program(j), Sure::Any, false);
    let mut read = 0;
    for i in (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool) {
        let p = &w.people[i];
        let season = match p.hs_lines.last() {
            Some(l) => w.high_schools[l.school as usize].seasons.iter().find(|s| s.year == l.year as i32),
            None => w.high_schools.get(p.hs).and_then(|s| s.seasons.last()),
        };
        let want = shown(season.and_then(|s| s.sos));
        assert_eq!(fields::value(&ctx, i, "sos"), want, "his last season's schedule");
        read += matches!(want, Val::N(_)) as usize;
    }
    assert!(read > 0, "high schoolers read a schedule");
    // Every school that played the latest season has one, and they centre
    // on the average team.
    let latest = w.high_schools.iter().filter_map(|s| s.seasons.last()).map(|x| x.year).max().expect("a season");
    let last: Vec<f64> = w
        .high_schools
        .iter()
        .filter_map(|s| s.seasons.last().filter(|x| x.year == latest))
        .map(|x| x.sos.expect("a season played has a schedule") as f64)
        .collect();
    let mean = last.iter().sum::<f64>() / last.len().max(1) as f64;
    assert!(mean.abs() < 5.0 && last.iter().all(|v| v.abs() < 60.0), "{} schools, mean {mean:.2}", last.len());
    // A kid with a varsity line reads the school he played for that year,
    // not the one he is at now (a transfer).
    let i = (0..w.people.len())
        .find(|&i| {
            let p = &w.people[i];
            p.stage == Stage::HighSchool
                && w.high_schools
                    .get(p.hs)
                    .and_then(|s| s.seasons.last())
                    .is_some_and(|x| x.year == latest && x.sos.is_some())
        })
        .expect("a high schooler at a school that played");
    let (year, now) = {
        let p = &w.people[i];
        (latest, w.high_schools[p.hs].seasons.last().and_then(|x| x.sos).unwrap())
    };
    let other = (0..w.high_schools.len())
        .find(|&h| {
            h != w.people[i].hs
                && w.high_schools[h].seasons.last().is_some_and(|x| x.year == year && x.sos.is_some_and(|v| v != now))
        })
        .expect("another school with a different schedule");
    let want = shown(w.high_schools[other].seasons.last().and_then(|x| x.sos));
    let line = HsLine {
        year: year as i16,
        school: other as u32,
        pos: w.people[i].player.position,
        games: 10,
        s: [0; HS_STAT_COUNT],
        listed: 0,
    };
    g.world.as_mut().unwrap().people[i].hs_lines.push(line);
    let w = g.world.as_ref().unwrap();
    let ctx = Ctx::new(w, Seat::College(j), Staff::Program(j), Sure::Any, false);
    assert_eq!(fields::value(&ctx, i, "sos"), want, "the school he played for that year");
    let _ = std::fs::remove_dir_all(dir);
}

/// The classification column counts from the biggest schools (minor bug 363).
#[test]
fn classification_one_is_the_biggest() {
    let w = World::empty(afm_engine::world::WorldOptions { scale: 0.03, ..Default::default() });
    let catalog = fields::catalog(Seat::College(0), &w);
    let label = |k: &str| catalog.iter().flat_map(|g| g.fields.iter()).find(|f| f.k == k).map(|f| f.label.clone());
    assert_eq!(label("class").as_deref(), Some("State classification (1 the biggest)"));
    // Schedule strength reads in rating points at both levels (minor bug 362).
    assert_eq!(label("sos").as_deref(), Some("Schedule strength (points)"));
}

/// Minor bug 382: a look that watched him (film or live) counts toward his
/// scouted habits. The count was taken from the looks log's family names
/// spelled wrong ("Film" and "Live"), so it was always 0 and every habit
/// read "Not seen". The two family names are spelled out here on purpose:
/// a renamed family fails this test instead of quietly zeroing the count.
#[test]
fn watched_looks_count_toward_his_habits() {
    use afm_engine::tendencies::Tend;
    use afm_engine::world::scouting::readers;

    let (g, dir) = college_world("habits");
    let w = g.world.as_ref().unwrap();
    let Some(TeamRef::College(j)) = views::mine(w) else { panic!("a college seat") };
    let st = Staff::Program(j);
    // Up to 60 players your staff has a file on, with the looks in each.
    let mut files: Vec<(usize, u32, usize)> = Vec::new();
    for i in 0..w.people.len() {
        if files.len() >= 60 {
            break;
        }
        let id = w.people[i].player.id;
        if !staff::has_file(w, st, id) {
            continue;
        }
        let Some((_, looks, _)) = readers::read(w, st, id) else { continue };
        let watched =
            looks.iter().filter(|l| matches!(l.kind.family(), "Film and charting" | "Live and school")).count();
        files.push((i, id, watched));
    }
    staff::forget();
    let ids: Vec<u32> = files.iter().map(|f| f.1).collect();
    let reads = staff::reads(w, st, &ids);
    let mut ctx = Ctx::new(w, Seat::College(j), st, Sure::Any, false);
    ctx.reads = reads.clone();
    let mut with_film = 0;
    for &(i, id, watched) in &files {
        let r = reads.get(&id).expect("his read");
        assert_eq!(r.film as usize, watched, "player {id}: the read counts the film and live looks in his file");
        if watched == 0 {
            continue;
        }
        // Film and live looks mean a habit he owns reads as a range, not
        // "Not seen" (a few positions own none).
        let pos = w.people[i].player.position;
        let Some(t) = Tend::ALL.iter().position(|t| t.owned_by(pos)) else { continue };
        with_film += 1;
        assert!(
            !matches!(fields::value(&ctx, i, &format!("tend:{t}")), Val::Unseen),
            "player {id} has {watched} film or live looks and his habit still reads Not seen"
        );
    }
    assert!(with_film > 0, "no player in the test world has a film or live look to check ({} files)", files.len());
    let _ = std::fs::remove_dir_all(dir);
}

/// National recruiting NR13: the signs of growth read with no file. His
/// listing a year ago is his school's roster from the season nearest a year
/// back, a line from before NR13 reads his own curve, and a parent who
/// played is his stored bloodline.
#[test]
fn signs_of_growth_read_with_no_file() {
    use afm_engine::world::background::Bloodline;
    use afm_engine::world::hs_year::{HS_STAT_COUNT, HsLine};
    use afm_engine::world::scouting::{file, signs};

    let (mut g, dir) = college_world("signs");
    let w = g.world.as_ref().unwrap();
    let Some(TeamRef::College(j)) = views::mine(w) else { panic!("a college seat") };
    let today = w.today;
    // The world's own lines keep the listing their season filed (a world
    // with high school seasons on the engine has some).
    for p in w.people.iter().filter(|p| p.stage == Stage::HighSchool) {
        assert!(p.hs_lines.iter().all(|l| file::unpack_listing(l.listed).is_some()), "a line built keeps its listing");
    }
    // A high schooler with no file.
    let i = (0..w.people.len())
        .find(|&i| {
            let p = &w.people[i];
            p.stage == Stage::HighSchool && !staff::has_file(w, Staff::Program(j), p.player.id)
        })
        .expect("an unseen high schooler");
    let (ht, wt) = file::listed(&w.people[i].player);
    // His roster two seasons back, two inches shorter and 15 lb lighter,
    // and last season's: the one two back is the newest at least half a
    // year old on 1 January.
    let line = |year: i32, listed: u16| HsLine {
        year: year as i16,
        school: w.people[i].hs as u32,
        pos: w.people[i].player.position,
        games: 10,
        s: [0; HS_STAT_COUNT],
        listed,
    };
    let lines = vec![
        line(today.year() - 2, file::pack_listing(ht - 2.0, wt - 15.0)),
        line(today.year() - 1, file::pack_listing(ht, wt)),
    ];
    let w = g.world.as_mut().unwrap();
    w.people[i].hs_lines = lines;
    let w = g.world.as_ref().unwrap();
    assert!(today.month() <= 5, "the test world starts in winter or spring: {today:?}");
    let ago = file::listed_year_ago(&w.people[i], today).expect("a roster a year old");
    assert_eq!((ago.season, ago.ht, ago.wt), (today.year() - 2, ht - 2.0, wt - 15.0));
    let catalog = fields::catalog(Seat::College(j), w);
    let ctx = Ctx::new(w, Seat::College(j), Staff::Program(j), Sure::Any, false);
    for k in ["signs", "grew_in", "beyond", "grew_lb", "ht_ago", "wt_ago", "parent"] {
        let f = fields::field_of(&catalog, k).expect("in the catalog");
        assert!(!f.staff, "{k} is public");
        assert!(matches!(fields::value(&ctx, i, k), Val::N(_)), "{k} reads with no file");
    }
    assert_eq!(fields::value(&ctx, i, "ht_ago"), Val::N(ht - 2.0));
    assert_eq!(fields::value(&ctx, i, "grew_in"), Val::N(2.0));
    assert_eq!(fields::value(&ctx, i, "grew_lb"), Val::N(15.0));
    let g2 = fields::growth(&ctx, i).unwrap();
    assert!(g2.typical > 0.0 && g2.typical < 4.0, "a boy his age grows a little: {}", g2.typical);
    let past = g2.past() >= signs::GREW_PAST;
    assert_eq!(signs::words(w, i).iter().any(|s| s.starts_with("grew 2 in")), past);
    // The signs field is the one score a projection assignment ranks by.
    assert_eq!(fields::value(&ctx, i, "signs"), Val::N(fields::signs_points(&ctx, i).unwrap()));
    // Grown past his age adds to it: half a point an inch.
    let mut flat = w.people[i].hs_lines.clone();
    flat[0].listed = file::pack_listing(ht, wt);
    let with = signs::projection(w, i).unwrap();
    let w = g.world.as_mut().unwrap();
    std::mem::swap(&mut w.people[i].hs_lines, &mut flat);
    let without = signs::projection(w, i).unwrap();
    std::mem::swap(&mut w.people[i].hs_lines, &mut flat);
    let w = g.world.as_ref().unwrap();
    let ctx = Ctx::new(w, Seat::College(j), Staff::Program(j), Sure::Any, false);
    assert!((with - without - (0.5 * g2.past()).clamp(0.0, 1.5)).abs() < 1e-9, "{with} against {without}");
    // A father who played reads as one, and is a sign.
    let k = (0..w.people.len())
        .find(|&k| w.people[k].stage == Stage::HighSchool && w.people[k].family().bloodline != Bloodline::None)
        .expect("a high schooler whose father played");
    let word = if w.people[k].family().bloodline == Bloodline::NflPlayer { 2.0 } else { 1.0 };
    assert_eq!(fields::value(&ctx, k, "parent"), Val::N(word));
    assert!(signs::words(w, k).iter().any(|s| s.starts_with("father played")));
    // A line from before NR13 reads his own curve at that season: shorter
    // than today, never taller.
    let w = g.world.as_mut().unwrap();
    w.people[i].hs_lines[0].listed = 0;
    let w = g.world.as_ref().unwrap();
    let curve = file::listed_year_ago(&w.people[i], today).unwrap();
    assert_eq!(curve.season, ago.season);
    assert!(curve.ht <= ht && curve.ht >= ht - 6.0, "his own curve: {} against {ht} now", curve.ht);
    posted_results_read_with_no_file(&mut g, j, i);
    let _ = std::fs::remove_dir_all(dir);
}

/// An open combine's posted sheet (national recruiting NR11) reads for a
/// kid with no stars and no file, verified, with the city it is from. Run
/// on the world of `signs_of_growth_read_with_no_file`: `i` has no file.
fn posted_results_read_with_no_file(g: &mut Game, j: usize, i: usize) {
    use afm_engine::world::combines::{CITIES, Mark, stops};
    use afm_engine::world::times::{At, Event, Time, Timed};

    let w = g.world.as_mut().unwrap();
    let id = w.people[i].player.id;
    w.people[i].stars = 0;
    w.people[i].camp_stars = 0;
    w.people[i].cal.offers.clear();
    w.times.by_id.remove(&id);
    w.times.marks.remove(&id);
    let ctx = Ctx::new(w, Seat::College(j), Staff::Program(j), Sure::Any, false);
    for k in ["t40", "tsh", "ht_v", "arm", "tat"] {
        assert_eq!(fields::value(&ctx, i, k), Val::None, "{k} before he tests anywhere");
    }
    // The forty his school lists and his meet's 100m are the ones on record.
    w.people[i].stars = 2;
    let day = w.today;
    let by_hand = |event: Event, timed: Timed, secs: f32, at: At| Time { event, timed, secs, date: day, at, lb: 200 };
    w.times.by_id.insert(
        id,
        vec![
            by_hand(Event::Forty, Timed::Hand, 4.38, At::School),
            by_hand(Event::M100, Timed::Hand, 10.7, At::Meet),
            by_hand(Event::M100, Timed::Fat, 11.02, At::Meet),
        ],
    );
    let ctx = Ctx::new(w, Seat::College(j), Staff::Program(j), Sure::Any, false);
    for (k, want) in [("t40", 4.38), ("m100", 11.02)] {
        let Val::N(x) = fields::value(&ctx, i, k) else { panic!("no {k}") };
        assert!((x - want).abs() < 1e-4, "{k} reads {x}");
    }
    assert_eq!(fields::value(&ctx, i, "m200"), Val::None);
    w.people[i].stars = 0;
    let stop = stops(w.dates.season)[6];
    let sheet = Mark::take(&w.people[i], stop.date, 7);
    w.times.marks.insert(id, vec![sheet]);
    let run =
        |event: Event, secs: f32| Time { event, timed: Timed::Laser, secs, date: stop.date, at: At::Regional, lb: 200 };
    w.times.by_id.insert(id, vec![run(Event::Forty, 4.62), run(Event::Split, 1.61)]);
    let ctx = Ctx::new(w, Seat::College(j), Staff::Program(j), Sure::Any, false);
    let read = |k: &str| match fields::value(&ctx, i, k) {
        Val::N(x) => x,
        v => panic!("{k} reads {v:?}"),
    };
    assert!((read("t40") - 4.62).abs() < 1e-4 && (read("t10") - 1.61).abs() < 1e-4);
    let want = [("tsh", sheet.shuttle()), ("t3c", sheet.cone()), ("tvj", sheet.vertical()), ("tbj", sheet.broad())];
    let body = [("ht_v", sheet.height()), ("wt_v", sheet.weight()), ("arm", sheet.arm()), ("wing", sheet.wingspan())];
    for (k, x) in want.into_iter().chain(body) {
        assert_eq!(read(k), x, "{k} as posted");
    }
    assert_eq!(fields::value(&ctx, i, "tbp"), Val::None, "nobody benches at one");
    assert_eq!(fields::TESTED[read("tat") as usize], CITIES[6]);
}

/// The database sweep: a kid a sweep found joins the search with no file
/// and the "Swept" mark, and the question comes from the page's position,
/// state and listed size.
#[test]
fn a_swept_kid_joins_the_search_and_the_question_is_the_pages() {
    let (mut g, dir) = college_world("sweep");
    let w = g.world.as_ref().unwrap();
    let Some(TeamRef::College(j)) = views::mine(w) else { panic!("a college seat") };
    let class = afm_engine::world::front_office::college::next_class(w);
    // A kid nobody ranks, has a file on, offered or placed at a pipeline school.
    let i = (0..w.people.len())
        .find(|&i| {
            let p = &w.people[i];
            p.stage == Stage::HighSchool
                && p.class_of == class
                && !w.programs[j].hs_pipeline.contains_key(&p.hs)
                && !staff::has_file(w, Staff::Program(j), p.player.id)
        })
        .expect("a high school kid");
    let (id, name) = (w.people[i].player.id, w.people[i].name.clone());
    let w = g.world.as_mut().unwrap();
    {
        let p = &mut w.people[i];
        p.stars = 0;
        p.camp_stars = 0;
        p.cal.offers.clear();
        p.cal.early_offers.clear();
        p.cal.commit = None;
        p.cal.all_state = 0;
    }
    w.front_office.college.board.retain(|t| t.id != id);
    let find = |g: &mut Game| {
        g.call("find_recruits", &json!({ "class": class, "level": "hs", "q": name.to_lowercase(), "filters": [] }))
            .unwrap()
    };
    let rows = |v: &serde_json::Value| v["rows"].as_array().unwrap().iter().filter(|r| r["id"] == id).count();
    assert_eq!(rows(&find(&mut g)), 0, "nobody knows him");
    let w = g.world.as_mut().unwrap();
    let today = w.today;
    w.scouting.dept.swept.push((id, today));
    let v = find(&mut g);
    assert_eq!(rows(&v), 1, "a sweep found him");
    let row = v["rows"].as_array().unwrap().iter().find(|r| r["id"] == id).unwrap();
    assert_eq!(row["swept"], true);
    assert!(row["read"].is_null() || row["looks"] == 0, "a name and a profile, no read of his play");
    assert_eq!(v["sweep"]["found"], 1);
    // The question is the page's: position, state and a listed height.
    let spec = json!({
        "level": "hs", "class": class, "pos": "OT", "state": "TX",
        "filters": [{ "k": "ht", "op": "ge", "v": 77 }, { "k": "cstars", "op": "ge", "v": 3 }],
    });
    let said = g.call("find_sweep", &json!({ "spec": spec })).unwrap()["said"].as_str().unwrap().to_string();
    assert!(said.contains("OT, TX, 6'5\" or taller"), "{said}");
    let bare = json!({ "level": "hs", "class": class, "filters": [] });
    assert!(g.call("find_sweep", &json!({ "spec": bare })).is_err(), "it needs a position or a state");
    let juco = json!({ "level": "juco", "pos": "OT" });
    assert!(g.call("find_sweep", &json!({ "spec": juco })).is_err(), "high school kids only");
    let _ = std::fs::remove_dir_all(dir);
}
