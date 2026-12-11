# The 24-team playoff on a world (seed 593, 2026-12-10)

Cain's yes on 2026-12-10 ("agree"), after PR 1028 built the 24-team College
Football Playoff from 2027. One small world (scale 0.05, one year of history,
seed 593, games on the stand-in) played on from February 2026 through the
2028 season's title game in January 2029, with `cfp_check` reading every
finished FBS season (`debug::cfp_seasons`). Built in 16 minutes, played on in
6 more on 4 cores.

`cargo run --release --bin cfp_check -- 0.05 1 593 2028`

## What is right

- **The field.** 2027 and 2028 each seed 24 teams. The four Power 4 champions
  are in, ranked 1-4 in 2027 and 1-3 and 16 in 2028 (Kansas won the Big 12 at
  10-4 and took its bid at 16th, as a low champion should). The best Group of
  6 champion is in each year (Florida Atlantic 8th in 2027, South Florida 18th
  in 2028). The other 19 are the next best in the committee's last ranking,
  seeded straight, so the 25th team is the first one out both years (BYU,
  Wake Forest).
- **Byes and campus games.** Seeds 1-8 skip round 1. Round 1 pairs 9 v 24 to
  16 v 17 and round 2 pairs 1 v the 16/17 winner to 8 v 9. Every round 1 and
  2 game is at the higher seed's stadium, and the quarterfinals, semifinals
  and title game are at the bowls' neutral sites.
- **The dates.** 2027: Group of 6 title games Saturday Nov 27, Army-Navy
  Saturday Dec 4, round 1 Thursday Dec 9 to Saturday Dec 11, round 2 Dec 16-18,
  quarterfinals Dec 31 and Jan 1, semifinals Jan 13-14, the title game Monday
  Jan 24, 2028. 2028: title games Nov 25, Army-Navy Dec 2, round 1 Dec 7-9,
  round 2 Dec 14-16, quarterfinals Dec 31 and Jan 1, semifinals Jan 11-12,
  the title game Jan 22, 2029.
- **Power 4 champions by tiebreak.** 2027's ACC had three teams at 7-1 (North
  Carolina, Virginia, Duke): all three are co-champions and North Carolina,
  2nd in the ranking, took the bid. 2028's ACC had Miami and Louisville at
  8-0 without meeting: both share the title and Miami (1st) took the bid.
- **Group of 6 title games stay, with the opt-out.** Every Group of 6 league
  with a title game played it on the Saturday before the Power 4's last week.
  In 2027 four teams turned theirs down: Tulsa (ranked 13th), Sacramento State
  (14th), UNLV (17th) and Marshall (22nd); all four made the field at those
  seeds, and the next team in each standings played instead. In 2028 nobody in
  contention had a place to turn down.
- **The 10-game standard.** In 2026, before the rule, 15 of 67 Power 4
  schools played fewer than 10 games against Power 4 schools and Notre Dame.
  With it, 6 of 67 in 2027 and 6 of 69 in 2028, each one game short (9),
  because contracts signed before the rule fill their books.
- 2026 still plays the 12-team field with its title games, as it should.

## What was wrong, and fixed

- **A school alone in a league was named its champion.** In 2028 San Diego
  State sat in the "Missouri Valley" with no league games and went 3-7; the
  Selection Day naming crowned it, because the standings put a team with no
  league games at a .500 share and a league of one has nobody to tie. The
  cause is in the standings: a team that played no league game has no place
  in them (`college::conference_order`), so it wins no title and holds no
  bid. The 2027 season test checks it.

## What is left (in `GAPS.md`)

- **A dead league is refilled.** The Missouri Valley is the 1980s league Tulsa
  played FBS in; the world still holds a media deal for it, and the yearly
  realignment fills any league under eight members from below
  (`finance::college`, the fill after `announce`), so it pulled San Diego
  State out of the Pac-12. Not this lane's code.
- **Seven Group of 6 teams in the 2027 field** (Florida Atlantic, Tulsa,
  Sacramento State, UNLV, UTSA, Marshall, Northern Illinois). 2026 had four
  ranked in the top 25 and 2028 four in the field (counting Washington State's
  Pac-12), so 2027 reads as one world's year on a small world, not the
  field's rules. A full-size world would say more.
- The opt-out's sizes stay proposed, not confirmed: four in 2027, none in
  2028.
