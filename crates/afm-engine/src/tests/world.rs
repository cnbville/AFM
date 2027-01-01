//! The world's building blocks: data, grades, coach reputation, backgrounds.

use super::mean;
use crate::attributes::Attr;
use crate::calendar::date_text;
use crate::player::{ProspectOptions, generate_prospect};
use crate::rng::Rng;
use crate::world::background::{BackgroundSeed, apply_background, generate_background, generate_family, hardship};
use crate::world::coach::{CoachTier, Group, Role, TitleKind, generate_coach};
use crate::world::data::{COLLEGES, Division, STATES, hs_nil};
use crate::world::high_school::transfer_rule;
use crate::world::program::{GradeCat, GradeSpeed, letter, move_grade};

#[test]
fn real_data_loads() {
    let count = |d: Division| COLLEGES.iter().filter(|c| c.division == d).count();
    assert_eq!((count(Division::FBS), count(Division::FCS), count(Division::D2)), (138, 127, 160));
    // Division III, the NAIA and the junior colleges (NJCAA and CCCAA) in 2026.
    assert_eq!((count(Division::D3), count(Division::NAIA), count(Division::JUCO)), (244, 96, 113));
    assert_eq!(STATES.len(), 51);
    // On3 (May 2026) counted 46 states plus DC; South Carolina barred it
    // in June 2025 (minor bug B20), and Arkansas, Missouri and Texas allow
    // it only around a college signing (N3), so 42 states plus DC open to
    // every high schooler.
    assert_eq!(STATES.iter().filter(|s| hs_nil(&s.code)).count(), 43);
    assert!(!hs_nil("AL") && hs_nil("CA") && !hs_nil("SC"));
    // B19: no state before California's 2021, and every allowing state
    // has its first season.
    assert_eq!(crate::world::data::hs_nil_from("CA"), Some(2021));
    assert!(
        STATES
            .iter()
            .filter(|s| hs_nil(&s.code))
            .all(|s| crate::world::data::hs_nil_from(&s.code).is_some_and(|y| y >= 2021))
    );
    let ca = STATES.iter().find(|s| s.code == "CA").unwrap();
    assert_eq!(ca.powerhouses.len(), 5);
}

#[test]
fn college_history_matches_real_counts() {
    use crate::world::data::DROPPED_COLLEGES;
    use crate::world::program::{Program, program_from_row};
    let rows = COLLEGES.iter().map(|r| (r, false)).chain(DROPPED_COLLEGES.iter().map(|r| (r, true)));
    let programs: Vec<Program> = rows
        .enumerate()
        .map(|(i, (r, dropped))| {
            let mut p = program_from_row(i, r, 2026, 1, &mut Rng::new(1));
            p.set_history(dropped);
            p
        })
        .collect();
    // Division I-A had 105 teams in 1984 and 119 in 2006; FBS had 136 in 2025.
    let fbs = |y: i32| programs.iter().filter(|p| p.real_status(y).is_some_and(|s| s.0 == Division::FBS)).count();
    assert_eq!((fbs(1984), fbs(2006), fbs(2025)), (105, 119, 136));
    let find = |n: &str| programs.iter().find(|p| p.real_name == n).unwrap();
    assert_eq!(find("Boise State").real_status(1990).map(|s| s.0), Some(Division::FCS));
    // UAB dropped football after 2014 and came back in 2017.
    let uab = find("UAB");
    assert!(uab.plays(2014) && !uab.plays(2015) && !uab.plays(2016) && uab.plays(2017));
    assert!(!find("Georgia State").plays(2009) && find("Georgia State").plays(2010));
}

/// Minor bugs 294-296: a program starts from its real past, not today's.
#[test]
fn programs_start_from_their_real_past() {
    use crate::world::data::{self, DIVISION_COUNT, DROPPED_COLLEGES};
    use crate::world::program::program_from_row;
    // Every row of the three files is one of the world's programs.
    let known = |n: &str| COLLEGES.iter().chain(DROPPED_COLLEGES.iter()).any(|r| r.name == n);
    for n in data::START_RECORDS.keys().chain(data::COLLEGE_TITLES.keys()).chain(data::COLLEGE_SEATS.keys()) {
        assert!(known(n), "{n} is not a program in the world");
    }
    // 294: the five seasons before the start, not 2021-25. James Madison
    // went 22-30 in 1979-83 (52-13 in 2021-25); Alabama 47-12-1.
    assert_eq!(data::start_record("James Madison", 1984), Some(22.0 / 52.0));
    assert_eq!(data::start_record("Alabama", 1984), Some(47.5 / 60.0));
    assert_eq!(data::start_record("James Madison", 2011), None);
    // 295: only the titles won before the start, each at its own level.
    assert_eq!(data::titles_before("Alabama", 1984)[Division::FBS as usize], 16);
    assert_eq!(data::titles_before("Alabama", 2026)[Division::FBS as usize], 24);
    let mut ndsu = [0; DIVISION_COUNT];
    ndsu[Division::D2 as usize] = 1;
    assert_eq!(data::titles_before("North Dakota State", 1984), ndsu);
    // 296: Bridgeforth Stadium's seats by season.
    assert_eq!(data::real_seats("James Madison", 1984), Some(12_500));
    assert_eq!(data::real_seats("James Madison", 2011), Some(24_877));
    // A temporary home in 2025 gives way to today's stadium in 2026.
    assert_eq!(data::real_seats("Northwestern", 2025), Some(12_023));
    assert_eq!(data::real_seats("Northwestern", 2026), Some(35_000));
    // The start reads all three: James Madison in 1984 as a I-AA school.
    let mut jmu = COLLEGES.iter().find(|r| r.name == "James Madison").unwrap().clone();
    jmu.division = Division::FCS;
    jmu.conference = "Yankee".into();
    let early = program_from_row(0, &jmu, 1984, 1, &mut Rng::new(1));
    let today = program_from_row(0, &jmu, 2026, 1, &mut Rng::new(1));
    assert_eq!((early.stadium, early.titles, today.titles), (12_500, 0, 2));
    assert!(early.recent < today.recent && early.fans < today.fans && early.prestige < today.prestige);
    // Tradition: a title below its level counts less than one at it.
    let fcs_row = |n: &str| {
        let mut r = COLLEGES.iter().find(|r| r.name == n).unwrap().clone();
        r.division = Division::FCS;
        r.conference = "Southland".into();
        r
    };
    let tradition = |n: &str| program_from_row(0, &fcs_row(n), 1984, 1, &mut Rng::new(1)).tradition;
    // Eastern Kentucky's two I-AA titles against Texas State's two Division II ones.
    assert!(tradition("Eastern Kentucky") > tradition("Texas State"));
    // A world's title count holds the real titles until its own record
    // begins: 1996 in a 30-year world (Alabama's 1992 title stands in for
    // the unrecorded spin-up), 1966 in a 60-year one (its recorded 1966-83
    // seasons are not counted twice).
    use crate::world::{World, WorldOptions};
    let bama = |h: u32| {
        let w = World::empty(WorldOptions { scale: 0.001, history_years: h, ..Default::default() });
        w.programs.iter().find(|p| p.real_name == "Alabama").map(|p| (p.titles, p.titles_before)).unwrap()
    };
    assert_eq!(bama(30), (17, data::titles_before("Alabama", 1996)));
    assert_eq!(bama(60).0, data::titles_before("Alabama", 1966).iter().sum::<u32>());
}

