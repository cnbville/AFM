# How many draft picks NFL clubs hold

2027-01-02, thread "Stop bad teams trading away their picks". Cain took over a club that isn't a contender and found no picks in the coming draft, a first in the next and four in the one after. Every size here is proposed, not confirmed.

How it's read: `pick_check` counts every club's picks over the next three drafts on each 1 January, from the world's own trade book and then on a world played on (stand-in games). The worlds are the three with an open past that start on 1 January 2026 (seeds 859, 881 and 929). Real is nflverse's trades and picks for the same day, 2011 to 2026, 512 club-years, compensatory picks left out.

## Before

| Picks over three drafts | Real | 859 | 881 | 929 |
| --- | --- | --- | --- | --- |
| Club-years since 2011 with 14 or fewer | 0% | 24% | 21% | 23% |
| Clubs whose GM reads the classic chart, 1 January 2026 | | 9.4 | 10.9 | 14.1 |
| Clubs whose GM reads the flat chart | | 27.9 | 26.3 | 27.1 |

The fewest any real club held was 15 (the 2012 Raiders), the most 29. The count itself is right: the trade book replayed from the start gives the same picks.

Real bad clubs hold more than good ones: 21.8 picks and 3.17 firsts for a club that won under 30% of its games, 20.5 and 2.91 for one that won 60% or more.

Cain's club reads like the Lions on seed 929: none in 2026, a first in 2027, rounds 1, 4, 5 and 7 in 2028. In three years they bought six men for picks (a defensive tackle of 28, a receiver, two edges, a linebacker and another receiver) while they won 44% of their games.

## Why

The two pick charts disagree on what a pile of small picks adds up to. A GM on the classic chart counts five late picks as next to nothing, so he hands them over gladly. A GM on the flat chart, two in three of them, counts the same five as more than the man is worth, so he sells. Both walk away sure they won, every year, and always in the same direction. Nothing pushed back as a club ran low: its last second-round pick was as cheap to it as one of ten.

It didn't matter whether the club was good or bad, which is why a club far from a title could be stripped as easily as a contender.

## What changed

- A pick is worth one thing in a trade for a man, on one scale (`slot_value`). A GM's own chart is a small lean on it (`CHART_LEAN`), no longer his whole count. Draft night keeps both charts, where picks go for picks.
- The fewer picks a club has left over the coming drafts, the more each one is worth to it, and the more it has, the less (`spare`). No cap: a club can still go all in, at a price that climbs.
- A buyer pays with the fewest picks whose worth lies between what the seller will take and what he would pay (`bargain::few`).

## Sizes, played

Each world played on for four seasons, 1,510 days. Share of club-years with 14 picks or fewer over three drafts, 1 January 2027 to 2030. The first five rows are an early version of the code.

| | 859 | 881 | 929 |
| --- | --- | --- | --- |
| As it was | 25% | 25% | 28% |
| One scale, no scarcity | 10% | 15% | 13% |
| Scarcity 0.25 | 10% | 16% | 10% |
| Scarcity 0.5 | 8% | 12% | 9% |
| Scarcity 0.25, lean 0.1 | 15% | 17% | 9% |
| Final code, scarcity 0.5, lean 0.1 | 12% | 13% | 9% |
| Final code, scarcity 0.75, lean 0.1 | 12% | 11% | 8% |
| **Final code, scarcity 1, lean 0.1** | 9% | 12% | 6% |
| Final code, scarcity 0.5, lean 0.05 | 11% | 12% | 9% |
| Final code, scarcity 0.5, no lean | 8% | 15% | not read |

These shares count the drained clubs each world starts with, so they can't reach the real 0% in four seasons. On the last two January days of each run, 64 clubs a world:

| Spread between clubs (standard deviation) | Real | 0.5 | 0.75 | **1** | 0.5, lean 0.05 |
| --- | --- | --- | --- | --- | --- |
| Picks in the next draft | 1.44 | 3.0 | 3.1 | 2.4 | 2.8 |
| Picks over three drafts | | 4.8 | 4.6 | 4.0 | 4.9 |

January 2030, three drafts, lowest tenth and highest tenth of clubs (real 19 and 23): 4 to 6 at the bottom before the change, 15 to 17 and 25 to 26 at scarcity 1.

Scarcity 1 is the pick. It is the closest to real on both spreads and the trades themselves stay where they were: 67 to 71 men traded a year (real 75), 1.4 to 1.6 picks a man, half of the picks paid from the next draft. The lean makes no difference that stands out of the noise between none, 0.05 and 0.1, so it stays at 0.1, where the agreed idea that each GM has his own chart still shows.

Bad clubs now hold the most, as in real life: at scarcity 1 clubs that won under 30% held 20.8, 24.4 and 23.0 picks and 3.2 to 3.6 firsts, clubs that won 60% or more 20.5, 19.9 and 21.6 and 2.5 to 3.0.

## What is left

- Clubs still lie further apart than real ones: 2.4 picks in the next draft against 1.4, and about one club in a hundred runs down to none in a draft (the real fewest is 2, Seattle 2021).
- 29 to 31 men a year are traded between the draft and the kickoff (real 18 to 22) and 20 to 22 before the draft (real 15).
- Men who go for a first: 5.0 to 8.0 a year (real 4.6).
- A world already running keeps the trades it has made. Its drained clubs win picks back over the next two or three drafts, as each new draft comes with a full set for every club.
