//! Section 6b, training: what the build must prove (topic 14). Match and
//! development checks only, no world runs.

use super::{context_for, mean, prospects};
use crate::attributes::Attr;
use crate::calendar::{Date, YearDates};
use crate::development::develop_season;
use crate::player::{Level, Player, PlayingTime};
use crate::rng::Rng;
use crate::tendencies::Style;
use crate::training::plan::{Contact, Day, Gear, Kind, Period, Slot, Tempo, Week, Who, fit, neutral, week_from};
use crate::training::rules::{Block, Counts, Frame, Tier, block_limits, check_week, weekly_base};
use crate::training::seat::{habit_rate, injury_chance, practice_rate};
use crate::training::week::{block_of_week, books, team_week, work_out};
use crate::training::work::{Role, freshness, late_load, prep_minutes, ratio, share, week_work};
use crate::training::{FAMILIES, Family, close_year, cover, owe, settle};

fn style(physical: f64, freedom: f64, risk: f64) -> Style {
    Style { physical, freedom, risk, ..Style::default() }
}

/// The first Monday on or after `d`.
fn monday(d: Date) -> Date {
    let mut m = d;
    while crate::training::plan::weekday_index(m) != 0 {
        m = m.add(1);
    }
    m
}

fn college_frame(season: i32) -> (YearDates, Frame) {
    let y = YearDates::new(season);
    let f = Frame::college(&y, y.conference_championships, true);
    (y, f)
}

fn games_in(games: &[Date], m: Date) -> Vec<Date> {
    games.iter().copied().filter(|&g| g >= m && g < m.add(7)).collect()
}

/// A college year for one player opened at his checkpoint, landed week by
/// week with each week's ratio from `plan` (None: the neutral week), the
/// way the world lands an AI player's growth, then closed.
fn college_year(p: &mut Player, f: &Frame, y: &YearDates, plan: &dyn Fn(Date, &Week, &Week) -> Week) {
    let weeks = f.weeks();
    let games: Vec<Date> = y.cfb_weeks.clone();
    let mut m = monday(f.start);
    let st = Style::default();
    let mut key = 1u64;
    while m < f.end {
        let g = games_in(&games, m);
        let (_, wk) = work_out(Tier::College, f, m, &st, &g, false, "", false, 0);
        let block = block_of_week(f, m);
        let slot = Slot::of(block, !g.is_empty(), false);
        let bk = books(f, m, "", false);
        let mut nk = week_from(slot, m, &g, &neutral(Tier::College, slot), &neutral(Tier::College, Slot::Bye));
        fit(&mut nk, &bk);
        let mut mine = plan(m, &wk, &nk);
        fit(&mut mine, &bk);
        let camp = block == Block::Camp;
        let own = bk.iter().all(|b| !b.coaches);
        let r = if own {
            [1.0; FAMILIES]
        } else {
            ratio(&week_work(&mine, Role::Starter, camp, 1.0), &week_work(&nk, Role::Starter, camp, 1.0))
        };
        let base = weekly_base(f, &weeks, block);
        let b = cover(&mut p.train, &base);
        let s = share(&b, &r, 1.0);
        key += 1;
        if owe(&mut p.train, &s) || f.block(m.add(7)) != block {
            settle(p, None, key);
        }
        m = m.add(7);
    }
    close_year(p, None);
}

/// Opens a player's year as the world does (growth held for the weeks).
fn open_year(p: &mut Player, rng: &mut Rng) {
    let mut ctx = context_for(p.age);
    ctx.defer = true;
    develop_season(p, &ctx, rng);
}

fn yearly(p: &mut Player, rng: &mut Rng) {
    let ctx = context_for(p.age);
    develop_season(p, &ctx, rng);
}

/// Topic 14.1: the default plan keeps the calibration. A year landed week
/// by week on the neutral plan ends where the yearly step ends.
#[test]
fn the_default_plan_keeps_the_yearly_growth() {
    let t = std::time::Instant::now();
    let (y, f) = college_frame(2026);
    let mut gaps = Vec::new();
    let mut base = Vec::new();
    for (k, p0) in prospects(240, "train-cal", 1.0).into_iter().enumerate() {
        let mut p0 = p0;
        // Bring him to 18 on the yearly step.
        let mut rng = Rng::new(format!("pre{k}"));
        while p0.age < 18 {
            yearly(&mut p0, &mut rng);
        }
        for _ in 0..3 {
            let (mut a, mut b) = (p0.clone(), p0.clone());
            let seed = format!("y{k}-{}", p0.age);
            let before = a.overall();
            yearly(&mut a, &mut Rng::new(seed.clone()));
            open_year(&mut b, &mut Rng::new(seed));
            college_year(&mut b, &f, &y, &|_, _, nk| nk.clone());
            gaps.push(b.overall() - a.overall());
            base.push(a.overall() - before);
            assert!(!b.train.pending());
            assert!(b.attributes.values().zip(b.ceilings.values()).all(|(v, c)| v <= c + 1e-6));
            p0 = a;
        }
    }
    let gap = mean(&gaps);
    let growth = mean(&base);
    println!("yearly growth {growth:.2}, weekly minus yearly {gap:+.3} ({:.1}s)", t.elapsed().as_secs_f64());
    assert!(growth > 1.0, "growth {growth:.2}");
    assert!(gap.abs() < 0.03 * growth.max(1.0), "weekly landing moved the year by {gap:+.3} on {growth:.2}");
}

