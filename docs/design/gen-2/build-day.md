# Build day · Open skill development

[Decision log](../gen-2-decisions.md) · [Tested Rust module](first-change/open_learning.rs) · [Offense](offense.md) · [Defense and specialists](defense.md)

## Current AFM patch

**24 December 2026 · 08:20 Berlin.** The installed Apple silicon demo and the Mac ZIP now use build 4. It includes the game, launcher, interface, generated world and offline injury comparisons. It uses its own library and simulated conversations. The extracted ZIP launched twice and kept the seed 7 world. All 254 entries matched the tested files.

The [attendance correction](injury-check.md#swapping-the-two-priorities-in-a-college-career) removed the effect of putting film ahead of ordinary strength. Reversing the pair changed 20 of 22 injury outcomes before the correction and zero afterward. All 132 reports survived a save and reload. The corrected game passed its college week, NFL career, menu checks and 18 existing save and setup checks. It repeated all [12 Mondays](injury-check.md#college-practice-through-the-year-boundary) with both injuries and returns, restored 82 of 82 records after the move to 2027, passed the earlier-reader test and reopened the four example saves.

The [four-week roster repeat](injury-check.md#two-priorities-across-one-college-roster) retained all 392 records across 14 positions. The [three ceiling settings](injury-check.md#changing-only-the-old-ceilings) produced identical previews and final ratings for the 98-player roster. The training templates displayed the expected minutes for 132 reloaded reports and 12 example weeks. Three separate starts in WebKit covered the Open and Standard screens and the specialist controls. All four in-game injury and return screens showed the correct dates and completed work.

**Check the Mac ZIP.** The system extractor on the test Mac preserved all 254 files, including the permissions on the launcher and game. Two launches used a fresh home with system utilities only. This Apple silicon build ran on macOS 15.2. The executable has an ad hoc signature for local testing. We have not tested a second Mac. If the Mac ZIP is beside the extracted source package, open the source folder and run the following command to compare the game with the tested copy. It leaves the game and your saves untouched.

```sh
python3 -B check-delivery.py --mac-zip "../AFM Gen 2 for Mac.zip"
```

**Fresh career check.** The source package includes **Practice replay.md**. Starting again from the original seed 7 world reproduced all 12 Monday reports, 392 roster observations and 132 individual reports recovered after saving and loading. All ten measurement files matched byte for byte. For the local check, Cargo found each example in the copied workspace and we linked the three example sources to the tested AFM libraries. We did not perform a clean Cargo build on a second Mac. Run `python3 -B check-delivery.py` from the extracted source package to check the records offline without running a season.

### Use the feature

1. Start a new career from a weekly-growth world. On **Your coaching style**, turn on **Player development → Open development**. This applies to every team in that career. Standard careers remain the default. Older saves keep their existing rules.
2. Open **Training → Players** and select a player's name. Under **Development → Focus**, pick a rating and choose **Set first focus**. Try **Route running** for a receiver. Choose **Release off the line** and **Add second focus**. Each receives half of the same period. **Replace focus 1** changes the first assignment and leaves release in place. Select either numbered focus to inspect it. In Training → Players, the first focus menu shows the second choice underneath. Choosing **Keep only** promotes the second choice. Clear the last one to return to staff control. If you leave both choices to the staff, the coaches assign work.
3. For an EDGE try finesse rush and play recognition. Open **Development → Plan** and choose **During injury → Film + unaffected strength**. The other choices preserve the plan or request extra film only. QB, WR, CB, S, K and P have annual strength updates, so the menu offers film for them. A healthy week uses the normal plan. Repeated absences reuse the preference and recalculate attendance and permission each week.
4. Advance past Monday practice and inspect **Development → Progress → Individual work**. The same completed week appears under **Plan**. The completed total includes the portion marked as coming from missed practice. A row showing 30 minutes including 15 from missed practice means he studied for 30 minutes in all. A zero means he did no eligible work on it. The game keeps the staff's usual rating ranges. Small changes can be invisible on a rounded card.

**Local demo start.** For the seed 7 demo, look for **World 2026** with one year of history. Pick **9 February · after signing day** to start from that world immediately. The January default simulates an additional season. This start was verified on the generated world in WebKit. For a reproducible example choose Penn State as head coach. On the roster, try WR Michael Anderson and EDGE William Therrien.

**Change a plan.** Select another rating, then choose **Replace focus 1** or **Replace focus 2**. To remove an assignment, select the existing rating and choose **Take it off his focus**. The remaining priority gets the full period. Removing both gives control back to staff and preserves the player’s injury preference. For a specialist, try **Long snapping** and **Play recognition** with LS Rhett Stanton at Penn State.

**Compare positions.** Open **Injury comparisons.html** beside the launcher in the local review folder. Pick a position, an injury and an absence schedule. The report shows the [16-week comparisons](injury-check.md#two-four-week-absences-at-every-position) for all 14 positions and offers the complete CSV. It works without a running game or save file.

**Local injury examples.** Open the separate **Review injury examples.command** beside the local build on the test Mac. Choose **Load game** and one of the four numbered saves. If the job presentation opens, choose **Skip all**. On **Previously**, choose **Pick up where you left off**. Go to **Training → Players → Nicholas Goodwin → Development → Progress → Individual work**. Compare the knee and shoulder absences with the first practice after each return. Use **Save as** to keep an example intact. These saves and their launcher are separate from the portable demo ZIP.

**Local build update.** Enabling open development retains the player's ratings and body project. The weekly priorities replace historical skill projects. A first manual priority takes the whole period, including when a coach previously proposed two skills. A second rating or tool shares the period. Standard careers keep skill projects. For NFL injuries, the remaining professional absence and an active injury record must agree before targeted extra lifting. The revised engine passed the project and injury checks. The expanded command test passed for all 14 positions, including a save and reload. Use the same fresh-world procedure below for both the original and the revised build.

**Reading the preview.** A mental rating uses film time. A field skill uses its own eligible drill. The comparison for teachable ratings now asks how much this instruction alone could add, assuming the same planned minutes on the remaining neutral schedule. It runs on copies of the ratings, the calendar and the last-paid Monday. It leaves out future injuries and changes of plan. Existing injury restrictions and rest days can remove field work. The current staff's reading still determines the range shown. Regular and replacement film on the same skill appear together in the completed work log.

**Injury scheduling.** Try 15 extra minutes of play recognition in a staffed period. Try a further 15 in the weight room on that same day only if enough time remains after treatment. Both must fit the actual schedule. A missed technical assignment must exist. The week must have eligible team film. Lifting also requires a scheduled weight room session for the player's role, an identified opposite area and an active weekly strength path. A leg restriction can make upper-body work eligible and a shoulder or hand restriction can make lower-body work eligible. A back injury can allow film alone. AFM blocks both extras for a concussion, neck injury or missing injury kind. These are AFM scheduling rules. The 15-minute increments and staff policy are implementation choices under review.

**Why the report can show 45 minutes.** Goodwin’s healthy plan reserves 15 minutes each for rush technique and recognition. In the knee example, he misses rush technique and keeps 15 minutes of ordinary film. AFM checks the entire day after treatment. When the [schedule](../../../crates/afm-engine/src/training/instruction.rs) releases at least 30 minutes from the field, he can spend 15 on extra film and 15 on a cleared upper-body lift. His report shows 30 minutes of film including the extra 15, and 15 minutes of lifting. The [time limit](../../../crates/afm-engine/src/open_learning.rs) is the smaller of field time removed and total time freed. In the engine test, a 120-minute day reduced to 90 with 75 minutes taken off the field frees 30 minutes. Reducing the day to 91 frees 29 and blocks the full pair of extra sessions. Nothing carries into the next day.

**Scope.** The open rule prices attended individual assignments for 56 skills. Nine physical attributes and arm, kick and punt power still use the body model. A calendar share funds at most one focus pool for that player and Monday, with no backfill at season end. This build suppresses legacy teachable-skill catch-up. It does not infer extra lessons from a box score or a family total. Remaining evaluation includes long-run balance, the pace of broad player development, old upside in personnel decisions and strength timing at positions paid annually. See the [decision log](../gen-2-decisions.md) for what the owner has decided.

### Build and checks

From the repository root with the project's Rust toolchain, Node and the locked dependencies, run the checks separately. If the Apple silicon linker runs out of range, substitute the [focused engine check](injury-check.md#focused-engine-check-on-apple-silicon) for the four engine commands. Keep the game commands in the original checkout. The game test generates a small world and uses a disposable home. It simulates 12 initial seasons plus one recorded year. The commands keep a copy of the input in a new temporary directory for the later checks. Use a separate target directory for any other checkout so its build metadata stays independent.

```sh
node --check app/ui/pregame.js
node --check app/ui/screens/training.js
node tools/gen2-ui-smoke.mjs
export RUST_MIN_STACK=16777216
export AFM_GEN2_TEST_DIR="$(mktemp -d)"
cargo check --locked -p afm-game --lib --tests
cargo test --locked -p afm-game --lib open_development -- --nocapture --test-threads=1
cargo test --locked -p afm-engine --lib open_learning::tests:: -- --test-threads=1
cargo test --locked -p afm-engine --lib tests::development:: tests::growth_reps:: tests::training:: tests::progression:: tests::speed_size:: -- --test-threads=1
cargo test --locked -p afm-engine --lib open_development -- --nocapture --test-threads=1
cargo test --locked -p afm-engine --lib training::rules::tests:: calendar:: world::clock::tests:: world::which_season::tests:: world::college::tests:: world::hs_year::tests:: world::nfl_year::tests:: -- --test-threads=1
cargo test --locked -p afm-game --lib autosave::tests:: career_save::tests:: files::tests:: setup::tests:: versions::tests:: -- --test-threads=1
cargo build --locked -p afm-game --bin afm_play
player="${CARGO_TARGET_DIR:-target}/debug/afm_play"
world="$AFM_GEN2_TEST_DIR/seed7-04-v2.afmsave"
python3 tools/gen2-career-smoke.py "$player" --world "$world" --check-stamp --check-positions
mkdir -p "$AFM_GEN2_TEST_DIR/review/worlds"
cp -n "$world" "$AFM_GEN2_TEST_DIR/review/worlds/Gen 2 demo.afmworld"
AFM_AI_FAKE=1 "$player" 7714 app/ui "$AFM_GEN2_TEST_DIR/review"
```

The [desktop command check](../../../tools/gen2-career-smoke.py) uses a separate temporary home and a local stand-in for conversations. With the executable alone it checks the start screen's library command and rejection of an unknown save version. With the generated input it also tests both career modes, weekly replay and both directions of a version mismatch. The timestamp check expects a Git checkout. The position check chooses real menu entries for one player at every position present on the roster. It sets the first rating, adds the second, checks rejection of a duplicate and verifies both after a save and reload. Positions absent from the team are reported separately.

To exercise compatibility with the actual earlier reader, build the game at 58e1446e in a separate directory and point `previous` to that executable. Keep the candidate and the generated world from the first check. The compatibility command starts each executable in turn using a disposable library. It writes a standard career with the older game, opens and saves it in the new game, then checks the two priorities and rest setting in the old game. The older reader must refuse a separate open career.

```sh
python3 tools/gen2-career-smoke.py "$player" --world "$world" --legacy-binary "$previous"
```

Open [the local game](http://127.0.0.1:7714/) while the server is running. Open careers write AFMWORLD version 3. Older clients should refuse those files. Standard worlds continue to write version 2. Keep the review home separate. To go back to standard development, start a separate career with the switch off.

| Evidence | Current implementation checkpoint |
|---|---|
| Rust engine, game and test targets | The first check mixed two revisions and reported three missing fields. A fresh check passed. The current source and its game tests passed the compiler check in the development checkout and in a separate copy of the older AFM tree. |
| Setup and training screens | Both syntax checks and the [template smoke test](../../../tools/gen2-ui-smoke.mjs) passed. The test checks the save warning, replacing either priority while keeping the other, the shared time explanation, combined film minutes and staff permissions. It runs without a browser. |
| Learning module | **20 passed, 0 failed** with the [production source](../../../crates/afm-engine/src/open_learning.rs) and AFM's real rating storage. The standalone run used the starter manifest, substituting the production module source. This repeats the common suite and adds no new cases to the historical count. |
| Computer teams | [Five matched copies](injury-check.md#computer-teams-on-one-monday) covered 870 players on 330 college teams. Only the intended ratings differed. Staff selected the drill in each case. The controlled comparisons measure raw rating differences. |
| Pro career | The current executable passed the generated 75-player NFL roster check. It wrote a version 3 career from a standard version 2 input, retained EDGE 37’s plan through reload and blocked an edit to another team’s EDGE 112. The engine separately passed [two three-week absences, two returns and 12 duplicate Monday calls](injury-check.md#two-absences-and-two-returns-on-an-nfl-roster). |
| College career | A seed 7 career with 88 roster slots passed the [command and weekly replay test](../../../crates/afm-game/src/open_development_tests.rs). On 9 February the calendar gave EDGE 129680 zero field minutes and 15 minutes of film. Restoring the earlier save and advancing again reproduced the result. A computer player trained. The standard copy had no open learning records. In a separate full year, all 12 controlled sessions matched the preceding build. Both the installed and corrected games restored all 82 team work records after the year changed to 2027. A [separate four-week roster check](injury-check.md#two-priorities-across-one-college-roster) verified 392 completed work reports for all 98 players at fall practice. A repeat matched all 392 player-weeks. [Four temporary preparation penalties](injury-check.md#why-four-completed-pairs-showed-a-loss) explain the difference between 369 raw gains on both priorities and 373 after removing the temporary deductions on copies. |
| Desktop and compatibility | The first build passed 17 of 18 checks because its timestamp was missing. The first optimized build and the current build passed all 18. The current build also passed the full-period preview for a first manual priority, all 14 menus, the combined film work log and rejection of an unknown file version. The [desktop test](../../../tools/gen2-career-smoke.py) confirmed the saved build timestamp, weekly replay and both file versions. All 14 positions on the generated roster accepted two offered priorities, blocked duplicates and kept both after reload. Removing the first EDGE priority retained the second and the injury plan. The earlier game at 58e1446e wrote a v2 career and reopened the new build’s v2 copy with both assignments and one rest day intact. It correctly refused the separate version 3 career. |
| Engine tests | **163 distinct checks passed** in the corrected engine’s focused binary. The first 97 comprised nine integration checks, 20 learning checks, training (16), growth from reps (16), speed and size (1), development (16) and progression (19). Another 66 covered the practice budget, game clock, calendars and season schedules. Both controlled runs reproduced all 168 rows. See the [compilation limitation, all positions and repeated injuries](injury-check.md). The 20 common tests count only once. |
| Playable build | WebKit at 1440 × 900 completed all six setup steps on a private copy of the demo and verified the automatic save. Using the actual training screens, a coach set two priorities on both a receiver and an EDGE, chose different injury plans and saved. Removing route running left release with the full 30 minutes. Loading the manual save restored both pairs and both plans. These are planned minutes. A second setup left the standard default enabled, concealed the open injury controls and wrote a v2 career. A third setup replaced each EDGE priority separately, then cleared both without losing his injury plan. After loading, LS Rhett Stanton still had 15 minutes each of long snapping and play recognition. The installed launcher used the isolated demo library. Reopening the game and the separate injury examples kept existing files intact. |

The first injury run completed all 16,128 pairs, then failed its separate results control. The standard FBS receiver's separation read did not change his rating. The second run kept this case and added a calibrated NFL EDGE. The new control moved, the open copy retained the evidence with no extra payment and every injury row matched the first run. [Read the transcript](injury-check.txt) or [compare all rows](injury-check.csv).

**Keep test worlds separate by AFM revision.** Build a fresh world when testing the adaptation to the older 93159189 source. The packaged demo contains a newer rules entry, `HsFalseReport`, which that source cannot read even though both builds label the standard world version 2. Passing a world between these two revisions fails during the initial read, before career setup. Use a separate empty test directory for each revision. Never reuse the same directory for the two different source versions. The current 30-file adaptation to 93159189 compiled and passed all five selected game checks with its own seed 7 world. The NFL test retained both priorities on a 75-player roster, reopened the version 3 career and rejected an edit to another team. The college test on that source had 78 roster slots, compared with 88 on the newer revision. Both tests read back the scheduled zero field minutes and 15 film minutes for their own EDGE. The separate sixth check ran through both absences, both returns and the change to 2027 on the older source. The two sources agreed on the work completed every Monday. Saving and loading preserved all 88 reports on the older source and all 82 on the packaged game. The two tests used different players in their own generated worlds.

Run the longer clock check separately. Setting `AFM_GEN2_TEST_DIR` to an empty test directory before the two career runs reuses the same generated input. The test writes to fresh temporary game homes.

```sh
cargo test --locked -p afm-game --lib open_development_full_year_and_two_returns -- --ignored --nocapture --test-threads=1
```

### Original build proposal and prototype evidence

The following records the original plan and the pre-integration evidence. Start with the patch and checks above for the current branch.

## What is ready to run

[Seven training plans](first-change/training-time.md) · [16 injury patterns and all positions](first-change/stretches.md) · [One-week outcomes and exceptions](first-change/evidence.md) · [Test transcript](first-change/test-output.txt) · [All 384 paired results](first-change/paired-results.csv)

From the repository root on the decision-log branch, run

```sh
cargo test --locked --manifest-path docs/design/gen-2/first-change/Cargo.toml
```

**20 standalone tests** cover the pricing and spending rules, 68 attributes, 14 example pairs and a per-player weekly marker. Leave the harness, manifest and lockfile here when moving the module.

**32 distinct tests through 24 December.** The 20 common module tests, eight engine tests, one [duration test](first-change/injury_spells.rs) and three [training-time tests](first-change/training_time.rs) passed on the pinned engine. The third training-time test was added and run separately. The updated module also reproduced the original 69,632 duration rows. [Inspect the latest output](first-change/time-output.txt) or [reproduce the comparison](first-change/training-time.md#reproduce-the-comparison).

**Original 25 tests including the engine fixture** ran against AFM [68252ad5](https://github.com/cnbville/AFM/commit/68252ad559936ad1de7591ae4f00de994468a6d6) on 23 December. This count includes the same 17 tests plus eight [calendar and replay tests](first-change/engine_week.rs). To reproduce in an isolated worktree containing this kit, run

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

## Field and film attendance

**Problem reproduced in the starter.** In the 7 September example, a backup corner had zero field minutes and 30 eligible film minutes after injury. Applying the first priority's minutes to both, as suggested by the existing focus input in `training/seat.rs::week`, gave play recognition either 0 or 0.0270 depending on order. This was an experiment with the starter's math. It does not measure a gain in a shipped career.

**Module change.** Reserve half the shared budget per distinct priority, then multiply each half by that priority's own attendance. Check that the task was verified. The [fixture](first-change/engine_week.rs) now uses the player's restricted practice schedule, including `pulled_week` for grades, and excludes personal work from staff time. A stale drill record cannot override a field restriction.

| Generated backup CB, both ratings start at 55 | Man coverage gain | Play recognition gain |
|---|---:|---:|
| Full week | +0.0270 | +0.0270 |
| Injury, film allowed | 0 | +0.0270 |
| Held off the field for grades | 0 | +0.0270 |
| Two field rest days | +0.0070 | +0.0270 |
| Absent from all staff work | 0 | 0 |

All five comparisons matched when the priority order was reversed. Removing the film evidence also removed that gain in every case. The results describe one schedule and one generated corner. D12 below covers an explicit change of plan.

## Reassigning practice time during injury

**D12 · Owner decision, 23 December.** A coach can change the plan before practice. An EDGE who cannot drill his rush because of a leg injury can spend some of that time reading film and some training his upper body. Both can improve in the same week. A restriction by itself awards nothing.

| Sample EDGE plan | Field rush | Play recognition on film | Extra upper-body work | Unused |
|---|---:|---:|---:|---:|
| Original 30-minute focus allocation | 15 | 15 | 0 | 0 |
| Injured, no change to the plan | 0 | 15 | 0 | 15 |
| Injured, coach revises the plan | 0 | 20 | 10 | 0 |

**Prototype assumptions.** The split is an example. Protect recovery first. Limit the change to the smaller of the missed focus minutes and the time actually available after all commitments. Apply staff capacity and the player's in-game restrictions to each activity. Verify what was completed. If the injury location is unknown, withhold additional lifting. A diagnosis alone never grants training permission.

Use `FocusHistory::settle_reassigned` in place of the ordinary settlement for that Monday. `InjuryWindow` describes available time and permissions. `Reassignment` describes completed replacements. Price film once together with normal film. The physical model must return the selected rating after the amended workout, including normal lifting once. Preserve all unrelated ratings. Reject overspending, missing evidence, training the restricted area and replays. A failed projection leaves both the ratings and the week's marker unchanged.

**Original single-player comparison.** The [fixture](first-change/engine_week.rs) used one generated college EDGE, the week of 7 September 2026 and 128 matched random keys per scenario. It kept the recovery periods, fit the new sessions inside a practice day, checked the schedule rules and measured additional load. Both alternatives used AFM's existing work absorption, practice shares and physical growth function. The injury, clearance, spare staff capacity and completed drill evidence were supplied by the test.

Play recognition went from 55 to **55.0270** with ordinary film and **55.0360** with the revised plan. Against the same injured schedule without the extra lifting, mean upper-body strength rose an additional **0.00660** in the knee example. With a shoulder restriction and permission to train the legs, mean lower-body strength rose an additional **0.00716**. Each difference was positive in 128 of 128 matched comparisons. The other 66 ratings stayed unchanged in the isolated projections, including speed and finesse rush. These are repeated draws for one player, not a population estimate or a guaranteed gain.

**Wider comparison.** On 64 additional generated players, the same change improved strength relative to the original plan for 54 with the knee restriction and 57 with the shoulder restriction. Both groups had one tie. The mean advantage was approximately 0.0025 rating points. [Inspect the player-level results and losses](first-change/evidence.md).

**Duration and recurrence.** [2,176 generated players, 16 schedules, two restrictions](first-change/stretches.md) showed that a coaching change can help across multiple absences. For 512 EDGEs the mean upper strength advantage by February was +0.0144 after one eight-week knee restriction, +0.0142 after two four-week stretches and +0.0143 after four two-week stretches. In the single eight-week case the revised plan added 0.0720 play recognition. Both injured plans missed 0.2161 finesse rush compared with healthy practice. Use the actual weekly calendar. Never allocate a lump sum based on projected time out.

**Build check for D12.** Verify that an EDGE resumes his field drill for the two healthy weeks between two four-week absences. On the second absence keep his accumulated work and most recent paid Monday. Reject a replay after save and reload. Include a summer control where no missed drill is available to replace. Show activity time separately from the expected rating effect. Under the current position weights QB, WR, CB, S, K and P received no weekly strength change from additional lifting. Check the target's eligibility before offering a benefit. Preserve the existing physical rules pending a separate decision.

**Trial for completed replacement work.** [The seven-plan comparison](first-change/training-time.md) suggests 15 extra film minutes and 15 extra minutes of lifting when both fit. At the same 15 minutes of film, tripling the lift time bought only 0.0126 additional upper strength points for an average EDGE over eight weeks. This is a proposed starting choice for a seeded demonstration. No multiplier or mandatory plan is approved.

**Integration order.** Use the existing restricted week as the starting point. Keep the 15-minute example above as a fallback. For a larger plan, compute `ReleasedPractice::from_day` from the original day's duration, the restricted duration including recovery and the actual field time removed. This limit already includes the lost priority. Check the revised practice against the schedule, staff, clearance and completion records. Call `settle_rescheduled` with that single budget. Cap film at the lost priority. The strength model uses the edited day's actual work and replaces the normal physical write for that target once. Stage the player and its calendar before settlement. Commit load, ratings, physical limits, weekly marker and calendar shares together only after success.

**Reload check.** The player-level test survived ten weekly MessagePack reloads across a four-week restriction, two healthy weeks and a second four-week restriction. The drill advanced only in the two healthy weeks. The prototype rejected all ten duplicate payments and four stale payments. Repeat this in an actual career with both human and CPU practice plans.

**Integration detail.** This version maps `Strength` and balance to the strength family, while `LowerBody` falls through to technique. Applying a family-wide increase could reward the wrong tasks. The fixture projects the weight-room share on a temporary player and keeps just the requested physical rating. For the build, supply an attribute-specific share at the existing physical write, preserve its normal ceilings and random draws, and account for load once. The full injury calendar, staff allocation, CPU decision and career save path still need integration.

**Next integration risk** — Supply real evidence per priority. Check the user and CPU paths against the same underlying assignments, including a player without a manually selected focus.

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
2. For the first WR demonstration use `b[Family::Technique as usize]` from that call. Price the single pool via `focus_budget(week_share, 1.0)`. Each `FocusPoint` carries its own eligible minutes divided by `development::USUAL_FOCUS_MINUTES` (30), capped at one. Use the restricted field or film schedule for that point. Use the same calendar basis throughout the year for each player, including the kicking calendar for specialists. Cross-family work shares that one pool. Never sum weekly family shares. The provisional 2.70084911 units apply to **one full neutral year of focused work across the player**. This borrows a scale from the [paired experiment](offense.md). That experiment did not calibrate an annual career rate.
3. Pair each distinct plan rating with its own attendance in `FocusWeek` and supply the verified drills. Two priorities reserve half each. Missing a session yields zero unless the coach schedules and the player completes a permitted replacement under D12. An ordinary observed rep instead uses `Lessons::record` once for all distinct tasks. Never give the same minutes to both. Use the residual `remaining()` for the final share when splitting a period. Skip the legacy focus multiplier, second focus cost, positional blanket and automatic catch-up. If only family totals exist, report the gap. A whole technique period cannot prove a jam.
4. Persist one `FocusHistory` per open-career player alongside underlying ratings. Keep it through transfers and training resets. Feed one complete `FocusWeek` with its original Monday. Use `preview` for the unedited plan. For an injury reassignment stage the revised plan and its physical projection together as described under D12. Stage `cover` on a copy of `Train` and commit it only when `settle` succeeds. A missed session closes at zero. A duplicate reports `AlreadySettled` and an older input reports `OutOfOrder`. Deliver deferred weeks in calendar order. Retain the normal season bookkeeping. Ordinary reps still require separate event identity. Never interpret old family balances as current focus.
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
