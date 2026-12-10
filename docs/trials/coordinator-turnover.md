# FBS coordinator turnover: the trace (2026-12-10)

From the CL7 world measure (`docs/trials/cl7-family-moves.md`, PR 942): FBS coordinators change jobs in 56% of seasons, real about 40%, and 27% of seasons end with the coordinator let go by his own head coach. Trace only; no code changed.

## What was read

- The book of world seed 321 played to 2035 (release `future-seed321-20261128-b3c90da`: 30 years of history built on main `094635f`, then 2026-2035 on `b3c90da`), full size, every college game on the engine. Read with `future-read.yml` (run 48548810788). Raw output: `coordinator-turnover-raw.txt`.
- `world/staff.rs`: `staff_review`, `college_review`, `STAFF_TURN`; `docs/reference/how-it-works/staff-and-coaches.md`.

## What the book says

FBS coordinator jobs that ended, as a share of FBS coordinator seats a season (two a program season):

| Why it ended | 2006-15 | 2016-25 | 2026-35 |
|---|---|---|---|
| Let go by the head coach (he stays) | 29.5% | 28.6% | 23.1% |
| Left for another job | 13.7% | 11.7% | 10.5% |
| Let go by the new staff | 8.7% | 8.5% | 13.0% |
| Fired during the season | 2.3% | 2.7% | 1.9% |
| Retired | 1.3% | 2.6% | 3.0% |
| **All** | **55.6%** | **54.1%** | **51.6%** |

So the full-size world on the engine agrees with the small CL7 worlds (54% to 56%). FBS head coach changes are at real (18.1% of programs a season, real 17.6%, check S8.fbs_new_head_coaches), so the cleanouts after a new head coach are not the problem.

A kept head coach lets coordinators go by the season's win share (2016-2035, per coordinator seat):

| Win share | 0-29% | 30-39% | 40-49% | 50-59% | 60-69% | 70-79% | 80%+ |
|---|---|---|---|---|---|---|---|
| Let go | 33.2% | 36.9% | 32.8% | 27.7% | 25.0% | 5.7% | 3.0% |

A team that goes 8-4 loses a coordinator to its own head coach one season in four. In 295 of 2,692 program seasons (11%) a kept head coach let both coordinators go. Of the stints a kept head coach ended, 55% lasted two calendar years or less. 1,089 of the 1,389 men let go took another coordinator job that winter or the next year, so the firings feed a merry-go-round that also lifts "left for another job".

## The cause

The kept head coach's staff review gives every coordinator past his first season a 42% chance to be let go after an ordinary season (`STAFF_TURN` 0.3 × `STAFF_TURN_COORDINATOR` 1.4), and never less than 17% after a good one (the season read's floor of 0.4). It was sized (minor bug 263) to bring all FBS on-field staff turnover to the real 40% on its own, because the world's other paths (new head coaches, moves up, retirements) gave only 15-17%; so firings stand in for the voluntary moves that make up most real turnover.

## The real split (my estimate, not a sourced count)

Real FBS coordinator changes run about 40% of seats a season (On3: 105 in 2022-23 among about 262 jobs; FootballScoop: 54 offensive coordinator changes in 2023-24, 52 in 2024-25). Nobody publishes the reasons as a count. My split from the parts that are counted: about 13% of seats from new head coaches (17.6% of programs, most replacing both men), about 4% hired as head coaches (37% of FBS head hires are assistants, `coach_moves.json`, plus Group of 5 and FCS head jobs), about 2-3% to the NFL, about 9% lateral or up to another college, 1-2% retired, which leaves about 10% let go by a head coach who stays. The world has 28.6% there and 11.7% leaving on their own (real about 15%).

## Same cause elsewhere

- Position coaches go through the same review at `STAFF_TURN` 0.3 (not read here).
- Coach and player bonds (`folk/bonds.rs`): a bond ends when the coach leaves, so the room loses its closest coaches every two years.
- Scheme continuity: a new coordinator brings a new system to install and learn.
- Recruiting: a recruit's coach is gone before he enrolls more often than real.
- The coach market: every firing opens a search that pulls a man from another school (the chain), and CL7's family pull and the "0.03 bar" lane read the same market.
- Your seat: AI head coaches around you churn their staffs; your own staff is yours (`market::is_you`).

## Proposal (proposed, not confirmed)

1. Resize the kept head coach's review so it carries only real firings: about 10% of FBS coordinator seats a season, not 28.6%.
2. Let a good season protect a coordinator: drop the season read's floor of 0.4, so the chance follows his results down toward zero (today 25% at 60-69% wins).
3. Run this lane after the "smooth the 0.03 bar" lane, which frees the voluntary moves the bar holds back, so those moves take their real share when the firings come down.
4. Size position coaches' firings on their own in the same lane, from the same split, measured beside the coordinators.

Measure on two small worlds, with and without the change, as CL7 did (about 40 minutes each on a runner).