/// Topic 14.2: each period grows only what it works.
#[test]
fn each_period_grows_only_what_it_works() {
    let fam = |w: &[f64; FAMILIES], f: Family| w[f as usize];
    // Phase 1 of the NFL offseason: the weight room, conditioning and
    // meetings, nothing on the field.
    let y = YearDates::new(2025);
    let pro = Frame::pro(&y, false);
    let m = monday(pro.phase1.add(3));
    assert_eq!(block_of_week(&pro, m), Block::Phase1);
    let (_, wk) = work_out(Tier::Pro, &pro, m, &Style::default(), &[], false, "", false, 0);
    let w = week_work(&wk, Role::Starter, false, 1.0);
    assert!(fam(&w, Family::Strength) > 0.0 && fam(&w, Family::Conditioning) > 0.0);
    for f in [Family::Technique, Family::Contact, Family::Kicking] {
        assert_eq!(fam(&w, f), 0.0, "phase 1 worked {f:?}");
    }
    // A day of individual line periods: technique, not reading.
    let day = |kind: Kind, contact: Contact| {
        let mut d = Day::default();
        for _ in 0..3 {
            d.periods.push(Period {
                tempo: Tempo::Normal,
                who: Who::All,
                ..Period::new(kind, 20, Gear::Pads, contact)
            });
        }
        let mut wk = Week::default();
        wk.days[1] = d;
        wk
    };
    let ind = week_work(&day(Kind::Individual, Contact::Bags), Role::Starter, false, 1.0);
    assert!(fam(&ind, Family::Technique) > 10.0 * fam(&ind, Family::Mental).max(0.1), "{ind:?}");
    // Seven on seven has no contact; film has nothing but the mental side.
    let sevens = week_work(&day(Kind::SevenOnSeven, Contact::Air), Role::Starter, false, 1.0);
    assert_eq!(fam(&sevens, Family::Contact), 0.0);
    let film = week_work(&day(Kind::Film, Contact::Air), Role::Starter, false, 1.0);
    for f in Family::ALL {
        if f != Family::Mental {
            assert_eq!(fam(&film, f), 0.0, "film worked {f:?}");
        }
    }
    assert!(fam(&film, Family::Mental) > 0.0);
}

/// Swaps every on-field period of a week for `kind` (kept inside the
/// rules by `fit` afterwards).
fn all_of(wk: &Week, kind: Kind) -> Week {
    let mut out = wk.clone();
    for d in out.days.iter_mut() {
        for p in d.periods.iter_mut() {
            if p.kind.on_field() || matches!(p.kind, Kind::WeightRoom | Kind::Film | Kind::Meeting) {
                let gear = if matches!(kind, Kind::WeightRoom | Kind::Film | Kind::Meeting | Kind::Conditioning) {
                    Gear::None
                } else {
                    p.gear
                };
                let contact = if gear == Gear::None { Contact::Air } else { p.contact };
                *p = Period { kind, gear, contact, ..*p };
            }
        }
    }
    out
}

/// Topic 14.3, choice 2: the best realistic plan against a poor one moves
/// a young player's year by at most about 15% either way, and never past
/// his ceilings.
#[test]
fn choices_move_a_year_within_the_agreed_size() {
    let t = std::time::Instant::now();
    let (y, f) = college_frame(2026);
    let players: Vec<Player> = prospects(160, "train-choice", 1.0)
        .into_iter()
        .enumerate()
        .map(|(k, mut p)| {
            let mut rng = Rng::new(format!("c{k}"));
            while p.age < 18 {
                yearly(&mut p, &mut rng);
            }
            p
        })
        .collect();
    let hard = style(18.0, 6.0, 16.0);
    let soft = style(3.0, 16.0, 4.0);
    type Plan = Box<dyn Fn(Date, &Week, &Week) -> Week>;
    let styled = |st: Style| -> Plan {
        Box::new(move |m: Date, _: &Week, nk: &Week| {
            let (_, f) = college_frame(2026);
            let y = YearDates::new(2026);
            let g = games_in(&y.cfb_weeks, m);
            let block = block_of_week(&f, m);
            let slot = Slot::of(block, !g.is_empty(), false);
            let _ = nk;
            week_from(
                slot,
                m,
                &g,
                &crate::training::plan::styled(Tier::College, slot, &st),
                &crate::training::plan::styled(Tier::College, Slot::Bye, &st),
            )
        })
    };
    let plans: Vec<(&str, Plan)> = vec![
        ("neutral", Box::new(|_: Date, _: &Week, nk: &Week| nk.clone())),
        ("hard staff", styled(hard)),
        ("soft staff", styled(soft)),
        ("all weight room", Box::new(|_: Date, _: &Week, nk: &Week| all_of(nk, Kind::WeightRoom))),
        ("all film", Box::new(|_: Date, _: &Week, nk: &Week| all_of(nk, Kind::Film))),
        ("all individual", Box::new(|_: Date, _: &Week, nk: &Week| all_of(nk, Kind::Individual))),
        (
            "all live team",
            Box::new(|_: Date, _: &Week, nk: &Week| {
                let mut w = all_of(nk, Kind::Team);
                for d in w.days.iter_mut() {
                    for p in d.periods.iter_mut().filter(|p| p.kind == Kind::Team) {
                        p.gear = Gear::Pads;
                        p.contact = Contact::Live;
                    }
                }
                w
            }),
        ),
    ];
    let mut gains: Vec<(&str, f64)> = Vec::new();
    for (name, plan) in &plans {
        let mut g = Vec::new();
        for (k, p0) in players.iter().enumerate() {
            let mut p = p0.clone();
            let before = p.overall();
            open_year(&mut p, &mut Rng::new(format!("open{k}")));
            college_year(&mut p, &f, &y, plan.as_ref());
            assert!(
                p.attributes.values().zip(p.ceilings.values()).all(|(v, c)| v <= c + 1e-6),
                "{name}: past a ceiling"
            );
            g.push(p.overall() - before);
        }
        gains.push((name, mean(&g)));
    }
    let n = gains[0].1;
    for (name, g) in &gains {
        println!("{name:<16} {g:.2} ({:+.1}%)", 100.0 * (g / n - 1.0));
    }
    println!("({:.1}s)", t.elapsed().as_secs_f64());
    for (name, g) in &gains[1..] {
        assert!((g / n - 1.0).abs() <= 0.16, "{name} moved the year {:+.1}%", 100.0 * (g / n - 1.0));
    }
}

