# Value tables: how it works today

Checked against main at 0cef59f on 2026-12-08 (value model lane VM3, "Build value model lane VM3"), with the nightly run added over it. The Attributes tab's worth and the engine's reads (value model step 6) checked over main 19b7e19 on 2026-12-13, before they merged.

The value tables say what every input the engine reads is worth, in team points a game, for each of the 24 starting jobs at each level (high school, FCS, FBS, the NFL), and what each job's typical starter is worth above the next man up. They are measured on the match engine (lane VM1, `docs/value-tables.md`) and set against real football (lane VM2, `docs/value-vs-real.md`). Nothing in the world reads them yet (step 2). The player page's Attributes tab shows them (step 6, below): words for everyone, exact numbers only under the sandbox's truth switch.

Paths are relative to `crates/afm-engine/src/` unless they start with `crates/`, `tools/`, `docs/` or `.github/`.

## Quick answers

- Where are the tables? `crates/afm-engine/data/value/`: `inputs.csv` (each input's worth by job), `men.csv` (each job above the next man up, and at the NFL above the man past the 53), `systems.csv` and `men_systems.csv` (a system's own numbers where it plays differently past its noise), `crafts.csv` (flaws and tools), `second.csv` (the pairs and rooms played again on new games), `engine_reads.csv` (how often the engine read each rating for a position and how often 10 more points changed how his snap played out, step 6), `spreads.csv` (how far apart the starters are, lane VM2) and `measured.csv` (which engine each level is on).
- Which engine are the tables from? Each level's own: `measured.csv` names the engine commit, the date, the games, the seeds and the GitHub run for each level, and every table's first line says the same (`tools/value/nightly.py`, `tables_head`).
- How are they measured? Team 0 of each level's test league is the typical team; every input of its 24 watched men moves a little at random in every game, each game with its twin with every move flipped; the twins' differences give each input's worth (`crates/afm-tools/src/fit/worth.rs`, `moved_team`, `play_pairs`). The games are split over GitHub machines that keep only their sums (`crates/afm-tools/src/fit/tables.rs`, `shard`), one job a level adds and reads them (`read`), the pairs that pass are played again (`second`) and the tables are written (`assemble`; the Value check workflow, `.github/workflows/value-check.yml`).
- How many games? FBS 1,200,000, FCS 1,000,000, the NFL 1,000,000, high school 640,000, on seed 151 (the NFL 161); the second tests on the seed plus 500 (`tools/value/nightly.py`, `GAMES`, `SEED`, `SECOND`).
- How sure are they? Every job above the next man up to ±0.1 points a game and a rating's 10 points to ±0.02 (Cain, 2026-12-07; `crates/afm-tools/src/fit/worth.rs`, `MAN_TARGET`, `MOVE_TARGET`). The nightly's check says which reading misses and by how much (`tools/value/nightly.py`, `check`).
- When are they measured again? Each night at 04:23 UTC, when code the measure reads changed since the last night's check, and then only at the levels whose games or measure changed (the Value check workflow's `changed` and `prints` jobs).
- How does the night know a level changed? It plays the measure's first 4,000 games at the level, as the machines do, and prints them bit for bit with the setup (every watched man's numbers, the men who would play instead, the measure's own code) (`crates/afm-tools/src/fit/tables.rs`, `prints`); it prints the flaws' and tools' situations' file (`situations`); a level whose prints differ from `measured.csv`'s is measured again (`tools/value/nightly.py`, `changed`). Same prints, same tables.
- Can a change slip past the prints? Only one that alters fewer than about one game in 4,000 of the measure's, which moves no table past about a thousandth of a point a game (`PRINT_GAMES`).
- What lands, and how? The new levels' tables merged into the others row by row (`tools/value/nightly.py`, `merge`), `spreads.csv` written again (`fit_check worth-spread`), checked (`check`), and pushed to main as a commit of their own by the `land` job, for the next app build. Nothing lands from a branch, from a run at less than the full games, when a level failed, when a reading is more than 1.5 times less sure than agreed (`GROSS`) or when something else wrote the tables on main since the commit measured.
- Where do I see what moved? `docs/value-tables-log.md`, newest first: the jobs before and after, the inputs that moved past 4 of their noise (with how many luck alone would give), the pairs that now hold or no longer do and the flaws and tools that moved (`tools/value/nightly.py`, `changes`). The run's page on GitHub shows the same.
- How does a lane meant to make a skill pay measure it before it merges? Run Value check by hand on its branch (levels `changed`, or a list; `scale` below 1 for a cheaper look; `watch` names rows to show whatever they did): the run measures the levels the branch changed against main's tables and its page shows what moved. Nothing lands from a branch.
- How much does a night cost? Nothing when no code the measure reads changed; about 45 minutes of two machines to build and print when code changed and no level did; one VM1-sized run for the levels that changed (about 2¾ hours on up to 14 machines at once for all four).

## On the Attributes tab (step 6)

`attr_view` carries a `worth` block for the player (`crates/afm-game/src/lane_ratings/attrs/worth.rs`, `view`; agreed by Cain 2026-12-13, `docs/design/value-model.md`, "Step 6").

