# Open development (Gen 2): how it works today

Written with the lane that built it, over main at 2762c1886 on 2026-12-24.

Cain's Gen 2 player development. A choice at the start of a career, off by default. Cain's growth decisions of 2026-12-24 (what a year teaches, why two players grow apart), the design and its evidence: `docs/design/gen-2-decisions.md` and `docs/design/gen-2/`. Everything a standard career does is on [development.md](development.md), [progression.md](progression.md) and [training.md](training.md).

## Quick answers

- How do I turn it on? In New career, on Your coaching style: Player development, Open development. It holds for every team in that career and can't be changed later (`app/ui/pregame.js`; `crates/afm-game/src/setup.rs`, `development_choice`, `development_at_start`).
- Can an old save use it? No. A save keeps the rule it was started with; a career without the field is a standard one (`world/seat.rs`, `Career.open_development`, `World::open_development`).
- Which worlds can start one? Any world with weekly practice. A trial world built with the yearly step says no (`crates/afm-game/src/setup.rs`, `development_choice`).
- Which skills are open? 56: every rating that isn't physical, without Arm Strength, Kick Power and Punt Power (`open_learning.rs`, `teachable`).
- Do those skills have a ceiling? No personal one. The only bound is the scale's own, and each point costs more work from 60 up (`open_learning.rs`, `cost`, `RATING_BOUND`).
- What about the body? The 9 physical ratings and the 3 powers keep the body model: ceilings, the weight room, body projects and age (`development.rs`, `develop_season`; `training/instruction.rs`, `physical_focus`).
- What makes a skill grow? Three things, every Monday: everyday work, his focus and the snaps he plays. Then two things set how fast: his coaches and his own hours. No dice (`training/instruction.rs`, `apply`, `skill_week`; `training/mod.rs`, `reps_land`).
- What does everyday work teach? Practice, meetings and film teach every skill his position uses, 4.75 points of work a year for a typical college man of 19 (`open_learning.rs`, `EVERYDAY_YEAR`).
- What does a focus add? One period of 30 minutes a week, 4.9 points of work a year on one skill; two share it. It takes a skill from 45 to about 70 in four college years, two at once each to about 62 (`open_learning.rs`, `FOCUS_YEAR`, `FOCUS_MINUTES`).
- What fades? Every skill his position uses loses 2.5 points of work a year, worked on or not. A hurt man keeps the meetings and film; a man on a mission or in the service has nothing against it (`open_learning.rs`, `FADE_YEAR`; `training/instruction.rs`, `classroom`; `training/week.rs`, `Stage::Away`).
- Does age matter? Full speed through 19, then a little slower every year, half speed from 30, so a pro is about flat by his eighth year. High schools teach at 82% of a college's pace, the pros at 77% (`open_learning.rs`, `pace`).
- Do his coaches matter? The best staffs of a level teach 20% more than its typical one, the worst 20% less (`open_learning.rs`, `teaching`).
- Do his snaps matter? Yes: a starter learns about a quarter more from everyday work than a man who never plays (`development.rs`, `GrowthCtx::snaps`; `training/mod.rs`, `reps_land`).
- What are his own hours? The film at night and the work after practice, in hours a week, on his Development tab with the reasons. They replace the work ethic number in what he learns: twice the typical hours teach 41% more, half of them 29% less, about 20% between two typical players (`training/hours.rs`, `worth`).
- What moves his own hours? His drive, his job, the man pushing him or ahead of him, his home, his mood, his contract, another sport, your talks and the extra sessions in his plan (`training/hours.rs`, `Cause`, `read`; `training/seat.rs`, `own_hours`).
- Does a slump come back? Yes: what it took from these skills returns over the next year, a little every Monday, whatever he works on (`open_learning.rs`, `Slump`; `player.rs`, `Player.slump`).
- What else takes from them? Age, injuries, an old position's skills and poor teaching take the same points as in a standard career (`development.rs`, "Ageing", "Old skills fade", "Teaching that costs ability").
- What doesn't touch them any more? The yearly growth, veteran learning, spring steps, bowl practices and growth from results (`development.rs`, `lesson`, `extra_practices`, `spring_jump`; `training/mod.rs`, `deferred`; `results/mod.rs`, `apply_in`).
- Do other teams play by it? Yes. Each of their players gets one drill a week, picked by what his position needs and where he is low, never by a hidden ceiling (`training/instruction.rs`, `staff_drill`; `training/week.rs`).
- Can the old game open such a save? No. It is written as format 3, and an older game says the file is newer (`save.rs`, `OPEN_FORMAT_VERSION`). Standard careers and worlds stay format 2.