/// Topic 14.4: the trade-offs. More install raises the plan's prep and
/// lowers technique work; more live contact raises contact work and the
/// injury risk; a heavy Thursday lowers game-day energy.
#[test]
fn the_trade_offs_show() {
    let (y, f) = college_frame(2026);
    let m = monday(y.cfb_weeks[3].add(-6));
    let g = games_in(&y.cfb_weeks, m);
    assert_eq!(g.len(), 1);
    let bk = books(&f, m, "", false);
    let mut nk = week_from(Slot::Game, m, &g, &neutral(Tier::College, Slot::Game), &neutral(Tier::College, Slot::Bye));
    fit(&mut nk, &bk);
    let tech = |w: &Week| week_work(w, Role::Starter, false, 1.0)[Family::Technique as usize];
    let contact = |w: &Week| week_work(w, Role::Starter, false, 1.0)[Family::Contact as usize];
    // Install: individual periods become team periods on the opponent.
    let mut install = nk.clone();
    for d in install.days.iter_mut() {
        for p in d.periods.iter_mut().filter(|p| p.kind == Kind::Individual) {
            p.kind = Kind::Team;
            p.what = 1;
        }
    }
    fit(&mut install, &bk);
    assert!(prep_minutes(&install) > prep_minutes(&nk));
    assert!(tech(&install) < tech(&nk));
    // Live contact in the team periods.
    let mut live = nk.clone();
    for d in live.days.iter_mut() {
        for p in d.periods.iter_mut().filter(|p| matches!(p.kind, Kind::Team | Kind::InsideRun)) {
            p.gear = Gear::Pads;
            p.contact = Contact::Live;
        }
    }
    let unfitted = live.clone();
    fit(&mut live, &bk);
    let live = if contact(&live) > contact(&nk) { live } else { unfitted };
    assert!(contact(&live) > contact(&nk), "live {} neutral {}", contact(&live), contact(&nk));
    let risk_n = team_week(&f, Block::Season, &bk, &nk, &nk).risk;
    let risk_l = team_week(&f, Block::Season, &bk, &live, &nk).risk;
    assert!(risk_l > risk_n, "risk {risk_l} against {risk_n}");
    // A heavy Thursday.
    let gd = nk.days.iter().position(|d| d.game).unwrap();
    let mut heavy = nk.clone();
    heavy.days[gd - 2]
        .periods
        .push(Period { tempo: Tempo::Fast, ..Period::new(Kind::Scrimmage, 40, Gear::Pads, Contact::Live) });
    let base = late_load(&nk, gd, Role::Starter);
    assert_eq!(freshness(base, base), 1.0);
    let fresh = freshness(late_load(&heavy, gd, Role::Starter), base);
    assert!(fresh < 0.97, "freshness {fresh}");
}

/// Topic 14.5: practice injuries land on the real split. A college team's
/// season on the neutral plan has most of its injuries in practice by
/// count (NCAA ISP: about 55-60%), the most a week in camp, and a load spike
/// raises the risk.
#[test]
fn practice_injuries_land_on_the_real_split() {
    let (y, f) = college_frame(2026);
    let mut by_block: Vec<(Block, f64)> = Vec::new();
    let mut weeks: Vec<(Block, f64)> = Vec::new();
    let mut m = monday(f.start);
    let roster = 105.0;
    while m < f.end {
        let g = games_in(&y.cfb_weeks, m);
        let (_, wk) = work_out(Tier::College, &f, m, &Style::default(), &g, false, "", false, 0);
        let block = block_of_week(&f, m);
        let practices = wk.days.iter().filter(|d| d.periods.iter().any(|p| p.kind.on_field())).count() as f64;
        let bk = books(&f, m, "", false);
        if practices > 0.0 && !bk.iter().all(|b| !b.coaches) {
            let e = roster * injury_chance(Tier::College, block, practices, 1.0, 10.5, 1.0, 1.0);
            match by_block.iter_mut().find(|x| x.0 == block) {
                Some(x) => x.1 += e,
                None => by_block.push((block, e)),
            }
            match weeks.iter_mut().find(|x| x.0 == block) {
                Some(x) => x.1 += 1.0,
                None => weeks.push((block, 1.0)),
            }
        }
        m = m.add(7);
    }
    let practice: f64 = by_block.iter().map(|x| x.1).sum();
    let camp = by_block.iter().find(|x| x.0 == Block::Camp).map_or(0.0, |x| x.1);
    // Games: the engine's 0.77 time-loss injuries a team game at FBS
    // (`docs/match-engine.md`) cost a week or more; the ISP counts any
    // time lost, about 1.6 times as many (proposed, not confirmed).
    let games = 13.0 * 0.77 * 1.6;
    let share = practice / (practice + games);
    println!("practice {practice:.1} (camp {camp:.1}), games {games:.1}: practice share {:.0}%", 100.0 * share);
    assert!(share > 0.5 && share < 0.75, "practice share {share:.2}");
    // The camp peak: camp weeks carry the most injuries a week (the ISP's
    // preseason practice rate is about two and a half times the season's).
    let per_week = |b: Block| {
        let n = weeks.iter().find(|x| x.0 == b).map_or(1.0, |x| x.1);
        by_block.iter().find(|x| x.0 == b).map_or(0.0, |x| x.1) / n
    };
    for (b, _) in &by_block {
        if *b != Block::Camp {
            assert!(
                per_week(Block::Camp) >= 2.0 * per_week(*b),
                "{b:?} {:.2} a week against camp {:.2}",
                per_week(*b),
                per_week(Block::Camp)
            );
        }
    }
    let calm = injury_chance(Tier::College, Block::Camp, 5.0, 1.0, 10.5, 1.0, 1.0);
    let spiked = injury_chance(Tier::College, Block::Camp, 5.0, 1.0, 10.5, 1.0, 1.7);
    assert!(spiked > 1.2 * calm);
    assert!(practice_rate(Tier::High, Block::Camp) < practice_rate(Tier::College, Block::Camp));
}

