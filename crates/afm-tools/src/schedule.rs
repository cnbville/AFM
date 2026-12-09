//! The league schedule the check tools play: every matchup of the league,
//! each twice in a row (once at each end), round after round.
//!
//! The tools used `h = 7k mod 32`, `a = 13k + 5 mod 32`, which repeats
//! every 32 matchups, so each team only ever met the same two opponents
//! (engine gaps item 25): a team's numbers carried those two opponents'
//! strength, and every spread between teams read wider than the teams are.

/// Game `g` of a league of `n` teams (an even number): a double round robin
/// by the circle method. Matchup `g / 2` is played at each end (`g` even at
/// the first team's home), every team plays once in each round of `n / 2`
/// matchups, and every pair has met after `n (n - 1) / 2` matchups.
pub fn league_pair(g: usize, n: usize) -> (usize, usize) {
    assert!(n >= 2 && n.is_multiple_of(2), "a league of an even number of teams");
    let per_round = n / 2;
    let k = (g / 2) % (per_round * (n - 1));
    let (r, i) = (k / per_round, k % per_round);
    let (h, a) = if i == 0 { (n - 1, r) } else { ((r + i) % (n - 1), (r + n - 1 - i) % (n - 1)) };
    if g.is_multiple_of(2) { (h, a) } else { (a, h) }
}

#[cfg(test)]
mod tests {
    use super::league_pair;

    #[test]
    fn every_team_meets_every_other_and_plays_once_a_round() {
        let n = 32;
        let mut met = std::collections::HashSet::new();
        for k in 0..n * (n - 1) / 2 {
            let (h, a) = league_pair(2 * k, n);
            assert_ne!(h, a);
            assert_eq!(league_pair(2 * k + 1, n), (a, h));
            assert!(met.insert((h.min(a), h.max(a))), "a matchup twice in one cycle");
        }
        assert_eq!(met.len(), n * (n - 1) / 2);
        for r in 0..n - 1 {
            let mut seen = vec![0; n];
            for i in 0..n / 2 {
                let (h, a) = league_pair(2 * (r * n / 2 + i), n);
                seen[h] += 1;
                seen[a] += 1;
            }
            assert!(seen.iter().all(|&c| c == 1), "round {r}");
        }
    }
}