#[test]
fn two_conference_titles_move_title_chances_far() {
    // Topic 7: no EA-style C- to C+ after back-to-back titles.
    let mut g = 70.0;
    assert_eq!(letter(g), "C-");
    for _ in 0..2 {
        g = move_grade(g, 93.0, GradeCat::TitleChances.speed(), false);
    }
    assert!(g >= 87.0, "title chances only reached {g:.1} ({})", letter(g));
    // A steady grade like tradition barely moves in two years.
    let mut t = 70.0;
    for _ in 0..2 {
        t = move_grade(t, 93.0, GradeCat::Tradition.speed(), false);
    }
    assert!(t < 78.0);
    assert_eq!(GradeCat::ConferenceStrength.speed(), GradeSpeed::Realignment);
}

#[test]
fn big_results_boost_reputation_massively_and_assistants_move_slower() {
    let mut rng = Rng::new("coach");
    let base = generate_coach(0, "A".into(), crate::world::ethnicity::Ethnicity::White, CoachTier::Fcs, 45, &mut rng);
    let mut champ = base.clone();
    let mut plain = base.clone();
    let mut assistant = base.clone();
    // An FCS coach's seasons, as the trade sees FCS work.
    let fcs = crate::world::coach::seen_at(CoachTier::Fcs);
    champ.update_reputation(0.2, TitleKind::Conference, 0.0, true, 0.5, fcs);
    plain.update_reputation(0.2, TitleKind::None, 0.0, true, 0.5, fcs);
    assistant.update_reputation(0.2, TitleKind::Conference, 0.0, false, 0.5, fcs);
    assert!(champ.reputation - plain.reputation >= 2.0);
    assert!(assistant.reputation - base.reputation < champ.reputation - base.reputation);
    // Recency bias: last season outweighs the one before.
    let mut a = base.clone();
    let mut b = base.clone();
    a.recent = vec![-0.2, 0.2];
    b.recent = vec![0.2, -0.2];
    assert!(a.hiring_buzz() > b.hiring_buzz() + 2.0);
}

#[test]
fn a_title_above_the_roster_raises_a_coach_more_than_one_as_expected() {
    // Program fortunes item 7: the 12th-best roster's title counts more
    // than the most talented roster's, and three seasons above the roster
    // make the heat (item 6).
    let mut rng = Rng::new("title above");
    let base = generate_coach(0, "A".into(), crate::world::ethnicity::Ethnicity::White, CoachTier::Fbs, 45, &mut rng);
    let mut favorite = base.clone();
    let mut riser = base.clone();
    favorite.recent = vec![0.02];
    riser.recent = vec![0.25];
    favorite.title_reputation(TitleKind::National, true, 1.0, crate::world::coach::Seen::TOP);
    riser.title_reputation(TitleKind::National, true, 0.3, crate::world::coach::Seen::TOP);
    assert!(riser.reputation - base.reputation > 2.0 * (favorite.reputation - base.reputation));
    riser.recent = vec![0.3, 0.25, 0.3];
    favorite.recent = vec![0.0, 0.05, 0.0];
    let three = |c: &crate::world::coach::Coach| c.last_three().iter().sum::<f64>();
    assert!(three(&riser) > 0.8 && three(&favorite) < 0.1);
}

#[test]
fn a_coordinator_is_worth_his_play_calling() {
    // Program fortunes items 5 and 8: a coordinator's worth reads his calling.
    let mut rng = Rng::new("caller");
    let mut a = generate_coach(0, "A".into(), crate::world::ethnicity::Ethnicity::White, CoachTier::Fbs, 45, &mut rng);
    let mut b = a.clone();
    a.ratings_mut().unwrap().scheme = 16.0;
    a.ratings_mut().unwrap().game_management = 16.0;
    b.ratings_mut().unwrap().scheme = 11.0;
    b.ratings_mut().unwrap().game_management = 11.0;
    use crate::world::staff::staff_worth;
    assert!(staff_worth(&a, Role::OffensiveCoordinator) > staff_worth(&b, Role::OffensiveCoordinator) + 2.5);
    assert_eq!(staff_worth(&a, Role::PositionCoach(Group::QB)), staff_worth(&b, Role::PositionCoach(Group::QB)));
}