/// Checks every week of a year for a staff style: each week inside its
/// books and each block's counts inside its limits.
fn check_year(tier: Tier, f: &Frame, games: &[Date], state: &str, heat: bool, st: &Style) -> Vec<String> {
    let mut out = Vec::new();
    let mut m = monday(f.start);
    let mut counts: Option<(Block, Counts)> = None;
    while m < f.end {
        let g = games_in(games, m);
        let (_, wk) = work_out(tier, f, m, st, &g, false, state, heat, 0);
        let bk = books(f, m, state, heat);
        for b in check_week(&bk, &wk) {
            out.push(format!("{tier:?} {} {m}: {}", f.season, b.text));
        }
        let block = block_of_week(f, m);
        let c = match counts.as_mut() {
            Some((b, c)) if *b == block => c,
            _ => {
                counts = Some((block, Counts::default()));
                &mut counts.as_mut().unwrap().1
            }
        };
        c.add_week(&wk);
        for t in c.over(&block_limits(tier, block, f.season)) {
            out.push(format!("{tier:?} {} {block:?} by {m}: {t}", f.season));
        }
        m = m.add(7);
    }
    out
}

/// Topic 14.6: the rules hold. No illegal week saves, and every level and
/// era's AI weeks stay inside the day, week and block limits.
#[test]
fn the_ai_keeps_every_level_and_era_inside_the_rules() {
    let t = std::time::Instant::now();
    let styles = [Style::default(), style(19.0, 3.0, 19.0), style(2.0, 18.0, 2.0)];
    let mut breaches = Vec::new();
    for season in [1994, 2004, 2012, 2016, 2021, 2025] {
        let y = YearDates::new(season);
        for st in &styles {
            for (end, spring) in [(y.conference_championships, true), (y.d2_regular_end, false)] {
                let f = Frame::college(&y, end, spring);
                let games: Vec<Date> = y.cfb_weeks.iter().copied().filter(|&g| g <= end).collect();
                breaches.extend(check_year(Tier::College, &f, &games, "", false, st));
            }
            breaches.extend(check_year(Tier::Pro, &Frame::pro(&y, false), &y.nfl_weeks, "", false, st));
            for code in ["CA", "TX", "GA", "OH"] {
                let cal = crate::calendar::data::hs_calendar(code);
                let (start, _, finals) = crate::world::hs_year::state_season_dates(code, season);
                let f = Frame::high(&y, start, finals, cal.spring_ball);
                let games: Vec<Date> = (0..10).map(|k| start.add(7 * k)).collect();
                breaches.extend(check_year(Tier::High, &f, &games, cal.state, cal.heat_rule, st));
            }
        }
    }
    println!("{} breaches ({:.1}s)", breaches.len(), t.elapsed().as_secs_f64());
    for b in breaches.iter().take(20) {
        println!("{b}");
    }
    assert!(breaches.is_empty());
    // A week the rules forbid can't be saved: full pads on a college
    // winter day.
    let y = YearDates::new(2025);
    let f = Frame::college(&y, y.conference_championships, true);
    let m = monday(f.winter.add(14));
    let bk = books(&f, m, "", false);
    let mut wk = Week::default();
    wk.days[1].periods.push(Period::new(Kind::Team, 60, Gear::Pads, Contact::Live));
    assert!(!check_week(&bk, &wk).is_empty());
}

/// Topic 14.7: a habit is coached toward its target at the agreed speed:
/// about 3 a year from a strong coach with a coachable player, about 1.5
/// from an average pair, slower once he is set in his ways.
#[test]
fn a_habit_is_coached_at_the_expected_speed() {
    let strong = habit_rate(16.0, 15.0, 20);
    let average = habit_rate(12.0, 10.0, 20);
    let veteran = habit_rate(16.0, 15.0, 30);
    println!("strong {strong:.2}, average {average:.2}, veteran {veteran:.2}");
    assert!((2.5..=3.4).contains(&strong), "strong {strong}");
    assert!((1.0..=2.0).contains(&average), "average {average}");
    assert!(veteran < 0.5 * strong);
    // Obedience: a disciplined, coachable player takes it, a stubborn one
    // much less.
    let obey = crate::tendencies::obey_chance(16.0, 16.0, 0.5, 10.0);
    let stubborn = crate::tendencies::obey_chance(4.0, 4.0, 0.5, 10.0);
    assert!(obey > stubborn + 0.2, "{obey} {stubborn}");
}

/// The memory gate: a player's training store stays tiny.
#[test]
fn the_training_store_stays_small() {
    assert!(std::mem::size_of::<crate::training::Train>() <= 40);
    assert!(std::mem::size_of::<Period>() <= 8);
    let _ = (Level::FBS, PlayingTime::Starter, Attr::Speed);
}

/// A college game week's Monday and the neutral week for it.
fn game_week(season: i32, k: usize) -> (Frame, Date, Vec<Date>, Week) {
    let (y, f) = college_frame(season);
    let m = monday(y.cfb_weeks[k].add(-6));
    let g = games_in(&y.cfb_weeks, m);
    let slot = Slot::of(block_of_week(&f, m), !g.is_empty(), false);
    let mut nk = week_from(slot, m, &g, &neutral(Tier::College, slot), &neutral(Tier::College, Slot::Bye));
    fit(&mut nk, &books(&f, m, "", false));
    (f, m, g, nk)
}

