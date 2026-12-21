//! The value tables' anchors against a world's own men: for every job at
//! every level, the tables' typical starter over their typical backup (a rig
//! built at the level's typical ratings), and the world's own next man up and
//! typical starter over the same backup, by their true ratings, every system
//! pooled. The Attributes and Worth tabs read every number over the world's
//! own next man up and its words against the world's own typical starter.
//!
//! `worth_anchor_check <world file>` prints the CSV.

fn main() {
    let path = std::env::args().nth(1).expect("a world file");
    let w = afm_game::files::read_world(std::path::Path::new(&path)).expect("read the world");
    eprintln!("{path} on {:?}", w.today);
    print!("{}", afm_game::lane_ratings::worth_anchors(&w));
}
