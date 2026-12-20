//! Social media in a scouting file (X5): followers and brand money come from
//! fame and Aura (`world::fame`, lane 1); a staff reads a prospect's accounts
//! for character (the Social look). This is only the words for a count.

/// Words for a follower count: 950, 12K, 1.2M.
pub fn words(f: u32) -> String {
    crate::numbers::count_short(f as f64)
}