#[test]
fn coaches_lose_sharpness_with_age_even_at_their_ceiling() {
    // Dynasty item 11.14: a coach who has stopped learning still declines from his late 50s.
    let mut rng = Rng::new("old coach");
    let mut c = generate_coach(0, "A".into(), crate::world::ethnicity::Ethnicity::White, CoachTier::Fbs, 50, &mut rng);
    c.learning_ceiling = 1.0;
    c.decline_from = 58.0;
    c.decline_rate = 0.2;
    let start = c.head_coach_value();
    for _ in 0..7 {
        c.age_one_year(None, &mut rng);
    }
    let at_57 = c.head_coach_value();
    for _ in 0..8 {
        c.age_one_year(None, &mut rng);
    }
    let at_65 = c.head_coach_value();
    assert!((at_57 - start).abs() < 0.5, "no decline before 58: {start:.2} -> {at_57:.2}");
    assert!(at_57 - at_65 > 1.0, "decline from 58 to 65: {at_57:.2} -> {at_65:.2}");
}

#[test]
fn background_marks_are_noteworthy_not_driving() {
    let mut rng = Rng::new("backgrounds");
    let mut poor = Vec::new();
    let mut rich = Vec::new();
    let mut grit_hard = Vec::new();
    let mut grit_easy = Vec::new();
    for k in 0..4000 {
        let resources = if k % 2 == 0 { 0.1 } else { 0.9 };
        let money = if k % 2 == 0 { 0.15 } else { 0.85 };
        let seed = BackgroundSeed { area_money: money, area_safety: money, school_resources: resources, aptitude: 0.0 };
        let mut p = generate_prospect(&mut rng, ProspectOptions { talent_z: Some(1.5), ..Default::default() });
        let before = p.potential();
        let (mut bg, structure) = generate_background(seed, &mut rng);
        let family = generate_family(&bg, Some(structure), &mut rng);
        apply_background(&mut p, &mut bg, &family, &mut rng);
        let lift = p.potential() - before;
        if k % 2 == 0 {
            poor.push(lift);
        } else {
            rich.push(lift);
        }
        if hardship(&bg) > 0.6 {
            grit_hard.push(bg.grit);
        } else if hardship(&bg) < 0.3 {
            grit_easy.push(bg.grit);
        }
        assert!(p.ceilings.get(Attr::Speed) <= 99.0);
    }
    let gap = mean(&poor) - mean(&rich);
    // Kids without resources keep a little more hidden upside: small, not decisive.
    assert!(gap > 0.3 && gap < 3.0, "upside gap {gap:.2}");
    assert!(mean(&grit_hard) > mean(&grit_easy) + 0.8);
}

#[test]
fn state_transfer_rules_read_from_summaries() {
    assert_eq!(transfer_rule("Transfers sit the first 50% of regular-season varsity games").sit_out, 0.5);
    assert_eq!(transfer_rule("transfers after the deadline sit 365 days").sit_out, 1.0);
    assert!(transfer_rule("One-time transfer allowed without sitting").free_once);
}

#[test]
fn heights_read_like_the_combine() {
    use crate::body::height_text;
    assert_eq!(height_text(72.75), "6'0 3/4\"");
    assert_eq!(height_text(75.5), "6'3 1/2\"");
    assert_eq!(height_text(71.99), "6'0\"");
    assert_eq!(height_text(69.125), "5'9 1/8\"");
}

#[test]
fn class_counts_read_the_leading_number() {
    // Florida's cell reads "7 (plus Independent League and FIT)"; DC's is
    // blank in the source and keeps the default of 4.
    let classes = |code: &str| STATES.iter().find(|s| s.code == code).unwrap().number_of_classes;
    assert_eq!((classes("FL"), classes("DC"), classes("TX"), classes("CA")), (7, 4, 12, 15));
    assert!(STATES.iter().all(|s| (1..=15).contains(&s.number_of_classes)));
}

#[test]
fn walk_ons_count_against_the_limit_only_under_the_house_roster_limit() {
    // F17: before 2025 the limits count players on aid, so walk-ons sit
    // outside them; the House settlement's 105 counts the whole roster,
    // except at the FCS programs that stayed out of it.
    use crate::world::ncaa::whole_roster_limit;
    use crate::world::program::program_from_row;
    let mut rng = Rng::new(7);
    let mut program = |name: &str| {
        let (i, row) = COLLEGES.iter().enumerate().find(|(_, c)| c.name == name).unwrap();
        program_from_row(i, row, 2026, 7, &mut rng)
    };
    let (fbs, fcs, out) = (program("Alabama"), program("Montana"), program("Holy Cross"));
    assert!(!whole_roster_limit(&fbs, 2024) && whole_roster_limit(&fbs, 2025));
    assert!(!whole_roster_limit(&fcs, 2024) && whole_roster_limit(&fcs, 2025));
    assert!(!whole_roster_limit(&out, 2025));
}

#[test]
fn notes_read_an_before_a_vowel_sound() {
    use crate::text::a_or_an;
    for w in ["EDGE", "OT", "IOL", "LB", "S", "RB", "LS", "FCS", "8", "11", "18", "80", "800", "11,000", "unranked"] {
        assert_eq!(a_or_an(w), "an", "{w}");
    }
    for w in ["QB", "WR", "TE", "DT", "CB", "K", "P", "CFP", "UCLA", "1", "10", "48", "180", "1,800", "Utah", "backup"]
    {
        assert_eq!(a_or_an(w), "a", "{w}");
    }
}

#[test]
fn counts_read_singular_and_plural() {
    use crate::world::news::count;
    assert_eq!(count(1u32, "season"), "1 season");
    assert_eq!(count(0u32, "signee"), "0 signees");
    assert_eq!(count(4u32, "more year"), "4 more years");
}

