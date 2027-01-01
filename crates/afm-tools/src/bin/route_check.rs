//! How fast receivers and the men on them move on a pass, tenth by tenth
//! from the snap, beside real NFL tracking (`data/real-world/route_speed.json`,
//! `docs/match-engine.md`, "How fast receivers get down the field"):
//! `route_check <nfl|fbs|hs> [games] [seed]`, 60 games by default (about 10
//! seconds on 4 cores).

use afm_engine::player::Level;
use afm_tools::pace::{BANDS, CARRIES, CATCH, CHASERS, GAINS, ROUTES, SPEEDS, STEPS, WIDE, YARDS, read};

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let level = match a.get(1).map(String::as_str) {
        Some("fbs") => Level::FBS,
        Some("hs") => Level::HS,
        _ => Level::NFL,
    };
    let games: usize = a.get(2).and_then(|v| v.parse().ok()).unwrap_or(60);
    let seed: u32 = a.get(3).and_then(|v| v.parse().ok()).unwrap_or(3);
    let r = read(level, games, seed);
    let real: serde_json::Value =
        serde_json::from_str(include_str!("../../../../data/real-world/route_speed.json")).expect("real numbers");
    let ball: serde_json::Value =
        serde_json::from_str(include_str!("../../../../data/real-world/carry_speed.json")).expect("real numbers");
    println!("{} at the {} (real numbers are the NFL's)", games, level.name());
    let line =
        |v: &[f64]| v.iter().map(|x| if x.is_nan() { "    -".into() } else { format!("{x:>5.1}") }).collect::<String>();
    let of = |v: &serde_json::Value| -> Vec<f64> {
        v.as_array().map(|a| a.iter().map(|x| x.as_f64().unwrap_or(f64::NAN)).collect()).unwrap_or_default()
    };
    println!("{:<28}{}", "seconds from the snap", line(&STEPS.map(|k| k as f64 / 10.0)));
    for (name, _) in ROUTES {
        let (m, w) = (&r.men[name], &real["from_the_snap"][name]);
        println!("{name} ({} men, real {})", m.men, w["men"]);
        for (what, engine, key) in [
            ("yards downfield", &m.depth, "depth"),
            ("  the deepest tenth", &m.deep, "depth_p90"),
            ("speed", &m.speed, "speed"),
            ("  the fastest tenth", &m.fast, "speed_p90"),
        ] {
            println!("  {what:<20} game {}\n  {:<20} real {}", line(engine), "", line(&of(&w[key])));
        }
    }
    let wide: serde_json::Value =
        serde_json::from_str(include_str!("../../../../data/real-world/wide_runs.json")).expect("real numbers");
    println!("\njet sweeps and tosses, the middle one");
    for (name, v) in &r.wide {
        let w = &wide[if name.starts_with("jet") { "jet sweep" } else { "toss" }];
        let (speed, behind) = (of(&w["speed"]), of(&w["behind"]));
        // A step is three tenths; over the line where `behind` turns negative.
        let over = behind.windows(2).position(|p| p[0] >= 0.0 && p[1] < 0.0).unwrap_or(0);
        let line = 0.3 * (over as f64 + behind[over] / (behind[over] - behind[over + 1]));
        let real = if name == WIDE[0] || name == WIDE[2] { line } else { speed[5] };
        println!("{name:<34} game {:>5.2} ({:>4} runs)   real {real:>5.2}", v.0, v.2);
    }
    println!("\nmiddle man and fastest tenth, yards a second");
    for (name, v) in &r.tops {
        let w = &real["top_speed"][name.as_str()];
        println!(
            "{name:<34} game {:>5.2} {:>5.2} ({:>5} men)   real {:>5.2} {:>5.2}",
            v.0,
            v.1,
            v.2,
            w[0].as_f64().unwrap_or(f64::NAN),
            w[1].as_f64().unwrap_or(f64::NAN)
        );
    }
    println!("\nhis speed with the ball as he crosses each yard\n{:<28}{}", "", line(&YARDS));
    for (name, v) in CARRIES.iter().zip(&r.carries) {
        let w = &ball["with_the_ball"][name];
        for (what, k, cells) in [
            ("the middle man", "speed", v.iter().map(|c| c.1).collect::<Vec<_>>()),
            ("  the fastest tenth", "speed_p90", v.iter().map(|c| c.2).collect()),
        ] {
            println!(
                "{name}, {} men (real {})\n  {what:<20} game {}\n  {:<20} real {}",
                v[0].0,
                w["men"],
                line(&cells),
                "",
                line(&of(&w[k]))
            );
        }
    }
    println!("\nthe defense on a play of 20 yards or more, by how far off him: under 3, 6, 10 and 15 yards");
    for (name, v) in CHASERS.iter().zip(&r.chase) {
        let w = &ball["going_to_him"][name];
        println!(
            "{name:<18} middle game {}  real {}   fastest tenth game {}  real {}",
            line(&v.iter().map(|c| c.1).collect::<Vec<_>>()),
            line(&of(&w["speed"])),
            line(&v.iter().map(|c| c.2).collect::<Vec<_>>()),
            line(&of(&w["speed_p90"]))
        );
    }
    let two = |v: &[f64]| {
        v.iter().map(|x| if x.is_nan() { "     -".into() } else { format!("{x:>+6.2}") }).collect::<String>()
    };
    println!(
        "\nhow much faster half a second later, by the speed he has now: from {:?} yards a second to the next",
        &SPEEDS[..5]
    );
    for (name, v) in GAINS.iter().zip(&r.gains) {
        let w = &ball["gain_in_half_a_second"][name];
        println!("{name:<62} game {}  real {}", two(&v.iter().map(|c| c.1).collect::<Vec<_>>()), two(&of(w)));
    }
    println!("\nround the catch, by yards in the air (game / real)");
    for ((band, _, _), (n, v)) in BANDS.iter().zip(&r.catch) {
        let w = &real["round_the_catch"][band];
        let cells: String = CATCH
            .iter()
            .zip(v)
            .map(|(k, x)| format!("  {} {x:.2}/{:.2}", k.replace('_', " "), w[k].as_f64().unwrap_or(f64::NAN)))
            .collect();
        println!("{band:<12}({n} throws){cells}");
    }
    println!(
        "\nthrown {:.2} s after the snap; air yards {:.2}, 20+ {:.1}%, 30+ {:.1}%",
        r.throw.0,
        r.throw.1,
        100.0 * r.throw.2,
        100.0 * r.throw.3
    );
}