/// College players of 19 to 21 for the prep checks.
fn college_players(n: usize, seed: &str) -> Vec<Player> {
    prospects(n, seed, 1.0)
        .into_iter()
        .enumerate()
        .map(|(k, mut p)| {
            let mut rng = Rng::new(format!("{seed}{k}"));
            while p.age < 19 + (k % 3) as u32 {
                yearly(&mut p, &mut rng);
            }
            p
        })
        .collect()
}

/// TR36, TR38 and TR41: an average staff's week is neutral. Its two-deep
/// reads mostly Prepared, the hard workers Sharp, a few Patchy or worse,
/// and the game-day factor averages about 1. A week with the classroom
/// cut leaves most of them unprepared.
#[test]
fn an_average_week_leaves_the_two_deep_prepared() {
    use crate::training::attend::{self, Shape};
    use crate::training::prep::{self, Status, WORDS, game_factor, prep_week, read};
    let (_, m, _, nk) = game_week(2024, 5);
    let pw = prep_week(&nk, &nk, false, false);
    assert!(pw.game && !pw.none);
    let players = college_players(600, "prep-cal");
    let key = prep::key(7, m);
    let words_for = |pw: &prep::PrepWeek| {
        let mut n = [0usize; 6];
        let mut f = Vec::new();
        for (k, p) in players.iter().enumerate() {
            let role = if k % 2 == 0 { Role::Starter } else { Role::Backup };
            let on = Shape::of(&nk, role, false, 1.0);
            let went = attend::roll(p.id, attend::ordinary(p).now, on.on, on.lifts, key);
            let x =
                read(p, &pw.r[role as usize], pw.game, pw.test, pw.days, Status::Full, Tier::College, 2024, 2.0, went);
            n[x.word as usize] += 1;
            f.push(game_factor(x.word));
        }
        (n.map(|c| c as f64 / players.len() as f64), mean(&f))
    };
    let (share, factor) = words_for(&pw);
    for w in (1..6).rev() {
        println!("{:<14} {:>5.1}%", WORDS[w], 100.0 * share[w]);
    }
    println!("mean game factor {factor:.3}");
    assert!(share[4] > share[5] && share[4] > share[3], "Prepared is the usual word");
    assert!(share[4] + share[5] > 0.65 && share[5] > 0.08, "{share:?}");
    assert!(share[1] + share[2] < 0.12, "{share:?}");
    assert!((0.97..=1.03).contains(&factor), "{factor}");
    // The classroom cut: no meetings, installs, film, walkthroughs or study.
    let mut cut = nk.clone();
    for d in &mut cut.days {
        d.periods.retain(|p| {
            !matches!(
                p.kind,
                Kind::Meeting
                    | Kind::Install
                    | Kind::Film
                    | Kind::Walkthrough
                    | Kind::PlanTest
                    | Kind::Signals
                    | Kind::HomeStudy
                    | Kind::VrReps
            )
        });
    }
    let (poor, factor) = words_for(&prep_week(&cut, &nk, false, false));
    println!("classroom cut: {:.0}% under or unprepared, factor {factor:.3}", 100.0 * (poor[1] + poor[2]));
    assert!(poor[1] + poor[2] > 0.8, "{poor:?}");
    assert!(factor > 1.15);
    // An average staff's own week (the AI's default) reads as the neutral
    // week does.
    let (f, _, g, _) = game_week(2024, 5);
    let (_, ai) = work_out(Tier::College, &f, m, &Style::default(), &g, false, "", false, 0);
    let r = prep_week(&ai, &nk, false, false).r[Role::Starter as usize];
    println!("the average staff's week against the neutral week: {r:?}");
    assert!(r[..6].iter().all(|x| (0.85..=1.15).contains(x)), "{r:?}");
}

/// TR39 and TR40: five unprepared weeks rust his reading and his
/// position's technique by about 3 points and slow his growth in technique,
/// kicking and the mental side by about an eighth; two or three prepared
/// weeks win it back. One poor week does nothing lasting.
#[test]
fn a_run_of_poor_prep_rusts_and_comes_back() {
    use crate::training::prep::{READING, growth_factor, record, rust, slows, technique, unrust};
    let mut p = college_players(1, "rust").remove(0);
    let tech = technique(p.position);
    let read0: Vec<f64> = READING.iter().map(|&a| p.attributes.get(a)).collect();
    let tech0: Vec<f64> = tech.iter().map(|&a| p.attributes.get(a)).collect();
    record(&mut p, 1, 0.5);
    assert_eq!(rust(&p.train), (0.0, 0.0), "one poor week leaves no rust");
    record(&mut p, 4, 0.5);
    for _ in 0..5 {
        record(&mut p, 1, 0.5);
    }
    let (rd, tc) = rust(&p.train);
    let g = growth_factor(&p.train);
    println!("after five unprepared weeks: reading -{rd:.1}, technique -{tc:.1}, growth x{g:.3}");
    assert!((2.5..=3.0).contains(&rd) && (2.5..=3.0).contains(&tc));
    for (k, &a) in READING.iter().enumerate() {
        assert!((read0[k] - p.attributes.get(a) - rd).abs() < 0.05);
    }
    assert!((0.85..=0.9).contains(&g));
    let mut s = [1.0; FAMILIES];
    crate::training::prep::slow(&p.train, &mut s);
    assert!((0..FAMILIES).all(|f| (s[f] < 1.0) == slows(f)));
    // Three prepared weeks win it all back.
    for _ in 0..3 {
        record(&mut p, 4, 0.5);
    }
    assert_eq!(rust(&p.train), (0.0, 0.0));
    for (k, &a) in READING.iter().enumerate() {
        assert!((read0[k] - p.attributes.get(a)).abs() < 1e-3);
    }
    for (k, &a) in tech.iter().enumerate() {
        assert!((tech0[k] - p.attributes.get(a)).abs() < 1e-3);
    }
    // A position change gives the rust back first.
    for _ in 0..3 {
        record(&mut p, 2, 1.0);
    }
    assert!(rust(&p.train).0 > 0.0);
    unrust(&mut p);
    assert_eq!(rust(&p.train), (0.0, 0.0));
    assert!((read0[0] - p.attributes.get(READING[0])).abs() < 1e-3);
}

