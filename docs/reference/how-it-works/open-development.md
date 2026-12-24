# Open development (Gen 2): how it works today

Written with the lane that built it, over main at 2762c1886 on 2026-12-24.

Cain's Gen 2 player development. A choice at the start of a career, off by default. Design, evidence and open questions: `docs/design/gen-2-decisions.md` and `docs/design/gen-2/`. Everything a standard career does is on [development.md](development.md), [progression.md](progression.md) and [training.md](training.md).

## Quick answers

- How do I turn it on? In New career, on Your coaching style: Player development, Open development. It holds for every team in that career and can't be changed later (`app/ui/pregame.js`; `crates/afm-game/src/setup.rs`, `development_choice`, `development_at_start`).
- Can an old save use it? No. A save keeps the rule it was started with; a career without the field is a standard one (`world/seat.rs`, `Career.open_development`, `World::open_development`).
- Which worlds can start one? Any world with weekly practice. A trial world built with the yearly step says no (`crates/afm-game/src/setup.rs`, `development_choice`).
- What grows from coaching? 56 skills: every rating that isn't physical, without Arm Strength, Kick Power and Punt Power (`open_learning.rs`, `teachable`).
- Do those skills have a ceiling? No personal one. The only bound is the scale's own, and each point costs more from 60 up (`open_learning.rs`, `advance`, `RATING_BOUND`).
- What about the body? The 9 physical ratings and the 3 powers keep the body model: ceilings, the weight room, body projects and age (`development.rs`, `develop_season`; `training/instruction.rs`, `physical_focus`).
- How much time is there? One period of 30 minutes a week a player. Two priorities get 15 minutes each (`open_learning.rs`, `FOCUS_MINUTES`; `training/instruction.rs`, `apply`).
- Does extra work after practice help? Extra film and extra technique fill a short week up to 30 minutes each; past that they add load and teach nothing. Extra lifting works the body as in a standard career (`training/instruction.rs`, `Instruction::from_week`; `training/seat.rs`, `focus_minutes`).
- What is a year of it worth? 2.7 points on one skill below 60 with every session attended, less above (`open_learning.rs`, `focus_budget`, `TRIAL_YEAR_UNITS`).
- What else raises those skills? Nothing. The yearly growth, veteran learning, spring steps, bowl practices, growth from snaps and from results leave them alone (`development.rs`, `lesson`, `extra_practices`, `spring_jump`; `training/mod.rs`, `deferred`; `results/mod.rs`, `apply_in`).
- Do they still fall? Yes: age, injuries, an old position's skills, poor teaching and slumps take the same points as in a standard career (`development.rs`, "Ageing", "Old skills fade", "Teaching that costs ability", `Ev::Slump`). A standard career grows a slump back toward the ceiling. An open one has nothing that does: 6 players in 100 a year lose 2 to 6 points on every taught skill, and only a priority wins any of it back.
- Do other teams play by it? Yes. Each of their players gets one drill a week, picked by what his position needs and where he is low, never by a hidden ceiling (`training/instruction.rs`, `staff_drill`; `training/week.rs`).
- Can the old game open such a save? No. It is written as format 3, and an older game says the file is newer (`save.rs`, `OPEN_FORMAT_VERSION`). Standard careers and worlds stay format 2.

## The week

- Each Monday is paid once: the career keeps the last Monday paid and each player his own (`world/seat.rs`, `Career.last_instruction`; `player.rs`, `Player.learning`; `open_learning.rs`, `FocusHistory`).
- A field skill needs a period on the schedule that teaches it: individual work, young players' work, one on ones, ball security, kicking stations or routes on air. A mental skill uses film (`training/instruction.rs`, `Instruction::point`).
- What he attended is what he is paid. Out hurt: no field minutes, film still counts. Away: nothing (`training/instruction.rs`, `Instruction::restricted`).
- With one physical priority and one skill, each keeps its half; the order doesn't matter (`training/instruction.rs`, `physical_focus`, `field_minutes`).
- What he did last week is shown as minutes, never as points (`world/seat.rs`, `Career.open_sessions`; `training/instruction.rs`, `Receipt`; `app/ui/screens/training.js`).

## Hurt players

- Your plan for a hurt man: keep the plan, extra film, or film and lifting for the healthy half of his body (`crates/afm-game/src/lane_training.rs`, `practice_plan`, `recovery`). Other teams use film and lifting (`training/week.rs`).
- The day must free the time: 15 minutes for film, 30 for both, inside the rule book's hours (`training/instruction.rs`, `recovery_slot`).
- A leg injury allows upper-body work, a shoulder or hand injury lower-body work. A back injury allows film. A concussion, a neck injury or an unknown injury allows neither (`training/instruction.rs`, `RecoverySlot::plan`).
- The extra lift moves only the one strength rating, and only at a position whose strength lands by the week. Quarterbacks, receivers, corners, safeties, kickers and punters get film (`training/instruction.rs`, `Makeup::additional`).

## What it changes elsewhere

- Skill projects end when the career starts, and none can be started: they only raise ceilings. Body projects stay (`progression.rs`; `crates/afm-game/src/setup.rs`, `development_at_start`).
- Lost sharpness (rust) can be won back past an old ceiling (`training/prep.rs`, `shift`, `payable_rust`).
- Drafts, recruiting and the portal still read the hidden ceilings as in a standard career (`player.rs`, `Player::potential`).

## Where the knobs are

- `open_learning.rs`: `TRIAL_YEAR_UNITS` 2.70084911, `FOCUS_MINUTES` 30, `KNEE` 60, `SCALE` 32.
- `training/instruction.rs`: `staff_drill` (weight 0.04, 200 a point of weight).

## Checks

- `open_learning::tests`, `training::instruction::tests`, `crates/afm-game/src/open_development_tests.rs`; `tools/gen2-career-smoke.py`, `tools/gen2-injury-report.py`, `tools/gen2-ui-smoke.mjs`.
- `cargo run --release -p afm-game --bin open_check -- <world file> <standard|open> <seasons> [csv]`: the same world played on under each rule, with how good players are by level and age every January.

## Related pages

- [development.md](development.md), [progression.md](progression.md), [training.md](training.md), [injuries.md](injuries.md), [saves.md](saves.md).