#[test]
fn the_uncapped_2010_year_keeps_its_books_and_six_year_free_agency() {
    // Trial 7 finding 5: 2010 had no cap, but teams kept their books and
    // free agency needed six accrued seasons.
    use crate::world::pro::money::{cap_books, capped, ufa_seasons};
    assert!(!capped(2010) && cap_books(2010));
    assert!(capped(2009) && capped(2011) && !cap_books(1993));
    assert_eq!((ufa_seasons(2009), ufa_seasons(2010), ufa_seasons(2011)), (4, 6, 4));
}

/// A tiny world's people, under one season's rules, and an FBS program.
fn college_world(season: i32) -> (crate::world::World, usize) {
    use crate::world::{World, WorldOptions};
    let mut w = World::empty(WorldOptions { scale: 0.001, ..Default::default() });
    // The college tests work on the class alone: the generated NFL goes.
    w.people.retain(|p| p.stage != crate::world::Stage::Pro);
    for club in w.clubs.iter_mut() {
        club.roster.clear();
    }
    crate::world::pro::rebuild(&mut w);
    w.add_class_aged(18);
    // The season itself too: a division's own rules read the year.
    w.year = season;
    w.rules = w.changes.rules(season);
    let c = w.programs.iter().position(|p| p.division == Division::FBS).unwrap();
    (w, c)
}

#[test]
fn the_redshirt_role_goes_only_below_the_travel_squad() {
    // F14: six freshmen at quarterback; the travel squad carries three.
    use crate::player::PlayingTime as Pt;
    use crate::positions::Position;
    use crate::world::season::{depth_chart, travel_slots};
    assert_eq!(travel_slots(Position::QB, 76), 3);
    let mut entries: Vec<(usize, Position, f64)> = (0..6).map(|i| (i, Position::QB, 80.0 - i as f64)).collect();
    let roles = |entries: &mut [(usize, Position, f64)], sits: &dyn Fn(usize) -> bool| {
        let mut r = depth_chart(entries, Some(76), &|_| true, sits, &crate::league::depth_slots);
        r.sort_by_key(|x| x.0);
        r.into_iter().map(|x| x.1).collect::<Vec<_>>()
    };
    let all = roles(&mut entries, &|_| false);
    assert_eq!(all, [Pt::Starter, Pt::Rotation, Pt::Backup, Pt::Redshirt, Pt::Redshirt, Pt::Redshirt]);
    // A quarterback sitting the season out takes no travel place.
    let one_sits = roles(&mut entries, &|i| i == 1);
    assert_eq!(one_sits, [Pt::Starter, Pt::Rotation, Pt::Backup, Pt::Backup, Pt::Redshirt, Pt::Redshirt]);
}

#[test]
fn camp_redshirts_sit_unless_their_position_is_short() {
    // F14: before 2018 a camp redshirt sits; from 2018 he plays up to four
    // games; either way he plays when absences leave his position short.
    use crate::player::PlayingTime as Pt;
    use crate::positions::Position;
    for (season, games, short, held) in
        [(2016, 0, false, true), (2016, 0, true, false), (2019, 2, false, false), (2019, 4, false, true)]
    {
        let (mut w, c) = college_world(season);
        for i in 0..3 {
            let p = &mut w.people[i];
            crate::athlete::set_position(&mut p.player, Position::QB);
            p.stage = crate::world::Stage::College;
            p.college = Some(c);
            p.last_role = Some(if i == 2 { Pt::Redshirt } else { Pt::Backup });
            p.redshirt_used = i == 2;
            p.cal.count_pending = i != 2;
        }
        w.programs[c].roster = vec![0, 1, 2];
        let mut cs = crate::world::college::new_season(&w);
        let rs = w.people[2].player.id;
        cs.snaps.insert(rs, (10, games));
        if short {
            cs.out.insert(w.people[0].player.id, "suspended");
        }
        let got = crate::world::college::held_redshirts(&w, &cs);
        assert_eq!(got.contains(&rs), held, "{season}, {games} games, short {short}");
    }
}

#[test]
fn a_camp_redshirt_who_plays_has_a_season_on_his_row() {
    // F1: before 2018 any game costs the year and the season was a
    // backup's; from 2018 four games or fewer keep it and the row stays a
    // redshirt row. His play shows either way, and his games missed are the
    // ones counted game by game (minor bug 315), never a roll.
    use crate::player::{DevelopmentEvent as Ev, Level, PlayingTime as Pt};
    for (season, played, burned) in [(2016, 7, true), (2019, 3, false), (2019, 6, true)] {
        let (mut w, c) = college_world(season);
        let mut cs = crate::world::college::new_season(&w);
        cs.on_engine = true;
        cs.results[c].wins = 8;
        cs.results[c].losses = 4;
        let p = &mut w.people[0];
        p.stage = crate::world::Stage::College;
        p.college = Some(c);
        let ctx = crate::development::SeasonContext::new(Level::FBS, 12.0, Pt::Redshirt);
        crate::development::develop_season(&mut p.player, &ctx, &mut p.rng);
        let row = p.player.history.last_mut().unwrap();
        row.events.add(Ev::MajorInjury);
        row.games_missed = 2;
        let age = row.age;
        p.last_role = Some(Pt::Redshirt);
        p.redshirt_used = true;
        cs.snaps.insert(p.player.id, (40, played));
        // A freshman who never got in keeps his redshirt year in every era.
        let q = &mut w.people[1];
        q.stage = crate::world::Stage::College;
        q.cal.count_pending = true;
        w.college = Some(cs);
        crate::world::college::settle_eligibility(&mut w);
        let p = &w.people[0];
        let row = p.player.history.last().unwrap();
        assert!(row.performance.is_some(), "{season}");
        assert_eq!(row.playing_time, if burned { Pt::Backup } else { Pt::Redshirt });
        assert_eq!(p.redshirt_used, !burned);
        assert_eq!(row.games_missed, 2, "the games counted stand");
        let note = p.notes.last().unwrap();
        assert!(note.contains(&format!("at {age}")), "{note}");
        assert!(w.people[1].redshirt_used && w.people[1].college_seasons == 0);
    }
}

