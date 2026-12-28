//! Debug tool: trace one snap. Usage: play_trace [run|pass|N concept index] [seed]

use afm_engine::game::OffScheme;
use afm_engine::game::flow::{trace_kickoff, trace_snap, trace_snap_opt};
use afm_engine::game::option;
use afm_engine::game::playbook::*;
use afm_engine::player::Level;
use afm_engine::same::Same;
use afm_tools::league::test_team;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let what = args.get(1).cloned().unwrap_or("run".into());
    let seed: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
    // AFM_LEVEL=fbs|hs plays the snap at that level (default NFL).
    let level = match std::env::var("AFM_LEVEL").as_deref() {
        Ok("fbs") => Level::FBS,
        Ok("hs") => Level::HS,
        _ => Level::NFL,
    };
    // AFM_OPTION=1 puts an option staff on A, the only one that cuts.
    let scheme = if std::env::var("AFM_OPTION").is_ok() { OffScheme::Option } else { OffScheme::WestCoast };
    let mut a = test_team("A", level, 0.0, scheme, 11);
    // AFM_BOOST=POS:points raises every attribute of that position's starter.
    if let Ok(v) = std::env::var("AFM_BOOST") {
        let parts: Vec<&str> = v.split(':').collect();
        let pos = parts[0];
        let by: f64 = parts.get(1).and_then(|s| s.parse().ok()).unwrap_or(10.0);
        let only: Vec<String> = parts.get(2).map(|s| s.split(',').map(String::from).collect()).unwrap_or_default();
        if let Some(p) = a.players.iter_mut().find(|p| format!("{:?}", p.position) == pos) {
            for at in afm_engine::attributes::Attr::ALL {
                if !only.is_empty() && !only.contains(&format!("{at:?}")) {
                    continue;
                }
                p.attrs.set(at, (p.attrs.get(at) + by).min(99.0));
            }
        }
    }
    let mut b = test_team("B", level, 0.0, OffScheme::WestCoast, 22);
    // AFM_TEAMBOOST=side:POS,POS:points raises every starter at those spots
    // (side a = offense, b = defense).
    if let Ok(v) = std::env::var("AFM_TEAMBOOST") {
        let parts: Vec<&str> = v.split(':').collect();
        let t = if parts[0] == "a" { &mut a } else { &mut b };
        let by: f64 = parts.get(2).and_then(|s| s.parse().ok()).unwrap_or(10.0);
        for pos in parts[1].split(',') {
            let n = afm_engine::positions::Position::ALL
                .iter()
                .find(|p| format!("{p:?}") == pos)
                .map(|&p| afm_engine::game::roster::starters(p))
                .unwrap_or(1);
            for p in t.players.iter_mut().filter(|p| format!("{:?}", p.position) == pos).take(n) {
                for at in afm_engine::attributes::Attr::ALL {
                    p.attrs.set(at, (p.attrs.get(at) + by).min(99.0));
                }
            }
        }
    }
    // `kickoff [seed] [n]`: n kickoffs by A to B, with where each lands, the
    // return and the spot (one traced when n is left out).
    if what == "kickoff" {
        let n: u64 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(0);
        if n == 0 {
            let (r, spot) = trace_kickoff(&a, &b, level, seed, true);
            println!("{} | land {:.0} ret {:.1} spot {spot:.1}", r.why, 100.0 - r.kick_distance - 35.0, r.return_yards);
            return;
        }
        let (mut tb, mut ret, mut yds, mut spot_sum, mut long) = (0, 0, 0.0, 0.0, 0);
        let (mut td, mut first_td) = (0, None);
        let mut ys = Vec::new();
        for s in seed..seed + n {
            let (r, spot) = trace_kickoff(&a, &b, level, s, false);
            spot_sum += spot;
            if r.touchback {
                tb += 1;
            } else if r.returner.is_some() && !r.fair_catch {
                ret += 1;
                yds += r.return_yards;
                ys.push(r.return_yards);
                if r.return_yards >= 40.0 {
                    long += 1;
                }
                if r.touchdown {
                    td += 1;
                    first_td.get_or_insert(s);
                }
            }
        }
        ys.sort_by(|a, b| a.same_cmp(b));
        let q = |f: f64| ys.get(((ys.len() as f64 - 1.0) * f) as usize).copied().unwrap_or(0.0);
        println!(
            "touchback {:.3} returned {:.3} avg {:.1} (p10 {:.0} p50 {:.0} p90 {:.0}) 40+ {:.3} TD {:.4} (first seed {:?}) start {:.1}",
            tb as f64 / n as f64,
            ret as f64 / n as f64,
            yds / ret.max(1) as f64,
            q(0.1),
            q(0.5),
            q(0.9),
            long as f64 / ret.max(1) as f64,
            td as f64 / ret.max(1) as f64,
            first_td,
            spot_sum / n as f64
        );
        return;
    }
    let kind = match what.as_str() {
        "run" => PlayKind::Run(RunConcept::InsideZone),
        "power" => PlayKind::Run(RunConcept::Power),
        "oz" => PlayKind::Run(RunConcept::OutsideZone),
        "toss" => PlayKind::Run(RunConcept::Toss),
        "counter" => PlayKind::Run(RunConcept::Counter),
        "draw" => PlayKind::Run(RunConcept::Draw),
        "sneak" => PlayKind::Run(RunConcept::Sneak),
        "read" => PlayKind::Run(RunConcept::ZoneRead),
        "duo" => PlayKind::Run(RunConcept::Duo),
        "trap" => PlayKind::Run(RunConcept::Trap),
        "iso" => PlayKind::Run(RunConcept::Iso),
        "qbpower" => PlayKind::Run(RunConcept::QbPower),
        "speed" => PlayKind::Run(RunConcept::SpeedOption),
        "triple" => PlayKind::Run(RunConcept::TripleOption),
        "midline" => PlayKind::Run(RunConcept::Midline),
        "rocket" => PlayKind::Run(RunConcept::RocketToss),
        "jet" => PlayKind::Run(RunConcept::JetSweep),
        // AFM_RPO=Power:RPO slant picks the run and the throw (default
        // inside zone with the glance).
        "rpo" => {
            let v = std::env::var("AFM_RPO").unwrap_or_default();
            let (rn, pn) = v.split_once(':').unwrap_or(("InsideZone", "RPO glance"));
            let rc = RUN_CONCEPTS.iter().copied().find(|r| format!("{r:?}") == rn).unwrap_or(RunConcept::InsideZone);
            PlayKind::Rpo(rc, concept(pn))
        }
        "pass" => PlayKind::Pass(4),
        s => PlayKind::Pass(s.parse().unwrap_or(0)),
    };
    // AFM_BASE=1: 12 personnel under center against a base defense.
    let base = std::env::var("AFM_BASE").is_ok();
    let (pers, mut bf) =
        if base { (Personnel::P12, Backfield::UnderCenter) } else { (Personnel::P11, Backfield::Shotgun) };
    // AFM_BF picks the backfield (uc, pistol, gun) whatever the personnel.
    match std::env::var("AFM_BF").as_deref() {
        Ok("uc") => bf = Backfield::UnderCenter,
        Ok("pistol") => bf = Backfield::Pistol,
        Ok("gun") => bf = Backfield::Shotgun,
        _ => {}
    }
    // AFM_SET picks the set (0 doubles .. 5 wing), AFM_MOTION the motion
    // (0 none, 1 jet, 2 orbit, 3 across, 4 shift).
    let env_n = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<usize>().ok());
    let sets = [Set::Doubles, Set::Trips, Set::Bunch, Set::Stack, Set::Empty, Set::Wing];
    let motions = [Motion::None, Motion::Jet, Motion::Orbit, Motion::Across, Motion::Shift, Motion::Tail];
    // AFM_FLEX=1: the flexbone (its option plays, midline and rocket toss).
    let pers = if std::env::var("AFM_FLEX").is_ok() { Personnel::Flex } else { pers };
    let mut formation = Formation::plain(pers, bf, 1.0);
    formation.set = env_n("AFM_SET").map_or(Set::Doubles, |k| sets[k % sets.len()]);
    formation.motion = env_n("AFM_MOTION")
        .map_or(if kind == PlayKind::Run(RunConcept::JetSweep) { Motion::Jet } else { Motion::None }, |k| {
            motions[k % motions.len()]
        });
    let dir = if kind == PlayKind::Run(RunConcept::JetSweep) { -1.0 } else { 1.0 };
    // AFM_DIR=-1 sends the run to the weak side.
    let dir = std::env::var("AFM_DIR").ok().and_then(|v| v.parse().ok()).unwrap_or(dir);
    let mut call = OffCall::new(formation, kind, dir, false);
    // AFM_FAKE=1 fakes the run before the throw (play action).
    call.fake = std::env::var("AFM_FAKE").is_ok_and(|v| v == "1");
    // AFM_ORDER=give|keep|pitch orders the ball on an option instead of the
    // read (option offense lane OP3).
    call.order = std::env::var("AFM_ORDER").ok().and_then(|o| option::Order::of(&o));
    // AFM_HAIL=1 calls the Hail Mary against its defense (engine gaps item
    // 15), AFM_HAIL=2 the last play's laterals (item 16).
    let hail = std::env::var("AFM_HAIL").ok();
    call.hail = hail.as_deref() == Some("1");
    call.laterals = hail.as_deref() == Some("2");
    // AFM_COV picks the coverage (0 Cover 0 .. 9 Cover 3 match), default Cover 3.
    let cov = env_n("AFM_COV").map_or(Coverage::Cover3, |k| Coverage::ALL[k % COVERAGE_COUNT]);
    // AFM_PRESSURE picks the pressure (0 four-man rush .. 5 fire zone).
    let pressures = [
        Pressure::Four,
        Pressure::LbBlitz,
        Pressure::DbBlitz,
        Pressure::DoubleA,
        Pressure::Simulated,
        Pressure::FireZone,
    ];
    let pressure = env_n("AFM_PRESSURE")
        .map_or(if cov == Coverage::Cover0 { Pressure::DoubleA } else { Pressure::Four }, |k| {
            pressures[k % pressures.len()]
        });
    let dcall = if call.hail {
        DefCall::new(DefPersonnel::Dime, Coverage::Cover4, Pressure::Four)
    } else {
        DefCall::new(if base { DefPersonnel::Base } else { DefPersonnel::Nickel }, cov, pressure)
    };
    // A third argument sweeps that many seeds without the trace.
    if let Some(n) = args.get(3).and_then(|s| s.parse::<u64>().ok()) {
        let mut ys = Vec::new();
        let mut ends = [0.0f64; 4];
        // Where an option's ball went: given, kept, pitched.
        let mut went = [0usize; 3];
        for s in seed..seed + n {
            let los = std::env::var("AFM_LOS").ok().and_then(|v| v.parse().ok()).unwrap_or(30.0);
            let r = trace_snap_opt(&a, &b, level, call, dcall, los, s, false);
            println!(
                "{s:>4} {:?} {:+.1} air {:.0} sep {:.1} cmp {} sack {} prs {} ttt {:.2} | {}",
                r.kind,
                r.yards,
                r.air_yards,
                r.separation,
                r.complete as u8,
                !r.sackers.is_empty() as u8,
                r.pressured as u8,
                r.time_to_throw,
                r.why
            );
            ys.push(r.yards);
            if let Some(o) = &r.option {
                went[o.went as usize] += 1;
            }
            ends[0] += r.complete as u8 as f64;
            ends[1] += r.touchdown as u8 as f64;
            ends[2] += r.interception as u8 as f64;
            ends[3] += (r.laterals > 0) as u8 as f64;
        }
        println!(
            "complete {:.3} touchdown {:.3} intercepted {:.3} lateral {:.3}",
            ends[0] / n as f64,
            ends[1] / n as f64,
            ends[2] / n as f64,
            ends[3] / n as f64
        );
        if went != [0; 3] {
            println!("given {} kept {} pitched {}", went[0], went[1], went[2]);
        }
        ys.sort_by(|a, b| a.same_cmp(b));
        let share = |lo: f64, hi: f64| 100.0 * ys.iter().filter(|&&y| y >= lo && y < hi).count() as f64 / n as f64;
        println!(
            "<=0 {:.0}% 1-3 {:.0}% 4-9 {:.0}% 10-19 {:.0}% 20+ {:.1}% 40+ {:.1}%",
            share(-99.0, 0.5),
            share(0.5, 3.5),
            share(3.5, 9.5),
            share(9.5, 19.5),
            share(19.5, 200.0),
            share(39.5, 200.0)
        );
        println!("mean {:.2} median {:.1}", ys.iter().sum::<f64>() / n as f64, ys[ys.len() / 2]);
        return;
    }
    let los = std::env::var("AFM_LOS").ok().and_then(|v| v.parse().ok()).unwrap_or(30.0);
    // AFM_SEEDS=3,14 traces those seeds, one after the other.
    let seeds = std::env::var("AFM_SEEDS").unwrap_or(seed.to_string());
    for seed in seeds.split(',').filter_map(|s| s.parse().ok()) {
        println!("-- seed {seed}");
        let r = trace_snap(&a, &b, level, call, dcall, los, seed);
        println!("{:?} {:+.1} yds | {}", r.kind, r.yards, r.why);
    }
}
