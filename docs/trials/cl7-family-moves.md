# Coach life CL7, measured: AI coaches' families and moves to another state

Thread "Measure CL7 coach moves on a world", 2026-12-09, on main 6d26767 with the measuring tool of this lane. The design is `docs/design/coach-life.md` (CL7, picks 9-12); how the pull works is `docs/reference/how-it-works/people.md`, "AI coaches' lives". Cain confirmed the family pull's sizes (CL7 picks 9, 11 and 12) on 2026-12-10; CL7's other sizes stay proposed, not confirmed.

## What was run

- **Two worlds on seed 529** (new), scale 0.03, 12 spin-up seasons (2004-2015) and 10 recorded ones (2016-2025), every game on the stand-in. They are the same except `AFM_FAMILY_PULL=off` in the second, which leaves every move as it was before CL7. About 40 minutes each, side by side, after a 15-minute build.
- **`family_check`** writes three files a world: every offer an AI coach in a job weighed and every man deciding whether to follow a new head coach, with what his family weighs on it whether the switch applied it or not (`offers.csv`, written by `coach_life::note_offer`); every change of job in the coaches' records (`moves.csv`); and every season a coach held a job through the carousel, with his family then (`years.csv`). `tools/coach_life/family_moves.py` reads both worlds against real.
- **Two reads.** The worlds part at the first answer the family changes, so their gap is the pull plus luck; the noise below is the season-to-season spread of that gap. Each world's own offers are also read both ways on its own rolls: the direct effect, with no luck in it.
- **Real**: the FBS head coach hires of the 2021-2025 cycles with their previous job, from Wikipedia's season pages (`data/real-world/coach_moves.json`, `scripts/fbs_coach_moves.py`: 131 hires whose previous job names a school or club); FBS head coach turnover (`college_people.json`); FBS coordinator changes (On3, FootballScoop); Atlas Van Lines' corporate relocation surveys; two named cases.

Numbers are for the recorded seasons, 2016-2025, unless they say otherwise.

## 1. How many fewer move to another state

| A season | With the pull | Without | Change | Noise of the gap |
|---|---|---|---|---|
| Left for a job in another state | 1,054 | 1,299 | -245 (-19%) | ±74 |
| Left for a job in the same state | 92 | 87 | +5 | ±8 |
| Hired after being fired or let go | 1,282 | 1,377 | -95 (-7%) | ±55 |
| Every change of job | 2,430 | 2,765 | -335 (-12%) | |

Over all 21 carousels (2005-2025) the drop is 170 a season (-14%, noise ±43), and 19 of the 21 seasons are lower with the pull.

**Why.** Two steps. First, the family turns answers: 87 a season (section 2). Second, each of those answers takes a chain of openings with it. When a man in a job says no, the search calls the next name, and more often than before the job goes to a man out of work, a man promoted in house or a new coach, none of whom leaves an opening behind. The job the man who said no would have left never opens, so the move that would have filled it never happens, and so on down the line. That is why the world loses about 2.8 moves to another state for each answer the family turns, and why fewer men are hired after a firing too (fewer head coaches move, so fewer new staffs let men go). Moves within a state barely rise: the world's searches rarely offer one (section 4).

## 2. The direct effect: the answers the family turned

- 214,354 offers to another state were weighed by men in jobs. The family weighs on 69% of them, -0.0073 on average: about what a 15% raise is worth (0.05 x ln 1.15).
- Read on the world's own rolls, those offers expect 9,295 yeses with the family and 10,173 without: **8.6% fewer**. The family turned 87 answers a season. The world without the pull, read the same way the other way round, gives 7.8% fewer.
- **88% of them came at the bar.** An offer whose whole pull is 0.03 or less is a no without a roll (`staff::weigh_offer`); just over it, a man says yes 35-50% of the time. So a family part of -0.004 can end a 40% chance, and the pull's effect is far bigger than its size against the money term suggests. Every other part of the pull works the same way (leaving home, his age and tenure); the bar is the carousel's own rule, older than CL7.
- The parts present when the family turned an answer: his wife's life in the state 30%, a household not settled since the last move 22%, her work that doesn't move 19%, a junior or senior in high school 17%, a sophomore 5%, children who live with their mother 3%, a child starting high school 3%.
- Staffs following a new head coach to another state: 1.2% fewer (22 men in ten seasons). The pull reads there at 1.5 times on a share of 35-55%, with no bar.

## 3. Who moves less

The share of coach-seasons that end in a move to another state:

| His family | With the pull | Without | Change |
|---|---|---|---|
| A junior or senior at home (16-17) | 7.6% | 9.8% | -23% |
| A sophomore (15) | 8.4% | 11.1% | -24% |
| A child starting high school (14) | 8.4% | 10.5% | -20% |
| Younger children only | 10.2% | 13.0% | -21% |
| No child at home, married | 9.4% | 11.2% | -17% |
| No child at home, single | 10.2% | 11.8% | -14% |
| Every coach | 9.6% | 11.8% | -19% |

**Why.** A single man with no child at home carries almost no family pull, yet he moves 14% less: that is the chains of section 1, fewer openings for everyone. Only the gap above that, about 8 points for a man with children at home, is his family's own. A man with a junior or senior moves least of anyone either way, mostly because he is older; his family adds about the same as any child at home, since the teenager is one part among several and the wife's parts are more common.