- Which table: your own level's where you have a team (a small college reads the FCS table), else his; which job: the one his listed spot plays (`role_of_spot`), with a menu of his position's jobs; which systems: your program's or club's installed offense, or front and coverage, with a menu that also offers every system pooled (`Pick`, `seat`). A high school seat has no installed systems and reads them pooled.
- A skill's worth at the job: the table's slope, moved by the picked system's own slope where it has one, and its bend about the typical starter's number, `slope × d + bend × d²` with d his number less the starter's, the square run straight past the measure's 20-point reach (`curve`, `bend_over`, as `fit::worth::bend_over`). Ten more points is `curve(x + 10) − curve(x)` (`ten_at`).
- The coordinator's word for a skill: its 10 points at the typical starter against the job's most valuable skill in play: "A lot" at 40% or more, "Some" at 12%, "Little" below that or inside two noises of nothing (`LOT`, `SOME`, `SURE`; proposed, not confirmed). The word is the job's, not the man's, so it shows without the truth switch.
- Why: the engine's use of the skill at his position (`lane_help::job_line`, the roles on the name's hover) and the engine's record from `engine_reads.csv`: the share of his snaps it read the skill and the share on which 10 more points changed something in how the snap played out, a yard, a step or who made the tackle, as the probe counts it (`game/reads.rs`, `probe`; `read_line`).
- His whole worth: the typical starter's worth above a typical backup at the job (`men.csv`, `worth_above_backup`, with the picked systems' shifts from `men_systems.csv`) plus each rating's and his body's `curve` at his number. Without the truth switch it is a word read off the same read that judges his bars (a skill nobody has seen counts as the typical starter's): against the typical starter's worth, 1.35 "Well above a typical starter", 1.1 "Above", 0.9 "About", 0.5 "Short of", 0 "About a typical backup", below that "Below a typical backup" (`MAN_WORDS`; proposed, not confirmed). With it, his true ratings and body give the number, each system's number shows in its menu, and the body's line gives 10 more pounds, an inch taller and an inch more arm.
- Compare: the second player at the first man's job. Without the truth switch, which of them gives more and a word for how much on your reads ("A lot" at a quarter of the typical starter's worth, "Some" at 8%, `GAP_LOT`, `GAP_SOME`); with it, the net in points and each skill's share on its row.
- Exact numbers only with the truth switch: the game sends them only while `World::truth_on()` is true, and the page shows them in `.tr-only` and the words in `.tr-hide` (`app/ui/screens/attrs.js`, `attrWorthCell`, `attrWorthCard`).
- The engine's reads: `fit_check worth-engine-reads <level> [games] [seed] [out]` (with `--features engine-reads`) plays the tape check's games (`world/scouting/film/cue_check.rs`, `table`, with its probe) and writes, for every position and rating the engine read for him, his snaps, the share read and the share 10 more points changed (`crates/afm-tools/src/fit/tables.rs`, `engine_reads`, 96 games a level, `ENGINE_READS_GAMES`). The nightly's `worth-situations` writes it beside the situations, and the `tables` job lands the levels measured again with the tables.

## The nightly run, job by job

- `changed`: on the schedule, the last nightly that finished green on main against today's main: a run goes on only when `crates/`, `data/`, `tools/value/`, the Cargo files or the workflow changed, the tables themselves left out.
- `build`, `build-reads`: the tool twice, plain for the games and with the `engine-reads` feature for the situations (the feature only records; results don't change).
- `prints`: at every level, `fit_check worth-situations <level> 4000 <seed>` (with the engine's reads, `engine_reads.csv`) and `fit_check worth-prints <level> 4000 <seed>`, then `nightly.py changed`: which levels to measure, with why, on the run's page; its situations are the read's too.
- `plan`: the machines for the levels to measure (`nightly.py plan`): FBS 5, FCS 4, the NFL 4, high school 3, then 6 a level for the second tests.
- `shard`, `read`, `second`: lane VM1's, at most 14 machines at once so other workflows keep room.
- `tables`: the levels' tables (`worth-tables`) and their engine reads from the situations, merged into the old ones with `measured.csv` (`nightly.py merge`), the starters' spread (`worth-spread`), the log's entry (`nightly.py changes`) and the check (`nightly.py check`, strict when the tables will land).
- `land`: on main, on the schedule or by hand with `land`: the tables and the log committed to main (`Value tables measured again: ... [skip ci]`), pushed with the job's own token, which starts no other workflow.

## Where the knobs are

- `crates/afm-tools/src/fit/tables.rs`: `PRINT_GAMES` (the prints' games a level), `MEASURE_SOURCES` (the measure's own code in the setup print).
- `crates/afm-tools/src/fit/worth.rs`: `MAN_TARGET`, `MOVE_TARGET` (how sure a table must be), `RATING`, `HEIGHT`, `WEIGHT`, `ARM`, `TEND`, `CHEM`, `TRAIT`, `LINK_P`, `CRAFT_ON` (how far a game moves each input).

The nightly's own sizes are in its script and workflow: the full tables' games, machines and seeds (`GAMES`, `SHARDS`, `SEED`, `SECOND`), the miss that keeps the tables off main (`GROSS`, 1.5 times the target) and what the log calls moved (`JOB_BAR` 3 and `INPUT_BAR` 4 of the noise) in `tools/value/nightly.py`; the schedule (04:23 UTC) and the machines at once (14) in `.github/workflows/value-check.yml`.

## Related pages

- [match-engine.md](match-engine.md): the engine the tables are measured on.
- [ratings.md](ratings.md): the ratings and how a position's overall weighs them.
- [flaws-and-tools.md](flaws-and-tools.md): the flaws and tools the tables price through their owner ratings.