/// Minor bug 426 (Cain 2026-12-09: "Make sure the years are already
/// flipped as soon as a new career starts"): a career that starts on
/// January 1, the morning before the season's eligibility day, reads next
/// season's classes from its first morning, and the eligibility day
/// doesn't count the season a second time.
#[test]
fn a_career_that_starts_on_january_1_starts_with_next_seasons_classes() {
    use crate::calendar::Date;
    use crate::world::seat::Job;
    use crate::world::{Stage, World, WorldOptions};
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    w.add_class_aged(18);
    let prog = w.programs.iter().position(|p| p.division == Division::FBS).unwrap();
    let mut cs = crate::world::college::new_season(&w);
    let season = cs.year;
    // A junior who played every game of the season just finished: his year
    // is pending.
    let i = (0..w.people.len()).find(|&i| w.people[i].stage == Stage::HighSchool).expect("a class of 18-year-olds");
    cs.snaps.insert(w.people[i].player.id, (600, 12));
    w.college = Some(cs);
    let p = &mut w.people[i];
    p.stage = Stage::College;
    p.college = Some(prog);
    p.class_of = season - 2;
    p.college_seasons = 2;
    p.redshirt_used = false;
    p.cal.count_pending = true;
    // Before the new year a career leaves the season to its day.
    w.today = Date::ymd(season, 12, 20);
    crate::world::college::settle_for_new_career(&mut w);
    assert_eq!(w.people[i].college_seasons, 2, "a December start waits for the eligibility day");
    w.today = Date::ymd(season + 1, 1, 1);
    w.start_career(&super::legacy::you(), Job::College(prog), 7);
    assert_eq!(w.people[i].college_seasons, 3, "a senior from the first morning");
    assert!(!w.people[i].cal.count_pending);
    let counted = crate::world::eligibility::counted_on(&w, season);
    assert_eq!(counted, Some(Date::ymd(season + 1, 1, 1)), "the Calendar's line moves to that morning");
    // The eligibility day finds the season settled.
    crate::world::college::settle_eligibility(&mut w);
    assert_eq!(w.people[i].college_seasons, 3, "the season counts once");
}

/// Cain 2026-12-12 ("i have no idea who's a actual RS Sr and who's out of
/// eligiblity"; "The saves start on the 31st of december"): two redshirt
/// seniors who have just played, a fourth-year man with a fifth season to
/// come and a fifth-year man whose clock has run out, carry the same class
/// label. From a career's first morning, 31 December as well as 1 January,
/// the screens read eligibility from next season on, so only the fifth-year
/// man is out. Before the season is counted neither is: both still have the
/// season in play.
#[test]
fn a_man_out_of_eligibility_reads_so_from_a_new_careers_first_morning() {
    use crate::calendar::Date;
    use crate::world::eligibility::{counted_on, next_season, out_of_eligibility, seasons_left};
    use crate::world::seat::Job;
    use crate::world::{Stage, World, WorldOptions};
    let mut w = World::empty(WorldOptions { scale: 0.001, history_years: 0, start_year: 2037, ..Default::default() });
    w.add_class_aged(18);
    // A scholarship school: an academy graduates its men after their
    // fourth year (`eligibility::clock_last`), and the first FBS program
    // in the world is Air Force.
    let prog =
        w.programs.iter().position(|p| p.division == Division::FBS && !crate::world::ncaa::service_academy(p)).unwrap();
    let mut cs = crate::world::college::new_season(&w);
    let season = cs.year;
    let mut kids = (0..w.people.len()).filter(|&i| w.people[i].stage == Stage::HighSchool);
    let (fourth, fifth) = (kids.next().unwrap(), kids.next().unwrap());
    // His year in school this season, and the seasons he had played before it.
    for (i, year, played) in [(fourth, 4, 2), (fifth, 5, 3)] {
        cs.snaps.insert(w.people[i].player.id, (600, 12));
        let p = &mut w.people[i];
        p.stage = Stage::College;
        p.college = Some(prog);
        p.class_of = season - year + 1;
        p.college_seasons = played;
        p.redshirt_used = true;
        p.cal.count_pending = true;
    }
    w.college = Some(cs);
    w.today = Date::ymd(season, 12, 20);
    assert_eq!(next_season(&w), season, "the season in play is still to finish");
    for i in [fourth, fifth] {
        assert!(!out_of_eligibility(&w, &w.people[i]), "{}", w.people[i].class_of);
    }
    w.today = Date::ymd(season, 12, 31);
    w.start_career(&super::legacy::you(), Job::College(prog), 7);
    assert_eq!(counted_on(&w, season), Some(Date::ymd(season, 12, 31)), "counted on New Year's Eve");
    assert_eq!(w.year, season, "the football year turns after the Super Bowl");
    assert_eq!(next_season(&w), season + 1, "once counted, next season is the one to play");
    assert!(out_of_eligibility(&w, &w.people[fifth]), "his five years are up");
    assert!(!out_of_eligibility(&w, &w.people[fourth]), "a fifth year to play");
    assert_eq!(seasons_left(&w.people[fourth], Division::FBS, next_season(&w)), 1);
}

