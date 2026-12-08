# The value tables, measured again

Each night the engine changed, the Value check workflow measures the value tables again at every level whose games changed (lane VM3, `docs/design/value-model.md`, topic 7) and lands them on main for the next app build. This page is its log, newest first: which levels were measured again, on which engine, and what moved past its noise since the last tables. The tables are in `crates/afm-engine/data/value/` (`measured.csv` says which engine each level is on); how they are read is `docs/value-tables.md`. Nothing in the world reads them yet (step 2), and no screen shows them (topic 8).

## 2026-12-07: Every level measured (lane VM1)

On engine `0356a57`, GitHub run 47856594055: FBS 1,200,000 games, FCS 1,000,000, the NFL 1,000,000 and high school 640,000, with the second tests on new games. The first tables, so nothing moved; what they found is `docs/value-tables.md`. The nightly run (lane VM3, 2026-12-08) takes these as each level's last tables: main at `0cef59f` plays the measure's games the same, since nothing the games read changed between them (only the world, the screens and the tools).
