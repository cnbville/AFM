# Gap test: the scouting eye and unit identity

2026-12-05, thread "Gap test: scouting eye and unit identity". Read-only: code and docs on main `8c192c3`, no world run, no engine run. Every claim is marked **code** (read in the code or the how-it-works pages), **measured** (with where) or **not measured**.

Cain's ask (2026-12-05): does AFM reward the developer's mindset? Cold nights at high schools seeing what nobody else sees, paying early to land him before others catch on, drafting for how players fit together (the Lions' receivers who all block and unlock Gibbs; Hutchinson drawing doubles so a gap tackle like McNeil and a fast edge on the other side eat), and that mindset paying off in recruiting.

## The short version

- **Finding gems mostly works, and it is mostly skill.** Ground, your own read of potential, finds and misses and the hunt are built. Gems exist because every AI staff reads a kid's upside through the services' shared read, so the services' blind spots are everyone's but yours.
- **There are too few gems.** Only 5.5% of the world's draft picks were unrated recruits (real 25.2%).
- **The things a developer really reads on a kid aren't readable before he's yours.** How fast he learns technique (his knack) and his learning aptitude only show up once he is on your roster.
- **Unit identity is missing.** The engine already has a few "the star draws help" pieces. But nothing in the world values how players fit together, and nobody has measured whether it pays on the field.

## 1. Finding: skill or luck?

What's built (**code**):
- Ground: standing with high school coaches decides who hears news first, leads come from coaches by standing, a find is a kid you offered while the world rated him low, and blooms pay you and the coach who told you. Each September 1 the misses report names up to 12 kids nobody of yours looked at who started somewhere else (`docs/reference/how-it-works/ground.md`, lane G4).
- Your own read of potential, from your own looks and your eye, judges every screen. Hints show from a 13 eye (`scouting.md`, "Potential, hints and comparisons").
- A kid who pops off another kid's tape comes with a read (`film/finds.rs`).

How the AI reads upside (**code**, `world/recruiting.rs` line 6147): `eval = 0.6 × (film + its noise) + 0.4 × (the services' projection + its noise)`, plus fit, body gifts it has seen and stars. An AI staff never reads potential with its own eye. Its eye only narrows the noise (SD 1 to 6) around the services' shared read.
- Good for you: when the services miss a late bloomer, every AI staff misses him too, and only your eye can see it. That is the cold-night edge, and it is real.
- Not real: no AI staff ever out-scouts the services on upside. Real programs with great evaluators find their own gems (Wisconsin's walk-ons, Iowa's linemen, Kansas State's junior college players). In AFM the race for a gem is against the services' clock, not against a rival's eye.

Gem supply (**measured**, realism audit item 17, `docs/trials/realism-audit-seed321.md`): 5.5% of picks were unrated recruits (real 25.2%), 47% three-stars (35.9%), 72% of five-stars drafted (63%). The services rate nearly everyone who signs. Agreed by Cain on 2026-11-24 with the audit; still waiting for its lane.

Late bloomers (**measured**, class sim without the world's weekly growth, `afm/late-bloom/findings.md`, 2026-11-14): of natural DBs with man coverage under 45 on senior film, almost none reach 80 in college, and only about 2,300 of 42,000 reach any college, because film under 45 gets few offers.

What a scout can't see yet (**code**):
- The technique knack is the biggest hidden development trait (one in five has it; it decides how fast coaching closes his room, `progression.md`). On a recruit no hint or look reads it. Its clues show only on your own player's Development tab, after he is yours (`progression.rs`, `clues`). The file's hints read coachability, work ethic, love of the game, growth and frame (`scouting/file.rs`, `hints`), never the knack.
- Learning aptitude (built 2026-12-04) shows only through grades and test scores. No look or hint names it.
- Your June camp gives "a day of coaching", but the camp look reads ratings and times only, not how fast he picked up what he was taught (`scouting/dept.rs`, camps). At real camps that is the thing coaches go to see.

## 2. Paying early: does acting first pay?

What's built (**code**): a recruit holding your offer commits on the spot once you lead his race by his bar; the first school to offer adds +0.02 to the relationship (later early offers +0.01), against a recruit's plain feel for a school of SD 0.07; every NIL dollar is your call; a find credits you as the finder; a hunt gives your head coach's time 1.8 and holds a scholarship. A commit who blooms is read again at each signing stage and can flip.

Gaps:
- **The first believer's edge is small and the same for everyone** (**code**). +0.02 whatever the kid's loyalty, and whatever the gap before the big schools came. Real under-recruited kids who blow up split both ways, and their loyalty and how long you were alone with him decide it.
- **Nobody measures whether finding pays** (**not measured**). No tool counts finds a program makes, what share bloom, what a find cost against a four-star, or how much of a class a finder program gets from below the star line. So we can't say if the developer's road beats the buyer's road in AFM.

## 3. Traits the world underrates

Everyone values a player by his position's overall: the services (film is his season's play or his overall, `film_raw`), AI college staffs (above), NFL boards (overall at his pro spot plus youth × potential, Links, fit and role, `draft.md`).

The blocking receiver (**code**):
- A receiver's overall has no Run Blocking. Blocking in Space is 0.4 of about 27 weight points (`positions.rs`, WR profile).
- The engine's stalk block reads his Run Blocking at 0.45 of his block power (`match-engine.md`, "Line blocking (run)", receivers' stalk blocks).
- So the engine plays a blocking receiver, and the whole market can't see him. That is the Lions' edge in principle, but it is an accident:
  - The fit table has no receiver Run Blocking row, and receiver Blocking in Space reads about 0 (`data/fit_values.csv`). AI boards and recruiting read that table.
  - The play caller's roster lean never reads a receiver on run calls (`data/roster_values.csv`, every `run:` row).
  - `ab_check` has no receiver Run Blocking arm, so its worth is **not measured**.
  - GAPS.md already says the world's receivers block corners too well (Run Blocking 45 against the test league's 30), worth about 0.47 yards a carry at FBS. So the size may also be wrong.