#[test]
fn a_redshirt_who_costs_nothing_fills_a_hole_before_one_whose_year_it_would_take() {
    // Review fix: one regular quarterback is out, so the two-deep is one
    // short. The redshirt who costs nothing today plays and the other sits,
    // whichever is better: from 2018 the one with games left under the
    // four-game rule, before it the one whose year is already gone.
    use crate::player::PlayingTime as Pt;
    use crate::positions::Position;
    for (season, best_games, other_games) in [(2019, 4, 2), (2016, 0, 1)] {
        let (mut w, c) = college_world(season);
        for i in 0..4 {
            let p = &mut w.people[i];
            crate::athlete::set_position(&mut p.player, Position::QB);
            p.stage = crate::world::Stage::College;
            p.college = Some(c);
            p.last_role = Some(if i >= 2 { Pt::Redshirt } else { Pt::Backup });
            p.redshirt_used = i >= 2;
            p.cal.count_pending = i < 2;
        }
        w.programs[c].roster = vec![0, 1, 2, 3];
        let (best, other) = if w.people[2].player.overall() >= w.people[3].player.overall() { (2, 3) } else { (3, 2) };
        let mut cs = crate::world::college::new_season(&w);
        let (best, other) = (w.people[best].player.id, w.people[other].player.id);
        cs.snaps.insert(best, (10, best_games));
        cs.snaps.insert(other, (5, other_games));
        cs.out.insert(w.people[0].player.id, "suspended");
        let held = crate::world::college::held_redshirts(&w, &cs);
        assert!(held.contains(&best) && !held.contains(&other), "{season}: held {held:?}");
    }
}

#[test]
fn an_early_enrollees_notes_give_the_age_of_his_first_college_row() {
    // Review fix (F2, F15): on campus before his first college row, every
    // note (enrollment, spring, spring term, NIL, portal) gives the age that
    // row will carry; once it exists, its own age.
    use crate::development::{SeasonContext, develop_season};
    use crate::player::{Level, PlayingTime as Pt};
    let (mut w, _) = college_world(2019);
    let p = &mut w.people[0];
    develop_season(&mut p.player, &SeasonContext::new(Level::HS, 9.0, Pt::Starter), &mut p.rng);
    let hs_age = p.player.history.last().unwrap().age;
    assert_eq!(p.row_age(), hs_age);
    p.stage = crate::world::Stage::College;
    assert_eq!(p.row_age(), hs_age + 1);
    develop_season(&mut p.player, &SeasonContext::new(Level::FBS, 12.0, Pt::Redshirt), &mut p.rng);
    assert_eq!(p.row_age(), hs_age + 1);
    assert_eq!(p.player.age, hs_age + 2);
}

#[test]
fn a_player_who_withdraws_from_the_draft_gives_up_his_all_star_invite() {
    // Review fix: back in school with eligibility left, he plays no
    // all-star game that winter.
    use crate::world::recruiting::{Declare, declarations};
    let (mut w, c) = college_world(2018);
    w.year = 2018;
    for p in w.people.iter_mut() {
        p.stage = crate::world::Stage::Declared;
        p.college = Some(c);
        p.class_of = 2017;
        p.college_seasons = 2;
        p.cal.draft_read = Some(crate::world::DraftRead { grade: 40.0, score: 0.0, round: 8 });
        // Early entrants: only a man who planned to go can withdraw.
        p.cal.declare_plan = Some(true);
        p.cal.all_star = Some("Senior Bowl");
    }
    declarations(&mut w, Declare::Withdraw);
    let back = w.people.iter().filter(|p| p.stage == crate::world::Stage::College).count();
    assert!(back > 0, "nobody withdrew");
    for p in &w.people {
        assert_eq!(p.cal.all_star.is_some(), p.stage == crate::world::Stage::Declared);
    }
}

#[test]
fn all_star_rosters_are_named_after_the_title_games_and_the_withdrawal_day() {
    // Review fix (F7): the one roster day comes after the FBS and FCS title
    // games, after the withdrawal day whenever the first game allows it,
    // and never after the first game held.
    use crate::calendar::YearDates;
    use crate::world::clock::all_star_roster_day;
    use crate::world::recruiting::all_star_held;
    for season in 1990..=2031 {
        let y = YearDates::new(season);
        let first = [
            (y.senior_bowl, "Senior Bowl"),
            (y.shrine_bowl, "East-West Shrine Bowl"),
            (y.hbcu_bowl, "HBCU Legacy Bowl"),
            (y.nflpa_bowl, "NFLPA Collegiate Bowl"),
        ]
        .into_iter()
        .filter(|g| all_star_held(g.1, season + 1))
        .map(|g| g.0)
        .min()
        .unwrap();
        let day = all_star_roster_day(&y);
        let fcs_final = *y.fcs_rounds.last().unwrap();
        assert!(day > y.title_game && day > fcs_final, "{season}: {}", date_text(day));
        assert!(day <= first && day >= first.add(-7), "{season}: {} vs {}", date_text(day), date_text(first));
        if first.add(-1) >= y.declare_withdraw {
            assert!(day >= y.declare_withdraw, "{season}: {}", date_text(day));
        }
    }
}

#[test]
fn a_played_redshirt_season_shows_how_he_played() {
    // Review fix (F1): every camp redshirt who played has a season on his
    // row, kept four-game years too, and a year that counts is a backup's.
    // How he played comes from his games, never from a draw: with no line
    // in the book he stands at his rating over the year.
    use crate::player::{Level, PlayingTime as Pt};
    for (season, played) in [(2016, 7), (2019, 3)] {
        let (mut w, c) = college_world(season);
        let mut cs = crate::world::college::new_season(&w);
        cs.on_engine = true;
        cs.results[c].wins = 8;
        cs.results[c].losses = 4;
        let ctx = crate::development::SeasonContext::new(Level::FBS, 12.0, Pt::Redshirt);
        for p in w.people.iter_mut() {
            p.stage = crate::world::Stage::College;
            p.college = Some(c);
            crate::development::develop_season(&mut p.player, &ctx, &mut p.rng);
            p.last_role = Some(Pt::Redshirt);
            p.redshirt_used = true;
            cs.snaps.insert(p.player.id, (20, played));
        }
        w.college = Some(cs);
        crate::world::college::settle_eligibility(&mut w);
        for p in w.people.iter() {
            let h = p.player.history.last().unwrap();
            let year = (h.opened() + p.player.overall()) / 2.0;
            assert!((h.performance.get().unwrap() - year).abs() < 1e-9, "{season}: {}", p.player.id);
            assert_eq!(p.last_performance.get(), h.performance.get());
            assert_eq!(h.playing_time, if played > 4 || season < 2018 { Pt::Backup } else { Pt::Redshirt });
        }
    }
}