## The week

- Each Monday is paid once: the career keeps the last Monday paid and each player his own (`world/seat.rs`, `Career.last_instruction`; `player.rs`, `Player.learning`; `open_learning.rs`, `FocusHistory`).
- Work is counted in points: one buys a rating point up to 60, less above it, and fading takes work, not rating points, so a star's last points are the slowest to go (`open_learning.rs`, `cost`, `everyday`).
- Motor, Toughness, Competitiveness and Physicality move at 40% of that, up and down (`open_learning.rs`, `moves`).
- A year no calendar plays (a forecast, a class built without weeks) lands its whole teaching and fading at once (`training/instruction.rs`, `usual_work`; `development.rs`, `develop_season`; `training/mod.rs`, `close_year`).
- A field skill needs a period on the schedule that teaches it: individual work, young players' work, one on ones, ball security, kicking stations or routes on air. A mental skill uses film (`training/instruction.rs`, `Instruction::point`).
- What he attended is what he is paid. Out hurt: no field minutes, film still counts. Away: nothing (`training/instruction.rs`, `Instruction::restricted`).
- With one physical priority and one skill, each keeps its half; the order doesn't matter (`training/instruction.rs`, `physical_focus`, `field_minutes`).
- What he did last week is shown as minutes, never as points (`world/seat.rs`, `Career.open_sessions`; `training/instruction.rs`, `Receipt`; `app/ui/screens/training.js`).

## His own hours

- The typical man: 3 hours a week in high school, 5 in college, 6 as a pro (`training/hours.rs`, `typical`).
- Each cause is a share, and they multiply: his drive (work ethic, a little professionalism) up to a third either way for most men; a job +10%; an even fight for it +22%, fading as the gap grows; a long line ahead of him up to -22%; mood up to 25% either way; the last year of a deal +10%, a big contract -11%; another sport in season -30%; something at home -14 to -26% the week it happens, gone after 90 days (`training/hours.rs`, `read`, `natural`, `homes`).
- Your talks: a yes to "more work on your own" adds a third (half for a man who owns it, an eighth for one who goes through the motions); a challenge adds or costs up to a third by how he takes it. It wears off over ten weeks and never goes past half more (`world/folk/persona/asks.rs`, `own_work`; `world/folk/talks.rs`, `CHALLENGE_WORK`; `training/seat.rs`, `URGE_DAYS`, `URGE_MOST`). See [live-talks.md](live-talks.md), "His own hours".
- Extra film and extra technique in his plan count as an hour each, in the weeks he really does them (`training/seat.rs`, `own_hours`, `does_extra`).
- Every other team's players have them too, by the same causes without talks and extra sessions (`training/week.rs`, `monday`; `training/hours.rs`, `spots`).
- The Development tab shows the hours, what most do and every reason with its hours; the Players table has them as a column (`training/hours.rs`, `reasons`; `crates/afm-game/src/lane_training.rs`, `own_json`; `app/ui/screens/training.js`, `dvOwn`).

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

- `open_learning.rs`: `EVERYDAY_YEAR` 4.75, `FOCUS_YEAR` 4.9, `FADE_YEAR` 2.5, `COACHES` 0.2, `FOCUS_MINUTES` 30, `KNEE` 60, `SCALE` 32, `pace`, `teaching`, `moves`.
- `training/hours.rs`: `typical`, `natural`, `read`, `takes`, `HOME_DAYS` 90, `MOST` 3, `LEAST` 0.1.
- `training/seat.rs`: `URGE_DAYS` 70, `URGE_MOST` 0.4. `world/folk/persona/asks.rs`: `own_work`. `world/folk/talks.rs`: `CHALLENGE_WORK` 4, `CHALLENGE_MOST` 0.3.
- `training/instruction.rs`: `staff_drill` (weight 0.04, 200 a point of weight).
- The sizes behind Cain's answers (45 to about 70 in four years, 2.5 points of fading, 20% by coaches, 20% by own hours) are agreed; the rest is proposed, not confirmed.

## Checks

- `open_learning::tests`, `training::instruction::tests`, `crates/afm-game/src/open_development_tests.rs`; `tools/gen2-career-smoke.py`, `tools/gen2-injury-report.py`, `tools/gen2-ui-smoke.mjs`.
- `cargo run --release -p afm-game --bin open_check -- <world file> <standard|open> <seasons> [csv]`: the same world played on under each rule, with how good players are by level and age every January.

## Related pages

- [development.md](development.md), [progression.md](progression.md), [training.md](training.md), [injuries.md](injuries.md), [saves.md](saves.md).