The wider question (**not measured**): no table compares what each rating is worth in the engine with its weight in the overall. That table is the list of what the world underrates, the moneyball list.

## 4. Unit synergy in the engine

What's built (**code**, `game/calling.rs`, the weekly plan; `game/scrimmage.rs`):
- Help on the best rusher: each staff's plan names the other team's best rusher when its film read puts him 3+ points over its blockers (`HELP_GAP`). A spare lineman slides to him, or a back or tight end chips him, and the helper stays on him rather than help a teammate who is winning. So his partners see more single blocks. That is the Hutchinson effect in principle.
- A bracket on the best receiver when no corner can match him, the weakest corner attacked, a spy on a running quarterback.
- Receivers' stalk blocks on runs read Run Blocking.

Gaps:
- **Nobody has measured whether a star rusher lifts his partners** (**not measured**). No `ab_check` arm reads a teammate's pressures, and no tally counts double teams. Real: Hutchinson saw a double team on 30% of his rushes as a rookie in 2022, tied with Myles Garrett for the most among edges (ESPN), and still ranked among the pressure leaders.
- **Run-game doubles never follow the player** (**code**). Combos are fixed by the play (two on inside zone, zone read, duo and draw; one on outside zone, power, counter and iso; `run_blocking`). A dominant nose or 3-technique never draws an extra double on runs, so he can't free his linebackers the way a Vita Vea does.
- **Help is one man and pass plays only** (**code**). `help_on` names one rusher. A great interior rusher next to a great edge doesn't change who the protection slides to. Section 12's topic 9 (protection set before the snap, lane GP5) is the natural home.
- **A defensive line has no chemistry** (**code**). A stunt's pickup reads the offensive line's chemistry; the two rushers running the game have none (`stunt_pickup`; chemistry covers passer-receiver, the secondary and the offensive line only).
- **Receivers' blocking is unmeasured on the field** (see 3).

