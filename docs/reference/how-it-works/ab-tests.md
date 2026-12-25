# A/B tests: how it works today

Checked against main at 6bcdfd35 on 2026-12-25 (two men head to head, thread "Compare two players in simulations").

`ab_check` changes one thing for every man at a position and plays the same games on the same seeds in every arm (`crates/afm-tools/src/ab/`, `bin/ab_check.rs`; the plan in the project folder's `afm/ab-tests/plan.md`). Paths are relative to `crates/afm-tools/src/` unless they start with `crates/`, `data/` or `docs/`.

## Quick answers

- What is a pure arm? The league's own men with one number moved (weight, height, a drill, a rating, a habit), everything else held: what the engine itself reads from that number (`ab/mod.rs`, `Knob::Set`, `Knob::Rating`).
- What is "as recruited"? Two groups of other men swapped in at the league man's overall, the low and the high sixth of the body number among men like him, so each brings what his body brings with it (`Knob::RecruitTail`, `recruit_tail`).
- Where do the as-recruited men come from at the NFL? Drafted men as they were on draft day, from 32 career-sim classes of 250,000 (`ab::Lens::Drafted`, `drafted`, `career::simulate_cohort`): the 240 nearest his overall at his position (half its drafted men at most), a sixth at each end by the number, one of them by his id, his skills moved together to the league man's overall with speed and burst kept (`drafted_pool`, `draft_pool_size`, `to_overall`).
- And at college and high school? The generator's boys at 14 read at their ceilings, 42 within 1.5 points of his overall (`Lens::Boys`, `tail_pool`, `draw_men`). The NFL reads them too with `AFM_AB_LENS=boys`.
- What real number is an as-recruited row checked against? On the drafted lens the real slope at the same draft slot (`ab_real.json`'s `held`); on the boys the raw slope (`ab/run.rs`, `report`).
- Can I size a body lean on the boys at 14? No. Size every body-to-skill or body-to-drill fit in the player draw on drafted men at the same draft slot: `bench_check` for the bench, the forty, the 3-cone and the shuttle by weight (against `data/real-world/bench_weight.json`, `forty_weight.json`, `agility_weight.json`, all held at the slot), and `ab_check <test> nfl` on the drafted lens for what the body does in games. The years to the draft move a weight tie: a linebacker 10 lb heavier at 14 at the same overall runs +0.31 s slower in the forty, drafted at the same slot +0.036 s (real +0.044), and the coverage lean sized on the boys pointed the wrong way twice (`docs/trials/heavy-lb-coverage-trace.md`).
- Why match on overall and check against the same slot? A drafted man's overall is where the draft placed him; `bench_check` reads both and they differ (a heavier linebacker at the same slot benches 1.42 reps more a 10 lb, at the same overall 1.12), so a fit is sized on the slot, as the real is held.
- How sure is an as-recruited row? Its band holds only the games. A group is a few dozen men drawn once, so the men themselves move a row too: run it again with `AFM_AB_DRAFT_SEED=2` (other classes), and read a row that moves past its band between drafts as the men, not the body.
- How long does the drafted lens take? About 12 minutes on 4 cores to grow its classes, once a run; `AFM_AB_DRAFTED=<file>` keeps them for the next run with the same classes and draft (delete it after any change to the player draw).

## Two men head to head

`ab_check vs <level> <position> <A> <B> [games] [seed]` (`ab/duo.rs`) sets several things at once on each team's starter at the position, once as player A and once as player B, and plays both on the same games. A and B are comma lists: a rating (`speed=85`, `strength+10`), a body number or drill (`weight=250`, `height=6-4`, `forty=4.55`; NFL numbers, read at his level below the NFL), or a habit (`tend:scramble=16`). What isn't named stays the league's own man, so an empty list is him. The starter is held at the top of his team's order, so a weaker man isn't benched. The rows are the ones the position's own tests read.

## Where the knobs are

- `crates/afm-tools/src/ab/mod.rs`: `DRAFT_CLASSES` (32), `DRAFT_CLASS_SIZE` (250,000), `DRAFT_POOL` (240), `TAIL_POOL` (42, the boys), `TAIL_MISS` (1.5 points, the boys), `DRAW_TRIES`.
- Environment: `AFM_AB_LENS`, `AFM_AB_CLASSES`, `AFM_AB_DRAFT_SEED`, `AFM_AB_DRAFTED`, and the run's own (`AFM_AB_OUT`, `AFM_AB_MAX`, `AFM_AB_REAL`, `AFM_AB_RESUME`, `AFM_AB_WORLD`; `bin/ab_check.rs`).
- `bench_check [boys] [seed] [class size] [classes]` (`bin/bench_check.rs`): the drafted men's bench, forty, 3-cone and shuttle by weight at the same overall and slot, each slot slope with its standard error.

## Related pages

- [body.md](body.md): the body, the combine and speed for size.
- [value-tables.md](value-tables.md): what each input is worth, measured on the engine.
