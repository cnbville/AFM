# Build day · Open skill development

[Decision log](../gen-2-decisions.md) · [Tested Rust module](first-change/open_learning.rs) · [Offense](offense.md) · [Defense and specialists](defense.md)

**24 December 2026 · 24 hours from kickoff · Proposed implementation for review**

**Goal for the day** — Start a fresh test career. Choose a receiver already at his old route ceiling. Spend the same practice time on routes alone or split it with release. Advance the week, inspect the difference, save, reload and advance through the season boundary. The receiver can improve beyond his old ceiling. The coach can see what the second priority cost. Repeat for a corner and a specialist.

**Start here, building team.** Branch from current `main` in a clean worktree. Bring over only [open_learning.rs](first-change/open_learning.rs) into `crates/afm-engine/src/`, register `mod open_learning;` in `lib.rs` and run the module tests. Wire a default-off, new-career option to the existing weekly focus choice. Demonstrate the receiver by hour 6. Keep existing careers on their original rules. Stop at a reviewable build. Add the build commit, test output and any cuts to [the change record](../gen-2-decisions.md#change-record).

No further ceiling study is on the critical path. D01, D02, D05 and D10 set the direction. The owner asked for a build window. The switch, price, boundaries and cutoff below are proposals. This PR carries a working calculation and tests. It does not activate a new rule in AFM.

## What is ready to run

From the repository root on the decision-log branch, run

```sh
cargo test --locked --manifest-path docs/design/gen-2/first-change/Cargo.toml
```

**12 standalone tests** cover the pricing and spending rules, 68 attributes, 14 example pairs and a per-player weekly marker. Leave the harness, manifest and lockfile here when moving the module.

**16 tests including the engine fixture** ran against AFM [68252ad5](https://github.com/cnbville/AFM/commit/68252ad559936ad1de7591ae4f00de994468a6d6) on 23 December. This count includes the same 12 tests plus four [calendar and replay tests](first-change/engine_week.rs). To reproduce in an isolated worktree containing this kit, run

```sh
mkdir -p crates/afm-engine/tests
cp docs/design/gen-2/first-change/engine_week.rs crates/afm-engine/tests/gen2_focus_week.rs
cargo test --locked -p afm-engine --test gen2_focus_week -- --nocapture
```

The exercise used generated players, AFM's fitted college schedules, role weights, focus minutes and covered calendar shares. Each test supplies the specific drills performed and attendance. A calendar tells us when instruction is possible. It cannot prove which skill a player worked.

| Receiver, both skills start at 55 | Starter example, 1/40 of a year | AFM week of 7 Sep 2026, 1/50 of a year |
|---|---:|---:|
| Misses practice | 55.0000 / 55.0000 | 55.0000 / 55.0000 |
| Routes only | 55.0675 / 55.0000 | 55.0540 / 55.0000 |
| Routes and release | 55.0338 / 55.0338 | 55.0270 / 55.0270 |

Values show route running / release. Two copies of the same receiver with former route ceilings of **55 and 85** had identical final ratings. The lower ceiling stayed at 55 and the receiver crossed it. A missed second drill in the starter left its share unused. Use a developer readout for small weekly gains. The rounded player card can stay unchanged.

- **Breadth.** One explicit field focus improved only its named skill for each of 14 generated players, including a young receiver, a backup corner and all three specialist positions. This checks the calculation once given evidence. It leaves the user and CPU assignment paths to integrate.
- **Calendar.** In a 53-Monday college frame, a starter WR had 21 funded weeks and a specialist P had 23. Assuming their assigned drill was confirmed whenever eligible, a 55 in the chosen skill became 57.1768 and 57.2185 respectively. Keep the 2.70084911 price provisional. A full calendar already differs from a full year of attended instruction.
- **Replay.** A backup CB improved man coverage without press. Named MessagePack round trips of the generated player and the weekly marker before and after instruction matched uninterrupted settlement. Replaying a paid week did not change ratings or calendar coverage. The marker survived a simulated training reset. Full AFMWORLD saves, actual year close, legacy writers and deferred CPU work remain unverified.

**Next integration risk** — Supply real evidence per priority. AFM's current focus calculation starts with the first point's field or film minutes. Check both orders of a field and a film priority, especially when grades remove field work. Make the user's and CPU's choices comparable on the same recorded inputs.

## The clock

| Hours | Deliverable | How to tell it works |
|---|---|---|
| 0–2 | Pin the build SHA, start the engine compile and baseline tests immediately. Add the per-world option, old-save default and an isolated seeded career. | The original mode follows the baseline with the same random streams. Starting another world cannot change it. |
| 2–6 | Connect one attended WR focus period to the module. Record before, work, spend, after and reason for zero. | Advance an actual week. The two receivers cross or stay below their respective old ceilings with identical gains. A missed session pays zero. |
| 6–12 | Use the same rule across positions. Separate all old teachable-skill writers from body growth, form and decline. Start a season simulation as soon as the paths connect. | Show a nickel working man without press, a specialist and a lineman. Check one case per position, including players outside the starting lineup. |
| 12–16 | Finish deferred work, forecast, year close and save/reload. Check the user team and the CPU on the same recorded inputs. | No second payment, phantom work, hidden cap, reset or switch back to legacy after reload. |
| 16–22 | Freeze features. Run the compatibility and replay checks below, compare elapsed time and save size, fix blockers. | Both worlds replay from the same checkpoint. Identify every missing case. |
| 22–24 | Package a review build and a short reproduction with the seed, mode, branch, steps and expected numbers. | A second person can repeat the week and year boundary. Record pass, partial or blocked. Keep rollout separate. |

## First connection to the game

Use [the engine source](../../../crates/afm-engine/src/) at the build SHA. Keep the existing practice screen and one- or two-point plan. An internal career creation option is enough.

1. In `training/seat.rs::week`, capture the current week's eligible work **before** adding `train.due`. Use the result of the existing `cover` call once. Check role, attendance, restrictions, a matching drill and actual instruction. A checked box alone earns nothing. A pulled player may still do eligible film work. A team absence supplies zero staff minutes. Keep practice and live work separate.
2. For the first WR demonstration use `b[Family::Technique as usize]` from that call. Price it once via `focus_budget(week_share, attended_fraction)`. Use actual eligible minutes divided by `development::USUAL_FOCUS_MINUTES` (30), capped at one. Use the same calendar basis throughout the year for each player, including the kicking calendar for specialists. Cross-family work shares that one pool. Never sum weekly family shares. The provisional 2.70084911 units apply to **one full neutral year of focused work across the player**. This borrows a scale from the [paired experiment](offense.md). That experiment did not calibrate an annual career rate.
3. Pass the distinct verified drills and `Focus.attr` / `Focus.second` to `Lessons::focus_period`. Two priorities reserve half each. Unworked time stays spent. An ordinary observed rep instead uses `Lessons::record` once for all distinct tasks. Never give the same minutes to both. Use the residual `remaining()` for the final share when splitting a period. No extra lift, second focus cost, positional blanket or automatic catch-up. If only family totals exist, report the gap. A whole technique period cannot prove a jam.
4. Persist one `FocusHistory` per open-career player alongside underlying ratings. Keep it through transfers and training resets. Feed one complete `FocusWeek` with its original Monday. Use `preview` for projections. Stage `cover` on a copy of `Train` and commit it only when `settle` succeeds. A missed session closes at zero. A duplicate reports `AlreadySettled` and an older input reports `OutOfOrder`. Deliver deferred weeks in calendar order. Retain the normal season bookkeeping. Ordinary reps still require separate event identity. Never interpret old family balances as current focus.
5. Apply the same eligibility test in `training/week.rs::monday` for CPU players and in fast simulation. Require a recorded task on both sides. If the CPU has only family totals, implement one equivalent explicit practice assignment for both sides or stop at the isolated demo. Silent CPU stagnation fails the playable target.

## Integration checklist

| Area | Work required before the review build passes |
|---|---|
| Career and saves | Store the rule on `world/mod.rs::World`. In `save.rs` read a missing rule as legacy. Version or guard open saves so an older reader cannot silently apply legacy rules. Keep test saves separate. Reject unknown rules explicitly. No migration. |
| Ordinary growth | Route the 56 candidate skills around the old gap and top-up logic in `development::{develop_season, grow_share, extra_practices, spring_jump}` and `training::{land_after, reps_land, focus_extra, projected_overall, settle, close_year}`. Preserve the original code path and draw order in legacy mode. Check immediate and deferred players. No default year-end credit for work they missed. |
| Hidden limits | Audit `progression::{limit, room, everyday, breakout, project_year, settle}` and `athlete::top_up_attr`. Old ceiling, knack, bloom, potential and project headroom must not determine a teachable gain. The common curve costs more above 60. Display 99 remains passable. Retain AFM's numeric bound of 150. |
| Body and form | Keep the nine physical attributes and ArmStrength, KickPower and PuntPower on existing physical paths for this build. Never rewrite ceilings globally. Check `weight_room_room`, which reads `player.potential()`. Freeze the body inputs in paired tests and check the full season for leaks. Keep temporary form, injuries, fatigue and decline separate. |
| Games and other readers | Check `results::{apply_in, reps, settle_reps, close}`, `career.rs`, `world/season.rs` and `world/pro/mod.rs` for repeat awards. Keep box scores intact. Leave unverified live learning off. Inventory potential readers in `world/forecast.rs`, scouting, recruiting and the draft. Keep old upside out of the new lesson and its preview. Track other legacy AI uses as release blockers. |

## Pass or cut

On the build branch run the starter again inside AFM, then the existing regressions and full engine suite. Start long runs early.

```sh
cargo test --locked -p afm-engine --lib open_learning
cargo test --locked -p afm-engine --lib tests::training
cargo test --locked -p afm-engine --lib tests::growth_reps
cargo test --locked -p afm-engine --lib tests::speed_size
cargo test --locked -p afm-engine --lib
```

- **Legacy** — Load a pre-change fixture and replay a fixed seed through a week and year close. Compare ratings, body, results, season rows and random streams with the pinned baseline. Confirm the default plan, focus cost and kicker regressions still run. Record test counts. A zero-test filter is a failure.
- **Open** — Repeat the ceiling swap with fixed playing time, current body and actual work. Change obsolete growth inputs independently. Check the same outcome, then change real work and require a difference. Exercise the [14 examples](first-change/open_learning.rs) through the game, including a reserve, a missed drill, an unjammed route, a hold without a punt and a player with no recorded work. Report by position.
- **Replay** — Save before and after a paid week. Compare uninterrupted play with both reloads through year close and the next opening. Compare the same work delivered immediately and deferred. The ledger must reconcile exactly once. Confirm disabling the option for a new world leaves existing worlds intact.

**Cut scope at hour 16.** Drop extra live observations, rate tuning, new screens and broader career changes first. If persistence, parity or double payment still fails, deliver the working seeded practice demo with saving disabled and the failing test attached. Mark it partial. Keep the game default unchanged.

After review, use actual career results for [combined workloads and retention](phase-one.md), then tackle generation, coaching, scouting and the draft. Resume research only for a named build decision or failing case.