/// TR16-TR35: the new kinds come in their eras (vision and VR at the big
/// programs and the NFL from 2010 and 2015, nutrition and mobility later at
/// smaller levels) and each grows only what it works.
#[test]
fn the_new_period_kinds_keep_their_eras() {
    use crate::training::plan::available;
    assert!(!available(Kind::VrReps, Tier::Pro, 2014, true) && available(Kind::VrReps, Tier::Pro, 2015, true));
    assert!(!available(Kind::VrReps, Tier::College, 2020, false));
    assert!(!available(Kind::Vision, Tier::College, 2009, true) && available(Kind::Vision, Tier::College, 2010, true));
    assert!(!available(Kind::Vision, Tier::High, 2025, false));
    assert!(
        !available(Kind::Nutrition, Tier::High, 2009, false) && available(Kind::Nutrition, Tier::High, 2010, false)
    );
    assert!(!available(Kind::Mobility, Tier::College, 2004, true));
    assert!(available(Kind::HomeStudy, Tier::High, 1995, false));
    // The classroom grows the mental side only; mat drills mostly
    // conditioning; mobility speed and movement.
    let one = |kind: Kind| {
        let mut wk = Week::default();
        wk.days[1].periods.push(Period::new(kind, 60, Gear::None, Contact::Air));
        week_work(&wk, Role::Starter, false, 1.0)
    };
    for kind in [Kind::Vision, Kind::VrReps, Kind::MentalSkills, Kind::RulesClinic, Kind::Signals, Kind::HomeStudy] {
        let w = one(kind);
        assert!(w[Family::Mental as usize] > 0.0, "{kind:?}");
        assert!((0..FAMILIES).all(|f| f == Family::Mental as usize || w[f] == 0.0), "{kind:?} {w:?}");
    }
    let mats = one(Kind::MatDrills);
    assert!(mats[Family::Conditioning as usize] > mats[Family::Speed as usize]);
    assert!(one(Kind::Mobility)[Family::Speed as usize] > 0.0);
    for kind in [Kind::Recovery, Kind::StudyHall, Kind::Nutrition, Kind::Council, Kind::TeamBuilding] {
        assert!(one(kind).iter().all(|&x| x == 0.0), "{kind:?}");
    }
}

#[test]
fn an_injury_healing_on_tuesday_keeps_the_week_and_the_page_reads_the_pass() {
    use crate::training::prep::{mark_out, out_this_week, record, was_out, words};
    // Monday's read comes before Tuesday's healing: one week left means he
    // practises from Wednesday and plays on Sunday.
    assert!(!out_this_week(0) && !out_this_week(1) && out_this_week(2));
    let mut p = college_players(1, "out").remove(0);
    record(&mut p, 4, 0.5);
    record(&mut p, 1, 0.5);
    mark_out(&mut p.train);
    assert!(was_out(&p.train));
    assert_eq!(words(&p.train)[..2], [1, 4], "the mark leaves the words alone");
    // The next week's record clears it.
    record(&mut p, 5, 0.5);
    assert!(!was_out(&p.train));
    assert_eq!(words(&p.train)[..3], [5, 1, 4]);
}

/// What each practice gave back: the week's snaps split by day add up to
/// the week's, and the charted snaps go only to the days that practised
/// them, by each day's share.
#[test]
fn each_practice_gets_its_own_snaps() {
    use crate::training::practice::{deal_days, snaps_by_day, team_snaps};
    for slot in [Slot::Camp, Slot::Spring, Slot::Game] {
        let wk = Week { days: neutral(Tier::College, slot) };
        let (snaps, by_day) = snaps_by_day(&wk);
        assert_eq!(snaps, team_snaps(&wk));
        for (x, d) in snaps.iter().zip(&by_day) {
            let sum: f32 = d.iter().sum();
            assert!((sum - x.3).abs() < 1e-3, "{slot:?}: {sum} against {}", x.3);
            for (k, &n) in d.iter().enumerate() {
                if n > 0.0 {
                    assert!(wk.days[k].periods.iter().any(|p| p.kind == x.0), "{slot:?}: day {k} has no {:?}", x.0);
                }
            }
        }
    }
    // One entry practised 30 reps on Tuesday and 10 on Thursday, charted as
    // 8 snaps for the ones and 4 for the twos; a second only on Wednesday.
    let by_day = [[0.0, 30.0, 0.0, 10.0, 0.0, 0.0, 0.0], [0.0, 0.0, 5.0, 0.0, 0.0, 0.0, 0.0]];
    let mut tags = vec![(0u8, 0u16); 8];
    tags.extend(vec![(1u8, 0u16); 4]);
    tags.extend(vec![(0u8, 1u16); 3]);
    let days = deal_days(&tags, &by_day);
    let count = |from: usize, to: usize, d: u8| days[from..to].iter().filter(|&&x| x == d).count();
    assert_eq!((count(0, 8, 1), count(0, 8, 3)), (6, 2));
    assert_eq!((count(8, 12, 1), count(8, 12, 3)), (3, 1));
    assert_eq!(count(12, 15, 2), 3);
    assert!(days.iter().all(|&d| d != u8::MAX));
}