## 4. Against real

- **FBS head coach turnover**: 20.9% of FBS head coach seasons end with the pull, 21.7% without; real 18.0% a season over 2016-2025 (213 new head coaches in 1,183 team seasons, `college_people.json`). The pull moves the world toward real and it is still above it.
- **FBS coordinators**: 56.1% of coordinator seasons end with the pull, 58.5% without; 27% of all coordinator seasons end with him let go by his head coach. Real is about 40%: On3 counted 105 FBS coordinator changes in the 2022-23 cycle (63 offensive, 42 defensive) among about 262 jobs; FootballScoop counted 54 offensive coordinator changes in 2023-24 and 52 in 2024-25. Again the pull moves toward real, and the world churns well above it.
- **FBS head coach hires from another state**: 88.5% with the pull (246 of 278), 89.3% without (260 of 291); real 82.4% (108 of 131, the 2021-2025 cycles). From the same school: 7.2% and 9.3% against real 9%. From another school in the same state: 4.3% and 1.4% against real 8.4% (Sonny Dykes SMU to TCU, Joey McGuire Baylor to Texas Tech). The pull adds a few in-state hires; the world's searches still find a man in the state half as often as real ones.
- **Where FBS head coaches come from**: in the world 63% were assistants, 27% sitting head coaches and 3% NFL men (with the pull; 53%, 35% and 2% without); real 37%, 49% and 5%. Real schools hire a head coach who has done the job (Group of 5 and FCS head coaches moving up) nearly twice as often as the world does. The gap is the carousel's own: a sitting head coach says yes to 2.3% of the FBS head jobs offered to him in another state, most of them under the bar. The pull widens it a little: read both ways, it takes 6-8% of a sitting head coach's yeses to an FBS head job and 3-6% of a coordinator's; the rest of the gap between the worlds (74 against 102 such hires) is the chains and luck.
- **Why men turn down a move**: Atlas Van Lines' corporate relocation survey has family ties as the first reason employees decline a move every year (58% of companies in its 2018 survey, 34% in its 2025 one), a spouse's job second in 2018 (53%), and children's schooling among the first five since it was added in the 2025 survey. The world's turned answers lead with the wife's life and her work, then the teenagers: the same order.
- **Named cases**: Glen Mason took the Georgia job in December 1995 and went back to Kansas a week later, his children the main reason, his son a high school senior. Joey McGuire turned down a Texas assistant job in 2015 to coach his son, a rising junior, at Cedar Hill. Both are the junior-or-senior part (-0.02, about a 50% raise).

## What it means

1. **The pull doesn't thin hiring below real.** At FBS, the world turned over more head coaches and coordinators than real before CL7 and still does after it; the pull takes about 1 point off the head coaches' turnover and 2.4 off the coordinators'.
2. **Most of the drop lands on men the family barely touches**, through the chains: in the real carousel a declined job mostly still goes to a man who leaves another job behind; in the world it goes more often to a man out of work.
3. **A man his family holds stays put.** Real coaches with a teenager take a job close to home (Dykes, McGuire); the world's searches rarely offer one in the state, so the family's real shape (fewer moves away, more moves near home) shows only as fewer moves.
4. **The pull mostly works at the bar.** Its parts are sized against the money term, but 88% of the answers it turns are offers pushed from just over 0.03 to under it, where a whole 35-50% chance goes at once.

## Cain's answers (2026-12-10)

Cain said "agreed" to all five questions:

1. **Family sizes**: the family pull's sizes are confirmed as built (CL7 picks 9, 11 and 12 in `docs/design/coach-life.md`).
2. **In-state searches**: a lane of its own so searches weigh coaches already in the state, sized to real FBS head coach hires (8.4% from another school in the same state).
3. **Coordinator turnover**: a trace of why FBS coordinators change jobs in 56% of seasons (real about 40%), on the full-size seed 321 world's book first.
4. **Sitting head coaches**: a trace of why only 27% of new FBS head coaches were sitting head coaches (real 49%).
5. **The offer bar**: a lane of its own that replaces the cliff at 0.03 with a smooth fall, measured on a world.

Lanes 2-5 are in `docs/handoff/agreed-not-built.md` (section 10b) and `GAPS.md`, one fresh thread each.

## Caveats

- A tiny world (scale 0.03) on the stand-in: team results, and so firings, are noisier than on a full-size world. The family's relative effect doesn't depend on the scale; the turnover levels should be read again on the full-size seed 321 world's book before any fix to them.
- One seed. The direct read of section 2 has no luck in it; the world gap of section 1 has, and 19 of 21 seasons point the same way.
- Real in-state shares exist only for FBS head coach hires; no real count of assistants' moves by state was found (Wikipedia's tables give previous jobs only from 2021; Sports Reference and the CFBD API are blocked here).

## Reproduce

```
cargo build --release -p afm-tools --bin family_check
family_check 0.03 10 529 on
AFM_FAMILY_PULL=off family_check 0.03 10 529 off
python3 -I tools/coach_life/family_moves.py on off data/real-world/coach_moves.json 2016
```

Raw files of this run (offers, moves, seasons for both worlds) are in the project folder at `afm/cl7-family-moves/`.