## 5. Identity in the recruiting pitch and on draft boards

What's built (**code**): AI boards and AI recruiting read scheme fit from the measured table (SF11); NFL clubs grade roles (slot or outside, 3-technique or nose, 4-3 end or 3-4 outside linebacker, PRs #466 and #468); the "U" names (WRU, DBU) add 0.03 to 0.06 to a recruit's lean for the leader of each group; your talks can cite draft picks at his position; the Playbook's Identity tab sets your play calling's identity.

Gaps:
- **Fit is one man at a time** (**code**). `fit_values.csv` adds up each man's ratings at his job; no pair or group term. A gap tackle is worth the same beside a double-teamed edge as beside nobody. The measured fit is also small: a roster's best system is worth +0.28 points a game (SF11).
- **No room identity** (**code**). Nothing stores or reads what a position room is built on ("our receivers block", "our front wins with games"). Not on a recruit's reasons, not in a pitch, not in a coach's taste, not on a draft board's need.
- **A recruit doesn't weigh how a school uses his position** (**code**). His development pull is the program's picks and its coach's name (`utility_fit`), not his position's. The U name is a flat lean for one school per group.

## 6. What the screens show

Built (**code**): finds, misses and leads on the Ground screens; the hunt page; your read beside your staff's on every potential word; the Data tab's blocking views for receivers and tight ends and the run-blocking facet grade.

Gaps:
- No room view says what a unit is built on or who fits it.
- No "why he fits beside X" on a recruit or prospect.
- No double-team rate or "attention drawn" number anywhere.
- No read of what the market misses ("the services don't grade blocking; your staff calls him the best blocking receiver in the state").
- No camp read of how a kid takes coaching.

## Proposed, not asked yet

These wait until Cain agrees the problems above are the right ones (his rule of 2026-12-01: problem first, proposals after). Each is one aspect. All proposed, not confirmed.

1. **Measure first, no world.** Add a receiver Run Blocking arm and a partner arm (one edge +15, read the other rushers' pressures) to `ab_check`, and count double teams in `match_check` against real. About 2 hours in a thread. Example: we learn whether a Jameson Williams who blocks adds a tenth of a yard to Gibbs's outside runs or nothing.
2. **The moneyball table.** One table of each rating's engine worth against its weight in the overall, position by position, from `fit_values.csv` and the A/B results. No run. It names what the world underrates.
3. **Audit item 17 gets its lane** (gem supply: unrated recruits at 25% of picks, not 5.5%). Already agreed; this only asks to move it ahead of items 6, 7, 8, 16 and 19.
4. **Some AI staffs read upside with their own eye**, by their evaluators, so a sharp rival can find a gem before the services do.
5. **The camp shows how a kid learns**: a coached rep's read of his technique knack and aptitude, by your position coach's eye.
6. **The first believer's edge reads his loyalty** and how long you were his only school.
7. **Run doubles follow the man**: a staff's plan doubles a dominant nose or 3-technique on runs, as it slides to the best rusher on passes.
8. **Protection reads the whole front**, not one man, inside GP5.
9. **Defensive line chemistry** for stunts and games.
10. **Fit with pair terms**: a man's fit reads who plays next to him (an edge beside a gap tackle, blocking receivers with a wide-zone back), measured on the engine before it enters any board.
11. **Room identity as a stored thing** your staff reads, a recruit weighs and an AI board needs.
12. **Screens**: a room view, a "fits beside" line, double-team rate, the market-miss line, the camp read. UI picks are Claude's, Cain's to change, once the systems behind them exist.

Sources for the real numbers: [Aidan Hutchinson double-teamed more than any other pass rusher in 2022 (Yahoo/ESPN data)](https://www.yahoo.com/sports/aidan-hutchinson-double-teamed-more-115003446.html); [PFF data study: the modern receiver and run blocking](https://www.pff.com/news/nfl-data-study-modern-wide-receiver-recast-run-blocking).
