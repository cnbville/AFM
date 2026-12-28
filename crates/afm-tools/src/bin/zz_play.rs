//! Scratch: a standard world played on with NFL games on the engine, saved on draft mornings.
use std::path::Path;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut w = afm_engine::save::read_world(Path::new(&a[1])).expect("read");
    let keep: Vec<i32> = a[3].split(',').map(|x| x.parse().unwrap()).collect();
    if std::env::var("AFM_OPEN").is_ok() {
        w.start_open_development();
        w.options.engine_from = Some(2026);
    } else {
        w.options.engine_from = Some(2100);
    }
    w.options.nfl_engine = true;
    let t0 = std::time::Instant::now();
    let last = *keep.iter().max().unwrap();
    loop {
        w.advance_day();
        if w.today == w.dates.draft[0].date {
            eprintln!("{:?} draft {:.0}s", w.today, t0.elapsed().as_secs_f64());
            if keep.contains(&w.year) {
                afm_engine::save::write_world(&w, Path::new(&format!("{}/{}.afmworld", a[2], w.year)), "Draft morning", "zz", None).unwrap();
            }
            if w.year >= last { return; }
        }
    }
}
