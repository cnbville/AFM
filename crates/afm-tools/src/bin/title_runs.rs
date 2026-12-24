//! Rows for the state title trace: `title_runs rows <world file> <out dir>`.
use std::fmt::Write as _;
use std::path::Path;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let w = afm_engine::save::read_world(Path::new(&a[1])).expect("read the world");
    let dir = Path::new(&a[2]);
    std::fs::create_dir_all(dir).unwrap();
    let mut s = String::from("h,name,state,real,private,enroll,class,class_label,prestige,name0,resources,money\n");
    let mut r = String::from("h,year,w,l,title,label,pw,semi,reached,playoffs,pf,pa,sos,coach\n");
    for (h, x) in w.high_schools.iter().enumerate() {
        let code = &w.states[x.state].code;
        let f = afm_engine::world::hs_playoffs::format(code);
        let _ = writeln!(
            s,
            "{h},\"{}\",{code},{},{},{},{},\"{}\",{:.3},{:.3},{:.3},{:.3}",
            w.school_name(h).replace('"', "'"),
            x.real as u8,
            x.private as u8,
            x.enrollment,
            x.classification,
            f.class_label(x.classification).unwrap_or(""),
            x.prestige,
            x.chain.start,
            x.resources,
            x.area_money
        );
        for y in &x.seasons {
            let _ = writeln!(
                r,
                "{h},{},{},{},{},\"{}\",{},{},{},{},{},{},{:.2},{}",
                y.year,
                y.wins,
                y.losses,
                y.state_title as u8,
                y.title.as_deref().unwrap_or(""),
                y.playoff_wins,
                y.semifinal as u8,
                y.reached.map_or(-1, |v| v as i32),
                y.playoffs as u8,
                y.points[0],
                y.points[1],
                y.sos.unwrap_or(f32::NAN),
                y.coach.map_or(-1, |c| c as i64)
            );
        }
    }
    std::fs::write(dir.join("schools.csv"), s).unwrap();
    std::fs::write(dir.join("seasons.csv"), r).unwrap();
}
