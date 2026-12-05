# Gap test: the scouting eye and unit identity

Round 2, 2026-12-05 (replaces round 1 of the same day, which Cain found "not exhaustive enough"). Thread "Gap test: scouting eye and unit identity". Read-only: code, docs and the repo's own data tables on main `d44c4dd`; no world run, no engine run. Every claim is marked:

- **code**: read in the code or a how-it-works page;
- **measured**: with where and when;
- **table**: worked out here from a data table already in the repo (no new games);
- **not measured**: nobody knows the size yet.

Cain's ask (2026-12-05): "hidden gems, cold nights at High schools seeing what no one else sees. Finding that one thing that convinces me to overpay to get him signed/commited before other schools have the time to see what i see. Drafting that one player based on synergic aspects", "a set position identity" (the Lions' receivers who block and unlock Gibbs; Hutchinson drawing doubles so a gap tackle and a fast edge eat), and "it's pivotal that mindset rewards you in recruiting".

The test follows one gem from start to finish, at all three seats, then the unit side unit by unit:

1. Where gems come from (the world's supply)
2. Why the world misses them
3. Your tools to see what others don't
4. Acting first: commit, sign, draft
5. Developing him: is your edge real
6. Keeping him once he blooms
7. Getting credit: does a developer's name pay
8. What the world underrates (the moneyball table)
9. Unit synergy in the engine, unit by unit
10. Identity in recruiting, AI building and draft boards
11. The screens
12. What only measuring can answer, with costs
13. Proposals (held until Cain agrees the problems)

## The root cause (added 2026-12-05 after Cain: "you're being symptomathic, i used blocking receivers as an example")

Every finding below is one gap showing in a different place.

- **The world has one measure of a player's worth: his position overall** (**code**). It is a fixed weighted mean of his ratings, its weights hand-set from real scouts' grading sheets ("proposed, not confirmed", `positions.rs`, `POSITION_PROFILES`), never derived from the engine. It is read 206 times in 61 files under `world/` and `career.rs`: talent at creation (`talent_from_z` sets his overall), potential (the overall of his ceilings), stars, AI college evals, NFL boards, free agency, revenue share, roles, transfers. The engine's measured fit is a bolt-on read in 5 files, small and one man at a time.
- **The engine decides games another way** (**code**): specific skills against specific opponents, in specific jobs, beside specific teammates. Nothing joins the two.
- **What follows**: a gem can only be a hidden high overall; every evaluator uses the same yardstick (and college staffs the same upside read), so they differ by noise, not by belief, and there is no market to beat and no identity to learn from; worth is per man and context-free, so unit identity can't exist; credit is judged by the overall, so nobody earns a name for seeing or developing what others missed; and where the engine pays nothing for a real skill, building around it is punished, with no skill-by-skill check of the engine against real football.
- **Direction (a design, Cain's to decide; proposed, not confirmed)**: one model of what wins, measured from the engine by job, scheme and teammates and re-measured whenever the engine changes; every evaluator reads it through its own beliefs, eye and scheme; the services and the public keep the plain overall as the consensus you beat; being right wins games and earns a reputation.

## The short version

- **The cold-night loop is built, and it is mostly skill.** Ground (standing, news in order, leads, finds and blooms, the misses report), your own potential read, film finds, the quiet hunt with its heat, the walk-on paths and a search that can filter any read.
- **But there are a fifth as many gems as real life**, and the world's richest gem signals (how fast a kid learns, his knack) can't be scouted on a recruit at all.
- **The AI never finds a gem.** College staffs read upside only through the services' shared rating and judge a kid only at his high school position. So nobody races you to a gem; you only race the services' clock. That makes acting first nearly free, which also makes it feel like nothing.
- **Developing pays, proving it doesn't.** Your coaching moves a kid's ceiling, but a program or coach that turns two-stars into pros gets no name for it: recruits read pick counts and coach prestige, and coaches are hired on ratings, not on what their players became.
- **The market is blind to exactly the things a developer would exploit.** Every price in the world (stars, AI boards, draft grades, free agency) reads one position overall. Read against the engine's own measured worth, the overall underpays tight end and tackle run blocking, edge and tackle hand use and block shedding, linebacker and safety tackling and zone coverage, a back's speed. Some of the overall's weight sits on ratings the engine pays nothing for (an edge's power rush, a linebacker's play recognition, a corner's press, a receiver's release). Each one is either a moneyball edge or an engine gap, and nothing tells you which.
- **Unit identity barely exists.** There are a few "the star draws help" pieces in the engine. But nothing in the world values how players fit together, nothing stores what a room is built on, and nobody has measured whether pairing pays on the field.

## 1. Where gems come from

What makes a late or hidden riser (**code**, `development.md`):
- Bloom: each boy's growth windows shift by N(0, 1.1) years (−2.5 to +3). Early bloomers start more mature at 14.
- Growth spurt: 9% a year to 17, physical ceilings +2 to +6 (×1.3 strength).
- Potential moves every year to 26 (full to 17, 0.75 to 20, 0.5 to 23) by a drive of work ethic, coachability × coaching, coaching, playing time and situation, at most 5 overall points a year. Breakouts 3.5% a year to 23.
- Speed is mostly set by 20 (80% of its ceiling at 14).
- Hidden technique knack (one in five has it) and body knack decide how fast coaching closes his room (`progression.md`). Learning aptitude speeds the five learned reads by up to 10%.
- Paths: preferred walk-ons, local walk-on offers, open tryouts, fall-camp scholarships for walk-ons who play their way up, junior college movers read again as new, athletes from other sports, a Group of 5 or FCS starter who measures himself against Power 4 starters and transfers up (`recruiting.md`; `world/college.rs`, `lean_checkpoint`).

How many there are (**measured**):
- Realism audit item 17 (seed 321, 2026-11-24): 5.5% of draft picks were unrated recruits (real 25.2%), 47% three-stars (35.9%), 72% of five-stars drafted (63%), 16% of four-stars (22.1%). Agreed with the audit on 2026-11-24, not built.
- Class sim, 2026-11-14 (`afm/late-bloom/findings.md`, no weekly landing): yearly steps of +8 overall are 0.8% in high school and 4% in an FBS first year; of 42,000 natural DBs with man coverage under 45 on senior film, about 2,300 reach any college and almost none reach 80.

Gaps:
- **Gem supply is a fifth of real** (item 17). Its cause per the audit: the services rate nearly everyone who signs. This is the biggest single limit on Cain's loop.
- **Most hidden ceilings never reach college** (**measured**, above). A kid with a 80 ceiling and 40 film gets no offer, so the only person who could find him is you, and only at the high school seat or through Ground.

## 2. Why the world misses them

What hides a kid (**code**, `world/recruiting.rs`, `recruit_visibility`): visibility = 0.05 + 0.3 × his school's prestige + 0.2 × his coach's network + 0.15 × camps he tested at + 0.25 × how his tape stands out + his state's football traffic + a viral clip + a famous name + all-state honors + his coach's calls. A poor family goes to camps at 0.3 the rate. Low visibility widens every read and costs stars (`star_score`: −12 × (1 − seen)²). The tape leans with his system and his schedule (`scouting/footage.rs`, `scout_tilt`).

The services' read (**code**): their projection is `scout_player` at accuracy 12 plus a lasting bias of SD 9 points (+1.6 a year older than his class), moving halfway with each look.

Gaps:
- **A kid playing out of position is hidden from AI colleges forever** (**code**). College staffs judge a recruit at the position his high school plays him (`run_signing_stage`, `c.pos`); only pro scouts project a new spot (`better_position`, NFL eye). Real staffs recruit "athletes" and project spots. For you this is a gem lane; for the AI it is a blind spot nobody ever fills.
- **How his high school used him isn't a hiding place** (**code**). A receiver on a run-first team or a back in a pass-first one has no lower visibility; only tape "context" leans. Real gems often hide in the wrong offense.
- **An injured junior year has no special effect** (**code**). Film is his season's play, so a lost junior season simply reads thin; nothing marks "missed his junior year" as a reason to look again.

## 3. Your tools to see what others don't

Built (**code**):
- Ground: standing with each high school coach decides who hears news first (Home the same day, Trusted a day later, Known on day 3); leads with blanks to fill; finds (an offer while the world rates him three stars or fewer with five or fewer offers); blooms pay standing and finder credit; the September misses report names up to 12 kids nobody of yours looked at (`ground.md`, G4).
- Your own potential read from your own looks, with your eye (0.7 evaluation + 0.3 teaching of his group), judges every screen; your eye's lasting lean shrinks with sharp(eye)³, so a 20 eye reads a trait within about ±1 after a season of tape, a 10 eye ±4 (`scouting.md`).
- Hints from a 13 eye: still growing, frame, work ethic, coachability, love of the game, young for his class, jumps routes, bend for his size, a safety's body at quarterback.
- Film finds: a kid off another kid's tape comes with a read.
- The search (Find) filters on your staff's read of any job, run blocking for a receiver included (`lane_find/fields.rs`, `POS_READS`), on "could play" and on fit.
- High school seat: hunt an in-state kid to transfer in; call colleges to raise a kid's visibility.
- NFL seat: your club's own file; AI clubs also read with their own files (unlike college staffs); small schools marked down −1 (FCS) to −7 (D3) grade points on every board.

Gaps:
- **A recruit's knack and aptitude can't be scouted** (**code**). No look or hint reads the technique knack; its clues show only on your own player's Development tab (`progression.rs`, `clues`). Aptitude shows only through grades.
- **Your camp's "day of coaching" reads nothing about learning** (**code**, `scouting/dept.rs`, camps). It is a Camp look of ratings and times. At real camps how fast a kid takes a coaching point is the thing a position coach drives there to see.
- **The misses report is college only** (**code**). The NFL seat has look-backs for players it graded, but no "who we passed on who became a starter".
- **The small-school discount is flat** (**code**, `scouts.rs`, `competition_discount`). Every AI club takes the same points off; nothing reads how a man did against good opponents or in an all-star week beyond the grade nudge. A flat rule, against Cain's "derive from attributes" rule.

## 4. Acting first: commit, sign, draft

Built (**code**):
- A recruit holding your offer commits on the spot once you lead his race by his bar (0.04 at the first summer wave up to 0.13 in February).
- First school to offer: +0.02 relationship, later early offers +0.01, against a recruit's plain feel for a school of SD 0.07.
- Every NIL dollar is your call; money that tops the field by 1.5 to 2 times usually wins (Rashada 1.46×, Underwood about 1.75 to 2×).
- The hunt: your head coach's time 1.8, a held scholarship, banked NIL, and heat from 0 to 1 (out loud 1.0, a trip seen 0.25, an offer 0.30, a leak 0.20); from 0.2 heat rivals may pile on. Quiet pays. This is the "before others see it" mechanic and it works.
- NFL: trade up on the clock, the undrafted rush with a bonus pool, waiver claims, practice squad poaching.

Gaps:
- **There is nobody to beat to a gem** (**code**). Because AI staffs read upside only through the services (`eval = 0.6 × (film + noise) + 0.4 × (services' projection + noise)`, `recruiting.rs`), a kid the services miss draws no AI offer until his film or stars rise. So overpaying early is rarely needed, and the tension Cain wants ("before other schools have the time") only comes from the services' calendar.
- **The first believer's edge is small and flat** (**code**). +0.02 whatever his loyalty or how long you were alone with him; nothing carries into his bond with the coach who found him.
- **A commit's offers read his public stars** (**code**). When his stars rise, rivals arrive; your own earlier, better read buys only the head start, not a lasting edge.

## 5. Developing him: is your edge real

Built (**code**): potential's drive reads coaching ((coach − 10)/10 terms) and coachability; the weekly landing, focus points (up to about double the climb at 60 minutes), flaws and tools, skill and body projects that move ceilings toward a limit, the knack's clues from three weeks into a project. AI staffs work the same rules with a slightly duller read of the knack (`AI_SHARP` 0.6 against your 1.0).

Gaps:
- **No room-wide emphasis** (**code**). Points of emphasis are set man by man (one or two each). A receivers coach can't make "we block" the room's work; you set it on each receiver.
- **Nobody measures what your development adds** (**not measured**). No tool compares your players' growth with the same players under an AI staff, or counts how many of your low-star signees became starters.

## 6. Keeping him once he blooms

Built (**code**): a Group of 5 or FCS starter measures himself against Power 4 starters and leans to the portal; the portal is a bidding war by value; his college price reads his season and tape; coach bonds (including the man who recruited him) make him likelier to stay; a friend entering pulls a leaning player; your stay-or-go talks.

Gaps:
- **Tampering isn't modelled** (**code**, `recruiting.md`: "rivals before a man enters (tampering) aren't modelled"). In real life your bloomed gem gets calls before the window; that is the cost of developing at a smaller school.
- **Being the one who believed in him doesn't hold him** (**code**). Nothing reads "they offered me when nobody did" at the stay-or-go moment; only the bond's time and trust do.

## 7. Getting credit: does a developer's name pay

Built (**code**): the pro pipeline grade (round-weighted picks of the last four drafts) and coach prestige are a recruit's development pull; a program's U name (WRU, DBU) adds 0.03 to 0.06 to a recruit's lean for the single leader of each group; your talks cite draft picks at his position; Ground finds build your name as a finder; hunt look-backs move your reputation; a high school's prestige climbs with its old players.

Gaps:
- **No developer reputation** (**code**). A pick from a two-star counts the same as a pick from a five-star in the pipeline grade. Nothing reads players who rose above their stars, for a program or a coach. Real programs sell exactly this (Wisconsin, Iowa, Kansas State).
- **Coaches aren't hired on what their players became** (**code**). A position coach's worth is his teaching ratings plus recruiting (`staff_worth`); his rooms' growth doesn't count. This sits inside Cain's new coach design, which this test does not touch.
- **No world count of finds** (**code**). Only your seat keeps finds, so the world can't compare developer programs with buyer programs.

## 8. What the world underrates (the moneyball table)

Every price in the world reads one position overall (`positions.rs`): the services (film is his season's play or overall, `film_raw`), AI college staffs, NFL boards (overall at his pro spot plus youth × potential, Links, fit and role) and free agency (a consensus read on the pay ladder, `market.rs`). AI staffs and boards add a fit term from the engine's measured table, but small (recruiting up to a third of an SD; boards 2.0 × fit weight).

**Table** (worked out here from `data/fit_values.csv`, scheme-fit lane SF11's per-point worth of each watched rating, FBS, 200,000 games, 2026-11-21, averaged over systems and jobs, negatives as 0; against each rating's share of the overall among the same ratings). Read "engine/overall" in percent of the watched ratings:

| Pos | Engine pays more than the overall | The overall pays more than the engine | Overall weight the table doesn't watch |
|---|---|---|---|
| QB | Medium Accuracy 21/10, Deep Accuracy 16/6, Arm 20/11, Eye Manipulation 8/3 | Decisions 3/12 | Play Recognition, Composure |
| RB | Speed 43/12, Elusiveness 17/12 | Ball Security 0/7, Balance 4/9 | - |
| WR | Speed 29/13, Acceleration 18/10, Agility 12/6 | Release 0/8, Ball Tracking 2/8 | (Run Blocking is in neither) |
| TE | Run Blocking 55/15, Agility 11/3, Hand Use 10/4 | Catching 0/16, Strength 0/10, Football IQ 0/7 | Acceleration |
| OT | Run Blocking 46/15, Hand Use 17/12 | Strength 0/12, Anchor 0/10, Football IQ 0/9 | Balance, Discipline |
| IOL | Run Blocking 43/22, Pass Blocking 27/17, Agility 12/3 | Strength 0/14, Anchor 3/13, Football IQ 0/10 | Balance |
| EDGE | Block Shedding 32/11, Hand Use 21/8, Anchor 10/4, Finesse Rush 20/14 | Power Rush 0/13, Acceleration 4/13, Speed 1/9, Flexibility 3/9 | Play Recognition, Anticipation, Motor |
| DT | Block Shedding 31/17, Hand Use 19/11 | Anchor 6/15 | Play Recognition, Motor |
| LB | Zone Coverage 30/9, Tackling 33/15, Block Shedding 15/6 | Play Recognition 2/15, Pursuit 0/9, Football IQ 0/9, Traffic 0/8 | Acceleration |
| CB | Zone Coverage 27/12, Tackling 17/4 | Press 0/8, Speed 11/17, Ball Tracking 0/5 | Flexibility, Contested Catch |
| S | Tackling 39/12, Zone Coverage 28/17, Anticipation 15/8 | Speed 4/15, Football IQ 0/8, Pursuit 0/8 | Disguise, Acceleration |

What it means:
- **Left column: moneyball edges.** Things the engine pays and the market underprices. A blocking tight end who can't catch, a run-blocking tackle with average pass sets, a tackling safety with average speed are cheap and win games. This is the Lions' way of building, and the engine already rewards some of it.
- **Middle column: either the market is wrong or the engine is.** An edge's power rush, a corner's press, a receiver's release, a linebacker's play recognition, a lineman's anchor are real skills in real football. When the engine pays nothing for them, a developer who builds around them is punished for being right. Each needs a look: some are engine gaps, not market errors.
- **Not in the table: the receiver's run blocking.** The stalk block reads it at 0.45 of his block power and the escort blocks after a catch read Blocking in Space, but the fit table doesn't watch it, so its worth is **not measured**. GAPS.md already says the world's receivers block corners too well (Run Blocking 45 against the test league's 30).
- **Caveats.** One table, FBS only, the typical team, averaged over systems; each value carries noise (SF10/SF11 lessons: a share moves ±0.15 to 0.3 points at 2,400 games); it predates the pass-rush lanes of 2026-11-25, which changed the edge and tackle numbers. A zero can mean "measured nothing" rather than "worth nothing". It is a map of where to look, not a verdict.

## 9. Unit synergy in the engine, unit by unit

**Offensive line** (**code**): line chemistry (0.25 + 0.15 per lineman who started 8+ games here last season) feeds stunt pickups; combos on inside zone, zone read, duo and draw; pulls; the climb to the linebacker. Gap: none found for this test.

**Receivers and tight ends blocking** (**code**): receivers stalk block the nearest man off the line on runs (Run Blocking, Hand Use, body); after any catch every free offensive player escorts (Blocking in Space) (`scrimmage.rs`, the `Escort` job). So a blocking room does help runs and yards after the catch in the engine. Gaps: its size is **not measured** (no `ab_check` arm, no fit row, no call lean reads it), and the play caller doesn't lean to wide runs or screens because his receivers block (`roster_values.csv` run rows never read a receiver).

**Backs** (**code**): pass protection picks up blitzers by Football IQ and Pass Blocking. Gap: none for this test.

**The star who draws help on passes** (**code**): each staff's plan names the other side's best rusher when its film puts him 3+ points over its blockers (`calling.rs`, `help_on`, `HELP_GAP`); a spare lineman slides to him, or a back or tight end chips him, and that helper stays rather than help a teammate who is winning. With two good rushers neither is clearly best, so neither is helped. Bracket on the best receiver, the weakest corner attacked, a spy. Gaps: whether this lifts the partners is **not measured**; no tally counts double teams (real: Hutchinson was doubled on 30% of his rushes in 2022, tied with Garrett for the most among edges, ESPN, and still among the pressure leaders); help is one man.

**The star who draws help on runs** (**code**): combos are set by the play, not the man. On a combo the helper climbs when the defender is losing (w < −0.15 after 0.35 s, or after 1.0 s), so a tackle who holds the double keeps the helper longer and frees his linebacker a little. Gap: no staff ever plans an extra double on a dominant nose or 3-technique, so the Vita Vea effect only happens by the play's luck.

**The defensive line as a unit** (**code**): stunts pass off by the offense's line chemistry; Gap: the two rushers running the game have no chemistry of their own; nobody reads a line built of complementary rushers (a gap tackle beside a doubled edge).

**Linebackers behind the line** (**code**): fills, misfits, the second level. Gap: none beyond the help above.

**The secondary** (**code**): chemistry from seasons together feeds coverage hand-offs; the ballhawk free safety behind a blitzing defense (SF6). Gap: none for this test.

**Special teams** (**code**): coverage by the bench. Gap: none for this test.

## 10. Identity in recruiting, AI building and draft boards

Built (**code**): AI recruiting and AI boards add fit from the measured table (SF11); NFL clubs grade roles (slot or outside, 3-technique or nose, 4-3 end or 3-4 outside linebacker, Mike, Will or Sam); U names; picks at his position in talks; the Playbook's Identity tab sets the play calling's identity and shows how the staff reads the roster's fit.

Gaps:
- **Fit is one man at a time** (**code**). `fit_values.csv` sums each man's ratings at his job; no pair or group term. The measured fit is small: a roster's best system +0.28 points a game (SF11).
- **No room identity** (**code**). Nothing stores what a position room is built on, so it can't be on a recruit's reasons, a pitch, a coach's taste, an AI staff's plan or a draft board's need. A draft board's need is the weakest starter (`career.rs`, `need`), not what the room lacks.
- **A recruit doesn't weigh how a school uses his position** (**code**). His development pull is the program's picks and coach, not his position's; the U name is a flat lean for one school per group.
- **AI staffs never recruit to a shape** (**code**). Class plans fill counts per position from real rosters (`class_plan`); boards rank by eval with fit. An AI program never decides "our receivers block" and recruits to it, so the world never shows you identity to learn from or play against.

## 11. The screens

Built (**code**): Ground's map, leads, person and report screens; finds and misses; the hunt page; your read beside your staff's on every potential word; the Find search with job reads and fit; the Development tab's knack clues for your own players; the Data tab's blocking views and run-blocking grades for receivers and tight ends; the Playbook's Identity tab.

Gaps:
- No room view says what a unit is built on or who fits it.
- No "fits beside X" on a recruit or prospect.
- No double-team rate or "attention drawn" number.
- No line for what the market misses ("the services don't grade blocking; your staff calls him the best blocking receiver in the state").
- No camp read of how a kid takes coaching.
- No developer record for a program or a coach ("12 of our last 30 two-stars started").
- At the NFL seat, no "who we passed on".

## 12. What only measuring can answer (costs)

- **A receiver's run blocking and a star's pull on his partners**: two `ab_check` arms (receiver Run Blocking ±15; one edge +15, read the other rushers) and a double-team count in `match_check` against real. About 2 hours in a thread, no world.
- **The moneyball table again, after the pass-rush lanes**: `fit_check values fbs 200000 151`, about 40 minutes, then the same arithmetic. Says which middle-column items are engine gaps.
- **Gem supply on the newest world**: read the seed 321 book's draft-picks-by-stars checks (P25) with the read workflow, about 40 minutes of a runner.
- **Does finding pay**: a small world played on with one program run on finds and one on stars, the same seeds. About 3 to 5 hours, a world run; needs Cain's yes.

## 13. Proposals (held)

Held until Cain agrees the problems above are the right ones (his rule of 2026-12-01: problem first, proposals after). Each is one aspect; all proposed, not confirmed. Order is my suggested order.

1. Measure first (section 12's first two items, about 3 hours, no world).
2. Audit item 17's lane ahead of items 6, 7, 8, 16 and 19 (gem supply).
3. AI staffs read upside with their own eye, by their evaluators, so a sharp rival can find a gem first.
4. AI staffs project a recruit's best spot, as pro scouts do.
5. Your camp shows how a kid takes coaching (his knack and aptitude), by your position coach's eye.
6. The first believer's edge reads his loyalty and how long you were alone with him, and carries into the bond.
7. Tampering before the window, from programs a level up, at your bloomed starters.
8. A developer record for programs and coaches (players above their stars), read by recruits.
9. The middle column's engine gaps fixed where measuring shows the engine underpays a real skill.
10. The play caller leans to wide runs and screens by his receivers' blocking.
11. Run doubles follow the man: a staff's plan doubles a dominant nose or 3-technique.
12. Protection reads the whole front, not one man (inside section 12's GP5).
13. Defensive line chemistry for stunts and games.
14. Fit with pair terms, measured on the engine before any board reads it.
15. Room identity as a stored thing your staff reads, recruits weigh, AI staffs plan for and draft boards need.
16. A room-wide point of emphasis for a position coach.
17. Screens for all of the above (Claude's pick on the look, Cain's to change).

Sources for the real numbers: [Aidan Hutchinson double-teamed more than any other pass rusher in 2022 (Yahoo, ESPN data)](https://www.yahoo.com/sports/aidan-hutchinson-double-teamed-more-115003446.html); [PFF data study: the modern receiver and run blocking](https://www.pff.com/news/nfl-data-study-modern-wide-receiver-recast-run-blocking).