#[test]
fn a_college_season_reads_as_his_games_went() {
    // Fall camp drew how everybody would play, and the portal, the climbs
    // and the NIL market read that number after the season, so a great year
    // could go unseen (2026-12-24). On the engine it is his own games.
    use crate::player::{Level, PlayingTime as Pt};
    use crate::positions::Position;
    let (mut w, c) = college_world(2025);
    let ctx = crate::development::SeasonContext::new(Level::FBS, 12.0, Pt::Starter);
    for p in w.people.iter_mut() {
        p.stage = crate::world::Stage::College;
        p.college = Some(c);
        crate::development::develop_season(&mut p.player, &ctx, &mut p.rng);
        p.last_role = Some(Pt::Starter);
        p.last_performance = p.player.history.last().unwrap().performance;
    }
    w.programs[c].roster = (0..w.people.len()).collect();
    let drawn: Vec<f64> = w.people.iter().map(|p| p.last_performance.get().unwrap()).collect();
    let year = |p: &crate::world::Person| (p.player.history.last().unwrap().opened() + p.player.overall()) / 2.0;
    // Every receiver has a plain year of 700 yards, a little apart; the
    // first one has a great one and the second never plays.
    let ends: Vec<usize> = (0..w.people.len()).filter(|&i| w.people[i].player.position == Position::WR).collect();
    assert!(ends.len() > 12, "{}", ends.len());
    let mut cs = crate::world::college::new_season(&w);
    cs.started = true;
    for (k, &i) in ends.iter().enumerate().filter(|x| x.0 != 1) {
        let mut l =
            crate::world::records::BookLine { program: c, pos: Some(Position::WR), games: 12, ..Default::default() };
        l.line.snaps_off = 700;
        l.line.rec_yds = if k == 0 { 1_700.0 } else { 700.0 + 15.0 * (k % 5) as f64 };
        l.line.rec_td = if k == 0 { 21 } else { 5 };
        cs.book.insert(w.people[i].player.id, l);
    }
    // On the stand-in the drawn number is what the games are played on.
    cs.on_engine = false;
    w.college = Some(cs);
    assert!(crate::world::production::settle(&mut w, Some(Division::FBS)).is_none());
    assert!(w.people.iter().zip(&drawn).all(|(p, d)| p.last_performance.get() == Some(*d)));
    w.college.as_mut().unwrap().on_engine = true;
    crate::world::production::settle(&mut w, Some(Division::FCS));
    assert!(w.people.iter().zip(&drawn).all(|(p, d)| p.last_performance.get() == Some(*d)), "another division's day");
    crate::world::production::settle(&mut w, Some(Division::FBS));
    let over = |i: usize| w.people[i].last_performance.get().unwrap() - year(&w.people[i]);
    assert!(over(ends[0]) > 5.0, "a great season: {:+.1}", over(ends[0]));
    assert!(over(ends[1]).abs() < 1e-9, "never played: {:+.1}", over(ends[1]));
    assert!(ends[2..].iter().all(|&i| over(i).abs() < 3.0), "a plain season stands near his rating");
    for (i, p) in w.people.iter().enumerate() {
        assert_eq!(p.last_performance.get(), p.player.history.last().unwrap().performance.get());
        assert!(ends.contains(&i) || over(i).abs() < 1e-9, "no numbers, no form");
    }
}

#[test]
fn a_long_save_keeps_its_calendar_and_money() {
    // Bug check (build 9): a save can run far past the trials' last year
    // (2045). Every year to 2200 has its dates in order, an era's rule
    // book and a cap that grows.
    use crate::calendar::YearDates;
    use crate::calendar::rules::RuleBook;
    use crate::world::pro::money;
    let mut cap = 0.0;
    for season in 2026..=2200 {
        let y = YearDates::new(season);
        assert!(y.start < y.nfl_kickoff && y.nfl_kickoff < y.super_bowl, "{season}");
        assert!(y.combine_invites < y.combine_start && y.combine_start < y.draft[0].date, "{season}");
        let r = RuleBook::era(season);
        assert!(r.nfl_games >= 16, "{season}");
        let c = money::price_cap(season);
        assert!(c.is_finite() && c > cap, "{season}: cap {c}");
        cap = c;
    }
}

#[test]
fn a_big_deal_pays_no_more_than_a_real_first_year() {
    // Trial 9 bug 11: Mckenzie Tupou Jr.'s five years at $62M carried a
    // $111.5M signing bonus, 52.6% of the 2025 cap in year one. The excess
    // bonus becomes guaranteed base in the later years.
    use crate::world::pro::money;
    let cap = money::price_cap(2025);
    let mut t = money::Terms::flat(5, 62.03e6);
    t.bonus_share = 0.36;
    t.base_guarantee = 0.19;
    t.ramp = 0.06;
    let gtd = t.guaranteed();
    assert!(t.first_year_cash() > 0.5 * cap);
    t.limit_first_year(money::FIRST_YEAR_MAX * cap);
    assert!((t.guaranteed() - gtd).abs() < 1.0, "the guarantee changed");
    let k = money::build(0, money::Kind::Veteran, 2025, &t);
    let y1 = &k.years[0];
    let cash = y1.pay() + y1.bonus_paid;
    let max = money::FIRST_YEAR_MAX * cap;
    assert!(cash <= max + 1.0 && cash > max - 0.01 * cap, "year one {:.1}% of the cap", 100.0 * cash / cap);
    assert!((k.total() - t.total()).abs() < 1.0, "the money changed");
    // A deal under the line is left alone.
    let mut s = money::Terms::flat(4, 20.0e6);
    s.bonus_share = 0.3;
    s.limit_first_year(money::FIRST_YEAR_MAX * cap);
    assert_eq!(s.bonus_share, 0.3);
}