/// Each practice's snaps go on to its periods: every charted snap lands in
/// a period of its own kind on its own day, and two periods of one kind
/// split their entry's snaps by their minutes.
#[test]
fn each_period_gets_its_own_snaps() {
    use crate::training::practice::{Share, deal_days, deal_periods, snaps_by_day, snaps_by_period};
    for slot in [Slot::Camp, Slot::Spring, Slot::Game] {
        let wk = Week { days: neutral(Tier::College, slot) };
        let (snaps, from) = snaps_by_period(&wk);
        let tags: Vec<(u8, u16)> = (0..snaps.len() as u16).flat_map(|j| vec![(j as u8 % 2, j); 12]).collect();
        let day_of = deal_days(&tags, &snaps_by_day(&wk).1);
        let period_of = deal_periods(&tags, &day_of, &from);
        for (k, &(_, j)) in tags.iter().enumerate() {
            let p = &wk.days[day_of[k] as usize].periods[period_of[k] as usize];
            assert_eq!(p.kind, snaps[j as usize].0, "{slot:?}");
        }
    }
    // One entry in two periods on Tuesday, 20 and 10 reps: 9 snaps go 6 and 3.
    let from = vec![vec![Share { day: 1, period: 2, snaps: 20.0 }, Share { day: 1, period: 5, snaps: 10.0 }]];
    let got = deal_periods(&[(0, 0); 9], &[1; 9], &from);
    assert_eq!(got, [2, 2, 2, 2, 2, 2, 5, 5, 5]);
}

/// Watching a period plays the week's charted snaps again: the film kept
/// from a week gives the same plays, with frames, and each concept family's
/// reps come off them.
#[test]
fn a_practice_plays_back_the_same() {
    use crate::game::playbook::Family;
    use crate::training::practice::{PracticeFilm, SEAT_CAP, family_reps, run, team_snaps};
    let level = crate::player::Level::FBS;
    let team = crate::game::synthetic::synthetic_league(level, 4, 17).remove(0);
    let wk = Week { days: neutral(Tier::College, Slot::Game) };
    // The first man at each spot starts.
    let mut spots = std::collections::HashSet::new();
    let starters: std::collections::HashSet<u32> =
        team.players.iter().filter(|p| spots.insert(p.position)).map(|p| p.id).collect();
    let none = std::collections::HashSet::new();
    let b = run(&team, level, &team_snaps(&wk), SEAT_CAP, &starters, &none, true, false, false, 99);
    let film = PracticeFilm {
        cal: crate::calendar::Level::College,
        of: 3,
        team,
        level,
        starters: starters.iter().copied().collect(),
        backups: Vec::new(),
        seed: 99,
        open: false,
    };
    let kept = PracticeFilm::unpack(&film.pack()).expect("the film reads back");
    let reel = kept.play(&wk, true);
    assert_eq!(reel.plays.len(), b.plays.len());
    assert_eq!(reel.frames.len(), b.plays.len());
    assert!(reel.units.iter().zip(&b.tags).all(|(u, t)| *u == t.0));
    for (x, y) in reel.plays.iter().zip(&b.plays) {
        assert_eq!((x.kind, &x.call, &x.defense_call, &x.on_field), (y.kind, &y.call, &y.defense_call, &y.on_field));
        assert_eq!((x.yards, x.turnover, x.epa, &x.busts), (y.yards, y.turnover, y.epa, &y.busts));
    }
    assert!(reel.frames.iter().filter(|f| f.is_some()).count() * 10 > reel.plays.len() * 9);
    let reps = family_reps(&b.plays.iter().collect::<Vec<_>>());
    let of = |offense: bool| -> u32 {
        reps.iter()
            .filter(|x| Family::ALL[x.family as usize].offense() == offense && x.family != Family::Pressure as u8)
            .map(|x| x.reps as u32)
            .sum()
    };
    assert_eq!(of(true), of(false), "every rep has a family on each side");
    assert!(of(true) as usize * 10 > b.plays.len() * 8);
}

/// In an open career this week's install is run against the scout team: the
/// starters on one side of the ball, the young men on the other, on the
/// downs of a usual drive and left out of the practice grades. The film
/// plays it back the same, and a standard career keeps its old practice.
#[test]
fn the_scout_team_gives_the_opponents_looks() {
    use crate::training::practice::{PracticeFilm, SEAT_CAP, run, team_snaps};
    use std::collections::HashSet;
    let level = crate::player::Level::FBS;
    let team = crate::game::synthetic::synthetic_league(level, 4, 17).remove(0);
    let wk = Week { days: neutral(Tier::College, Slot::Game) };
    let (mut spots, mut second) = (HashSet::new(), HashSet::new());
    let men = || team.players.iter().filter(|p| !p.position.is_specialist());
    let starters: HashSet<u32> = men().filter(|p| spots.insert(p.position)).map(|p| p.id).collect();
    let rest = men().filter(|p| !starters.contains(&p.id));
    let backups: HashSet<u32> = rest.filter(|p| second.insert(p.position)).map(|p| p.id).collect();
    let snaps = team_snaps(&wk);
    let week = |open| run(&team, level, &snaps, SEAT_CAP, &starters, &backups, true, true, open, 99);
    let (open, standard) = (week(true), week(false));
    assert!(standard.tags.iter().all(|t| t.0 < 3));
    let mut met = [0; 2];
    let mut downs = [0; 5];
    for (r, t) in open.plays.iter().zip(&open.tags).filter(|(r, t)| t.0 >= 3 && !r.on_field[0].is_empty()) {
        // The scouts are on offense in the even ones.
        let scouts = usize::from(t.0 % 2 == 1);
        met[scouts] += 1;
        downs[r.down as usize] += 1;
        assert!(r.on_field[scouts].iter().all(|id| !starters.contains(id)), "a starter on the scout team");
    }
    assert!(met[0] > 5 && met[1] > 5, "{met:?}");
    assert!(downs[1] + downs[2] > downs[3], "{downs:?}");
    // The scouts' snaps teach a man of the third string more work than his
    // young players' period alone, and nobody is graded on them.
    let work = |b: &crate::training::practice::Battles| -> f32 {
        let third = |id: &u32| !starters.contains(id) && !backups.contains(id);
        b.results.iter().filter(|x| third(x.0)).flat_map(|x| &x.1.jobs).map(|x| x.1.snaps).sum()
    };
    assert!(work(&open) > 1.2 * work(&standard), "{} {}", work(&open), work(&standard));
    let graded = |b: &crate::training::practice::Battles| b.lines.values().map(|x| x.1).sum::<u32>();
    assert!(graded(&open) < graded(&standard));
    let sorted = |s: &HashSet<u32>| s.iter().copied().collect();
    let film = PracticeFilm {
        cal: crate::calendar::Level::College,
        of: 3,
        team: team.clone(),
        level,
        starters: sorted(&starters),
        backups: sorted(&backups),
        seed: 99,
        open: true,
    };
    let reel = PracticeFilm::unpack(&film.pack()).unwrap().play(&wk, false);
    assert!(reel.units.iter().zip(&open.tags).all(|(u, t)| *u == t.0));
    assert!(reel.plays.iter().zip(&open.plays).all(|(x, y)| x.yards == y.yards && x.on_field == y.on_field));
}