#[test]
fn a_player_hurt_in_camp_goes_on_reserve_or_is_settled_with() {
    // Trial 9 bug 7: every camp injury of six weeks or more went to reserve
    // before the cutdown, so nobody hurt was ever cut and settled with (12
    // in 50 years). Now a club keeps a hurt player it wants on reserve with
    // his return open, and one it cuts is waived/injured: hurt for long he
    // reverts to its list for the year, soon fit he takes a settlement. It
    // never puts a hurt man on its practice squad. Camp injuries are too
    // rare for the test world to show it (trial 9 finding 13), so here a
    // whole club is hurt and must cut down to 40.
    use crate::world::franchise::active;
    use crate::world::pro::{self, Status};
    use crate::world::{World, WorldOptions};
    for (days, long) in [(56, true), (21, false)] {
        let mut w = World::empty(WorldOptions { scale: 0.001, ..Default::default() });
        w.rules.nfl_roster = 40;
        let t = (0..w.clubs.len()).find(|&t| active(t, w.year) && w.clubs[t].roster.len() > 45).unwrap();
        let roster: Vec<usize> = w.clubs[t]
            .roster
            .iter()
            .copied()
            .filter(|&i| w.people[i].pro.as_ref().unwrap().status == Status::Roster)
            .collect();
        for &i in &roster {
            w.people[i].pro.as_mut().unwrap().out_for(days);
        }
        let d = w.today;
        pro::cutdown(&mut w, d);
        let (mut kept, mut reverted, mut settled) = (0, 0, 0);
        for &i in &roster {
            let p = &w.people[i];
            let c = p.pro.as_ref().unwrap();
            assert_ne!(c.status, Status::PracticeSquad, "{} hurt on the practice squad", p.name);
            if c.team == Some(t) {
                let on = if long { Status::Reserve } else { Status::Roster };
                assert_eq!(c.status, on, "{} kept hurt {days} days on the wrong list", p.name);
                if c.ir_out { reverted += 1 } else { kept += 1 }
            } else {
                assert!(
                    p.notes.iter().any(|n| n.contains("with an injury settlement")),
                    "{} cut hurt, not settled",
                    p.name
                );
                settled += 1;
            }
        }
        let cut = roster.len() - 40;
        let want = if long { (40, cut, 0) } else { (40, 0, cut) };
        assert_eq!((kept, reverted, settled), want, "kept, reverted and settled of {} at {days} days", roster.len());
    }
}

/// Minor bug 246: a staff reads its own region first. Iowa, a power program
/// at 0.84 of its level's leader, reads Illinois far more than Texas and
/// reads Texas less than Georgia does; a Division III staff in Minnesota
/// barely reads Texas at all.
#[test]
fn recruiting_reach_reads_the_region_first() {
    use crate::world::geo;
    use crate::world::program::{Program, program_from_row, rebuild_footprint};
    let mut programs: Vec<Program> =
        COLLEGES.iter().enumerate().map(|(i, r)| program_from_row(i, r, 2026, 1, &mut Rng::new(1))).collect();
    let overflow = crate::world::overflow_by_state(&programs, 2025);
    let at = |c: &str| geo::state_index(c).expect("state");
    let mut read = |find: &dyn Fn(&Program) -> bool, rel: f64, fans: f64| {
        let p = programs.iter_mut().find(|p| find(p)).expect("program");
        p.prestige_rel = rel;
        p.fans = fans;
        p.pipeline = [0.0; 51];
        rebuild_footprint(p, &overflow, 2025);
        p.footprint
    };
    let iowa = read(&|p| p.real_name == "Iowa", 0.84, 0.7);
    let georgia = read(&|p| p.real_name == "Georgia", 0.98, 0.9);
    let d3 = read(&|p| p.division == Division::D3 && p.state == at("MN"), 0.9, 0.3);
    let (il, tx) = (at("IL"), at("TX"));
    assert!(iowa[il] > 0.4 && iowa[tx] < 0.2, "Iowa reads Illinois {:.2}, Texas {:.2}", iowa[il], iowa[tx]);
    assert!(georgia[tx] > iowa[tx] + 0.1, "Georgia reads Texas {:.2}, Iowa {:.2}", georgia[tx], iowa[tx]);
    assert!(d3[tx] < 0.01, "a Minnesota Division III staff reads Texas {:.3}", d3[tx]);
}

/// Minor bug 246: every state's talent has its fit to the real rosters, a
/// nudge of at most about half a standard deviation, up in the upper
/// Midwest and down in Mississippi.
#[test]
fn every_state_has_a_talent_fit() {
    use crate::world::TALENT_FIT;
    for s in STATES.iter() {
        let fit = TALENT_FIT.iter().find(|r| r.0 == s.code).unwrap_or_else(|| panic!("{} has no fit", s.code));
        assert!(fit.1.abs() <= 0.6, "{}: {}", s.code, fit.1);
    }
    let of = |c: &str| TALENT_FIT.iter().find(|r| r.0 == c).map(|r| r.1).unwrap();
    assert!(of("IA") > 0.0 && of("MN") > 0.0 && of("MS") < 0.0);
}