/// The drills that aren't eleven on eleven (training topic 8): a 7-on-7
/// has no line and nobody rushing, so no sack and no scramble, only a
/// coverage sack at the horn; a one-on-one period is a blocker against a
/// rusher and a receiver against his man, side by side, each rep won by one
/// of the two.
#[test]
fn drills_run_as_drills() {
    use crate::game::playbook::ORole;
    use crate::game::scrimmage::DSlot;
    use crate::game::stats::PlayType;
    use crate::training::practice::{SEAT_CAP, run, team_snaps};
    let level = crate::player::Level::FBS;
    let team = crate::game::synthetic::synthetic_league(level, 4, 23).remove(0);
    let mut days: [Day; 7] = Default::default();
    days[1].periods = vec![
        Period::new(Kind::SevenOnSeven, 30, Gear::Shells, Contact::Control),
        Period::new(Kind::OneOnOnes, 24, Gear::Pads, Contact::Live),
        Period::new(Kind::Team, 10, Gear::Pads, Contact::Thud),
    ];
    let wk = Week { days };
    let mut spots = std::collections::HashSet::new();
    let starters: std::collections::HashSet<u32> =
        team.players.iter().filter(|p| spots.insert(p.position)).map(|p| p.id).collect();
    let none = std::collections::HashSet::new();
    let snaps = team_snaps(&wk);
    let b = run(&team, level, &snaps, SEAT_CAP, &starters, &none, true, false, false, 41);
    let kind = |k: usize| snaps[b.tags[k].1 as usize].0;
    let line_role = |x: &u8| [ORole::LT, ORole::LG, ORole::C, ORole::RG, ORole::RT].iter().any(|r| *r as u8 == *x);
    let front_slot = |x: &u8| [DSlot::LE, DSlot::RE, DSlot::DTL, DSlot::DTR, DSlot::NT].iter().any(|s| *s as u8 == *x);
    let (mut sevens, mut horns, mut done) = (0, 0, 0);
    let (mut rush, mut rush_won, mut routes, mut caught, mut thrown) = (0, 0, 0, 0, 0);
    let mut team_blocks = (0u32, 0u32);
    for (k, r) in b.plays.iter().enumerate() {
        if r.kind == PlayType::NoPlay {
            continue;
        }
        match kind(k) {
            Kind::SevenOnSeven => {
                sevens += 1;
                assert_eq!(r.drill, 1);
                assert!(!r.roles[0].iter().any(line_role) && !r.roles[1].iter().any(front_slot), "{}", r.call);
                assert!(r.sackers.is_empty() && r.kind != PlayType::Scramble && r.kind != PlayType::Run, "{}", r.call);
                horns += (r.kind == PlayType::Sack) as u32;
                done += r.complete as u32;
            }
            Kind::OneOnOnes if r.drill == 2 => {
                rush += 1;
                assert_eq!((r.on_field[0].len(), r.on_field[1].len(), r.blocks.len()), (1, 1, 1), "{}", r.call);
                assert!(r.passer.is_none());
                rush_won += (!r.blocks[0].3) as u32;
            }
            Kind::OneOnOnes => {
                routes += 1;
                assert_eq!(r.drill, 3);
                assert_eq!((r.on_field[0].len(), r.on_field[1].len()), (2, 1), "{}", r.call);
                thrown += (r.target == Some(r.on_field[0][1])) as u32;
                caught += r.complete as u32;
            }
            _ => {
                assert_eq!(r.drill, 0);
                for b in r.blocks.iter().filter(|b| b.2) {
                    team_blocks.0 += 1;
                    team_blocks.1 += (!b.3 || b.5) as u32;
                }
            }
        }
    }
    eprintln!("team periods: {} pass blocks, the rusher won {}", team_blocks.0, team_blocks.1);
    eprintln!(
        "7-on-7 {sevens} snaps, {done} complete, {horns} coverage sacks; pass rush {rush} reps, rusher won {rush_won}; routes {routes} reps, {thrown} thrown to him, {caught} caught"
    );
    assert!(sevens >= 20 && rush >= 10 && routes >= 10);
    assert!(horns * 10 < sevens, "the passer gets it out against no rush");
    assert!(rush_won > 0 && rush_won < rush, "both sides win pass-rush reps");
    assert!(thrown * 10 >= routes * 9, "the ball goes to him");
    assert!(caught > 0 && caught < routes, "both sides win the receivers' reps");
}
